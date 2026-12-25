//! What yargs and bun say: help pages, mistakes on the command line, and the
//! report of a call that failed.
//!
//! None of it is composed here. The texts are recorded from the TypeScript
//! (src/spoken_table.rs, written by rs/spoken.gen.mjs and checked by the
//! parity job), and this module decides whether the recording holds for this
//! machine: `Voice::find` hands back wherever the TypeScript would say it in
//! another way. The languages are those of `PHRASES`; the width is 80 columns,
//! which yargs never exceeds, so a narrower terminal goes back; yargs has to
//! be a version that was compared, and src/index.ts the file the lines were
//! taken from.
//!
//! The TypeScript has no error handler, so a call that fails ends in the
//! command's help and bun's report of the error: lines of src/index.ts, the
//! message, and the calls that led there. For a command that changes
//! something the binary has to say exactly that itself: when the request is
//! out, handing back would send it again.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use crate::env::{HandBack, Res};
use crate::mcp::{Fault, FaultKind};

#[path = "spoken_table.rs"]
mod table;

pub struct Phrases {
    pub locale: &'static str,
    /// `Not enough non-option arguments: got %s, need at least %s`, for one
    /// and for any other number.
    pub too_few: [&'static str; 2],
    /// `Unknown argument: %s`, for one and for several.
    pub unknown: [&'static str; 2],
}

pub struct Help {
    pub locale: &'static str,
    pub page: &'static str,
    pub text: &'static str,
}

pub struct Excerpt {
    pub plain: &'static str,
    pub coloured: &'static str,
}

pub struct Failure {
    pub command: &'static str,
    /// Which of the command's calls, from 1; 0 for an error of its own.
    pub call: usize,
    pub kind: FaultKind,
    /// `error` or `TypeError`, as bun names it.
    pub error: &'static str,
    /// The message, where it is always the same.
    pub message: Option<&'static str>,
    pub excerpt: usize,
    /// Function, file, line, column.
    pub frames: &'static [(&'static str, &'static str, u32, u32)],
}

/// The versions of yargs whose texts are the recorded ones (`node
/// rs/spoken.gen.mjs --check` with each of them installed). 18.0.0, 18.1.0
/// and 18.2.0 are not among them: they list the choices of `usage calibrate
/// --tier` twice.
const YARGS_COMPARED: [&str; 1] = ["18.2.1"];

/// The file the reports quote and count the lines of.
const SOURCE: &[u8] = include_bytes!("../../src/index.ts");

/// How the TypeScript speaks on this machine.
pub struct Voice {
    phrases: &'static Phrases,
    /// bun colours what goes to standard error.
    coloured: bool,
    /// The package's directory, links followed, as bun names its files.
    root: String,
    cwd: String,
    /// `<…>/node_modules/yargs`, links followed.
    yargs: PathBuf,
}

/// What a failed command writes after its output, in this order: on a
/// terminal the two streams are one.
pub type Report = Vec<Piece>;

pub enum Piece {
    Stdout(String),
    Stderr(String),
}

impl Voice {
    pub fn find() -> Res<Voice> {
        let phrases = language()?;
        // `YARGS_DISABLE_WRAP`; and the width yargs lays its pages out for.
        if std::env::vars_os().any(|(name, _)| name.to_string_lossy().starts_with("YARGS_")) {
            return Err(HandBack);
        }
        let (out, err) = (std::io::stdout().is_terminal(), std::io::stderr().is_terminal());
        if out && columns()? < 80 {
            return Err(HandBack);
        }
        // bun decides about colours by standard error (bun 1.4.5) or by
        // either (1.4.0), and by variables with rules of their own.
        let has = |name: &str| std::env::var_os(name).is_some();
        let plain_terminal = std::env::var_os("TERM").is_none_or(|term| term.is_empty() || term == "dumb");
        if has("FORCE_COLOR") || (out && !err) || (err && (has("NO_COLOR") || plain_terminal)) {
            return Err(HandBack);
        }
        let root = crate::js_fallback::package_root().and_then(|root| std::fs::canonicalize(root).ok()).ok_or(HandBack)?;
        if std::fs::read(root.join("src").join("index.ts")).ok().as_deref() != Some(SOURCE) {
            return Err(HandBack);
        }
        let yargs = yargs(&root)?;
        let cwd = std::env::current_dir().ok().and_then(|cwd| cwd.into_os_string().into_string().ok()).ok_or(HandBack)?;
        Ok(Voice { phrases, coloured: err, root: root.into_os_string().into_string().map_err(|_| HandBack)?, cwd, yargs })
    }

    pub fn help(&self, page: &str) -> Res<&'static str> {
        table::HELP.iter().find(|help| help.locale == self.phrases.locale && help.page == page).map(|help| help.text).ok_or(HandBack)
    }

    /// `console.error(text)`: red where bun colours.
    pub fn console_error(&self, text: &str) -> String {
        if self.coloured { format!("\x1b[0m\x1b[31m{text}\x1b[0m\n") } else { format!("{text}\n") }
    }

    /// yargs's answer to a mistake: the page, an empty line and the message.
    /// The empty line is a `console.error()` without arguments, which bun
    /// writes to standard output.
    pub fn mistake(&self, page: &str, message: &str) -> Res<Report> {
        Ok(vec![Piece::Stderr(self.console_error(self.help(page)?)), Piece::Stdout("\n".to_string()), Piece::Stderr(self.console_error(message))])
    }

    /// `Not enough non-option arguments: got 0, need at least 1`
    pub fn too_few(&self, got: usize, need: usize) -> String {
        self.phrases.too_few[usize::from(got != 1)].replacen("%s", &got.to_string(), 1).replacen("%s", &need.to_string(), 1)
    }

    /// `Unknown argument: x`
    pub fn unknown(&self, words: &[&str]) -> String {
        self.phrases.unknown[usize::from(words.len() != 1)].replacen("%s", &words.join(", "), 1)
    }

    /// `error.message`, where the TypeScript catches the error and prints it.
    pub fn message(&self, fault: &Fault) -> String {
        match fault {
            Fault::Fetch { code, message, .. } => FetchWords::of(bun_version()).message(code, message).to_string(),
            _ => fault.message(),
        }
    }

    /// The report of an error in this command (`page` is its help).
    pub fn failure(&self, page: &str, command: &str, call: usize, fault: &Fault) -> Report {
        if let (Fault::Silent, Ok(help)) = (fault, self.help(page)) {
            // No line of the program is named, so it is the same everywhere.
            return vec![Piece::Stderr(self.console_error(help)), Piece::Stdout("\n".to_string()), Piece::Stderr(silence(self.coloured, bun_version()))];
        }
        let of = |kind: &FaultKind| table::FAILURES.iter().find(|failure| failure.command == command && failure.call == call && failure.kind == *kind);
        let known = match fault {
            Fault::Known(kind, message) => of(kind).and_then(|failure| Some((failure, failure.error, failure.message.or(message.as_deref())?, None))),
            Fault::Fetch { kind, code, message, url } => {
                let words = FetchWords::of(bun_version());
                of(kind).map(|failure| (failure, words.error, words.message(code, message), Some((code, url, words.stack))))
            }
            Fault::Silent | Fault::Other(_) => None,
        };
        let (Some((failure, error, message, connection)), Ok(help)) = (known, self.help(page)) else {
            return unreported(&fault.message());
        };
        let mut stderr = String::new();
        let excerpt = &table::EXCERPTS[failure.excerpt];
        let stack = connection.is_none_or(|(_, _, stack)| stack);
        if self.coloured {
            if stack {
                stderr.push_str(excerpt.coloured);
            }
            stderr.push_str(&format!("\x1b[0m\x1b[31m{error}\x1b[0m\x1b[2m:\x1b[0m \x1b[1m{message}\x1b[0m\n"));
            if let Some((code, url, _)) = connection {
                let colon = "\x1b[0m\x1b[2m:\x1b[0m";
                let comma = "\x1b[0m\x1b[0m\x1b[2m,\x1b[0m";
                stderr.push_str(&format!("  path{colon} \x1b[0m\x1b[32m\"{url}\"{comma}\n errno{colon} \x1b[0m\x1b[33m0{comma}\n  code{colon} \x1b[32m\"{code}\"\x1b[0m\n\n"));
            }
        } else {
            if stack {
                stderr.push_str(excerpt.plain);
            }
            stderr.push_str(&format!("{error}: {message}\n"));
            if let Some((code, url, _)) = connection {
                stderr.push_str(&format!("  path: \"{url}\",\n errno: 0,\n  code: \"{code}\"\n\n"));
            }
        }
        for (name, file, line, column) in failure.frames.iter().filter(|_| stack) {
            let path = format!("{}/{file}", self.root);
            if self.coloured {
                // The current directory's part of the path is dimmed.
                let shown = match path.strip_prefix(&self.cwd).and_then(|rest| rest.strip_prefix('/')) {
                    Some(rest) => format!("\x1b[2m{}/\x1b[0m\x1b[36m{rest}", self.cwd),
                    None => path,
                };
                // A function without a name is dimmed, any other stands out.
                let style = if name.ends_with("<anonymous>") { "\x1b[2m" } else { "\x1b[1m\x1b[3m" };
                stderr.push_str(&format!("\x1b[0m      \x1b[2mat \x1b[0m\x1b[0m{style}{name}\x1b[0m\x1b[2m (\x1b[0m\x1b[0m\x1b[36m{shown}\x1b[0m\x1b[2m:\x1b[0m\x1b[33m{line}\x1b[0m\x1b[2m:\x1b[33m{column}\x1b[0m\x1b[2m)\x1b[0m\n"));
            } else {
                stderr.push_str(&format!("      at {name} ({path}:{line}:{column})\n"));
            }
        }
        stderr.push('\n');
        vec![Piece::Stderr(self.console_error(help)), Piece::Stdout("\n".to_string()), Piece::Stderr(stderr)]
    }

    /// `guessVersion()` of yargs: the version in the package.json nearest to
    /// where yargs believes the program is, the directory that holds the last
    /// `node_modules` on the way to itself. After `npm i -g` that is
    /// qqdocs's; after `bun add -g` it is the one of bun's global directory,
    /// which has no version.
    pub fn version(&self) -> Res<String> {
        let yargs = self.yargs.to_str().ok_or(HandBack)?;
        let main = Path::new(&yargs[..yargs.rfind("node_modules").ok_or(HandBack)?]);
        // yargs takes a directory with a dot in its name for a file.
        if main.file_name().and_then(|name| name.to_str()).is_none_or(|name| name.contains('.')) {
            return Err(HandBack);
        }
        for dir in main.ancestors() {
            let file = dir.join("package.json");
            if std::fs::symlink_metadata(&file).is_err() {
                continue;
            }
            let text = std::fs::read_to_string(&file).map_err(|_| HandBack)?;
            let crate::json::Json::Obj(package) = crate::json::parse(&text).map_err(|_| HandBack)? else { return Err(HandBack) };
            return match package.get("version") {
                None => Ok("unknown".to_string()),
                Some(crate::json::Json::Str(version)) if !version.is_empty() => Ok(version.clone()),
                Some(_) => Err(HandBack),
            };
        }
        Err(HandBack)
    }
}

/// bun's report of a silent connection. Before 1.5.0 the error shows its
/// `stack`, an empty one.
fn silence(coloured: bool, version: Option<[u32; 3]>) -> String {
    let (said, stack) = if coloured {
        (table::SILENT.coloured, "\n  \x1b[0mstack\x1b[2m:\x1b[0m \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n")
    } else {
        (table::SILENT.plain, "\n  stack: \"\",\n")
    };
    if version.is_some_and(|version| version < [1, 5, 0]) { said.replacen('\n', stack, 1) } else { said.to_string() }
}

/// How a version of bun words what `fetch` throws. The recording holds for
/// 1.4.3 and later; the older ones were compared by hand (1.3.0 to 1.4.2).
struct FetchWords {
    /// `ECONNRESET: The socket …`: the message begins with the code.
    code_first: bool,
    error: &'static str,
    /// The error knows where it was thrown.
    stack: bool,
}

impl FetchWords {
    fn of(version: Option<[u32; 3]>) -> FetchWords {
        let since = |first: [u32; 3]| version.is_none_or(|version| version >= first);
        FetchWords { code_first: since([1, 4, 3]), error: if since([1, 4, 0]) { "TypeError" } else { "error" }, stack: since([1, 3, 12]) }
    }

