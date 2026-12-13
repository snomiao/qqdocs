//! The project files bun reads before the program's first line.
//!
//! Whatever script it runs, bun reads `package.json`, `tsconfig.json` and
//! `jsconfig.json` of the current directory and of every directory above it,
//! and writes to standard error what it finds wrong with them: a file it
//! cannot parse, a key given twice, a `type` it does not know, an `exports`
//! map it does not accept, a `paths` entry that is not a list, and a few
//! more (measured with bun 1.4.5; the checks are those of its
//! `src/resolver/package_json.rs` and `tsconfig_json.rs`). A file it has
//! nothing to say about changes nothing else for qqdocs: the program lives
//! in another directory, and what a project's files set (`"type"`, `paths`)
//! applies only to the files inside that project.
//!
//! Except where the program does live inside it. bun applies the
//! `tsconfig.json` (or `jsconfig.json`) of the directories above a script to
//! that script, wherever it is started from: there `paths` and `baseUrl`
//! decide where `yargs` or `yaml` come from, and `extends` can bring them
//! in. So above the installed package such a file has to be one that sets
//! none of what bun reads from it; it can say nothing about qqdocs then
//! (qqdocs's TypeScript has no classes, decorators or JSX for the rest of
//! what bun reads to change).
//!
//! `quiet` takes the files bun would pass over in silence, in the subset
//! that is easy to be sure of: JSON, with the comments and trailing commas
//! bun allows, no key twice, and the fields bun checks in forms it accepts.
//! Anything else is `HandBack`, and the JavaScript runs as before.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::env::{HandBack, Res};

/// A value of a project file, as far as the checks below need it.
#[derive(Debug)]
enum Value {
    Null,
    Bool,
    Number,
    Str(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(entries) => entries.iter().find(|(name, _)| name == key).map(|(_, value)| value),
            _ => None,
        }
    }

    fn string(&self) -> Option<&str> {
        match self {
            Value::Str(text) => Some(text),
            _ => None,
        }
    }
}

/// How deep values may nest before the file is left to bun.
const DEEPEST: usize = 64;

