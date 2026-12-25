//! One MCP call: an HTTP POST with a JSON-RPC body (src/index.ts
//! fetchWithRetry, mcpRequest, mcpCall).
//!
//! The answer the TypeScript was written for is HTTP 2xx with a JSON object
//! that has no `error`. For everything else it throws, and what becomes of
//! that depends on who called:
//!
//! - Almost everywhere the error ends the command, and the TypeScript
//!   reports it in the words of its runtime, with a stack trace. Such a call
//!   is `HandBack`: the commands that run here only read, nothing has been
//!   printed or written yet, and the JavaScript does the work again.
//! - In two places the TypeScript catches the error and goes on: the dates
//!   of `ls --dates` (a date is left out) and the title of `read` (no title
//!   line). There the failure has to be the same one, after the same
//!   requests: `call_caught` says `Failed::Thrown` when it is, and makes the
//!   retries the TypeScript makes before it gives up.
//!
//! The commands that change something use `change` instead. Once such a
//! request has begun to leave this machine nothing may be handed back any
//! more, as the JavaScript would send it again: `committed()` says so to the
//! rest of the program, the retries are those of the TypeScript, and a
//! failure is a `Fault` that says all the TypeScript's report says
//! (src/spoken.rs prints it).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use crate::env::{Env, HandBack, Res};
use crate::json::{self, Json};
use crate::url::Address;

pub struct Mcp {
    url: String,
    token: String,
    /// Successful `tools/call` requests: what `incrementUsage()` counts.
    calls: AtomicU32,
    /// Those of them that are in usage.json already.
    recorded: AtomicU32,
    #[cfg(feature = "net")]
    agent: ureq::Agent,
}

/// Set for good when the first request that may change something begins to
/// leave this machine.
static COMMITTED: AtomicBool = AtomicBool::new(false);

/// Whether the invocation can no longer be handed back.
pub fn committed() -> bool {
    COMMITTED.load(Ordering::SeqCst)
}

/// Called as the first byte leaves (src/wire.rs), so that a bug that ends the
/// program from then on does not hand back either.
#[cfg(feature = "net")]
pub fn commit() {
    COMMITTED.store(true, Ordering::SeqCst);
}

/// The ways a call fails that the TypeScript reports, as src/spoken_table.rs
/// names them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FaultKind {
    /// A status that is not 2xx.
    Http,
    /// An answer that is not a JSON object.
    Shape,
    /// A JSON-RPC error.
    Rpc,
    /// An answer without a `result`.
    NoResult,
    /// A `result` that is null.
    NullResult,
    /// A tool's answer that is not JSON.
    Text,
    /// A tool's answer that is a list or an object where its text should be.
    NotText,
    /// `fetch` fails: the connection was closed before an answer.
    Dropped,
    /// The answer's body fails while it is waited for: the connection was
    /// closed in the middle of it.
    Cut,
    /// The answer's body cannot be read, which is known as soon as it is
    /// asked for.
    Garbled,
    /// Not the call's: the answer is null, and the command reads a property
    /// of it.
    Null,
    /// `flowchart --perm` with a word that is no policy.
    BadPolicy,
    /// `import` waited as long as it was told to.
    TimedOut,
}

/// A call that failed, or an answer a command fails on.
#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    /// Reported by the TypeScript: the kind, and the message where it
    /// depends on the answer (the fixed ones are in src/spoken_table.rs).
    Known(FaultKind, Option<String>),
    /// What bun's `fetch` throws: where (`Dropped`, `Cut` or `Garbled`), the
    /// error's `code`, its message and its `path`.
    Fetch { kind: FaultKind, code: &'static str, message: String, url: String },
    /// `fetch` gave up on a silent connection.
    Silent,
    /// Anything else (a connection that was refused, a broken TLS
    /// connection, …), in words of the binary's own.
    Other(String),
}

impl Fault {
    /// The connection was closed.
    fn closed(kind: FaultKind, url: &str) -> Fault {
        let message = "ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()";
        Fault::Fetch { kind, code: "ECONNRESET", message: message.to_string(), url: url.to_string() }
    }

