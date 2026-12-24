//! The commands that create, change or delete a document: `rename`, `cp`,
//! `delete`, `perm set`, `canvas edit`, `create`, `flowchart` (src/index.ts
//! cmdDocsRename and the rest). `import` is in import.rs.

use super::change::{self, arguments, fields, file_id, or, policy, policy_lines, policy_to_create_with, print_result, set_policy, text, Changes, Done, Policy, AGAIN, ONCE};
use super::{print_object, Effects};
use crate::args::{self, Kind, Opt, Parsed, Spec};
use crate::env::{Env, HandBack, Res};
use crate::json::{self, js_len, Json};
use crate::mcp::{Failed, Fault, FaultKind, Mcp};
use crate::spoken::Piece;

const fn option(long: &'static str) -> Opt {
    Opt { long, short: None, kind: Kind::Text }
}

const NOTHING: Spec = Spec { options: &[], flags: &[] };

/// A command line with exactly these positionals.
pub fn with<const N: usize>(rest: &[String], spec: &Spec) -> Option<([String; N], Parsed)> {
    let mut parsed = args::parse(rest, spec)?;
    let positionals = std::mem::take(&mut parsed.positionals).try_into().ok()?;
    Some((positionals, parsed))
}

fn owned(value: Option<&str>) -> Option<String> {
    value.map(String::from)
}

// ── rename ───────────────────────────────────────────────────────────────────

pub struct Rename {
    reference: String,
    title: String,
}

pub fn parse_rename(rest: &[String]) -> Option<Rename> {
    let ([reference, title], _) = with(rest, &NOTHING)?;
    Some(Rename { reference, title })
}

/// `renameDoc(fileId, title)`
pub fn renaming(file_id: Option<Json>, title: &str) -> Json {
    arguments([("file_id", file_id), ("title", Some(json::string(title)))])
}

pub fn rename(changes: &mut Changes, args: &Rename) -> Done<()> {
    let id = file_id(changes, &args.reference)?;
    let result = changes.call(1, "manage.rename_file_title", renaming(Some(id.clone()), &args.title), AGAIN)?;
    let title = or(changes.read(1, &result, "title")?, &args.title);
    let trace = changes.read(1, &result, "trace_id")?;
    print_object(&fields([("file_id", Some(id)), ("title", Some(title)), ("trace_id", trace)]), changes.effects);
    Ok(())
}

// ── cp ───────────────────────────────────────────────────────────────────────

pub struct Copy {
    reference: String,
    title: Option<String>,
}

pub fn parse_copy(rest: &[String]) -> Option<Copy> {
    const SPEC: Spec = Spec { options: &[option("title")], flags: &[] };
    let ([reference], parsed) = with(rest, &SPEC)?;
    Some(Copy { reference, title: owned(parsed.value("title")) })
}

pub fn copy(changes: &mut Changes, args: &Copy) -> Done<()> {
    let source = file_id(changes, &args.reference)?;
    let copy = changes.call(1, "manage.copy_file", arguments([("file_id", Some(source.clone()))]), ONCE)?;
    let mut title = changes.read(1, &copy, "title")?;
    let id = changes.read(1, &copy, "id")?;
    if let Some(wanted) = args.title.as_deref().filter(|wanted| title.as_ref().and_then(Json::as_str) != Some(wanted)) {
        let renamed = changes.call(2, "manage.rename_file_title", renaming(id.clone(), wanted), AGAIN)?;
        title = Some(or(changes.read(2, &renamed, "title")?, wanted));
    }
    let url = changes.read(1, &copy, "url")?;
    print_object(&fields([("file_id", id), ("title", title), ("url", url), ("source_file_id", Some(source))]), changes.effects);
    Ok(())
}

// ── perm set ─────────────────────────────────────────────────────────────────

pub struct SetPolicy {
    reference: String,
    policy: String,
}

pub fn parse_set_policy(rest: &[String]) -> Option<SetPolicy> {
    let ([reference, policy], _) = with(rest, &NOTHING)?;
    Some(SetPolicy { reference, policy })
}

pub fn set_permission(changes: &mut Changes, args: &SetPolicy) -> Done<()> {
    let id = file_id(changes, &args.reference)?;
    let policy = match policy(&args.policy)? {
        Policy::Shared(policy) => policy,
        Policy::Private => {
            changes.log("Setting \"private\" is not supported by Tencent Docs MCP. New documents default to private.");
            return Ok(());
        }
        Policy::Unsupported => {
            changes.log("Unsupported permission policy. Use \"private\", \"link-read\", or \"link-edit\".");
            return Ok(());
        }
    };
    let answer = changes.call(1, "manage.set_privilege", set_policy(Some(&id), policy), AGAIN)?;
    // `{ ...permission, policy: describeDocPermissionPolicy(policy) }`
    let mut permission = json::Object::new();
    change::spread(&mut permission, &answer);
    permission.set("policy", json::string(if policy == 2.0 { "link-read" } else { "link-edit" }));
    print_object(&permission, changes.effects);
    Ok(())
}