/// JSON as bun reads its project files, in a subset: no byte order mark,
/// strings in double quotes with JSON's escapes, `//` and `/* */` comments
/// and one trailing comma in a list or an object (which bun takes in all
/// three files), nothing after the value, and no key twice in an object (bun
/// warns about that). A key with an escape in it is not taken either. `None`
/// for everything else.
fn parse(text: &str) -> Option<Value> {
    let mut parser = Parser { bytes: text.as_bytes(), at: 0 };
    let value = parser.value(0)?;
    parser.blank()?;
    (parser.at == parser.bytes.len()).then_some(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    /// Blanks and comments. `None` for a comment that does not end.
    fn blank(&mut self) -> Option<()> {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\n' | b'\r') => self.at += 1,
                Some(b'/') => match self.bytes.get(self.at + 1) {
                    Some(b'/') => {
                        while !matches!(self.peek(), None | Some(b'\n')) {
                            self.at += 1;
                        }
                    }
                    Some(b'*') => {
                        let end = self.bytes[self.at + 2..].windows(2).position(|pair| pair == b"*/")?;
                        self.at += 2 + end + 2;
                    }
                    _ => return None,
                },
                _ => return Some(()),
            }
        }
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > DEEPEST {
            return None;
        }
        self.blank()?;
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => self.string().map(Value::Str),
            b't' => self.word("true", Value::Bool),
            b'f' => self.word("false", Value::Bool),
            b'n' => self.word("null", Value::Null),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn word(&mut self, word: &str, value: Value) -> Option<Value> {
        if !self.bytes[self.at..].starts_with(word.as_bytes()) {
            return None;
        }
        self.at += word.len();
        // `trueish` is not `true`.
        if self.peek().is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$') {
            return None;
        }
        Some(value)
    }

    /// JSON's number, exactly.
    fn number(&mut self) -> Option<Value> {
        let digits = |parser: &mut Self| {
            let start = parser.at;
            while parser.peek().is_some_and(|b| b.is_ascii_digit()) {
                parser.at += 1;
            }
            parser.at > start
        };
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        if self.peek() == Some(b'0') {
            self.at += 1;
        } else if !digits(self) {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if !digits(self) {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if !digits(self) {
                return None;
            }
        }
        if self.peek().is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b == b'.') {
            return None;
        }
        Some(Value::Number)
    }

    /// A string in double quotes: no control characters, JSON's escapes
    /// only. Lone halves of a surrogate pair become U+FFFD; the checks below
    /// never look at such text.
    fn string(&mut self) -> Option<String> {
        self.at += 1;
        let mut units: Vec<u16> = Vec::new();
        let mut text = String::new();
        loop {
            let b = self.peek()?;
            match b {
                b'"' => {
                    self.at += 1;
                    text.push_str(&String::from_utf16_lossy(&units));
                    return Some(text);
                }
                b'\\' => {
                    let escape = *self.bytes.get(self.at + 1)?;
                    self.at += 2;
                    let unit = match escape {
                        b'"' => b'"' as u16,
                        b'\\' => b'\\' as u16,
                        b'/' => b'/' as u16,
                        b'b' => 8,
                        b'f' => 12,
                        b'n' => b'\n' as u16,
                        b'r' => b'\r' as u16,
                        b't' => b'\t' as u16,
                        b'u' => {
                            let hex = std::str::from_utf8(self.bytes.get(self.at..self.at + 4)?).ok()?;
                            if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                                return None;
                            }
                            self.at += 4;
                            u16::from_str_radix(hex, 16).ok()?
                        }
                        _ => return None,
                    };
                    units.push(unit);
                }
                0..=0x1f => return None,
                _ => {
                    // A whole character of UTF-8 (the text is a str).
                    let rest = std::str::from_utf8(&self.bytes[self.at..]).ok()?;
                    let c = rest.chars().next()?;
                    let mut buffer = [0u16; 2];
                    units.extend_from_slice(c.encode_utf16(&mut buffer));
                    self.at += c.len_utf8();
                }
            }
        }
    }

    fn array(&mut self, depth: usize) -> Option<Value> {
        self.at += 1;
        let mut items = Vec::new();
        loop {
            self.blank()?;
            if self.peek()? == b']' {
                self.at += 1;
                return Some(Value::Array(items));
            }
            items.push(self.value(depth + 1)?);
            self.blank()?;
            match self.peek()? {
                b',' => self.at += 1,
                b']' => {}
                _ => return None,
            }
            // `[,]` and `[1,,]` are not taken: a comma must follow a value.
            if self.bytes[self.at - 1] == b',' {
                self.blank()?;
                if self.peek()? == b',' {
                    return None;
                }
            }
        }
    }

    fn object(&mut self, depth: usize) -> Option<Value> {
        self.at += 1;
        let mut entries: Vec<(String, Value)> = Vec::new();
        loop {
            self.blank()?;
            match self.peek()? {
                b'}' => {
                    self.at += 1;
                    return Some(Value::Object(entries));
                }
                b'"' => {}
                _ => return None,
            }
            let start = self.at;
            let key = self.string()?;
            if self.bytes[start..self.at].contains(&b'\\') || entries.iter().any(|(name, _)| *name == key) {
                return None;
            }
            self.blank()?;
            if self.peek()? != b':' {
                return None;
            }
            self.at += 1;
            let value = self.value(depth + 1)?;
            entries.push((key, value));
            self.blank()?;
            match self.peek()? {
                b',' => {
                    self.at += 1;
                    self.blank()?;
                    if self.peek()? == b',' {
                        return None;
                    }
                }
                b'}' => {}
                _ => return None,
            }
        }
    }
}