    /// An error bun has no sentence for.
    fn plain(kind: FaultKind, code: &'static str, url: &str) -> Fault {
        let message = format!("{code} fetching \"{url}\". For more information, pass `verbose: true` in the second argument to fetch()");
        Fault::Fetch { kind, code, message, url: url.to_string() }
    }

    /// `error.message`, as the newest bun has it (`Voice::message` for the
    /// installed one).
    pub fn message(&self) -> String {
        match self {
            Fault::Known(_, Some(message)) | Fault::Fetch { message, .. } => message.clone(),
            Fault::Known(FaultKind::NoResult, None) => "undefined is not an object (evaluating 'j.structuredContent')".to_string(),
            Fault::Known(FaultKind::NullResult, None) => "null is not an object (evaluating 'j.structuredContent')".to_string(),
            Fault::Known(FaultKind::NotText, None) => r#"text.replace is not a function. (In 'text.replace(/\s+/g, " ")', 'text.replace' is undefined)"#.to_string(),
            Fault::Known(kind, None) => format!("{kind:?}"),
            Fault::Silent => "The operation timed out.".to_string(),
            Fault::Other(words) => words.clone(),
        }
    }
}

/// A call that gave no answer.
#[derive(Debug, PartialEq)]
pub enum Failed {
    /// `mcpCall` throws here in the TypeScript as well, having sent the same
    /// requests and counted the same calls.
    Thrown,
    /// Something this client does not reproduce (no connection, a redirect,
    /// an answer only JavaScript reads the same way).
    NotReproduced,
}

/// What to do about a status the TypeScript asks again for (`fetchWithRetry`).
#[derive(Clone, Copy, PartialEq)]
enum Retries {
    /// Leave them to the JavaScript: the first such answer hands back. Used
    /// where a call that fails in the end is reported by the TypeScript
    /// anyway, so that the service is asked once more and not four times.
    Left,
    /// Make them here, as the TypeScript does: up to four attempts.
    Made,
}

/// An HTTP answer: status, the `Retry-After` headers, the body if it could
/// be read as text.
struct Answer {
    status: u16,
    retry_after: Vec<String>,
    body: Option<String>,
}

/// `RETRYABLE_FETCH_STATUS_CODES`
const RETRYABLE: [u16; 7] = [408, 425, 429, 500, 502, 503, 504];
/// `DEFAULT_FETCH_RETRY_MAX_ATTEMPTS`
const MAX_ATTEMPTS: u32 = 4;

impl Mcp {
    /// A client for this machine's token. Without a usable token the
    /// TypeScript throws on its first request.
    pub fn new(env: &Env) -> Res<Mcp> {
        let token = env.token.clone().ok_or(HandBack)?;
        Ok(Mcp {
            url: env.endpoint.clone(),
            token,
            calls: AtomicU32::new(0),
            recorded: AtomicU32::new(0),
            #[cfg(feature = "net")]
            agent: agent(),
        })
    }

    pub fn calls(&self) -> u32 {
        self.calls.load(Ordering::SeqCst)
    }

    /// The calls made since this was asked last.
    pub fn take_unrecorded(&self) -> u32 {
        let calls = self.calls();
        calls - self.recorded.swap(calls, Ordering::SeqCst)
    }

    /// `fetchWithRetry(url, init)`: the answer `mcpRequest` goes on with.
    fn fetch(&self, body: &str, retries: Retries) -> Result<Answer, Failed> {
        let mut attempt = 1;
        loop {
            // A fetch that fails is tried again by the TypeScript as well,
            // but which failures those are is its runtime's to say.
            let answer = self.post(body).map_err(|_| Failed::NotReproduced)?;
            if !RETRYABLE.contains(&answer.status) || attempt == MAX_ATTEMPTS {
                return Ok(answer);
            }
            if retries == Retries::Left {
                return Err(Failed::NotReproduced);
            }
            std::thread::sleep(retry_delay(attempt, &answer.retry_after).ok_or(Failed::NotReproduced)?);
            attempt += 1;
        }
    }