// ── canvas edit ──────────────────────────────────────────────────────────────

pub struct Edit {
    reference: String,
    action: &'static str,
    id: Option<String>,
    content: Option<String>,
}

/// Also `assertCanvasEditArgs`: an action it does not know, or one without
/// what it needs, is an error the TypeScript reports.
pub fn parse_edit(rest: &[String]) -> Option<Edit> {
    const SPEC: Spec = Spec { options: &[option("id"), option("content")], flags: &[] };
    let ([reference, action], parsed) = with(rest, &SPEC)?;
    let action = json::js_trim(&action);
    let action = match action.is_ascii().then(|| action.to_ascii_uppercase())?.as_str() {
        "INSERT_BEFORE" | "INSERT-BEFORE" | "BEFORE" => "INSERT_BEFORE",
        "INSERT_AFTER" | "INSERT-AFTER" | "AFTER" | "APPEND" => "INSERT_AFTER",
        "UPDATE" => "UPDATE",
        "DELETE" => "DELETE",
        _ => return None,
    };
    let (id, content) = (owned(parsed.value("id")), owned(parsed.value("content")));
    let complete = (id.is_some() || action.starts_with("INSERT")) && (content.is_some() || action == "DELETE");
    complete.then_some(Edit { reference, action, id, content })
}

pub fn edit(changes: &mut Changes, args: &Edit) -> Done<()> {
    let id = file_id(changes, &args.reference)?;
    let call = arguments([
        ("file_id", Some(id.clone())),
        ("action", Some(json::string(args.action))),
        ("id", args.id.as_deref().map(json::string)),
        ("content", args.content.as_deref().map(json::string)),
    ]);
    let result = changes.call(1, "smartcanvas.edit", call, if args.action.starts_with("INSERT") { ONCE } else { AGAIN })?;
    print_result(changes, fields([("file_id", Some(id)), ("action", Some(json::string(args.action)))]), &result);
    Ok(())
}

// ── create ───────────────────────────────────────────────────────────────────

pub struct Create {
    title: String,
    kind: String,
    format: Option<String>,
    content: Option<String>,
    perm: Option<f64>,
}

const KINDS: &[&str] = &["smartcanvas", "doc", "sheet", "slide", "mind", "flowchart", "smartsheet", "form"];

pub fn parse_create(rest: &[String]) -> Option<Create> {
    const SPEC: Spec = Spec {
        options: &[
            Opt { long: "type", short: None, kind: Kind::Choice(KINDS) },
            Opt { long: "format", short: None, kind: Kind::Choice(&["mdx", "markdown"]) },
            option("perm"),
            option("content"),
        ],
        flags: &[],
    };
    let ([title], parsed) = with(rest, &SPEC)?;
    Some(Create {
        title,
        kind: parsed.value("type").unwrap_or("smartcanvas").to_string(),
        format: owned(parsed.value("format")),
        content: owned(parsed.value("content")),
        perm: policy_to_create_with(parsed.value("perm")).ok()?,
    })
}

impl Create {
    /// `createDoc` has two calls, and a failure is reported from its own.
    fn canvas_content(&self) -> Option<&str> {
        self.content.as_deref().filter(|_| self.kind == "smartcanvas")
    }

    pub fn id(&self) -> &'static str {
        if self.canvas_content().is_some() { "create-canvas" } else { "create" }
    }
}

/// `createDoc(title, "smartcanvas", { content, contentFormat })`
pub fn creating_canvas(title: &str, content: &str, format: Option<&str>) -> Json {
    arguments([("title", Some(json::string(title))), ("mdx", Some(json::string(content))), ("content_format", format.map(json::string))])
}

pub fn create(changes: &mut Changes, args: &Create) -> Done<()> {
    let result = match args.canvas_content() {
        Some(content) => changes.call(1, "create_smartcanvas_by_mdx", creating_canvas(&args.title, content, args.format.as_deref()), ONCE)?,
        None => changes.call(1, "manage.create_file", arguments([("title", Some(json::string(&args.title))), ("file_type", Some(json::string(&args.kind)))]), ONCE)?,
    };
    let id = changes.read(1, &result, "file_id")?;
    // Texts first: an id the TypeScript cannot make text of ends it here.
    text(id.as_ref())?;
    let title = text(Some(&or(changes.read(1, &result, "title")?, &args.title)))?;
    changes.log(&format!("Created: {title}"));
    let url = text(changes.read(1, &result, "url")?.as_ref())?;
    changes.log(&format!("URL: {url}"));
    changes.log(&format!("ID: {}", text(id.as_ref())?));
    policy_lines(changes, id.as_ref(), args.perm)
}

