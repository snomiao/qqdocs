//! Addresses as fetch asks for them: the parsing rules of the URL standard,
//! for http and https and a host written as a name or as four numbers.
//!
//! The service names the address a file is uploaded to, and an answer may
//! redirect to another. Both are written by someone else, and fetch corrects
//! more than one would think: blanks around an address, line ends in it, `\`
//! for `/`, `..`, characters that belong behind a `%`. A signed address has to
//! arrive as fetch would send it, no character more and none less.

#[derive(Clone, Debug, PartialEq)]
pub struct Address {
    scheme: &'static str,
    /// With the port, where it is not the scheme's own.
    host: String,
    path: String,
    /// With its `?`; empty without one.
    query: String,
}

fn is_slash(c: char) -> bool {
    matches!(c, '/' | '\\')
}

impl Address {
    /// `new URL(text, base)`. `None` for one that is none, and for what is not
    /// done here: another scheme, a name and password, a host in other
    /// characters or other numbers.
    pub fn parse(text: &str, base: Option<&Address>) -> Option<Address> {
        let text: String = text.trim_matches(|c: char| c <= ' ').chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect();
        let text = text.split('#').next()?;
        let colon = text.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))).filter(|at| text[*at..].starts_with(':') && text.starts_with(|c: char| c.is_ascii_alphabetic()));
        let (scheme, rest) = match colon {
            Some(at) => {
                let scheme = match text[..at].to_ascii_lowercase().as_str() {
                    "http" => "http",
                    "https" => "https",
                    _ => return None,
                };
                // `http:x` is relative to an http address.
                if base.is_some() && !text[at + 1..].starts_with("//") {
                    return None;
                }
                (scheme, &text[at + 1..])
            }
            None => {
                let base = base?;
                if text.chars().take_while(|c| is_slash(*c)).count() < 2 {
                    return Some(base.join(text));
                }
                (base.scheme, text)
            }
        };
        let rest = rest.trim_start_matches(is_slash);
        let end = rest.find(|c: char| is_slash(c) || c == '?').unwrap_or(rest.len());
        let host = host(&rest[..end], scheme)?;
        Some(Address { scheme, host, path: "/".to_string(), query: String::new() }.join(&rest[end..]))
    }

    /// The address `reference`, a path or a query, leads to from here.
    fn join(&self, reference: &str) -> Address {
        let (path, query) = reference.split_once('?').map_or((reference, None), |(path, query)| (path, Some(query)));
        let mut joined = self.clone();
        if !path.is_empty() {
            let mut segments: Vec<String> = Vec::new();
            if !path.starts_with(is_slash) {
                segments.extend(self.path.split('/').skip(1).map(String::from));
                segments.pop();
            }
            let mut parts = path.strip_prefix(is_slash).unwrap_or(path).split(is_slash).peekable();
            while let Some(part) = parts.next() {
                match part.to_ascii_lowercase().replace("%2e", ".").as_str() {
                    ".." => drop(segments.pop()),
                    "." => {}
                    _ => {
                        segments.push(encoded(part, " \"<>?`{}^"));
                        continue;
                    }
                }
                if parts.peek().is_none() {
                    segments.push(String::new());
                }
            }
            joined.path = format!("/{}", segments.join("/"));
        }
        if query.is_some() || !path.is_empty() {
            joined.query = query.map_or(String::new(), |query| format!("?{}", encoded(query, " \"<>'")));
        }
        joined
    }

    /// What bun writes at the head of a request to this address: of several
    /// slashes at the start of the path only one (bun 1.4.0 to 1.5.0). Its
    /// error reports have the address itself.
    pub fn to_ask(&self) -> String {
        format!("{}://{}/{}{}", self.scheme, self.host, self.path.trim_start_matches('/'), self.query)
    }

    pub fn same_origin(&self, other: &Address) -> bool {
        self.scheme == other.scheme && self.host == other.host
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}://{}{}{}", self.scheme, self.host, self.path, self.query)
    }
}

/// The host and port as the standard writes them.
fn host(text: &str, scheme: &str) -> Option<String> {
    let (name, port) = text.split_once(':').unwrap_or((text, ""));
    let name = name.to_ascii_lowercase();
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_')) {
        return None;
    }
    // A name that ends in a number is an address in numbers, which has more
    // spellings than the plain one.
    let last = name.strip_suffix('.').unwrap_or(&name).rsplit('.').next()?;
    if last.starts_with(|c: char| c.is_ascii_digit()) && name.parse::<std::net::Ipv4Addr>().is_err() {
        return None;
    }
    // Names in Punycode are checked, which is not done here.
    if name.split('.').any(|label| label.starts_with("xn--")) {
        return None;
    }
    if !port.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let own = if scheme == "http" { 80 } else { 443 };
    match port {
        "" => Some(name),
        port => port.parse::<u16>().ok().map(|port| if port == own { name } else { format!("{name}:{port}") }),
    }
}

