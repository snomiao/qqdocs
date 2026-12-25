#!/usr/bin/env node
// Runs one command against a stand-in for the Tencent Docs MCP endpoint.
//
//   node rs/parity/with-mock.mjs <command> [args...]
//
// qqdocs talks to one address, https://docs.qq.com/openapi/mcp. This starts a
// server on 127.0.0.1 that answers in its place, runs the command with
// QQDOCS_PARITY_MCP_URL naming that server, and afterwards writes down every
// request the server received ($TMPDIR/mcp.log), so that a parity case can
// compare what each implementation asked for and not only what it printed.
//
// The Rust binary reads QQDOCS_PARITY_MCP_URL itself (loopback addresses
// only). The TypeScript knows no such variable, so rs/parity/bin is put first
// on PATH: its `bun` starts the real bun with rs/parity/seam.ts preloaded,
// which redirects the one address and refuses every other. That covers the
// TypeScript side of a case and the JavaScript a binary hands back to alike.
// Nothing here can reach the real service.
//
// On Windows that `bun` is a shell script, which neither node nor the binary
// starts: both look for bun.exe. There the seam goes in through BUN_OPTIONS,
// which bun reads from the environment (after the case's own BUN_OPTIONS, if
// it has one). The binary hands back whenever a BUN_ variable is set, so the
// variable is left out where no real program can run: in the --handback
// check, whose package root holds the parity runner's stand-in entry (one
// console.log line), as long as the command is not bun itself.
//
//   node rs/parity/with-mock.mjs --check
//
// fails unless a bun started the way the cases start it loads the seam. The
// parity command runs it first, on every platform.
//
// What the server answers comes from QQDOCS_PARITY_MOCK, a JSON object:
//
//   { "rules": [ { "tool": "get_content",            // tools/call of this tool
//                  "where": { "file_id": "abc" },    // optional: arguments to match
//                  "replies": [ <reply>, ... ] },    // used in turn; the last one repeats
//                { "method": "tools/list", "replies": [ ... ] },
//                { "path": "/other", "replies": [ ... ] },     // whatever is asked for there
//                { "method": "PUT", "replies": [ ... ] } ],    // an upload
//     "batches": [1, 2] }                            // optional, see below
//
// A reply is one of
//   { "structured": <value> }   result.structuredContent
//   { "text": "<string>" }      result.content[0].text
//   { "result": <value> }       the JSON-RPC result as given
//   { "error": <value> }        a JSON-RPC error
//   { "status": 503, "body": "...", "headers": {...} }   any HTTP response
//                               ("reason" for other words after the status;
//                               a "content-length" above the body's: the
//                               connection ends in the middle of the answer)
//   { "raw": "<string>" }       these bytes, HTTP or not, and the connection
//                               is closed
//   { "silent": true }          no answer, and the connection stays open
//   { "drop": true }            the connection is closed without an answer
//                               (the socket itself: under bun, res.destroy()
//                               of a request that was held can send a 200)
// A request no rule matches gets a JSON-RPC error saying so. In a reply, the
// string "@now-90000" stands for the number of milliseconds since 1970 as of
// 90 seconds before the reply is sent ("@now-90000@text" for the same as a
// string of digits), for answers that are shown relative to the present, and
// "@uploads/…" for an address on a second server of this script, for the
// upload `import` makes. (Tencent has uploads at another host too. On one and
// the same, bun would send the file over the connection it has open, and
// sends a PUT a second time, unasked, when that turns out closed.)
//
// "@self/…" is an address on the first server, for redirects.
//
// "batches" is for calls the TypeScript makes at the same time
// (Promise.all): [1, 2] says the first request comes alone and the next two
// together. The server holds a batch until all of it has arrived and logs it
// in a fixed order, marked "N at once"; an implementation that sends those
// one after the other waits out the hold and is logged differently.

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const isWindows = process.platform === "win32";
const SEAM_MARK = 'Symbol.for("qqdocs-parity-seam")';
const checking = process.argv[2] === "--check";
const [program, ...programArgs] = checking ? ["bun", "-e", `process.exit(globalThis[${SEAM_MARK}] === true ? 0 : 3)`] : process.argv.slice(2);
if (!program) {
  console.error("usage: with-mock.mjs <command> [args...] | --check");
  process.exit(2);
}