    /// `mcpRequest(url, method, params)`: `j.result`, which may be missing.
    fn request(&self, method: &str, params: Json, retries: Retries) -> Result<Option<Json>, Failed> {
        let body = json::object([("jsonrpc", json::string("2.0")), ("id", Json::Num(1.0)), ("method", json::string(method)), ("params", params)]);
        let answer = self.fetch(&body.compact(), retries)?;
        // fetch follows a redirect by rules of its own; 1xx is not an answer.
        if !(200..300).contains(&answer.status) && !(400..600).contains(&answer.status) {
            return Err(Failed::NotReproduced);
        }
        // `await res.text()`, then `parseJsonResponseBody(body)`.
        let text = answer.body.ok_or(Failed::NotReproduced)?;
        let parsed = match json::parse(&text) {
            Ok(parsed) => Some(parsed),
            Err(json::ParseError::Syntax) => None,
            Err(json::ParseError::Unsupported) => return Err(Failed::NotReproduced),
        };
        // `if (!res.ok) throw …`
        if !(200..300).contains(&answer.status) {
            return Err(Failed::Thrown);
        }
        // Anything but an object: "Invalid MCP response JSON".
        let Some(Json::Obj(answer)) = parsed else { return Err(Failed::Thrown) };
        // `if (j.error) throw …`
        if answer.get("error").is_some_and(Json::truthy) {
            return Err(Failed::Thrown);
        }
        Ok(answer.get("result").cloned())
    }

    /// `mcpListTools(url)`: `result?.tools ?? []`
    pub fn list_tools(&self) -> Res<Option<Json>> {
        let result = self.request("tools/list", Json::Obj(json::Object::new()), Retries::Left).map_err(|_| HandBack)?;
        Ok(match result {
            Some(Json::Obj(result)) => result.get("tools").filter(|tools| !matches!(tools, Json::Null)).cloned(),
            _ => None,
        })
    }

    /// `mcpCall(url, tool, args)`: the tool's answer, from
    /// `structuredContent` or from the JSON text in `content[0].text`.
    fn call_with(&self, tool: &str, args: Json, retries: Retries) -> Result<Json, Failed> {
        let params = json::object([("name", json::string(tool)), ("arguments", args)]);
        let result = self.request("tools/call", params, retries)?;
        // `await incrementUsage()`, before the answer is looked at.
        self.calls.fetch_add(1, Ordering::SeqCst);
        let result = match result {
            // `j.structuredContent` of undefined or null throws.
            None | Some(Json::Null) => return Err(Failed::Thrown),
            Some(Json::Obj(result)) => result,
            // No number, string or list has either property: `JSON.parse("{}")`.
            Some(_) => return Ok(Json::Obj(json::Object::new())),
        };
        if let Some(structured) = result.get("structuredContent") {
            return Ok(structured.clone());
        }
        // `j.content?.[0]?.text ?? "{}"`
        let first = match result.get("content") {
            Some(Json::Arr(items)) => items.first(),
            Some(Json::Obj(content)) => content.get("0"),
            // A string has a first character, which has no `text`.
            _ => None,
        };
        let text = match first {
            Some(Json::Obj(first)) => match first.get("text") {
                None | Some(Json::Null) => "{}",
                Some(Json::Str(text)) => text.as_str(),
                // JSON.parse turns anything else into a string first.
                Some(_) => return Err(Failed::NotReproduced),
            },
            _ => "{}",
        };
        // Text that is not JSON: "returned non-JSON content".
        json::parse(text).map_err(|error| match error {
            json::ParseError::Syntax => Failed::Thrown,
            json::ParseError::Unsupported => Failed::NotReproduced,
        })
    }

    /// A call whose failure the TypeScript reports: any failure hands back.
    pub fn call(&self, tool: &str, args: Json) -> Res<Json> {
        self.call_with(tool, args, Retries::Left).map_err(|_| HandBack)
    }

    /// A call whose failure the TypeScript catches (`.catch(() => null)`,
    /// `Promise.allSettled`): `Failed::Thrown` is that failure.
    pub fn call_caught(&self, tool: &str, args: Json) -> Result<Json, Failed> {
        self.call_with(tool, args, Retries::Made)
    }