    fn message<'a>(&self, code: &str, message: &'a str) -> &'a str {
        let without = message.strip_prefix(code).and_then(|rest| rest.strip_prefix(": "));
        without.filter(|_| !self.code_first).unwrap_or(message)
    }
}

/// The version of the bun that would run the TypeScript. It is asked only
/// when a connection has failed; the other reports are the same in all.
fn bun_version() -> Option<[u32; 3]> {
    use std::process::{Command, Stdio};
    let output = Command::new("bun").arg("--version").stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let mut parts = text.trim().split(['.', '-', '+']).map(|part| part.parse().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}

/// `qqdocs completion`: the script for the shell in SHELL.
pub fn completion() -> Res<&'static str> {
    let of = |name: &str| std::env::var_os(name).map(|value| value.into_string()).transpose().map_err(|_| HandBack).map(Option::unwrap_or_default);
    let shell = of("SHELL")?;
    let kind = if shell.contains("zsh") || of("ZSH_NAME")?.contains("zsh") {
        "zsh"
    } else if shell.contains("fish") {
        "fish"
    } else {
        "sh"
    };
    table::COMPLETIONS.iter().find(|(name, _)| *name == kind).map(|(_, script)| *script).ok_or(HandBack)
}

/// Where the TypeScript's report cannot be given and the request is out. In
/// the binary's own words: they say what the user has to know.
pub fn unreported(why: &str) -> Report {
    vec![Piece::Stderr(format!("qqdocs: a request that may have changed something was sent, and what became of it could not be read: {why}\nLook at the document before running the command again.\n"))]
}

