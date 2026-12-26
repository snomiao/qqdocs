#!/usr/bin/env node
// Writes rs/src/spoken_table.rs: what yargs and bun say when the TypeScript
// prints a help page, answers a mistake on the command line, or reports a
// failed call.
//
//   node rs/spoken.gen.mjs           # rewrite rs/src/spoken_table.rs
//   node rs/spoken.gen.mjs --check   # fail if it is not what this writes
//
// Nothing here is composed by hand: every text is taken from a run of
// bin/qqdocs.ts under bun, against the stand-in of rs/parity/with-mock.mjs
// (no run reaches the real service).
//
// - The help pages: every command's, in the languages below. yargs lays them
//   out for 80 columns wherever the terminal is not narrower.
// - The failures: the TypeScript has no error handler, so yargs prints the
//   command's help and then the error as bun shows it: six lines of
//   src/index.ts, the message, and the calls that led there. For every
//   command that writes, each of its calls is made to fail in each of the
//   ways below. A message that comes from the service is not kept (the
//   binary fills in its own); the source lines are kept in both spellings,
//   plain and coloured.
//
// The table is only right for the src/index.ts it was taken from. The binary
// holds that file and compares it with the installed one before it writes
// anything (src/spoken.rs), and `--check` in the parity job fails when either
// the TypeScript or what bun or yargs prints has changed.

import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.dirname(HERE);
const OUT = path.join(HERE, "src", "spoken_table.rs");
const work = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), "qqdocs-spoken-")));
const YARGS = path.join(REPO, "node_modules", "yargs");

/** The languages of the table: yargs's own names. */
const LOCALES = ["en", "zh_CN", "zh_TW", "ja", "ko"];

let runs = 0;
/** Runs the TypeScript; resolves to its exit code and what it printed. */
function run(args, { env = {}, mock = {}, files = {} } = {}) {
  const dir = path.join(work, String(++runs));
  for (const sub of ["home/.qqdocs", "tmp", "cwd"]) fs.mkdirSync(path.join(dir, sub), { recursive: true });
  for (const [name, content] of Object.entries(files)) fs.writeFileSync(path.join(dir, "cwd", name), content);
  const clean = Object.fromEntries(
    Object.entries(process.env).filter(([name]) => !/^(LC_.*|LANG|LANGUAGE|SHELL|ZSH_NAME|NO_COLOR|FORCE_COLOR|YARGS_.*|QQDOCS_.*|TENCENT_.*|NODE_.*|BUN_(?!INSTALL).*)$/i.test(name)),
  );
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, [path.join(HERE, "parity", "with-mock.mjs"), "bun", path.join(REPO, "bin", "qqdocs.ts"), ...args], {
      cwd: path.join(dir, "cwd"),
      stdio: ["ignore", "pipe", "pipe"],
      env: { ...clean, LC_ALL: "en_US.UTF-8", TZ: "UTC", HOME: path.join(dir, "home"), TMPDIR: path.join(dir, "tmp"), TENCENT_DOCS_TOKEN: "fake-token", QQDOCS_PARITY_MOCK: JSON.stringify(mock), ...env },
    });
    const out = { stdout: [], stderr: [] };
    child.stdout.on("data", (chunk) => out.stdout.push(chunk));
    child.stderr.on("data", (chunk) => out.stderr.push(chunk));
    child.on("error", reject);
    child.on("close", (code) => resolve({ code, stdout: Buffer.concat(out.stdout).toString("utf8"), stderr: Buffer.concat(out.stderr).toString("utf8") }));
  });
}

/** `work` on each item, a few at a time, in order. */
async function each(items, job) {
  const results = new Array(items.length);
  let next = 0;
  const lanes = Number(process.env.QQDOCS_SPOKEN_LANES || 3);
  await Promise.all(Array.from({ length: lanes }, async () => {
    while (next < items.length) {
      const at = next++;
      results[at] = await job(items[at]);
    }
  }));
  return results;
}

function must(condition, what) {
  if (!condition) throw new Error(what);
}

// ── help ─────────────────────────────────────────────────────────────────────

/**
 * Every page, by the words that ask for it. The first spelling of an alias
 * names the page. Not `sync`: it has no builder, and with --help yargs prints
 * its page and runs the command all the same.
 */