    /// Calls made at the same time (`Promise.all`, `Promise.allSettled`),
    /// answers in the same order. `caught` says for each call whether the
    /// TypeScript catches its failure.
    pub fn call_together(&self, calls: Vec<(&str, Json, bool)>) -> Vec<Result<Json, Failed>> {
        std::thread::scope(|scope| {
            let running: Vec<_> = calls
                .into_iter()
                .map(|(tool, args, caught)| scope.spawn(move || if caught { self.call_caught(tool, args) } else { self.call_with(tool, args, Retries::Left) }))
                .collect();
            running.into_iter().map(|call| call.join().unwrap_or(Err(Failed::NotReproduced))).collect()
        })
    }

    /// A call that may change something, with the retries of the TypeScript
    /// (`again`: also after a connection that failed, its
    /// `retryNetworkErrors`). `Err(HandBack)` only when nothing has been sent
    /// by this or an earlier such call.
    #[cfg(feature = "net")]
    pub fn change(&self, tool: &str, args: Json, again: bool) -> Res<Result<Json, Fault>> {
        let params = json::object([("name", json::string(tool)), ("arguments", args)]);
        let body = json::object([("jsonrpc", json::string("2.0")), ("id", Json::Num(1.0)), ("method", json::string("tools/call")), ("params", params)]).compact();
        let headers = [("Content-Type", "application/json"), ("Authorization", self.token.as_str())];
        let answer = match send_change("POST", &Address::parse(&self.url, None).ok_or(HandBack)?, &headers, body.as_bytes(), again)? {
            Ok(answer) => answer,
            Err(fault) => return Ok(Err(fault)),
        };
        Ok(self.changed(tool, answer))
    }

    /// `mcpRequest` and `mcpCall` from the answer on.
    #[cfg(feature = "net")]
    fn changed(&self, tool: &str, answer: Changed) -> Result<Json, Fault> {
        use FaultKind::*;
        let known = |kind, message: String| Err(Fault::Known(kind, Some(message)));
        let unsupported = || Fault::Other("the answer holds text only JavaScript can hold".to_string());
        let text = answer.body?;
        let parsed = match json::parse(&text) {
            Ok(parsed) => parsed,
            // `parseJsonResponseBody`
            Err(json::ParseError::Syntax) => Json::Null,
            Err(json::ParseError::Unsupported) => return Err(unsupported()),
        };
        if !(200..300).contains(&answer.status) {
            // `extractMcpErrorMessage(j) ?? body`
            let said = match parsed.as_object().and_then(|payload| payload.get("error")) {
                Some(error) => error_message(error).map(|said| js_text(said).ok_or_else(unsupported)).transpose()?,
                None => None,
            };
            let said = said.unwrap_or(text);
            let suffix = if said.is_empty() { String::new() } else { format!(": {}", json::summarize(&said, 160)) };
            return known(Http, format!("MCP HTTP {} {}{suffix}", answer.status, answer.reason));
        }
        let Json::Obj(parsed) = parsed else {
            let suffix = if text.is_empty() { String::new() } else { format!(": {}", json::summarize(&text, 160)) };
            return known(Shape, format!("Invalid MCP response JSON{suffix}"));
        };
        if let Some(error) = parsed.get("error").filter(|error| error.truthy()) {
            let said = match error_message(error) {
                Some(said) => js_text(said).ok_or_else(unsupported)?,
                None => error.compact(),
            };
            return known(Rpc, format!("MCP error: {said}"));
        }
        self.calls.fetch_add(1, Ordering::SeqCst);
        let first = match parsed.get("result") {
            None => return Err(Fault::Known(NoResult, None)),
            Some(Json::Null) => return Err(Fault::Known(NullResult, None)),
            Some(Json::Obj(result)) => {
                if let Some(structured) = result.get("structuredContent") {
                    return Ok(structured.clone());
                }
                match result.get("content") {
                    Some(Json::Arr(items)) => items.first().cloned(),
                    Some(Json::Obj(content)) => content.get("0").cloned(),
                    _ => None,
                }
            }
            Some(_) => None,
        };
        let text = match first.as_ref().and_then(Json::as_object).and_then(|first| first.get("text")) {
            None | Some(Json::Null) => return Ok(Json::Obj(json::Object::new())),
            Some(Json::Str(text)) => text.clone(),
            // `JSON.parse` takes the text of anything; of what is not JSON
            // then, `summarizeText` takes text only.
            Some(value) => {
                return match json::parse(&js_text(value).ok_or_else(unsupported)?) {
                    Ok(value) => Ok(value),
                    Err(json::ParseError::Syntax) => Err(Fault::Known(NotText, None)),
                    Err(json::ParseError::Unsupported) => Err(unsupported()),
                }
            }
        };
        match json::parse(&text) {
            Ok(value) => Ok(value),
            Err(json::ParseError::Syntax) => {
                known(Text, format!("MCP tool \"{tool}\" returned non-JSON content: JSON Parse error: {}: {}", json::complaint(&text), json::summarize(&text, 160)))
            }
            Err(json::ParseError::Unsupported) => Err(unsupported()),
        }
    }

