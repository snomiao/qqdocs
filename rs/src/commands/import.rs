//! `qqdocs import <path>` (src/index.ts cmdDocsImport): Markdown becomes a
//! new document in one call; any other file is announced, uploaded to an
//! address the service names, and asked after until it is imported.

use std::path::Path;
use std::time::{Duration, Instant};

use super::change::{arguments, or, policy_lines, policy_to_create_with, text, Changes, Done, Stop, AGAIN, ONCE};
use super::documents::{creating_canvas, renaming, with};
use super::nodes::moving;
use crate::args::{Kind, Opt, Spec};
use crate::env::{HandBack, Res};
use crate::json::{self, Json};
use crate::mcp::{Fault, FaultKind};
use crate::url::Address;

pub struct Args {
    path: String,
    title: Option<String>,
    perm: Option<f64>,
    space: Option<String>,
    parent: Option<String>,
    poll: f64,
    timeout: f64,
    /// The format of a file that becomes a document at once; `None` for one
    /// that is uploaded.
    canvas: Option<&'static str>,
}

pub enum Parsed {
    Import(Args),
    /// `--parent` without `--space`: one line, and nothing is done.
    ParentAlone,
}

pub fn parse(rest: &[String]) -> Option<Parsed> {
    const fn option(long: &'static str, kind: Kind) -> Opt {
        Opt { long, short: None, kind }
    }
    const SPEC: Spec = Spec {
        options: &[
            option("title", Kind::Text),
            option("perm", Kind::Text),
            option("space", Kind::Text),
            option("parent", Kind::Text),
            option("poll", Kind::Count),
            option("timeout", Kind::Count),
        ],
        flags: &[],
    };
    let ([path], parsed) = with(rest, &SPEC)?;
    let owned = |name: &str| parsed.value(name).map(String::from);
    if parsed.value("parent").is_some() && parsed.value("space").is_none() {
        return Some(Parsed::ParentAlone);
    }
    // detectLocalDocImportStrategy; a kind of file it does not take is an
    // error the TypeScript reports.
    let extension = extension(name_of(&path)?);
    let canvas = match extension.is_ascii().then(|| extension.to_ascii_lowercase())?.as_str() {
        ".md" | ".markdown" => Some("markdown"),
        ".mdx" => Some("mdx"),
        ".xls" | ".xlsx" | ".csv" | ".doc" | ".docx" | ".txt" | ".text" | ".ppt" | ".pptx" | ".pdf" | ".xmind" => None,
        _ => return None,
    };
    Some(Parsed::Import(Args {
        title: owned("title"),
        perm: policy_to_create_with(parsed.value("perm")).ok()?,
        space: owned("space"),
        parent: owned("parent"),
        poll: parsed.count("poll").unwrap_or(5000.0),
        timeout: parsed.count("timeout").unwrap_or(300_000.0),
        canvas,
        path,
    }))
}

impl Args {
    /// The command in src/spoken_table.rs.
    pub fn id(&self) -> &'static str {
        if self.canvas.is_some() { "import-canvas" } else { "import" }
    }
}

/// `basename(path)`; a path that ends in a slash is left to the JavaScript.
fn name_of(path: &str) -> Option<&str> {
    path.rsplit('/').next().filter(|name| !name.is_empty() && *name != "." && *name != "..")
}

/// `extname(name)`: from the last dot, unless the name starts with it.
fn extension(name: &str) -> &str {
    name.rfind('.').filter(|at| *at > 0).map_or("", |at| &name[at..])
}

/// `readLocalFile(path)`; whatever is wrong with the file is an error the
/// TypeScript reports.
fn read_file(path: &str) -> Res<Vec<u8>> {
    let file = Path::new(path);
    if !std::fs::metadata(file).map_err(|_| HandBack)?.is_file() {
        return Err(HandBack);
    }
    std::fs::read(file).map_err(|_| HandBack)
}

pub fn run(changes: &mut Changes, args: &Args) -> Done<()> {
    let bytes = read_file(&args.path)?;
    let name = name_of(&args.path).ok_or(HandBack)?;
    let (id, url, title) = match args.canvas {
        Some(format) => {
            // `basename(path, extname(path))`
            let title = args.title.as_deref().unwrap_or(&name[..name.len() - extension(name).len()]);
            let content = String::from_utf8_lossy(&bytes);
            let result = changes.call(1, "create_smartcanvas_by_mdx", creating_canvas(title, &content, Some(format)), ONCE)?;
            let id = changes.read(1, &result, "file_id")?;
            (id, changes.read(1, &result, "url")?, or(changes.read(1, &result, "title")?, title))
        }
        None => upload(changes, args, name, &bytes)?,
    };
    if let Some(space) = &args.space {
        // The second call of a document made at once, the sixth of an upload.
        let call = if args.canvas.is_some() { 2 } else { 6 };
        changes.call(call, "manage.move_file_to_space", moving(id.clone(), space, args.parent.as_deref()), AGAIN)?;
    }
    text(id.as_ref())?;
    changes.log(&format!("{}: {}", if args.canvas.is_some() { "Created" } else { "Imported" }, text(Some(&title))?));
    if let Some(url) = url.filter(Json::truthy) {
        changes.log(&format!("URL: {}", text(Some(&url))?));
    }
    changes.log(&format!("ID: {}", text(id.as_ref())?));
    if let Some(space) = &args.space {
        let parent = args.parent.as_ref().map_or(String::new(), |parent| format!(" (parent: {parent})"));
        changes.log(&format!("Space: {space}{parent}"));
    }
    policy_lines(changes, id.as_ref(), args.perm)
}