const PAGES = [
  "", "tools", "raw", "ls", "search", "read", "rename", "open", "cp", "delete", "info", "import", "perm", "perm get", "perm set", "space", "space list",
  "space create", "space ls", "space mkdir", "space mkdoc", "space link", "space rm", "space move", "canvas", "canvas read", "canvas find", "canvas edit",
  "flowchart", "usage", "usage calibrate", "create", "upgrade",
];
const helps = new Map();
await each(LOCALES.flatMap((locale) => PAGES.map((page) => ({ locale, page }))), async ({ locale, page }) => {
  const words = page ? page.split(" ") : [];
  const { code, stdout, stderr } = await run([...words, "--help"], { env: { LC_ALL: `${locale}.UTF-8` } });
  must(code === 0 && stderr === "" && stdout.endsWith("\n"), `--help of "${page}" in ${locale}: exit ${code}, ${stderr}`);
  helps.set(`${locale} ${page}`, stdout.slice(0, -1));
});

/** The two mistakes the binary answers, from yargs's own files. */
const phrases = LOCALES.map((locale) => {
  const words = JSON.parse(fs.readFileSync(path.join(YARGS, "locales", `${locale}.json`), "utf8"));
  const pair = (key, one, other) => [words[key]?.one ?? one, words[key]?.other ?? other];
  return {
    locale,
    tooFew: pair("Not enough non-option arguments: got %s, need at least %s", "Not enough non-option arguments: got %s, need at least %s", "Not enough non-option arguments: got %s, need at least %s"),
    unknown: pair("Unknown argument: %s", "Unknown argument: %s", "Unknown arguments: %s"),
  };
});
const yargsLocales = fs.readdirSync(path.join(YARGS, "locales")).filter((name) => name.endsWith(".json")).map((name) => name.slice(0, -5)).sort();

const completions = await each([["sh", "/bin/bash"], ["zsh", "/bin/zsh"], ["fish", "/usr/bin/fish"]], async ([shell, SHELL]) => {
  const { code, stdout } = await run(["completion"], { env: { SHELL } });
  must(code === 0, `completion for ${shell}: exit ${code}`);
  return [shell, stdout];
});

// ── failures ─────────────────────────────────────────────────────────────────

const ID = "dFzLAbBjFuBr";
const ok = (structured) => ({ structured });
const doc = { file_id: "newdoc000001", title: "New", url: "https://docs.qq.com/doc/New" };
const info = { tool: "manage.query_file_info", good: ok({ title: "Plan", url: "https://docs.qq.com/doc/x" }) };
const content = { tool: "get_content", good: ok({ content: "text" }) };
const setPolicy = { tool: "manage.set_privilege", good: ok({ policy: 2 }) };
const move = { tool: "manage.move_file_to_space", good: ok({}) };
const rename = { tool: "manage.rename_file_title", good: ok({ title: "x" }) };
const node = { tool: "create_space_node", good: ok({ node_info: { node_id: "n", title: "t" } }) };
const upload = { put: true, good: { status: 200, body: "" } };
const importing = [
  { tool: "manage.pre_import", good: ok({ upload_url: "@uploads/upload", file_key: "k", task_id: "t" }) },
  upload,
  { tool: "manage.async_import", good: ok({ task_id: "t" }) },
  { tool: "manage.import_progress", good: ok({ progress: 100, file_id: "imported0001", file_name: "a.txt", file_url: "https://docs.qq.com/doc/I" }) },
  rename,
  move,
];
/**
 * The commands that write: the page yargs shows, a command line, and the
 * calls whose failure ends the command. `before` are calls that only read.
 */