/** True where the JavaScript this command could reach is only the runner's stand-in. */
function onlyTheStandIn() {
  if (/^bun(\.exe)?$/i.test(path.basename(program))) return false;
  const root = process.env.QQDOCS_PACKAGE_ROOT;
  if (!root) return false;
  try {
    return /^console\.log\("[^"\\]*"\);\n$/.test(fs.readFileSync(path.join(root, "bin", "qqdocs.ts"), "utf8"));
  } catch {
    return false;
  }
}

/**
 * In the --handback check the package is the runner's stand-in, which holds
 * nothing but the entry. The binary looks at two more things of its package
 * before it changes anything or speaks for yargs (rs/src/spoken.rs): that
 * src/index.ts is the one it knows, and which yargs is installed. They are
 * put there, so that the check shows who answers with the real package.
 */
function furnishTheStandIn() {
  const root = process.env.QQDOCS_PACKAGE_ROOT;
  const repo = path.resolve(here, "..", "..");
  for (const file of ["src/index.ts", "node_modules/yargs/package.json", "package.json"]) {
    const target = path.join(root, file);
    if (file === "package.json" ? /"version"/.test(fs.readFileSync(target, "utf8")) : fs.existsSync(target)) continue;
    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.copyFileSync(path.join(repo, file), target);
  }
}

/** What the program's bun needs to load the seam, beyond rs/parity/bin on PATH. */
function seamVariables() {
  if (!isWindows || onlyTheStandIn()) return {};
  const key = Object.keys(process.env).find((name) => name.toUpperCase() === "BUN_OPTIONS") ?? "BUN_OPTIONS";
  const seam = path.join(here, "seam.ts").replace(/\\/g, "/");
  const own = process.env[key];
  return { [key]: `--preload ${seam}${own ? ` ${own}` : ""}` };
}

const scenario = JSON.parse(process.env.QQDOCS_PARITY_MOCK || "{}");
const rules = (scenario.rules || []).map((rule) => ({ ...rule, used: 0 }));
const batches = [...(scenario.batches || [])];
const logFile = process.env.QQDOCS_PARITY_LOG || path.join(process.env.TMPDIR || os.tmpdir(), "mcp.log");
/** How long a batch waits for its missing requests. */
const HOLD_MS = 1500;

const lines = [];
let pending = [];
let want = batches.shift() ?? 1;
let timer = null;
let sequence = 0;

function matches(rule, call, req) {
  if (rule.path !== undefined) return rule.path === req.url;
  if (rule.method === "PUT" || req.method === "PUT") return rule.method === req.method;
  if ((rule.method || "tools/call") !== call?.method) return false;
  if (rule.tool !== undefined && rule.tool !== call?.params?.name) return false;
  const args = call?.params?.arguments || {};
  return Object.entries(rule.where || {}).every(([key, value]) => JSON.stringify(args[key]) === JSON.stringify(value));
}

/** Replaces the "@now±N" strings of a reply by times relative to now. */
function timed(value) {
  if (typeof value === "string") {
    if (value.includes("@uploads/")) return value.replace("@uploads", `http://127.0.0.1:${uploads.address().port}`);
    if (value.includes("@self/")) return value.replace("@self", `http://127.0.0.1:${server.address().port}`);
    const stamp = /^@now([+-]\d+)(@text)?$/.exec(value);
    if (!stamp) return value;
    const ms = Date.now() + Number(stamp[1]);
    return stamp[2] ? String(ms) : ms;
  }
  if (Array.isArray(value)) return value.map(timed);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, timed(v)]));
  return value;
}

