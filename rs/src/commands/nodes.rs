//! The `space` commands that change something: `create`, `mkdir`, `mkdoc`,
//! `link`, `rm`, `move` (src/index.ts cmdSpaceCreate and the rest).

use super::change::{arguments, fields, file_id, print_result, text, Changes, Done, AGAIN, ONCE};
use super::documents::with;
use super::print_object;
use crate::args::{Flag, Kind, Opt, Spec};
use crate::env::Res;
use crate::json::{self, Json};

const fn option(long: &'static str) -> Opt {
    Opt { long, short: None, kind: Kind::Text }
}

const BEFORE: &[Flag] = &[Flag { long: "before", short: None }];

pub struct Create {
    title: String,
    description: Option<String>,
}

pub fn parse_create(rest: &[String]) -> Option<Create> {
    const SPEC: Spec = Spec { options: &[option("description")], flags: &[] };
    let ([title], parsed) = with(rest, &SPEC)?;
    Some(Create { title, description: parsed.value("description").map(String::from) })
}

pub fn create(changes: &mut Changes, args: &Create) -> Done<()> {
    let call = arguments([("title", Some(json::string(&args.title))), ("description", args.description.as_deref().map(json::string))]);
    let result = changes.call(1, "create_space", call, ONCE)?;
    if result == Json::Null {
        // `Object.entries(null)`
        return Err(changes.null(1));
    }
    print_result(changes, json::Object::new(), &result);
    Ok(())
}

