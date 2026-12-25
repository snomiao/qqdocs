//! What yargs answers itself: help pages, `--version`, `completion`, and
//! the two mistakes people make most, a word too few and a word too many.
//!
//! Taken in the plainest spelling only: the command, its subcommand, and
//! `--help`, `-h` or `--version` as the last word. Everything else about
//! yargs's own output (the word `help`, options it does not know, values it
//! does not take) stays with yargs.

use super::Effects;
use crate::args::{self, Flag, Kind, Opt, Spec};
use crate::env::Res;
use crate::spoken::{self, Voice};

pub enum Args {
    Help(&'static str),
    Version,
    Completion,
    /// No command at all.
    NoCommand,
    /// `space`, `perm` or `canvas` alone, or fewer words than the command
    /// needs: the page, how many there are and how many it takes.
    TooFew(&'static str, usize, usize),
    /// Words the command has no use for.
    Unknown(&'static str, Vec<String>),
}

const fn text(long: &'static str) -> Opt {
    Opt { long, short: None, kind: Kind::Text }
}
const fn flag(long: &'static str) -> Flag {
    Flag { long, short: None }
}

/// A command as yargs sees it: its page, its names, how many words it needs
/// and how many it takes, and the options that change nothing about that.
/// Options whose values yargs checks are left out: with one of those on the
/// line, which mistake it names first is its own affair.
struct Shape {
    page: &'static str,
    names: &'static [&'static str],
    needs: usize,
    takes: usize,
    spec: Spec,
}

const fn shape(page: &'static str, names: &'static [&'static str], needs: usize, takes: usize, options: &'static [Opt], flags: &'static [Flag]) -> Shape {
    Shape { page, names, needs, takes, spec: Spec { options, flags } }
}

/// `sync` is not here: it has no builder, and yargs runs it even with --help.
static SHAPES: &[Shape] = &[
    shape("tools", &["tools"], 0, 1, &[], &[]),
    shape("raw", &["raw"], 1, 1, &[text("json")], &[]),
    shape("ls", &["ls", "list"], 0, 1, &[], &[flag("json"), Flag { long: "dates", short: Some("d") }]),
    shape("search", &["search"], 1, 1, &[], &[flag("json")]),
    shape("read", &["read"], 1, 1, &[], &[]),
    shape("rename", &["rename", "mv"], 2, 2, &[], &[]),
    shape("open", &["open"], 1, 1, &[], &[]),
    shape("cp", &["cp", "copy"], 1, 1, &[text("title")], &[]),
    shape("delete", &["delete", "rm"], 1, 1, &[], &[]),
    shape("info", &["info"], 1, 1, &[], &[flag("json")]),
    shape("import", &["import", "upload"], 1, 1, &[text("title"), text("perm"), text("space"), text("parent")], &[]),
    shape("perm get", &["get"], 1, 1, &[], &[]),
    shape("perm set", &["set"], 2, 2, &[], &[]),
    shape("space list", &["list"], 0, 0, &[], &[flag("asc")]),
    shape("space create", &["create"], 1, 1, &[text("description")], &[]),
    shape("space ls", &["ls"], 1, 1, &[text("parent")], &[]),
    shape("space mkdir", &["mkdir"], 2, 2, &[text("parent")], &[flag("before")]),
    shape("space mkdoc", &["mkdoc"], 2, 2, &[text("parent")], &[flag("before")]),
    shape("space link", &["link"], 3, 3, &[text("description"), text("parent")], &[flag("before")]),
    shape("space rm", &["rm"], 2, 2, &[], &[flag("all")]),
    shape("space move", &["move"], 2, 2, &[text("parent")], &[]),
    shape("canvas read", &["read"], 1, 1, &[text("page"), text("next")], &[flag("all")]),
    shape("canvas find", &["find"], 2, 2, &[], &[]),
    shape("canvas edit", &["edit"], 2, 2, &[text("id"), text("content")], &[]),
    shape("flowchart", &["flowchart"], 1, 1, &[text("perm")], &[]),
    shape("create", &["create"], 1, 1, &[text("perm"), text("content")], &[]),
];

const GROUPS: [&str; 3] = ["perm", "space", "canvas"];

/// `bin/qqdocs.ts` demandCommand's message.
const NO_COMMAND: &str = "Specify a subcommand: tools, raw, ls, search, read, rename, open, delete, info, import, perm, space, canvas, flowchart, sync, usage, create, upgrade";

fn unknown_command(word: &str) -> bool {
    let known = GROUPS.contains(&word) || matches!(word, "sync" | "usage" | "upgrade" | "completion" | "help") || SHAPES.iter().any(|shape| !shape.page.contains(' ') && shape.names.contains(&word));
    !known && word.starts_with(|c: char| c.is_ascii_alphabetic()) && word.bytes().all(|b| b.is_ascii_graphic())
}

/// The command these words name, and what follows them.
fn find(args: &[String]) -> Option<(&'static Shape, &[String])> {
    let (first, rest) = args.split_first()?;
    let grouped = GROUPS.contains(&first.as_str());
    let (name, rest) = if grouped { rest.split_first()? } else { (first, rest) };
    SHAPES
        .iter()
        .find(|shape| shape.names.contains(&name.as_str()) && shape.page.split_once(' ').map(|(group, _)| group) == grouped.then_some(first.as_str()))
        .map(|shape| (shape, rest))
}

/// Tried after every ported command has declined the line.
pub fn parse(args: &[String]) -> Option<Args> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] => return Some(Args::NoCommand),
        ["--version"] => return Some(Args::Version),
        ["completion"] => return Some(Args::Completion),
        ["--help" | "-h"] => return Some(Args::Help("")),
        [group] if GROUPS.contains(group) => {
            return GROUPS.iter().find(|name| *name == group).map(|page| Args::TooFew(page, 0, 1));
        }
        [group, "--help" | "-h"] if GROUPS.contains(group) || matches!(*group, "usage" | "upgrade") => {
            return [GROUPS.as_slice(), &["usage", "upgrade"]].concat().into_iter().find(|name| name == group).map(Args::Help);
        }
        // No command of that name.
        [word] if unknown_command(word) => return Some(Args::Unknown("", vec![word.to_string()])),
        ["usage", "calibrate", "--help" | "-h"] => return Some(Args::Help("usage calibrate")),
        _ => {}
    }
    let (shape, rest) = find(args)?;
    if matches!(rest, [last] if last == "--help" || last == "-h") {
        return Some(Args::Help(shape.page));
    }
    let given = args::parse(rest, &shape.spec)?.positionals;
    if given.len() < shape.needs {
        return Some(Args::TooFew(shape.page, given.len(), shape.needs));
    }
    // A word that is only blanks, looks like a number or names the command
    // again is written or counted by yargs in ways of its own.
    let more = &given[shape.takes.min(given.len())..];
    let plain = |word: &String| word.starts_with(|c: char| c.is_ascii_alphabetic()) && word.bytes().all(|b| b.is_ascii_graphic()) && !args[..2].contains(word);
    let distinct = more.iter().enumerate().all(|(at, word)| !more[..at].contains(word));
    (!more.is_empty() && distinct && more.iter().all(plain)).then(|| Args::Unknown(shape.page, more.to_vec()))
}

pub fn run(args: &Args) -> Res<Effects> {
    let mut effects = Effects::default();
    if let Args::Completion = args {
        effects.log(spoken::completion()?.strip_suffix('\n').unwrap_or_default());
        effects.quiet = true;
        return Ok(effects);
    }
    let voice = Voice::find()?;
    let (page, message) = match args {
        Args::Help(page) => {
            effects.log(voice.help(page)?);
            effects.quiet = true;
            return Ok(effects);
        }
        Args::Version => {
            effects.log(&voice.version()?);
            effects.quiet = true;
            return Ok(effects);
        }
        Args::NoCommand | Args::Completion => ("", NO_COMMAND.to_string()),
        Args::TooFew(page, got, need) => (*page, voice.too_few(*got, *need)),
        Args::Unknown(page, words) => (*page, voice.unknown(&words.iter().map(String::as_str).collect::<Vec<_>>())),
    };
    effects.report = Some(voice.mistake(page, &message)?);
    Ok(effects)
}