/// What a file of that name in a directory is: not there, or its text.
/// A directory of that name, a link that leads nowhere, a file that cannot
/// be read or is not UTF-8: `HandBack`.
fn read(path: &Path) -> Res<Option<String>> {
    match fs::symlink_metadata(path) {
        Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return Ok(None),
        Err(_) => return Err(HandBack),
        Ok(_) => {}
    }
    let meta = fs::metadata(path).map_err(|_| HandBack)?;
    if !meta.is_file() {
        return Err(HandBack);
    }
    let bytes = fs::read(path).map_err(|_| HandBack)?;
    String::from_utf8(bytes).map(Some).map_err(|_| HandBack)
}

/// The value of a project file, if it is an object; `None` for a file of
/// no bytes, which bun passes over.
fn object_of(text: &str) -> Res<Option<Value>> {
    if text.is_empty() {
        return Ok(None);
    }
    match parse(text) {
        Some(value @ Value::Object(_)) => Ok(Some(value)),
        _ => Err(HandBack),
    }
}

/// A package.json that bun reads without a word.
fn quiet_package_json(text: &str) -> Res<()> {
    let Some(json) = object_of(text)? else { return Ok(()) };
    if let Some(kind) = json.get("type") {
        if !matches!(kind.string(), Some("module" | "commonjs")) {
            return Err(HandBack);
        }
    }
    if let Some(Value::Object(browser)) = json.get("browser") {
        if !browser.iter().all(|(_, value)| matches!(value, Value::Str(_) | Value::Bool)) {
            return Err(HandBack);
        }
    }
    for field in ["exports", "imports"] {
        if let Some(map) = json.get(field) {
            if !quiet_exports(map) {
                return Err(HandBack);
            }
        }
    }
    Ok(())
}

/// An `exports` or `imports` map bun takes: text, null, lists of these,
/// and objects whose keys all start with `.` or none does. (A boolean or a
/// number anywhere, or the two kinds of key in one object, bun warns about.)
fn quiet_exports(value: &Value) -> bool {
    match value {
        Value::Null | Value::Str(_) => true,
        Value::Bool | Value::Number => false,
        Value::Array(items) => items.iter().all(quiet_exports),
        Value::Object(entries) => {
            let dotted = entries.iter().filter(|(key, _)| key.starts_with('.')).count();
            (dotted == 0 || dotted == entries.len()) && entries.iter().all(|(_, value)| quiet_exports(value))
        }
    }
}

/// The parts of `compilerOptions` that bun reads.
const READ_BY_BUN: [&str; 11] = [
    "baseUrl",
    "paths",
    "jsx",
    "jsxFactory",
    "jsxFragmentFactory",
    "jsxImportSource",
    "experimentalDecorators",
    "emitDecoratorMetadata",
    "useDefineForClassFields",
    "importsNotUsedAsValues",
    "moduleSuffixes",
];