    #[cfg(not(feature = "net"))]
    pub fn change(&self, _tool: &str, _args: Json, _again: bool) -> Res<Result<Json, Fault>> {
        let _ = (&self.url, &self.token);
        Err(HandBack)
    }

    /// `uploadImportBytes(uploadUrl, bytes)`: a PUT to an address the service
    /// named, tried again as every fetch is.
    #[cfg(feature = "net")]
    pub fn upload(&self, url: &Address, bytes: &[u8]) -> Res<Result<(), Fault>> {
        if self.url.starts_with(LOOPBACK) && !url.to_string().starts_with(LOOPBACK) {
            return Ok(Err(Fault::Other(NOT_HERE.to_string())));
        }
        let answer = match send_change("PUT", url, &[], bytes, true)? {
            Ok(answer) => answer,
            Err(fault) => return Ok(Err(fault)),
        };
        if (200..300).contains(&answer.status) {
            return Ok(Ok(()));
        }
        // `await res.text().catch(() => "")`
        let body = answer.body.unwrap_or_default();
        let suffix = if body.is_empty() { String::new() } else { format!(": {}", json::summarize(&body, 160)) };
        Ok(Err(Fault::Known(FaultKind::Http, Some(format!("Import upload failed with {} {}{suffix}", answer.status, answer.reason)))))
    }

    #[cfg(not(feature = "net"))]
    pub fn upload(&self, _url: &Address, _bytes: &[u8]) -> Res<Result<(), Fault>> {
        Err(HandBack)
    }

    /// One POST: the status, and the body as text.
    #[cfg(feature = "net")]
    fn post(&self, body: &str) -> Res<Answer> {
        let mut response = self
            .agent
            .post(&self.url)
            .header("Content-Type", "application/json")
            .header("Authorization", &self.token)
            .send(body.as_bytes())
            .map_err(|_| HandBack)?;
        let status = response.status().as_u16();
        let retry_after = response.headers().get_all("retry-after").iter().map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned()).collect();
        // `res.text()` has its own rules for bytes that are not UTF-8 and
        // for a byte order mark.
        let body = response
            .body_mut()
            .with_config()
            .limit(MAX_BODY)
            .read_to_vec()
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .filter(|text| !text.starts_with('\u{feff}'));
        Ok(Answer { status, retry_after, body })
    }

    #[cfg(not(feature = "net"))]
    fn post(&self, _body: &str) -> Res<Answer> {
        let _ = (&self.url, &self.token);
        Err(HandBack)
    }
}

/// `error?.data?.message ?? error?.message`
#[cfg(feature = "net")]
fn error_message(error: &Json) -> Option<&Json> {
    let error = error.as_object()?;
    let present = |value: &&Json| !matches!(value, Json::Null);
    let of_data = error.get("data").and_then(Json::as_object).and_then(|data| data.get("message")).filter(present);
    of_data.or_else(|| error.get("message").filter(present))
}