function answer(entry) {
  let call = null;
  try {
    call = JSON.parse(entry.body);
  } catch {
    // not JSON: no rule matches
  }
  const rule = rules.find((r) => matches(r, call, entry.req));
  const replies = rule?.replies || [];
  const reply = replies.length
    ? replies[Math.min(rule.used++, replies.length - 1)]
    : { error: { code: -32601, message: `parity mock: no rule for ${call?.method} ${call?.params?.name ?? ""}`.trim() } };
  const { req, res } = entry;
  if (reply.drop) return req.socket.destroy();
  if (reply.silent) return;
  if (reply.raw !== undefined) return req.socket.end(reply.raw);
  if (reply.status !== undefined) {
    const headers = timed(reply.headers || {});
    // "reason": the words after the status, where they are not the usual ones.
    if (reply.reason !== undefined) res.writeHead(reply.status, reply.reason, headers);
    else res.writeHead(reply.status, headers);
    // A body shorter than its Content-Length: the connection ends in the
    // middle of the answer. Not at once: bun's report of it names the
    // functions that waited for the body, and those are others when the
    // connection is gone before anything waits. Which of the two happens is
    // a race then, and across a network the body is waited for.
    const promised = Number(reply.headers?.["content-length"] ?? 0);
    if (promised > Buffer.byteLength(reply.body ?? "")) return res.write(reply.body, () => setTimeout(() => req.socket.end(), 500));
    return res.end(reply.body ?? "");
  }
  const payload = { jsonrpc: "2.0", id: 1 };
  if (reply.error !== undefined) payload.error = reply.error;
  else if (reply.result !== undefined) payload.result = timed(reply.result);
  else if (reply.text !== undefined) payload.result = { content: [{ type: "text", text: reply.text }] };
  else if (reply.structured !== undefined) payload.result = { structuredContent: timed(reply.structured) };
  res.writeHead(200, { "content-type": "application/json" });
  res.end(JSON.stringify(payload));
}

function release(timedOut) {
  clearTimeout(timer);
  timer = null;
  const group = pending;
  pending = [];
  sequence++;
  // Requests sent at the same time arrive in no particular order.
  group.sort((a, b) => (a.line < b.line ? -1 : a.line > b.line ? 1 : 0));
  const together = want > 1 ? `${group.length} at once${timedOut ? `, waited for ${want}` : ""}` : "alone";
  for (const entry of group) lines.push(`${sequence}\t${together}\t${entry.line}`);
  want = batches.shift() ?? 1;
  for (const entry of group) answer(entry);
}

/** The token as sent, if it is one of the cases' made-up ones. A real one is never written down. */
function shownToken(value) {
  if (value === undefined) return "(none)";
  return /fake-/.test(value) && value.length <= 64 ? value : `(not a parity token, ${value.length} characters)`;
}

const received = (req, res) => {
  const chunks = [];
  req.on("data", (chunk) => chunks.push(chunk));
  req.on("end", () => {
    const bytes = Buffer.concat(chunks);
    // A file is written down by its length, as announced, and its digest.
    const body = req.method === "PUT" ? `content-length: ${req.headers["content-length"] ?? "(none)"}, sha256: ${createHash("sha256").update(bytes).digest("hex")}` : bytes.toString("utf8");
    const line = [
      `${req.method} ${req.url}`,
      `content-type: ${req.headers["content-type"] ?? "(none)"}`,
      `authorization: ${shownToken(req.headers.authorization)}`,
      body,
    ].join("\t");
    pending.push({ req, res, body, line });
    if (pending.length >= want) release(false);
    else if (!timer) timer = setTimeout(() => release(true), HOLD_MS);
  });
};
const server = http.createServer(received);
const uploads = http.createServer(received);

if (!checking && onlyTheStandIn()) furnishTheStandIn();

uploads.listen(0, "127.0.0.1", () => server.listen(0, "127.0.0.1", start));

function start() {
  const { port } = server.address();
  // Path and PATH are one variable on Windows: keep the name it has.
  const pathKey = Object.keys(process.env).find((name) => name.toUpperCase() === "PATH") ?? "PATH";
  const child = spawn(program, programArgs, {
    stdio: "inherit",
    env: {
      ...process.env,
      [pathKey]: `${path.join(here, "bin")}${path.delimiter}${process.env[pathKey] ?? ""}`,
      ...seamVariables(),
      QQDOCS_PARITY_MCP_URL: `http://127.0.0.1:${port}/openapi/mcp`,
    },
  });
  const finish = (code) => {
    if (checking) {
      console.error(code === 0 ? "with-mock: bun loads the seam" : `with-mock: bun does not load the seam (exit code ${code}); the cases would reach the real service`);
      process.exit(code === 0 ? 0 : 1);
    }
    fs.writeFileSync(logFile, lines.length ? `${lines.join("\n")}\n` : "(no requests)\n");
    process.exit(code);
  };
  child.on("error", (error) => {
    console.error(`with-mock: could not run ${program}: ${error.message}`);
    finish(127);
  });
  child.on("exit", (code, signal) => finish(code ?? 128 + (os.constants.signals[signal] ?? 0)));
}