/// A tsconfig.json or jsconfig.json that bun reads without a word, with the
/// files it extends. `inert`: also one that sets nothing bun reads, for the
/// directories above the program.
fn quiet_tsconfig(path: &Path, text: &str, inert: bool, depth: usize) -> Res<()> {
    let Some(json) = object_of(text)? else { return Ok(()) };
    if let Some(extends) = json.get("extends") {
        // Only a file beside or above, by a relative path; bun reads it as
        // a tsconfig of its own (and warns about it).
        let target = extends.string().ok_or(HandBack)?;
        let relative = target.starts_with("./") || target.starts_with("../");
        if inert || depth >= 4 || !relative || !target.ends_with(".json") || target.contains('\\') {
            return Err(HandBack);
        }
        let next = path.parent().ok_or(HandBack)?.join(target);
        let text = read(&next)?.ok_or(HandBack)?;
        quiet_tsconfig(&next, &text, inert, depth + 1)?;
    }
    let Some(options) = json.get("compilerOptions") else { return Ok(()) };
    let Value::Object(options) = options else { return Err(HandBack) };
    if inert && options.iter().any(|(key, _)| READ_BY_BUN.contains(&key.as_str())) {
        return Err(HandBack);
    }
    let get = |key: &str| options.iter().find(|(name, _)| name == key).map(|(_, value)| value);
    // `${configDir}` is put in by bun; not taken.
    let plain = |text: &str| !text.contains("${");
    let has_base_url = match get("baseUrl") {
        None => false,
        Some(Value::Str(base)) if plain(base) => true,
        Some(_) => return Err(HandBack),
    };
    match get("importsNotUsedAsValues") {
        None => {}
        Some(value) if matches!(value.string(), Some("preserve" | "error" | "remove")) => {}
        Some(_) => return Err(HandBack),
    }
    match get("moduleSuffixes") {
        None => {}
        Some(Value::Array(items)) if items.iter().all(|item| item.string() == Some("")) => {}
        Some(_) => return Err(HandBack),
    }
    for factory in ["jsxFactory", "jsxFragmentFactory"] {
        match get(factory) {
            None => {}
            Some(Value::Str(text)) if text.split('.').all(identifier) => {}
            Some(_) => return Err(HandBack),
        }
    }
    match get("paths") {
        None => {}
        Some(Value::Object(paths)) => {
            for (pattern, substitutes) in paths {
                let Value::Array(substitutes) = substitutes else { return Err(HandBack) };
                if pattern.matches('*').count() > 1 {
                    return Err(HandBack);
                }
                for substitute in substitutes {
                    let text = substitute.string().ok_or(HandBack)?;
                    if !plain(text) || text.matches('*').count() > 1 || !(has_base_url || explicit_path(text)) {
                        return Err(HandBack);
                    }
                }
            }
        }
        Some(_) => return Err(HandBack),
    }
    Ok(())
}

/// An identifier in ASCII, as in `React.createElement`.
fn identifier(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '$') && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// A substitute of `paths` that bun takes without `baseUrl`: one that starts
/// with `./`, `../` or `/`.
fn explicit_path(text: &str) -> bool {
    text.starts_with("./") || text.starts_with("../") || text.starts_with('/')
}