/// `${value}`: also of a list or an object. `None` where the object brings
/// a `toString` of its own.
pub fn js_text(value: &Json) -> Option<String> {
    match value {
        Json::Arr(items) => {
            let parts: Option<Vec<String>> = items.iter().map(|item| if matches!(item, Json::Null) { Some(String::new()) } else { js_text(item) }).collect();
            Some(parts?.join(","))
        }
        Json::Obj(object) if object.get("toString").is_some() || object.get("valueOf").is_some() => None,
        Json::Obj(_) => Some("[object Object]".to_string()),
        other => other.to_js_string(),
    }
}

/// The answer to a request that may have changed something.
#[cfg(feature = "net")]
struct Changed {
    status: u16,
    reason: String,
    /// `await res.text()`
    body: Result<String, Fault>,
}

/// In a parity run nothing may leave this machine.
#[cfg(feature = "net")]
const LOOPBACK: &str = "http://127.0.0.1:";
#[cfg(feature = "net")]
const NOT_HERE: &str = "a parity run talks to 127.0.0.1 only";

/// How long bun waits while a connection is silent, as measured with bun
/// 1.4.5 (1.4.0 gives up after 302 seconds). Not less: a call that is tried
/// again would go out while the TypeScript still waits for the answer.
#[cfg(feature = "net")]
const SILENCE: Duration = Duration::from_secs(362);

/// How many requests bun makes for one `fetch` before it says the redirects
/// are too many.
#[cfg(feature = "net")]
const MAX_REQUESTS: usize = 127;

/// `fetchWithRetry(url, init, { retryNetworkErrors })` for a request that may
/// change something. A connection of its own for every request: one the
/// server has closed meanwhile would look like a request that failed.
/// `Err(HandBack)` only while nothing at all has been sent.
#[cfg(feature = "net")]
fn send_change(method: &str, url: &Address, headers: &[(&str, &str)], body: &[u8], again: bool) -> Res<Result<Changed, Fault>> {
    let client = Client::new(SILENCE);
    let mut attempt = 1;
    loop {
        let outcome = client.fetch(method, url, headers, body);
        if !committed() {
            // Nothing has left this machine.
            return Err(HandBack);
        }
        let (mut response, answered) = match outcome {
            Ok(answer) => answer,
            Err(fault) => {
                if !again || attempt == MAX_ATTEMPTS {
                    return Ok(Err(fault));
                }
                std::thread::sleep(change_delay(attempt, &[]));
                attempt += 1;
                continue;
            }
        };
        let status = response.status().as_u16();
        if RETRYABLE.contains(&status) && attempt < MAX_ATTEMPTS {
            let retry_after: Vec<String> = response.headers().get_all("retry-after").iter().map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned()).collect();
            std::thread::sleep(change_delay(attempt, &retry_after));
            attempt += 1;
            continue;
        }
        if status < 200 {
            return Ok(Err(Fault::Other(format!("it answered with the status {status}"))));
        }
        let reason = client.watch.seen().reason();
        // `res.text()`: bytes that are not UTF-8 become U+FFFD, a byte order
        // mark goes.
        let body = match response.body_mut().with_config().limit(MAX_BODY).read_to_vec() {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
            }
            Err(error) => Err(body_fault(&error, &answered.to_string())),
        };
        return Ok(Ok(Changed { status, reason, body }));
    }
}

/// `fetch`, for the calls that change something.
#[cfg(feature = "net")]
struct Client {
    agent: ureq::Agent,
    watch: crate::wire::Watch,
}

#[cfg(feature = "net")]
impl Client {
    fn new(silence: Duration) -> Client {
        use ureq::unversioned::{resolver::DefaultResolver, transport::{Connector, DefaultConnector}};
        let watch = crate::wire::Watch::default();
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .proxy(None)
            .user_agent(concat!("qqdocs/", env!("CARGO_PKG_VERSION")))
            .max_idle_connections(0)
            // An upload may take as long as it needs, as long as it moves.
            .timeout_connect(Some(silence))
            .timeout_per_read(Some(silence))
            .timeout_per_write(Some(silence))
            .build();
        Client { agent: ureq::Agent::with_parts(config, DefaultConnector::default().chain(watch.clone()), DefaultResolver::default()), watch }
    }