const COMMANDS = [
  { id: "raw", page: "raw", args: ["raw", "some.tool"], calls: [{ tool: "some.tool", good: ok({}) }] },
  { id: "rename", page: "rename", args: ["rename", ID, "x"], calls: [rename] },
  { id: "cp", page: "cp", args: ["cp", ID, "--title", "x"], calls: [{ tool: "manage.copy_file", good: ok({ id: "copy00000001", title: "c", url: "u" }) }, rename] },
  { id: "delete", page: "delete", args: ["delete", ID, "--confirm", "1142"], before: [info, content], calls: [{ tool: "manage.delete_file", good: ok({}) }] },
  { id: "import-canvas", page: "import", args: ["import", "a.md", "--space", "s"], files: { "a.md": "# a\n" }, calls: [{ tool: "create_smartcanvas_by_mdx", good: ok(doc) }, move] },
  { id: "import", page: "import", args: ["import", "a.txt", "--space", "s", "--title", "x"], files: { "a.txt": "a\n" }, calls: importing },
  { id: "perm-set", page: "perm set", args: ["perm", "set", ID, "link-read"], calls: [setPolicy] },
  { id: "space-create", page: "space create", args: ["space", "create", "t"], calls: [{ tool: "create_space", good: ok({}) }] },
  { id: "space-mkdir", page: "space mkdir", args: ["space", "mkdir", "s", "t"], calls: [node] },
  { id: "space-mkdoc", page: "space mkdoc", args: ["space", "mkdoc", "s", "t"], calls: [node] },
  { id: "space-link", page: "space link", args: ["space", "link", "s", "t", "https://example.com"], calls: [node] },
  { id: "space-rm", page: "space rm", args: ["space", "rm", "s", "n"], calls: [{ tool: "delete_space_node", good: ok({}) }] },
  { id: "space-move", page: "space move", args: ["space", "move", ID, "s"], calls: [move] },
  { id: "canvas-edit", page: "canvas edit", args: ["canvas", "edit", ID, "append", "--content", "c"], calls: [{ tool: "smartcanvas.edit", good: ok({}) }] },
  { id: "flowchart", page: "flowchart", args: ["flowchart", "t", "-m", "graph TD", "--perm", "link-read"], calls: [{ tool: "create_flowchart_by_mermaid", good: ok(doc) }, setPolicy] },
  { id: "create", page: "create", args: ["create", "t"], calls: [{ tool: "manage.create_file", good: ok(doc) }] },
  { id: "create-canvas", page: "create", args: ["create", "t", "--content", "c"], calls: [{ tool: "create_smartcanvas_by_mdx", good: ok(doc) }] },
];