/// `Ok` when bun, started in `cwd` to run the program of the package in
/// `package_root`, reads no project file that it would report on or that
/// would change the program.
pub fn quiet(cwd: &Path, package_root: Option<&Path>) -> Res<()> {
    for dir in cwd.ancestors() {
        if let Some(text) = read(&dir.join("package.json"))? {
            quiet_package_json(&text)?;
        }
        for name in ["tsconfig.json", "jsconfig.json"] {
            let path = dir.join(name);
            if let Some(text) = read(&path)? {
                quiet_tsconfig(&path, &text, false, 0)?;
            }
        }
    }
    // Above the program: the package as it was named and where its links
    // lead, with the directories of its scripts.
    let Some(root) = package_root else { return Ok(()) };
    let mut tops: Vec<PathBuf> = vec![root.to_path_buf()];
    tops.push(fs::canonicalize(root).map_err(|_| HandBack)?);
    for top in &tops {
        for dir in [top.join("bin"), top.join("src")].iter().map(PathBuf::as_path).chain(top.ancestors()) {
            for name in ["tsconfig.json", "jsconfig.json"] {
                let path = dir.join(name);
                if let Some(text) = read(&path)? {
                    quiet_tsconfig(&path, &text, true, 0)?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_as_bun_reads_project_files() {
        for text in [
            "{}",
            " {\"a\": [1, -2.5e+3, true, false, null, \"x\\n\\u00e9\"]}\n",
            "// c\n{\"a\": 1, /* b */ \"b\": [1,],}\n",
            "{\"a\": {\"b\": 1}, \"c\": {\"b\": 2}}",
            "{\"é\": \"\\ud800\"}",
        ] {
            assert!(parse(text).is_some(), "{text:?}");
        }
        for text in [
            "",
            " ",
            "// only a comment",
            "{",
            "{\"a\":1,\"a\":2}",
            "{\"a\":{\"b\":1,\"b\":2}}",
            "{\"\\u0061\":1}",
            "{'a':1}",
            "{a:1}",
            "{\"a\":1,,}",
            "[,]",
            "[1,,]",
            "{\"a\":01}",
            "{\"a\":1.}",
            "{\"a\":.5}",
            "{\"a\":+1}",
            "{\"a\":NaN}",
            "{\"a\":\"\t\"}",
            "{\"a\":\"\\x41\"}",
            "{} {}",
            "{} x",
            "\u{feff}{}",
            "/* open {}",
            "{\"a\":truex}",
        ] {
            assert!(parse(text).is_none(), "{text:?}");
        }
        let deep = format!("{}{}", "[".repeat(DEEPEST + 2), "]".repeat(DEEPEST + 2));
        assert!(parse(&deep).is_none());
    }

    #[test]
    fn package_json_that_bun_passes_over() {
        for text in [
            "",
            "{}",
            "{\"name\":\"a\",\"version\":\"1.0.0\",\"private\":true,\"type\":\"module\",\"scripts\":{\"x\":\"y\"},\"dependencies\":{\"a\":\"^1\"}}",
            "{\"type\":\"commonjs\"}",
            "{\"exports\":{\".\":{\"import\":\"./a.js\",\"require\":null},\"./b\":[\"./b.js\"]}}",
            "{\"exports\":\"./a.js\",\"imports\":{\"#a\":\"./a.js\"}}",
            "{\"browser\":{\"fs\":false,\"./a\":\"./b\"}}",
            "{\"browser\":\"./b.js\",\"sideEffects\":false,\"workspaces\":[\"a/*\"]}",
        ] {
            assert_eq!(quiet_package_json(text), Ok(()), "{text:?}");
        }
        for text in [
            "\n",
            "[]",
            "{\"type\":\"cjs\"}",
            "{\"type\":1}",
            "{\"type\":null}",
            "{\"exports\":true}",
            "{\"exports\":{\".\":{\"import\":1}}}",
            "{\"exports\":{\"x\":\"y\",\"./z\":\"w\"}}",
            "{\"browser\":{\"a\":1}}",
            "{\"name\":\"a\",\"name\":\"b\"}",
        ] {
            assert_eq!(quiet_package_json(text), Err(HandBack), "{text:?}");
        }
    }

    #[test]
    fn tsconfig_that_bun_passes_over() {
        let path = Path::new("/nowhere/tsconfig.json");
        for text in [
            "",
            "{}",
            "{\n  // tsc --init\n  \"compilerOptions\": {\n    \"target\": \"es2016\", /* comment */\n    \"strict\": true,\n  },\n}\n",
            "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@/*\":[\"src/*\"]}}}",
            "{\"compilerOptions\":{\"paths\":{\"@/*\":[\"./src/*\",\"../x\"]}}}",
            "{\"compilerOptions\":{\"jsx\":\"react-jsx\",\"jsxFactory\":\"React.createElement\",\"moduleSuffixes\":[\"\"],\"importsNotUsedAsValues\":\"remove\"}}",
        ] {
            assert_eq!(quiet_tsconfig(path, text, false, 0), Ok(()), "{text:?}");
        }
        for text in [
            "{bad",
            "{\"a\":1,\"a\":2}",
            "{\"compilerOptions\":{\"paths\":{\"a\":\"b\"}}}",
            "{\"compilerOptions\":{\"paths\":{\"a*b*\":[\"./b\"]}}}",
            "{\"compilerOptions\":{\"paths\":{\"a\":[\"b\"]}}}",
            "{\"compilerOptions\":{\"moduleSuffixes\":[\".ios\",\"\"]}}",
            "{\"compilerOptions\":{\"jsxFactory\":\"h-x\"}}",
            "{\"compilerOptions\":{\"importsNotUsedAsValues\":\"x\"}}",
            "{\"compilerOptions\":{\"baseUrl\":\"${configDir}\"}}",
            "{\"compilerOptions\":1}",
            "{\"extends\":\"@tsconfig/node20/tsconfig.json\"}",
            "{\"extends\":[\"./a.json\"]}",
            "{\"extends\":\"./missing.json\"}",
        ] {
            assert_eq!(quiet_tsconfig(path, text, false, 0), Err(HandBack), "{text:?}");
        }
        // Above the program: nothing that bun reads.
        assert_eq!(quiet_tsconfig(path, "{\"compilerOptions\":{\"strict\":true,\"types\":[\"bun\"]}}", true, 0), Ok(()));
        for text in ["{\"compilerOptions\":{\"baseUrl\":\".\"}}", "{\"compilerOptions\":{\"paths\":{}}}", "{\"compilerOptions\":{\"jsx\":\"react\"}}"] {
            assert_eq!(quiet_tsconfig(path, text, true, 0), Err(HandBack), "{text:?}");
        }
    }

    /// A small random number source, the same on every run.
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }

        fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
            list[self.below(list.len())]
        }
    }

    /// A value, from the forms bun takes and those it reports.
    fn field_value(dice: &mut Dice, depth: usize) -> String {
        let leaves = ["\"module\"", "\"commonjs\"", "\"cjs\"", "\"\"", "1", "0.5", "-1e3", "null", "true", "false", "\"./a.js\"", "\"a*b*\"", "\"./src/*\"", "\"src/*\"", "\"${configDir}/x\"", "\"React.createElement\"", "\"h-x\"", "\"preserve\"", "\"remove\"", "\"error\"", "\"x\"", "\".ios\"", "\"é\\u00e9\""];
        match dice.below(if depth > 3 { 2 } else { 5 }) {
            0 | 1 => dice.pick(&leaves).to_string(),
            2 => {
                let n = dice.below(4);
                let items: Vec<String> = (0..n).map(|_| field_value(dice, depth + 1)).collect();
                format!("[{}{}]", items.join(", "), if n > 0 && dice.below(4) == 0 { "," } else { "" })
            }
            _ => {
                let keys = [".", "./a", "./b/*", "import", "require", "default", "#a", "@/*", "a", "b*", "a*b*", "fs", "./x", "node", "types"];
                let n = dice.below(4);
                let mut used = Vec::new();
                let mut entries = Vec::new();
                for _ in 0..n {
                    let key = dice.pick(&keys);
                    // Now and then a key twice, which bun reports.
                    if used.contains(&key) && dice.below(3) != 0 {
                        continue;
                    }
                    used.push(key);
                    entries.push(format!("\"{key}\": {}", field_value(dice, depth + 1)));
                }
                format!("{{{}}}", entries.join(", "))
            }
        }
    }

    /// A project file of that name: fields bun reads and others, in the
    /// syntax bun takes and some it does not.
    fn project_file(dice: &mut Dice, name: &str) -> String {
        let top: &[&str] = if name == "package.json" {
            &["name", "version", "type", "browser", "exports", "imports", "main", "sideEffects", "dependencies", "scripts", "private", "workspaces"]
        } else {
            &["compilerOptions", "compilerOptions", "compilerOptions", "extends", "include", "exclude", "files"]
        };
        let options = ["baseUrl", "paths", "jsx", "jsxFactory", "jsxFragmentFactory", "jsxImportSource", "importsNotUsedAsValues", "moduleSuffixes", "experimentalDecorators", "useDefineForClassFields", "strict", "target", "types"];
        let mut entries = Vec::new();
        for _ in 0..dice.below(5) {
            let key = dice.pick(top);
            let value = match key {
                "compilerOptions" if dice.below(5) != 0 => {
                    let mut inner = Vec::new();
                    for _ in 0..dice.below(4) {
                        let option = dice.pick(&options);
                        inner.push(format!("\"{option}\": {}", field_value(dice, 1)));
                    }
                    format!("{{{}}}", inner.join(", "))
                }
                "extends" => dice.pick(&["\"./base.json\"", "\"./missing.json\"", "\"../base.json\"", "\"@tsconfig/node20/tsconfig.json\"", "[\"./base.json\"]", "1"]).to_string(),
                _ => field_value(dice, 0),
            };
            entries.push(format!("\"{key}\": {value}"));
        }
        let mut text = format!("{{{}}}", entries.join(", "));
        // The syntax around it.
        match dice.below(12) {
            0 => text = format!("// a comment\n{text}\n"),
            1 => text = format!("/* a comment */ {text}"),
            2 => text = text.replacen('}', ",}", 1),
            3 => text = format!("{text} trailing"),
            4 => text = format!("\u{feff}{text}"),
            5 => text = text.replacen('"', "'", 2),
            6 => text = String::new(),
            7 => text = "\n".to_string(),
            8 => text = text.replacen(": ", ":: ", 1),
            9 => text = format!("{text}\n// end"),
            _ => {}
        }
        text
    }

    /// Generated project files, each in a directory of its own (with a
    /// `base.json` beside a tsconfig.json for it to extend), against bun
    /// started there: every file `quiet` takes, bun has to pass over without
    /// a word on standard error. bun has to be on PATH.
    #[cfg(unix)]
    #[test]
    fn every_project_file_taken_is_one_bun_passes_over_in_silence() {
        use std::process::Command;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Mutex;
        let root = std::env::temp_dir().join(format!("qqdocs-project-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("program")).unwrap();
        let program = root.join("program").join("main.ts");
        fs::write(&program, "").unwrap();
        let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
        let mut files = Vec::new();
        for index in 0..4000 {
            let name = ["package.json", "tsconfig.json", "jsconfig.json"][index % 3];
            let base = if dice.below(2) == 0 { project_file(&mut dice, "tsconfig.json") } else { "{}".to_string() };
            files.push((name, project_file(&mut dice, name), base));
        }
        let next = AtomicUsize::new(0);
        let found: Mutex<Vec<(usize, bool, String)>> = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(8) {
                scope.spawn(|| {
                    while let Some(index) = Some(next.fetch_add(1, Ordering::Relaxed)).filter(|index| *index < files.len()) {
                        let (name, text, base) = &files[index];
                        let dir = root.join(format!("case-{index}")).join("w");
                        fs::create_dir_all(&dir).unwrap();
                        fs::write(dir.join(name), text).unwrap();
                        fs::write(dir.join("base.json"), base).unwrap();
                        let taken = quiet(&dir, None).is_ok();
                        let output = Command::new("bun").arg(&program).current_dir(&dir).env_clear().env("PATH", std::env::var_os("PATH").unwrap_or_default()).env("HOME", &root).output().expect("this test needs bun on PATH");
                        assert!(output.status.success() || !taken, "bun failed on a file that was taken: {name} {text:?}");
                        found.lock().unwrap().push((index, taken, String::from_utf8_lossy(&output.stderr).into_owned()));
                        let _ = fs::remove_dir_all(dir.parent().unwrap());
                    }
                });
            }
        });
        let _ = fs::remove_dir_all(&root);
        let found = found.into_inner().unwrap();
        let taken = found.iter().filter(|(_, taken, _)| *taken).count();
        let silent = found.iter().filter(|(_, _, said)| said.is_empty()).count();
        let wrong: Vec<String> = found.iter().filter(|(_, taken, said)| *taken && !said.is_empty()).map(|(index, _, said)| format!("{} {:?} (base.json {:?}):\n{said}", files[*index].0, files[*index].1, files[*index].2)).collect();
        println!("{} project files: {taken} taken, {silent} passed over by bun in silence, {} left to bun although it says nothing", found.len(), silent - taken);
        assert!(found.len() == files.len() && taken > 500, "too little was compared: {} files, {taken} taken", found.len());
        assert!(wrong.is_empty(), "bun reports on {} files that are taken:\n{}", wrong.len(), wrong.join("\n"));
    }
}