/// importLocalFile, and the title set afterwards: the document's id, address
/// and title.
fn upload(changes: &mut Changes, args: &Args, name: &str, bytes: &[u8]) -> Done<(Option<Json>, Option<Json>, Json)> {
    use md5::Digest as _;
    let md5: String = md5::Md5::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    let file = |more: [(&str, Option<Json>); 2]| {
        let [key, task] = more;
        arguments([("file_name", Some(json::string(name))), ("file_size", Some(Json::Num(bytes.len() as f64))), ("file_md5", Some(json::string(&md5))), key, task])
    };
    changes.log(&format!("Uploading: {name}"));
    let prepared = changes.call(1, "manage.pre_import", file([("file_key", None), ("task_id", None)]), ONCE)?;
    changes.show();
    let target = changes.read(1, &prepared, "upload_url")?;
    let address = target.as_ref().and_then(Json::as_str).and_then(|url| Address::parse(url, None)).ok_or_else(|| other(changes, "the service named no address to upload the file to"))?;
    changes.mcp.upload(&address, bytes)?.map_err(|fault| changes.fail(2, fault))?;
    let key = changes.read(1, &prepared, "file_key")?;
    let task = changes.read(1, &prepared, "task_id")?;
    let started = changes.call(3, "manage.async_import", file([("file_key", key), ("task_id", task)]), ONCE)?;
    let task = changes.read(3, &started, "task_id")?;
    let done = wait(changes, args, task)?;
    let of = |key: &str| done.prop(key).ok().flatten().cloned();
    let id = of("file_id");
    let mut title = or(of("file_name"), args.title.as_deref().unwrap_or(name));
    if let Some(wanted) = args.title.as_deref().filter(|wanted| of("file_name").as_ref().and_then(Json::as_str) != Some(wanted)) {
        let renamed = changes.call(5, "manage.rename_file_title", renaming(id.clone(), wanted), AGAIN)?;
        title = or(changes.read(5, &renamed, "title")?, wanted);
    }
    Ok((id, of("file_url"), title))
}

/// waitForImport: a line whenever the progress changes, until it is 100.
fn wait(changes: &mut Changes, args: &Args, task: Option<Json>) -> Done<Json> {
    let pause = args.poll.max(250.0);
    let timeout = args.timeout.max(pause);
    let started = Instant::now();
    let mut last = Some(Json::Num(-1.0));
    loop {
        let answer = changes.call(4, "manage.import_progress", arguments([("task_id", task.clone())]), AGAIN)?;
        let progress = changes.read(4, &answer, "progress")?;
        // (`!==`: a list or an object is never the one of the answer before.)
        if progress != last || matches!(progress, Some(Json::Arr(_) | Json::Obj(_))) {
            changes.log(&format!("Progress: {}%", text(progress.as_ref())?));
            changes.show();
            last = progress.clone();
        }
        // `(progress.progress ?? 0) >= 100`
        if progress.as_ref().map_or(Ok(0.0), number)? >= 100.0 {
            return Ok(answer);
        }
        if started.elapsed().as_millis() as f64 >= timeout {
            let at = text(progress.filter(|progress| !matches!(progress, Json::Null)).as_ref().or(Some(&Json::Num(0.0))))?;
            let message = format!("Import timed out after {}ms (last progress: {at}%).", json::number_to_string(timeout));
            return Err(changes.fail(0, Fault::Known(FaultKind::TimedOut, Some(message))));
        }
        std::thread::sleep(Duration::from_millis(pause as u64));
    }
}

/// What JavaScript makes of a value it compares with a number.
fn number(value: &Json) -> Res<f64> {
    Ok(match value {
        Json::Null => 0.0,
        Json::Bool(value) => f64::from(u8::from(*value)),
        Json::Num(value) => *value,
        Json::Str(_) | Json::Arr(_) | Json::Obj(_) => json::js_number(&text(Some(value))?),
    })
}

fn other(changes: &Changes, why: &str) -> Stop {
    changes.fail(0, Fault::Other(why.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_extensions() {
        for (path, name, ext) in [("a.md", "a.md", ".md"), ("x/y.z/notes", "notes", ""), ("/a/.md", ".md", ""), ("a.tar.GZ", "a.tar.GZ", ".GZ"), ("a.", "a.", ".")] {
            assert_eq!(name_of(path), Some(name));
            assert_eq!(extension(name), ext, "{path}");
        }
        for path in ["a/", ".", "x/..", ""] {
            assert_eq!(name_of(path), None, "{path}");
        }
    }
}