// ── flowchart ────────────────────────────────────────────────────────────────

pub struct Flowchart {
    title: String,
    mermaid: Option<String>,
    file: Option<String>,
    perm: Option<String>,
}

pub fn parse_flowchart(rest: &[String]) -> Option<Flowchart> {
    const SPEC: Spec = Spec {
        options: &[
            Opt { long: "mermaid", short: Some("m"), kind: Kind::Text },
            Opt { long: "file", short: Some("f"), kind: Kind::Text },
            option("perm"),
        ],
        flags: &[],
    };
    let ([title], parsed) = with(rest, &SPEC)?;
    Some(Flowchart { title, mermaid: owned(parsed.value("mermaid")), file: owned(parsed.value("file")), perm: owned(parsed.value("perm")) })
}

pub fn flowchart(changes: &mut Changes, args: &Flowchart) -> Done<()> {
    // `argv.mermaid ?? (argv.file ? readFileSync(argv.file, "utf-8") : undefined)`;
    // a file that cannot be read is an error the TypeScript reports. It is
    // looked at before the service is, as there. (No diagram at all: see
    // `no_diagram`.)
    let mermaid = args.diagram()?.ok_or(HandBack)?;
    // Read before the request: what it can hand back, it has to now. The
    // TypeScript finds a word that is no policy only after the document has
    // been created.
    let policy = args.perm.as_deref().map(policy).transpose()?;
    let result = changes.call(1, "create_flowchart_by_mermaid", arguments([("title", Some(json::string(&args.title))), ("mermaid", Some(json::string(&mermaid)))]), AGAIN)?;
    let url = changes.read(1, &result, "url")?;
    let id = changes.read(1, &result, "file_id")?;
    changes.log(&format!("Created: {}", args.title));
    changes.log(&format!("URL: {}", text(url.as_ref())?));
    changes.log(&format!("ID: {}", text(id.as_ref())?));
    match policy {
        None | Some(Policy::Private) => {}
        Some(Policy::Shared(policy)) => {
            changes.call(2, "manage.set_privilege", set_policy(id.as_ref(), policy), AGAIN)?;
        }
        Some(Policy::Unsupported) => return Err(changes.fail(0, Fault::Known(FaultKind::BadPolicy, None), "")),
    }
    Ok(())
}

impl Flowchart {
    /// The diagram's text; `None` where there is none or an empty one.
    pub fn diagram(&self) -> Res<Option<String>> {
        let text = match (&self.mermaid, &self.file) {
            (Some(mermaid), _) => mermaid.clone(),
            (None, Some(file)) => String::from_utf8_lossy(&std::fs::read(file).map_err(|_| HandBack)?).into_owned(),
            (None, None) => return Ok(None),
        };
        Ok(Some(text).filter(|text| !text.is_empty()))
    }
}

/// `flowchart` without a diagram: one line, and exit code 1.
pub fn no_diagram() -> Res<Effects> {
    let voice = crate::spoken::Voice::find()?;
    Ok(Effects { report: Some(vec![Piece::Stderr(voice.console_error("Provide --mermaid <string> or --file <path>"))]), ..Effects::default() })
}

// ── delete ───────────────────────────────────────────────────────────────────

pub struct Delete {
    reference: String,
    confirm: Option<String>,
}

pub fn parse_delete(rest: &[String]) -> Option<Delete> {
    // `sha` is another name of `confirm`; the two together make a list.
    const SPEC: Spec = Spec { options: &[Opt { long: "confirm", short: Some("c"), kind: Kind::Text }, option("sha")], flags: &[] };
    let ([reference], parsed) = with(rest, &SPEC)?;
    let confirm = match (parsed.value("confirm"), parsed.value("sha")) {
        (Some(_), Some(_)) => return None,
        (confirm, sha) => owned(confirm.or(sha)),
    };
    Some(Delete { reference, confirm })
}

/// `createDeleteConfirmCode(content)`: the first six bytes of the SHA-256.
fn confirm_code(content: &str) -> String {
    use sha2::Digest as _;
    let hash = sha2::Sha256::digest(content.as_bytes());
    let number = hash[..6].iter().fold(0u64, |number, byte| number << 8 | u64::from(*byte));
    format!("{:04}", number % 10_000)
}

