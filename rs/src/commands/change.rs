//! The commands that change something.
//!
//! A request that creates, changes or deletes must go out exactly as often
//! as the TypeScript sends it. Handing an invocation back starts it over, so
//! everything that could hand back is decided before the first such request:
//! the arguments, the files, the title that has to be searched for, and
//! whether the binary can report a failure the way the TypeScript does on
//! this machine (`Voice::find`). `Changes` holds what is needed from then on.
//! Its `call` still hands back when not a byte of the request has left the
//! machine (no connection), and never after that: a failure becomes the
//! TypeScript's report of it, and what cannot be reported in its words is
//! said in the binary's own (`spoken::unreported`).

use super::{print_object, resolve_file_id, Effects};
use crate::env::{Env, HandBack, Res};
use crate::json::{self, Json, Object};
use crate::mcp::{committed, js_text, Fault, FaultKind, Mcp};
use crate::spoken::{self, Report, Voice};

/// Why a command stopped before its end.
pub enum Stop {
    HandBack,
    Failed(Report),
}

impl From<HandBack> for Stop {
    fn from(_: HandBack) -> Stop {
        Stop::HandBack
    }
}

pub type Done<T> = Result<T, Stop>;

/// Runs a command that changes something. Whatever stops it after the first
/// request is out becomes its outcome.
pub fn run(env: &Env, mcp: &Mcp, effects: &mut Effects, page: &'static str, id: &'static str, command: impl FnOnce(&mut Changes) -> Done<()>) -> Res<()> {
    let voice = Voice::find()?;
    let mut changes = Changes { env, mcp, effects, voice, page, id };
    effects.report = match command(&mut changes) {
        Ok(()) => None,
        Err(Stop::HandBack) if !committed() => return Err(HandBack),
        Err(Stop::HandBack) => Some(spoken::unreported("the answer has another form than expected")),
        Err(Stop::Failed(report)) => Some(report),
    };
    Ok(())
}

pub struct Changes<'a> {
    env: &'a Env,
    pub mcp: &'a Mcp,
    pub effects: &'a mut Effects,
    voice: Voice,
    /// The page of the command's help.
    page: &'static str,
    /// The command in src/spoken_table.rs.
    id: &'static str,
}

/// `retryNetworkErrors`: whether a connection that failed is tried again.
pub const AGAIN: bool = true;
/// `NO_NETWORK_RETRY`: for what would be created twice.
pub const ONCE: bool = false;

impl Changes<'_> {
    /// One call, its failure left to the caller.
    pub fn try_call(&mut self, tool: &str, args: Json, again: bool) -> Res<Result<Json, Fault>> {
        let outcome = self.mcp.change(tool, args, again)?;
        self.settle();
        Ok(outcome)
    }

    /// The command's `call`-th call, whose failure ends it.
    pub fn call(&mut self, call: usize, tool: &str, args: Json, again: bool) -> Done<Json> {
        self.try_call(tool, args, again)?.map_err(|fault| self.fail(call, fault, self.mcp.url()))
    }

    pub fn fail(&self, call: usize, fault: Fault, url: &str) -> Stop {
        Stop::Failed(self.voice.failure(self.page, self.id, call, &fault, url))
    }

    /// `answer.key`, where the answer to the `call`-th call may be null: the
    /// TypeScript fails on that. (Properties of text, numbers and lists are
    /// missing; no name read here is one of theirs.)
    pub fn read(&self, call: usize, answer: &Json, key: &str) -> Done<Option<Json>> {
        match answer.prop(key) {
            Ok(value) => Ok(value.cloned()),
            Err(json::NullAccess) => Err(self.null(call)),
        }
    }

    pub fn null(&self, call: usize) -> Stop {
        self.fail(call, Fault::Known(FaultKind::Null, None), self.mcp.url())
    }

    /// Writes down what has happened so far: the TypeScript counts a call as
    /// soon as it is answered, and a command that ends in the middle (or is
    /// ended with Ctrl-C) has counted those before.
    fn settle(&mut self) {
        crate::usage::record_calls(self.env, self.mcp.take_unrecorded());
        if let Some(document) = self.effects.remember.take() {
            super::read::remember(self.env, &document);
        }
    }

    /// Prints what there is, for a command that takes its time.
    pub fn show(&mut self) {
        use std::io::Write as _;
        debug_assert!(committed());
        let mut stdout = std::io::stdout().lock();
        let _ = stdout.write_all(self.effects.stdout.as_bytes()).and_then(|_| stdout.flush());
        self.effects.stdout.clear();
    }

    /// `error.message` of a call that failed inside a `try`.
    pub fn log(&mut self, line: &str) {
        self.effects.log(line);
    }
}

/// `${value}` for a property that may be missing.
pub fn text(value: Option<&Json>) -> Res<String> {
    value.map_or(Ok("undefined".to_string()), |value| js_text(value).ok_or(HandBack))
}