const MARK = "What-The-Service-Said";
/** The ways a call fails, and what the message is when it is the service's. */
const FAULTS = [
  { id: "Http", reply: { status: 403, body: MARK }, message: `MCP HTTP 403 Forbidden: ${MARK}` },
  { id: "Shape", reply: { status: 200, body: MARK }, message: `Invalid MCP response JSON: ${MARK}` },
  { id: "Rpc", reply: { error: { message: MARK } }, message: `MCP error: ${MARK}` },
  { id: "NoResult", reply: {} },
  { id: "NullResult", reply: { result: null } },
  { id: "Text", reply: { text: MARK }, message: (tool) => `MCP tool "${tool}" returned non-JSON content: JSON Parse error: Unexpected identifier "What": ${MARK}` },
  { id: "NotText", reply: { result: { content: [{ type: "text", text: {} }] } } },
  { id: "Dropped", reply: { drop: true } },
  { id: "Cut", reply: { status: 200, headers: { "content-length": "100" }, body: "{" } },
  { id: "Garbled", reply: { raw: "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n{}\r\n0\r\n\r\n" }, message: /^InvalidHTTPResponse fetching "http:/ },
  // Not the call: the answer is null, and the command reads a property of it.
  { id: "Null", reply: ok(null) },
];
const UPLOAD_FAULTS = [
  { id: "Http", reply: { status: 403, body: MARK }, message: `Import upload failed with 403 Forbidden: ${MARK}` },
  { id: "Dropped", reply: { drop: true } },
];

const ruleFor = (call, replies) => (call.put ? { method: "PUT", replies } : { tool: call.tool, replies });
const jobs = [];
for (const command of COMMANDS) {
  command.calls.forEach((call, at) => {
    for (const fault of call.put ? UPLOAD_FAULTS : FAULTS) {
      const rules = [...(command.before || []), ...command.calls].map((other) => ruleFor(other, [other === call ? fault.reply : other.good]));
      jobs.push({ command, call: at + 1, fault, tool: call.tool, rules });
    }
  });
}
{
  // Two errors that are not a call's: a --perm flowchart reads only after it
  // has created the document, and an import that takes too long.
  const flowchart = COMMANDS.find((c) => c.id === "flowchart");
  jobs.push({ command: { ...flowchart, args: ["flowchart", "t", "-m", "graph TD", "--perm", "everyone"] }, call: 0, fault: { id: "BadPolicy" }, rules: flowchart.calls.map((call) => ruleFor(call, [call.good])) });
  const slow = COMMANDS.find((c) => c.id === "import");
  jobs.push({
    command: { ...slow, args: [...slow.args, "--poll", "250", "--timeout", "250"] },
    call: 0,
    fault: { id: "TimedOut", message: "Import timed out after 250ms (last progress: 5%)." },
    rules: slow.calls.map((call) => ruleFor(call, [call.tool === "manage.import_progress" ? ok({ progress: 5 }) : call.good])),
  });
}

const excerpts = new Map();
const failures = (await each(jobs, async (job) => {
  const { command, call, fault, rules, tool } = job;
  const name = `${command.id}, call ${call}, ${fault.id}`;
  const options = { mock: { rules }, files: command.files };
  const [plain, coloured] = [await run(command.args, options), await run(command.args, { ...options, env: { FORCE_COLOR: "1" } })];
  if (fault.id === "Null" && plain.code === 0 && coloured.code === 0) return null;
  must(plain.code === 1 && coloured.code === 1, `${name}: exit ${plain.code} and ${coloured.code}\n${plain.stderr}`);
  // The empty line between the two, a console.error() without arguments,
  // goes to standard output: bun writes it there.
  must(plain.stdout.endsWith("\n") && coloured.stdout === plain.stdout, `${name}: no empty line on standard output`);
  const help = `${helps.get(`en ${command.page}`)}\n`;
  must(plain.stderr.startsWith(help), `${name}: the report does not start with the help of "${command.page}"\n${plain.stderr}`);
  const report = plain.stderr.slice(help.length);
  const parsed = /^((?:\d+ \|.*\n)+ *\^\n)(\w+): (.*)\n((?: *\w+: .*\n)*)\n?((?: +at .*\n)+)\n$/.exec(report);
  must(parsed, `${name}: a report of another form\n${JSON.stringify(report)}`);
  const [, excerpt, error, message, more, stack] = parsed;
  // On malformed chunks Bun sometimes includes Response.text itself before
  // the call in src/index.ts. Keep checking every application frame.
  const calls = fault.id === "Garbled" ? stack.replace(/^      at text \(unknown:1:1\)\n(?=      at )/, "") : stack;
  const frames = calls.trimEnd().split("\n").map((line) => {
    const frame = /^ {6}at (.+) \((.*):(\d+):(\d+)\)$/.exec(line);
    must(frame && frame[2].startsWith(`${REPO}/`), `${name}: a frame of another form\n${line}`);
    return [frame[1], frame[2].slice(REPO.length + 1), Number(frame[3]), Number(frame[4])];
  });
  const expected = typeof fault.message === "function" ? fault.message(tool) : fault.message;
  if (expected !== undefined) must(expected instanceof RegExp ? expected.test(message) : message === expected, `${name}: the message is ${message}`);
  must((more !== "") === ["Dropped", "Cut", "Garbled"].includes(fault.id), `${name}: more than a message\n${more}`);
  // The same lines in colour: up to the name of the error.
  const colouredHelp = `\x1b[0m\x1b[31m${helps.get(`en ${command.page}`)}\x1b[0m\n`;
  must(coloured.stderr.startsWith(colouredHelp), `${name}: the coloured report does not start with the help`);
  const colouredReport = coloured.stderr.slice(colouredHelp.length);
  const end = colouredReport.indexOf(`\x1b[0m\x1b[31m${error}\x1b[0m\x1b[2m:`);
  must(end > 0, `${name}: a coloured report of another form\n${JSON.stringify(colouredReport)}`);
  const pair = JSON.stringify([excerpt, colouredReport.slice(0, end)]);
  excerpts.set(pair, true);
  return { command: command.id, call, fault: fault.id, error, message: expected === undefined ? message : null, pair, frames };
})).filter(Boolean);

/**
 * bun gives up on a silent connection after five or six minutes, or after as
 * many seconds as a variable of its own says. The report names no line.
 * Before 1.5.0 it has one property more, which the binary puts back
 * (`Voice::silence`).
 */
const silent = await each([{}, { FORCE_COLOR: "1" }], async (env) => {
  const { code, stderr } = await run(["cp", ID], { mock: { rules: [{ tool: "manage.copy_file", replies: [{ silent: true }] }] }, env: { ...env, BUN_CONFIG_HTTP_IDLE_TIMEOUT: "5" } });
  const at = stderr.search(/(\x1b\[[\d;]*m)*DOMException/);
  must(code === 1 && at > 0 && stderr.includes("The operation timed out."), `silence: exit ${code}\n${stderr}`);
  return stderr.slice(at).replace(/\n[^\n]*stack\b[^\n]*""[^\n]*(?=\n)/, "");
});

fs.rmSync(work, { recursive: true, force: true });

// ── the table ────────────────────────────────────────────────────────────────

const str = (text) => `"${text.replace(/[\\"]/g, "\\$&").replace(/\n/g, "\\n").replace(/\t/g, "\\t").replace(/\x1b/g, "\\x1b")}"`;
/** Readable where it can be: several lines as they are. */
const block = (text) => (/[\r\x1b\t]|"#/.test(text) ? str(text) : `r#"${text}"#`);
const excerptList = [...excerpts.keys()].sort((a, b) => parseInt(JSON.parse(a)[0]) - parseInt(JSON.parse(b)[0]) || (a < b ? -1 : 1));
const lines = [
  "//! Written by rs/spoken.gen.mjs from runs of the TypeScript. Do not edit.",
  "",
  "use super::{Excerpt, Failure, Help, Phrases};",
  "use crate::mcp::FaultKind;",
  "",
  "/// Every language yargs has a file for; the ones in `PHRASES` are in this table.",
  `pub static YARGS_LOCALES: &[&str] = &[${yargsLocales.map(str).join(", ")}];`,
  "",
  "pub static PHRASES: &[Phrases] = &[",
  ...phrases.map((p) => `    Phrases { locale: ${str(p.locale)}, too_few: [${p.tooFew.map(str).join(", ")}], unknown: [${p.unknown.map(str).join(", ")}] },`),
  "];",
  "",
  "/// `qqdocs completion`, by the kind of shell.",
  "pub static COMPLETIONS: &[(&str, &str)] = &[",
  ...completions.map(([shell, script]) => `    (${str(shell)}, ${block(script)}),`),
  "];",
  "",
  "/// Lines of src/index.ts around an error, plain and coloured.",
  "pub static EXCERPTS: &[Excerpt] = &[",
  ...excerptList.map((pair) => {
    const [plain, coloured] = JSON.parse(pair);
    return `    Excerpt {\n        plain: ${str(plain)},\n        coloured: ${str(coloured)},\n    },`;
  }),
  "];",
  "",
  "/// What bun says when it gives up on a silent connection.",
  `pub static SILENT: Excerpt = Excerpt {\n    plain: ${str(silent[0])},\n    coloured: ${str(silent[1])},\n};`,
  "",
  "pub static FAILURES: &[Failure] = &[",
  ...failures.map(
    (f) =>
      `    Failure { command: ${str(f.command)}, call: ${f.call}, kind: FaultKind::${f.fault}, error: ${str(f.error)}, message: ${f.message === null ? "None" : `Some(${str(f.message)})`}, excerpt: ${excerptList.indexOf(f.pair)}, frames: &[${f.frames
        .map(([name, file, line, column]) => `(${str(name)}, ${str(file)}, ${line}, ${column})`)
        .join(", ")}] },`,
  ),
  "];",
  "",
  "pub static HELP: &[Help] = &[",
  ...LOCALES.flatMap((locale) => PAGES.map((page) => `    Help { locale: ${str(locale)}, page: ${str(page)}, text: ${block(helps.get(`${locale} ${page}`))} },`)),
  "];",
  "",
];
const table = lines.join("\n");
if (process.argv.includes("--check")) {
  if (!fs.existsSync(OUT) || fs.readFileSync(OUT, "utf8").replace(/\r\n/g, "\n") !== table) {
    fs.writeFileSync(path.join(os.tmpdir(), "spoken_table.rs"), table);
    console.error(`rs/src/spoken_table.rs is not what rs/spoken.gen.mjs writes (what it writes: ${path.join(os.tmpdir(), "spoken_table.rs")}). The TypeScript, bun or yargs says something else than when it was taken; run \`node rs/spoken.gen.mjs\``);
    process.exit(1);
  }
  console.log(`rs/src/spoken_table.rs is current (${helps.size} help pages, ${failures.length} failures)`);
} else {
  fs.writeFileSync(OUT, table);
  console.log(`wrote ${helps.size} help pages and ${failures.length} failures to rs/src/spoken_table.rs`);
}