/// Writes a report. A reader that has gone is ignored, as bun ignores it.
pub fn write(report: &Report) {
    use std::io::Write as _;
    for piece in report {
        match piece {
            Piece::Stdout(text) => {
                let mut stdout = std::io::stdout().lock();
                let _ = stdout.write_all(text.as_bytes()).and_then(|_| stdout.flush());
            }
            Piece::Stderr(text) => {
                let _ = std::io::stderr().write_all(text.as_bytes());
            }
        }
    }
}

/// `guessLocale()` of yargs and the file its y18n takes for that name.
fn language() -> Res<&'static Phrases> {
    let mut locale = "en_US".to_string();
    for name in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Some(value) = std::env::var_os(name).filter(|value| !value.is_empty()) {
            locale = value.into_string().map_err(|_| HandBack)?;
            break;
        }
    }
    // `locale.replace(/[.:].*/, '')`
    let locale = locale.split(['.', ':']).next().unwrap_or_default();
    phrases_of(locale)
}

fn phrases_of(locale: &str) -> Res<&'static Phrases> {
    if locale.is_empty() || !locale.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err(HandBack);
    }
    let language = locale.split('_').next().unwrap_or_default();
    // Whether a name in other capitals finds the file is the disk's to say.
    let has_file = |name: &str| match table::YARGS_LOCALES.iter().find(|file| file.eq_ignore_ascii_case(name)) {
        Some(file) if *file == name => Ok(true),
        Some(_) => Err(HandBack),
        None => Ok(false),
    };
    let file = if has_file(locale)? {
        locale
    } else if locale.contains('_') && has_file(language)? {
        language
    } else {
        // No file at all: yargs's own words, which are English.
        "en"
    };
    table::PHRASES.iter().find(|phrases| phrases.locale == file).ok_or(HandBack)
}