    /// One request, and those the answers redirect it to: the answer, and the
    /// address it came from.
    fn fetch(&self, method: &str, url: &Address, headers: &[(&str, &str)], body: &[u8]) -> Result<(ureq::http::Response<ureq::Body>, Address), Fault> {
        let asked = url.to_string();
        let (mut method, mut url, mut headers, mut body) = (method, url.clone(), headers.to_vec(), Some(body));
        for _ in 0..MAX_REQUESTS {
            let response = self.send(method, &url.to_ask(), &headers, body).map_err(|error| self.fault(&error, &asked))?;
            let status = response.status().as_u16();
            let location = response.headers().get("location").map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned()).filter(|location| !location.is_empty());
            let (301 | 302 | 303 | 307 | 308, Some(location)) = (status, location) else { return Ok((response, url)) };
            let Some(next) = Address::parse(&location, Some(&url)) else {
                return Err(Fault::Other("it named another address to ask, and that is none this program can ask".to_string()));
            };
            if asked.starts_with(LOOPBACK) && !next.to_string().starts_with(LOOPBACK) {
                return Err(Fault::Other(NOT_HERE.to_string()));
            }
            // The rules of the fetch standard: after these the next request
            // only asks, and the token stays with the host it was meant for.
            if status == 303 || (matches!(status, 301 | 302) && method == "POST") {
                (method, body) = ("GET", None);
                headers.retain(|(name, _)| *name != "Content-Type");
            }
            if !next.same_origin(&url) {
                headers.retain(|(name, _)| *name != "Authorization");
            }
            url = next;
        }
        let message = "TooManyRedirects: The response redirected too many times. For more information, pass `verbose: true` in the second argument to fetch()";
        Err(Fault::Fetch { kind: FaultKind::Dropped, code: "TooManyRedirects", message: message.to_string(), url: asked })
    }

    fn send(&self, method: &str, url: &str, headers: &[(&str, &str)], body: Option<&[u8]>) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
        *self.watch.seen() = Default::default();
        let mut request = ureq::http::Request::builder().method(method).uri(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        match body {
            Some(body) => self.agent.run(request.body(body)?),
            None => self.agent.run(request.body(())?),
        }
    }

    /// `fetch` threw: the connection ended before the last line of the
    /// answer's head, or that head is not HTTP.
    fn fault(&self, error: &ureq::Error, asked: &str) -> Fault {
        let sent = self.watch.seen().sent;
        match error {
            ureq::Error::Io(error) if sent && is_closed(error) => Fault::closed(FaultKind::Dropped, asked),
            ureq::Error::Protocol(why) if sent && why.to_string().starts_with("http parse fail") => Fault::plain(FaultKind::Dropped, "Malformed_HTTP_Response", asked),
            error if is_silence(error) => Fault::Silent,
            _ => Fault::Other(error.to_string()),
        }
    }
}

/// The body did not arrive as the head announced it.
#[cfg(feature = "net")]
fn body_fault(error: &ureq::Error, answered: &str) -> Fault {
    match error {
        ureq::Error::Io(error) if is_closed(error) => Fault::closed(FaultKind::Cut, answered),
        ureq::Error::Protocol(_) => Fault::plain(FaultKind::Garbled, "InvalidHTTPResponse", answered),
        error if is_silence(error) => Fault::Silent,
        _ => Fault::Other(error.to_string()),
    }
}

#[cfg(feature = "net")]
fn is_silence(error: &ureq::Error) -> bool {
    matches!(error, ureq::Error::Timeout(ureq::Timeout::PerRead | ureq::Timeout::PerWrite))
}

#[cfg(feature = "net")]
fn is_closed(error: &std::io::Error) -> bool {
    use std::io::ErrorKind::*;
    matches!(error.kind(), UnexpectedEof | ConnectionReset | ConnectionAborted | BrokenPipe)
}

/// `retry_delay`, for where there is no way back: a `Retry-After` in the
/// form HTTP gives a date is waited for, and any other it cannot read counts
/// as none.
#[cfg(feature = "net")]
fn change_delay(attempt: u32, retry_after: &[String]) -> Duration {
    let seconds_until = |value: &str| {
        let when = crate::clock::http_date_ms(json::js_trim(value))?;
        Some(Duration::from_millis((when - crate::clock::now_ms()?).max(0.0) as u64))
    };
    retry_delay(attempt, retry_after)
        .or_else(|| retry_after.first().and_then(|value| seconds_until(value)))
        .or_else(|| retry_delay(attempt, &[]))
        .unwrap_or_default()
}