/// What `delete` does before it deletes: everything but the last step, which
/// is `Some` with the document's id and the code when it is to be taken.
pub fn delete_check(env: &Env, mcp: &Mcp, args: &Delete, effects: &mut Effects) -> Res<Option<(Json, String)>> {
    let id = super::resolve_file_id(mcp, &args.reference)?;
    let cached = if args.confirm.is_some() { super::read::cached(env, &id)? } else { None };
    let (info, content) = match cached {
        Some((info, content)) => (info, content),
        None => {
            // As in `read`: the counts of two calls at once, before
            // ~/.qqdocs exists, overwrite each other in the TypeScript.
            if mcp.calls() == 0 && !env.state_dir().is_dir() {
                return Err(HandBack);
            }
            let (info_tool, info_args) = super::info_call(&id);
            let mut answers = mcp.call_together(vec![(info_tool, info_args, true), ("get_content", json::object([("file_id", json::string(&id))]), false)]).into_iter();
            let info = match answers.next().ok_or(HandBack)? {
                Ok(info) => info,
                Err(Failed::Thrown) => Json::Null,
                Err(Failed::NotReproduced) => return Err(HandBack),
            };
            // A document that cannot be read is reported with the error's
            // message; nothing has been changed, so the JavaScript does it.
            let answer = answers.next().ok_or(HandBack)?.map_err(|_| HandBack)?;
            let Some(content) = answer.as_object().and_then(|answer| answer.get("content")).and_then(Json::as_str).map(String::from) else { return Err(HandBack) };
            effects.remember = Some(super::read::Remember::new(&id, &content, &info));
            (Some(info), content)
        }
    };
    let expected = confirm_code(&content);
    let again = format!("Re-run: qqdocs delete {id} --confirm={expected}");
    let Some(confirm) = &args.confirm else {
        // `docInfo?.title ?? docInfo?.file_name`
        let field = |first: &str, second: &str| {
            let info = info.as_ref()?.as_object()?;
            info.get(first).filter(|value| !matches!(value, Json::Null)).or_else(|| info.get(second)).filter(|value| value.truthy())
        };
        if let Some(title) = field("title", "file_name") {
            effects.log(&format!("  title: {}", text(Some(title))?));
        }
        if let Some(url) = field("url", "file_url") {
            effects.log(&format!("  url:   {}", text(Some(url))?));
        }
        effects.log(&format!("  id:    {id}"));
        let length = js_len(&content);
        effects.log(&format!("  size:  {} chars", grouped(length)?));
        let snippet = json::js_cut(&json::collapse_whitespace(&content), 120);
        if !snippet.is_empty() {
            effects.log(&format!("  preview: {snippet}{}", if length > 120 { "…" } else { "" }));
        }
        effects.log("\n⚠  Moves to recycle bin at docs.qq.com/desktop/trash — not restorable via CLI.");
        effects.log(&format!("\nConfirm code: {expected}"));
        effects.log(&again);
        return Ok(None);
    };
    // `normalizeDeleteConfirmCode`
    let provided = json::js_trim(confirm);
    if provided.len() != 4 || !provided.bytes().all(|b| b.is_ascii_digit()) {
        effects.log("Delete confirmation code must be exactly 4 digits.");
        return Ok(None);
    }
    if provided != expected {
        effects.log("Confirmation code mismatch for current document content.");
        effects.log(&format!("Expected: {expected}"));
        effects.log(&again);
        return Ok(None);
    }
    Ok(Some((json::string(&id), provided.to_string())))
}

pub fn delete(changes: &mut Changes, id: Json, code: String) -> Done<()> {
    let result = changes.call(1, "manage.delete_file", arguments([("file_id", Some(id.clone()))]), AGAIN)?;
    print_result(changes, fields([("file_id", Some(id)), ("delete_type", Some(json::string("origin"))), ("confirm", Some(json::string(&code)))]), &result);
    let link = super::link("docs.qq.com/desktop/trash", "https://docs.qq.com/desktop/trash");
    changes.log(&format!("\nMoved to recycle bin. Restore at: {link}"));
    Ok(())
}

/// `chars.toLocaleString()`. On Linux bun writes numbers as en-US does
/// whatever the environment says; on a Mac the system's language decides, so
/// a number that would be grouped goes back there.
fn grouped(number: usize) -> Res<String> {
    let digits = number.to_string();
    if digits.len() > 3 && !cfg!(target_os = "linux") {
        return Err(HandBack);
    }
    let mut out = String::new();
    for (at, digit) in digits.char_indices() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirm_codes() {
        // As rs/spoken.gen.mjs has it from node's crypto.
        assert_eq!(confirm_code("text"), "1142");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn numbers_are_grouped() {
        for (number, text) in [(0, "0"), (999, "999"), (1000, "1,000"), (123_456, "123,456"), (1_234_567, "1,234,567")] {
            assert_eq!(grouped(number).unwrap(), text);
        }
    }
}