/// `text` with `%` codes for the characters of `also`, control characters,
/// and everything beyond ASCII.
fn encoded(text: &str, also: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii() && !c.is_ascii_control() && !also.contains(c) {
            out.push(c);
        } else {
            c.encode_utf8(&mut [0; 4]).bytes().for_each(|b| out.push_str(&format!("%{b:02X}")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compared with `new URL(…).href` of bun 1.4.5.
    #[test]
    fn addresses_are_written_as_fetch_writes_them() {
        for (given, asked) in [
            ("https://a.example.com/k/f.txt?sign=q%2Fz&x=1", Some("https://a.example.com/k/f.txt?sign=q%2Fz&x=1")),
            ("http://127.0.0.1:81/a b/预.txt?n='x' y", Some("http://127.0.0.1:81/a%20b/%E9%A2%84.txt?n=%27x%27%20y")),
            ("https://a.example.com?x#y", Some("https://a.example.com/?x")),
            ("https://a.example.com/a|b[c]", Some("https://a.example.com/a|b[c]")),
            (" \u{1}https://a.example.com/x \n", Some("https://a.example.com/x")),
            ("https://a.example.com/a\tb\r\nc", Some("https://a.example.com/abc")),
            ("https://a.example.com/a\u{1}b\u{7f}", Some("https://a.example.com/a%01b%7F")),
            ("https://a.example.com/a/../b/./c", Some("https://a.example.com/b/c")),
            ("https://a.example.com/a/%2E%2e/x/.", Some("https://a.example.com/x/")),
            ("https://a.example.com/../..", Some("https://a.example.com/")),
            ("https://a.example.com//a//../b", Some("https://a.example.com//a/b")),
            ("https:\\\\a.example.com\\a\\x?b\\c/../d", Some("https://a.example.com/a/x?b\\c/../d")),
            ("https:a.example.com/x", Some("https://a.example.com/x")),
            ("https:////a.example.com/x", Some("https://a.example.com/x")),
            ("HTTPS://A.Example.COM:443/X", Some("https://a.example.com/X")),
            ("http://a.example.com:0080", Some("http://a.example.com/")),
            ("https://user@a.example.com/", None),
            ("https://a.example.com:x/", None),
            ("https://127.1/", None),
            ("https:///", None),
            ("ftp://a.example.com/", None),
            ("/upload", None),
            ("", None),
        ] {
            assert_eq!(Address::parse(given, None).map(|address| address.to_string()).as_deref(), asked, "{given}");
        }
    }

    #[test]
    fn one_slash_at_the_start_is_asked_for() {
        for (given, asked) in [("//a//b?x", "/a//b?x"), ("//", "/"), ("/..//b", "/b"), ("/a//b", "/a//b")] {
            assert_eq!(Address::parse(&format!("https://a.example.com{given}"), None).unwrap().to_ask(), format!("https://a.example.com{asked}"));
        }
    }

    #[test]
    fn a_redirect_is_relative_to_the_address_that_was_asked() {
        let base = Address::parse("https://a.example.com/openapi/mcp?q=1", None).unwrap();
        for (location, asked) in [
            ("/other", Some("https://a.example.com/other")),
            ("other", Some("https://a.example.com/openapi/other")),
            ("../../a/./b", Some("https://a.example.com/a/b")),
            ("..", Some("https://a.example.com/")),
            ("?p=2", Some("https://a.example.com/openapi/mcp?p=2")),
            ("#x", Some("https://a.example.com/openapi/mcp?q=1")),
            ("//b.example.com/x", Some("https://b.example.com/x")),
            ("/\\b.example.com/x", Some("https://b.example.com/x")),
            ("http://b.example.com", Some("http://b.example.com/")),
            ("https:x", None),
            ("mailto:x", None),
            ("http://", None),
        ] {
            let found = Address::parse(location, Some(&base));
            assert_eq!(found.as_ref().map(|address| address.to_string()).as_deref(), asked, "{location}");
        }
        let origin = |text: &str| Address::parse(text, None).unwrap().same_origin(&base);
        assert!(origin("https://a.example.com:443/y"));
        assert!(!origin("http://a.example.com/y") && !origin("https://a.example.com:444/") && !origin("https://b.example.com/"));
    }
}