/// `computeRetryDelayMs(attempt, { retryAfterHeader })`: the seconds the
/// service asked for, or half a second doubled with each attempt plus up to
/// a quarter of that at random. `None` for a `Retry-After` in a form only
/// JavaScript reads the same way (a date, several headers).
fn retry_delay(attempt: u32, retry_after: &[String]) -> Option<Duration> {
    match retry_after {
        [] => {}
        [value] => {
            let value = json::js_trim(value);
            if !value.is_empty() {
                // `/^\d+$/`, and few enough digits for a timer.
                if value.len() > 6 || !value.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                return Some(Duration::from_secs(value.parse().ok()?));
            }
        }
        _ => return None,
    }
    let backoff = (500u64 << (attempt - 1)).min(10_000);
    let jitter_range = (backoff + 2) / 4; // Math.round(backoff * 0.25)
    // `Math.floor(Math.random() * (jitterRange + 1))`
    let random = std::hash::BuildHasher::hash_one(&std::collections::hash_map::RandomState::new(), attempt);
    Some(Duration::from_millis(backoff + random % (jitter_range + 1)))
}

/// Larger answers than this are left to the JavaScript.
#[cfg(feature = "net")]
const MAX_BODY: u64 = 256 * 1024 * 1024;

/// An HTTP client that does what `fetch` does for the plain case and nothing
/// of its own: no proxy from the environment (a machine with proxy variables
/// is handed back before this), no redirects followed (a redirect is handed
/// back), no status turned into an error.
#[cfg(feature = "net")]
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .user_agent(concat!("qqdocs/", env!("CARGO_PKG_VERSION")))
        // bun gives up on a silent server after five minutes.
        .timeout_global(Some(std::time::Duration::from_secs(300)))
        .build()
        .new_agent()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server that says nothing, before its answer or in the middle of it.
    #[cfg(feature = "net")]
    #[test]
    fn a_silent_server() {
        use std::io::{Read, Write};
        for head in ["", "HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\n{"] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = Address::parse(&format!("http://{}/", listener.local_addr().unwrap()), None).unwrap();
            let server = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream.write_all(head.as_bytes()).unwrap();
                // Until the client gives up.
                let _ = stream.read_to_end(&mut Vec::new());
            });
            let client = Client::new(Duration::from_millis(300));
            let fault = match client.fetch("POST", &url, &[], b"{}") {
                Err(fault) => fault,
                Ok((mut response, _)) => body_fault(&response.body_mut().read_to_vec().unwrap_err(), ""),
            };
            assert_eq!(fault, Fault::Silent, "{head:?}");
            drop(client);
            server.join().unwrap();
        }
    }

    #[test]
    fn retry_delays() {
        let header = |text: &str| vec![text.to_string()];
        assert_eq!(retry_delay(1, &header("0")), Some(Duration::ZERO));
        assert_eq!(retry_delay(3, &header(" 7 ")), Some(Duration::from_secs(7)));
        assert_eq!(retry_delay(1, &header("999999")), Some(Duration::from_secs(999_999)));
        // A date, a fraction, a sign, too many digits, two headers: JavaScript's to read.
        for odd in ["Wed, 21 Oct 2026 07:28:00 GMT", "1.5", "-1", "+1", "1000000", "1 2"] {
            assert_eq!(retry_delay(1, &header(odd)), None, "{odd}");
        }
        assert_eq!(retry_delay(1, &[String::from("1"), String::from("2")]), None);
        // No header, or an empty one: the back-off.
        for (attempt, base) in [(1, 500), (2, 1000), (3, 2000)] {
            for retry_after in [vec![], header(""), header("  ")] {
                let delay = retry_delay(attempt, &retry_after).unwrap().as_millis() as u64;
                assert!((base..=base + base / 4).contains(&delay), "{attempt}: {delay}");
            }
        }
    }
}