/// `value ?? other`
pub fn or(value: Option<Json>, other: &str) -> Json {
    value.filter(|value| !matches!(value, Json::Null)).unwrap_or_else(|| json::string(other))
}

/// The arguments of a call: a property that is missing is left out.
pub fn arguments<const N: usize>(pairs: [(&str, Option<Json>); N]) -> Json {
    let mut object = Object::new();
    for (key, value) in pairs {
        if let Some(value) = value {
            object.set(key, value);
        }
    }
    Json::Obj(object)
}

/// `{ ...object, ...value }`
pub fn spread(object: &mut Object, value: &Json) {
    match value {
        Json::Obj(more) => more.entries().for_each(|(key, value)| object.set(&key, value.clone())),
        Json::Arr(items) => items.iter().enumerate().for_each(|(at, item)| object.set(&at.to_string(), item.clone())),
        // One property for each UTF-16 unit; half a character prints as U+FFFD.
        Json::Str(text) => text.encode_utf16().enumerate().for_each(|(at, unit)| {
            object.set(&at.to_string(), json::string(&char::from_u32(unit.into()).unwrap_or('\u{fffd}').to_string()));
        }),
        Json::Null | Json::Bool(_) | Json::Num(_) => {}
    }
}

/// The words `--perm` and `perm set` take, once in lower case and without
/// blanks around them. `None` for any other. (Capitals beyond ASCII are left
/// to the JavaScript before anything is sent.)
pub enum Policy {
    Private,
    Shared(f64),
    Unsupported,
}

pub fn policy(input: &str) -> Res<Policy> {
    let value = json::js_lowercase(json::js_trim(input)).ok_or(HandBack)?;
    Ok(match value.as_str() {
        "private" | "owner" | "me" | "default" => Policy::Private,
        "link-read" | "read" | "view" | "viewer" | "readonly" | "read-only" => Policy::Shared(2.0),
        "link-edit" | "edit" | "write" | "editor" | "editable" | "readwrite" | "read-write" => Policy::Shared(3.0),
        _ => Policy::Unsupported,
    })
}

/// `parseCreateDocPermissionPolicy(opts.perm)` before anything is sent: a
/// word that is no policy is an error the TypeScript reports.
pub fn policy_to_create_with(perm: Option<&str>) -> Res<Option<f64>> {
    match perm.map(policy).transpose()? {
        None | Some(Policy::Private) => Ok(None),
        Some(Policy::Shared(policy)) => Ok(Some(policy)),
        Some(Policy::Unsupported) => Err(HandBack),
    }
}

/// `setDocPermission(fileId, policy)`
pub fn set_policy(file_id: Option<&Json>, policy: f64) -> Json {
    arguments([("file_id", file_id.cloned()), ("policy", Some(Json::Num(policy)))])
}

/// The end of `create` and `import`: the policy is set if one was asked for,
/// then read again; a failure of either is printed, and the command goes on.
pub fn policy_lines(changes: &mut Changes, file_id: Option<&Json>, requested: Option<f64>) -> Done<()> {
    let mut failed = None;
    if let Some(policy) = requested {
        failed = changes.try_call("manage.set_privilege", set_policy(file_id, policy), AGAIN)?.err();
    }
    let line = match failed {
        Some(fault) => Err(fault.message()),
        None => match changes.try_call("manage.get_privilege", arguments([("file_id", file_id.cloned())]), AGAIN)? {
            Err(fault) => Err(fault.message()),
            Ok(Json::Null) => Err("null is not an object (evaluating 'permission.policy')".to_string()),
            Ok(permission) => Ok(super::perm::policy_label(permission.prop("policy").map_err(|_| HandBack)?)?),
        },
    };
    match line {
        Ok(policy) => changes.log(&format!("Policy: {policy}")),
        Err(message) => changes.log(&format!("Policy: unavailable ({message})")),
    }
    let id = text(file_id)?;
    changes.log(&format!("Check: qqdocs perm get {id}"));
    changes.log(&format!("Update: qqdocs perm set {id} <private|link-read|link-edit>"));
    Ok(())
}

/// `printObject({ …, ...result })`
pub fn print_result(changes: &mut Changes, mut object: Object, result: &Json) {
    spread(&mut object, result);
    print_object(&object, changes.effects);
}

/// An object to print, from pairs.
pub fn fields<const N: usize>(pairs: [(&str, Option<Json>); N]) -> Object {
    match arguments(pairs) {
        Json::Obj(object) => object,
        _ => Object::new(),
    }
}

/// `resolveFileId`, whose searches only read: they may hand back, but not
/// once a request is out.
pub fn file_id(changes: &Changes, reference: &str) -> Res<Json> {
    resolve_file_id(changes.mcp, reference).map(|id| json::string(&id))
}