/// `mkdir`, `mkdoc` and `link`: one call, `create_space_node`.
pub struct Node {
    pub page: &'static str,
    pub id: &'static str,
    space: String,
    title: String,
    node_type: &'static str,
    parent: Option<String>,
    before: bool,
    /// What the kind of node adds: its key and its value.
    detail: (&'static str, Json),
}

pub fn parse_mkdir(rest: &[String]) -> Option<Node> {
    const SPEC: Spec = Spec { options: &[option("parent")], flags: BEFORE };
    let ([space, title], parsed) = with(rest, &SPEC)?;
    let detail = ("wiki_folder_node", json::object([("title", json::string(&title))]));
    Some(Node { page: "space mkdir", id: "space-mkdir", space, title, node_type: "wiki_folder", parent: parsed.value("parent").map(String::from), before: parsed.flag("before"), detail })
}

pub fn parse_mkdoc(rest: &[String]) -> Option<Node> {
    const SPEC: Spec = Spec {
        options: &[Opt { long: "type", short: None, kind: Kind::Choice(&["smartcanvas", "doc", "sheet", "slide", "mind", "flowchart", "smartsheet", "form"]) }, option("parent")],
        flags: BEFORE,
    };
    let ([space, title], parsed) = with(rest, &SPEC)?;
    // `normalizeSpaceDocType`
    let kind = match parsed.value("type").unwrap_or("smartcanvas") {
        "doc" => "word",
        "sheet" => "excel",
        kind => kind,
    };
    let detail = ("wiki_tdoc_node", json::object([("title", json::string(&title)), ("doc_type", json::string(kind))]));
    Some(Node { page: "space mkdoc", id: "space-mkdoc", space, title, node_type: "wiki_tdoc", parent: parsed.value("parent").map(String::from), before: parsed.flag("before"), detail })
}

pub fn parse_link(rest: &[String]) -> Option<Node> {
    const SPEC: Spec = Spec { options: &[option("description"), option("parent")], flags: BEFORE };
    let ([space, title, url], parsed) = with(rest, &SPEC)?;
    let detail = (
        "link_node",
        arguments([("title", Some(json::string(&title))), ("link_url", Some(json::string(&url))), ("link_description", parsed.value("description").map(json::string))]),
    );
    Some(Node { page: "space link", id: "space-link", space, title, node_type: "link", parent: parsed.value("parent").map(String::from), before: parsed.flag("before"), detail })
}

pub fn node(changes: &mut Changes, args: &Node) -> Done<()> {
    let call = arguments([
        ("space_id", Some(json::string(&args.space))),
        ("title", Some(json::string(&args.title))),
        ("node_type", Some(json::string(args.node_type))),
        ("parent_node_id", args.parent.as_deref().map(json::string)),
        ("is_before", Some(Json::Bool(args.before))),
        (args.detail.0, Some(args.detail.1.clone())),
    ]);
    let result = changes.call(1, "create_space_node", call, ONCE)?;
    // printCreateNodeResult
    if let Some(node) = changes.read(1, &result, "node_info")?.filter(Json::truthy) {
        let of = |key: &str| node.prop(key).ok().flatten();
        changes.log(&format!("Created: {}", text(of("title"))?));
        changes.log(&format!("Node ID: {}", text(of("node_id"))?));
        if let Some(url) = of("url").filter(|url| url.truthy()) {
            changes.log(&format!("URL: {}", text(Some(url))?));
        }
        if let Some(kind) = of("node_type").filter(|kind| kind.truthy()) {
            changes.log(&format!("Type: {}", kind_of(kind, of("doc_type"))?));
        }
    }
    let (error, trace) = (changes.read(1, &result, "error")?, changes.read(1, &result, "trace_id")?);
    print_object(&fields([("error", error), ("trace_id", trace)]), changes.effects);
    Ok(())
}

/// `describeSpaceNodeKind(node)`
fn kind_of(node_type: &Json, doc_type: Option<&Json>) -> Res<String> {
    match node_type.as_str() {
        Some("wiki_folder") => Ok("folder".to_string()),
        Some("wiki_file") => match doc_type.filter(|kind| kind.truthy()) {
            Some(kind) => text(Some(kind)),
            None => Ok("file".to_string()),
        },
        _ => text(Some(node_type)),
    }
}

pub struct Remove {
    space: String,
    node: String,
    all: bool,
}

pub fn parse_remove(rest: &[String]) -> Option<Remove> {
    let ([space, node], parsed) = with(rest, &Spec { options: &[], flags: &[Flag { long: "all", short: None }] })?;
    Some(Remove { space, node, all: parsed.flag("all") })
}

pub fn remove(changes: &mut Changes, args: &Remove) -> Done<()> {
    let (space, node) = (json::string(&args.space), json::string(&args.node));
    let call = arguments([("space_id", Some(space.clone())), ("node_id", Some(node.clone())), ("remove_type", args.all.then(|| json::string("all")))]);
    let result = changes.call(1, "delete_space_node", call, AGAIN)?;
    let kind = json::string(if args.all { "all" } else { "current" });
    print_result(changes, fields([("space_id", Some(space)), ("node_id", Some(node)), ("remove_type", Some(kind))]), &result);
    Ok(())
}

pub struct Move {
    reference: String,
    space: String,
    parent: Option<String>,
}

pub fn parse_move(rest: &[String]) -> Option<Move> {
    const SPEC: Spec = Spec { options: &[option("parent")], flags: &[] };
    let ([reference, space], parsed) = with(rest, &SPEC)?;
    Some(Move { reference, space, parent: parsed.value("parent").map(String::from) })
}

/// `moveFileToSpace(fileId, spaceId, targetParentId)`
pub fn moving(file_id: Option<Json>, space: &str, parent: Option<&str>) -> Json {
    arguments([("file_id", file_id), ("space_id", Some(json::string(space))), ("target_parent_id", parent.map(json::string))])
}

pub fn move_file(changes: &mut Changes, args: &Move) -> Done<()> {
    let id = file_id(changes, &args.reference)?;
    let result = changes.call(1, "manage.move_file_to_space", moving(Some(id.clone()), &args.space, args.parent.as_deref()), AGAIN)?;
    print_result(changes, fields([("file_id", Some(id)), ("space_id", Some(json::string(&args.space)))]), &result);
    Ok(())
}