/// The yargs bin/qqdocs.ts imports, links followed, if it is one whose texts
/// are known.
fn yargs(root: &Path) -> Res<PathBuf> {
    for dir in root.ancestors() {
        // Node's lookup skips `node_modules/node_modules`.
        if dir.file_name().is_some_and(|name| name == "node_modules") {
            continue;
        }
        let candidate = dir.join("node_modules").join("yargs");
        let Ok(text) = std::fs::read_to_string(candidate.join("package.json")) else { continue };
        let package = crate::json::parse(&text).map_err(|_| HandBack)?;
        let version = package.as_object().and_then(|package| package.get("version")).and_then(|version| version.as_str()).ok_or(HandBack)?;
        if !YARGS_COMPARED.contains(&version) {
            return Err(HandBack);
        }
        return std::fs::canonicalize(candidate).map_err(|_| HandBack);
    }
    Err(HandBack)
}

/// `process.stdout.columns`, with a terminal that does not know its width
/// counted as wide, as yargs does.
fn columns() -> Res<u16> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::os::fd::AsRawFd;
        #[cfg(target_os = "linux")]
        const TIOCGWINSZ: std::ffi::c_ulong = 0x5413;
        #[cfg(target_os = "macos")]
        const TIOCGWINSZ: std::ffi::c_ulong = 0x4008_7468;
        extern "C" {
            fn ioctl(fd: std::ffi::c_int, request: std::ffi::c_ulong, ...) -> std::ffi::c_int;
        }
        // struct winsize: rows, columns, and two numbers nobody sets.
        let mut size = [0u16; 4];
        // SAFETY: TIOCGWINSZ writes one `struct winsize`, four u16, to the
        // address it is given, and `size` is that large and lives long enough.
        if unsafe { ioctl(std::io::stdout().as_raw_fd(), TIOCGWINSZ, size.as_mut_ptr()) } == 0 {
            return Ok(if size[1] == 0 { u16::MAX } else { size[1] });
        }
    }
    Err(HandBack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages() {
        for (locale, file) in [("en_US", "en"), ("en", "en"), ("C", "en"), ("POSIX", "en"), ("zh_CN", "zh_CN"), ("zh_TW", "zh_TW"), ("ja_JP", "ja"), ("ko_KR", "ko"), ("zh_HK", "en"), ("zh", "en"), ("sv_SE", "en")] {
            assert_eq!(phrases_of(locale).map(|phrases| phrases.locale), Ok(file), "{locale}");
        }
        // Languages that are not recorded, and names yargs would make a path of.
        for locale in ["de_DE", "fr", "pirate", "pt_BR", "zh_cn", "EN", "de_DE@euro", "../en", ""] {
            assert!(phrases_of(locale).is_err(), "{locale}");
        }
    }

    #[test]
    fn words_of_older_buns() {
        let words = |version| FetchWords::of(version);
        let message = "ECONNRESET: The socket";
        for (version, said, error, stack) in [
            (None, message, "TypeError", true),
            (Some([1, 5, 0]), message, "TypeError", true),
            (Some([1, 4, 3]), message, "TypeError", true),
            (Some([1, 4, 2]), "The socket", "TypeError", true),
            (Some([1, 3, 14]), "The socket", "error", true),
            (Some([1, 3, 11]), "The socket", "error", false),
        ] {
            assert_eq!((words(version).message("ECONNRESET", message), words(version).error, words(version).stack), (said, error, stack), "{version:?}");
        }
        // Not a code and a sentence.
        assert_eq!(words(Some([1, 4, 0])).message("InvalidHTTPResponse", "InvalidHTTPResponse fetching \"u\""), "InvalidHTTPResponse fetching \"u\"");
    }

    #[test]
    fn silence_in_older_buns() {
        for version in [None, Some([1, 5, 0])] {
            assert!(silence(false, version).starts_with("DOMException {\n  code: 23,\n"));
        }
        assert!(silence(false, Some([1, 4, 5])).starts_with("DOMException {\n  stack: \"\",\n  code: 23,\n"));
        assert!(silence(true, Some([1, 4, 5])).starts_with("DOMException {\n  \x1b[0mstack\x1b[2m:\x1b[0m \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mcode"));
    }

    #[test]
    fn every_failure_has_its_page_and_its_lines() {
        for failure in table::FAILURES {
            assert!(failure.excerpt < table::EXCERPTS.len());
            assert!(!failure.frames.is_empty());
        }
    }
}
