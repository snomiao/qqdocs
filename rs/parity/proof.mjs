#!/usr/bin/env node
// The proof that the binary behaves like the TypeScript, as the pipeline's
// parity job runs it on linux-x64, darwin-arm64 and win32-x64, and as it runs
// by hand from a checkout (after `bun install` and a release build):
//
//   node rs/parity/proof.mjs <the binary> <rustify's templates/parity/parity.mjs>
//
// 1. rs/parity.json is what rs/parity.gen.mjs writes.
// 2. Every bun the cases start loads the stand-in's seam
//    (rs/parity/with-mock.mjs --check), so that no case can reach the service.
// 3. The cases, TypeScript against the binary. What the binary hands back
//    reaches bin/qqdocs.ts of this checkout. Then the cases on a terminal
//    (rs/parity-tty.json), on Linux and macOS: they take python3.
// 4. Which cases the binary answered itself (--handback): exactly those the
//    cases do not mark "handback" for this system.
// 5. The crate's own tests (cargo test), which compare the zone data of the
//    binary with bun's for every zone, and what it takes of project files
//    with what bun reports. And, on Linux and macOS, rs/src/spoken_table.rs
//    is what rs/spoken.gen.mjs records of the TypeScript on this machine: the
//    help pages, and how each command that changes something reports each
//    failure.
//
// 3 and 4 run in parts, every part at once and beside 5: QQDOCS_PARITY_PARTS
// parts each (3 on Windows, where a case takes longest, 2 elsewhere), case 1,
// 1 + n, 1 + 2n, … in part 1 and so on. Each run has a temp directory of its
// own, and its output is printed whole when everything has ended. A node
// script and not a shell script: a checkout on Windows may give a shell
// script CR LF line ends, which bash does not read.
//
// 6. On CI only, on Linux and macOS, with QQDOCS_PARITY_SYSTEM_ZONES set to
//    zone names: after all that, the machine is put into each of those zones
//    in turn (sudo ln -sf …/zoneinfo/<zone> /etc/localtime), and the cases
//    that leave TZ out run in it, 3 and 4 again. The machine's zone is put
//    back at the end. Never on a machine of one's own: it changes the zone
//    of the whole machine for a while.

import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const [binaryArg, runnerArg] = process.argv.slice(2);
if (!binaryArg || !runnerArg) {
  console.error("usage: node rs/parity/proof.mjs <the binary> <rustify's templates/parity/parity.mjs>");
  process.exit(2);
}
const binary = path.resolve(binaryArg);
const runner = path.resolve(runnerArg);
const isWindows = process.platform === "win32";
const parts = Number(process.env.QQDOCS_PARITY_PARTS || (isWindows ? 3 : 2));
if (!Number.isInteger(parts) || parts < 1) {
  console.error(`QQDOCS_PARITY_PARTS must be a whole number above 0, not ${JSON.stringify(process.env.QQDOCS_PARITY_PARTS)}`);
  process.exit(2);
}
process.chdir(repo);

for (const step of [["rs/parity.gen.mjs", "--check"], ["rs/parity/with-mock.mjs", "--check"]]) {
  const { status } = spawnSync(process.execPath, step, { stdio: "inherit" });
  if (status !== 0) process.exit(1);
}

const work = fs.mkdtempSync(path.join(os.tmpdir(), "qqdocs-proof-"));

// In 3 the binary is given this checkout as its package. Something above the
// checkout that the binary leaves to bun (a tsconfig.json that sets what bun
// reads, an .env.local) makes it hand back every case, and 3 would compare
// the TypeScript with itself. (Windows hands back in any case.)
if (!isWindows) {
  const home = fs.mkdtempSync(path.join(work, "home-"));
  const probe = spawnSync(binary, ["usage"], {
    cwd: home,
    encoding: "utf8",
    env: { ...process.env, HOME: home, TZ: "UTC", QQDOCS_PACKAGE_ROOT: repo, RUSTIFY_HANDBACK_TRACE: "1" },
  });
  if (!String(probe.stdout).startsWith("API usage") || String(probe.stderr).includes("handed back")) {
    console.error(`the binary does not answer \`qqdocs usage\` with ${repo} as its package, so the comparison would be the TypeScript's with itself; is there a tsconfig.json, jsconfig.json or .env.local above the checkout?`);
    fs.rmSync(work, { recursive: true, force: true });
    process.exit(1);
  }
}
const spec = JSON.parse(fs.readFileSync("rs/parity.json", "utf8"));
// A terminal takes python3's pty module, which Windows does not have.
const ttySpec = isWindows ? null : JSON.parse(fs.readFileSync("rs/parity-tty.json", "utf8"));
// A word for the runner's --ts and --rs, which it splits at spaces.
const word = (text) => (/\s/.test(text) ? `"${text}"` : text);
const withMock = `node rs/parity/with-mock.mjs ${word(binary)}`;

/**
 * Starts one run; resolves to its name, exit code and output file when it has
 * ended. `id` names its files: no blanks, as the cases' lines do not quote
 * the directories they are given.
 */
function start(id, name, command, args) {
  const tmp = path.join(work, `${id}.tmp`);
  fs.mkdirSync(tmp);
  const log = path.join(work, `${id}.log`);
  const out = fs.openSync(log, "w");
  const env = { ...process.env, TMPDIR: tmp, ...(isWindows ? { TEMP: tmp, TMP: tmp } : {}) };
  const child = spawn(command, args, { stdio: ["ignore", out, out], env, windowsHide: true });
  fs.closeSync(out);
  return new Promise((resolve) => {
    child.on("error", (error) => {
      fs.appendFileSync(log, `could not start ${command}: ${error.message}\n`);
      resolve({ name, code: 127, log });
    });
    child.on("exit", (code, signal) => resolve({ name, code: code ?? `signal ${signal}`, log }));
  });
}

/** The two runs of 3 and 4 for these cases. */
function both(id, what, cases) {
  const file = path.join(work, `${id}.json`);
  fs.writeFileSync(file, JSON.stringify(cases));
  return [
    start(`compare-${id}`, `${what}, TypeScript against the binary`, process.execPath, [
      runner, "--cases", file,
      "--ts", "node rs/parity/with-mock.mjs bun bin/qqdocs.ts",
      "--rs", `env ${word(`QQDOCS_PACKAGE_ROOT=${repo}`)} ${withMock}`,
    ]),
    start(`handback-${id}`, `${what}, who answers each`, process.execPath, [runner, "--cases", file, "--rs", withMock, "--handback", "QQDOCS_PACKAGE_ROOT=bin/qqdocs.ts"]),
  ];
}

const runs = [];
for (const [id, what, source] of [["part", "the cases", spec], ["tty", "the cases on a terminal", ttySpec]]) {
  if (!source) continue;
  for (let part = 0; part < parts; part++) {
    runs.push(...both(`${id}-${part + 1}`, `${what}, part ${part + 1} of ${parts}`, { ...source, cases: source.cases.filter((_, index) => index % parts === part) }));
  }
}
if (!isWindows) runs.push(start("spoken", "what the binary says in the TypeScript's words (rs/spoken.gen.mjs --check)", process.execPath, ["rs/spoken.gen.mjs", "--check"]));
runs.push(start("cargo-test", "cargo test", "cargo", ["test", "--release", "--manifest-path", path.join("rs", "Cargo.toml")]));

const ended = await Promise.all(runs);

// 6: the machine's own zone.
// (Windows has no /etc/localtime, and there the binary hands the zone back.)
const systemZones = isWindows ? [] : (process.env.QQDOCS_PARITY_SYSTEM_ZONES || "").split(/\s+/).filter(Boolean);
if (systemZones.length && process.env.GITHUB_ACTIONS !== "true") {
  console.error("QQDOCS_PARITY_SYSTEM_ZONES is for CI only: it changes the zone of the whole machine");
  process.exit(2);
}
if (systemZones.length) {
  const localtime = "/etc/localtime";
  const before = fs.readlinkSync(localtime);
  const sudo = (...args) => spawnSync("sudo", args, { stdio: "inherit" }).status === 0;
  const unset = { ...spec, cases: spec.cases.filter((c) => !("TZ" in c.env)) };
  try {
    for (const zone of systemZones) {
      if (!/^[A-Za-z0-9_+-]+(\/[A-Za-z0-9_+-]+)*$/.test(zone) || !fs.existsSync(`/usr/share/zoneinfo/${zone}`) || !sudo("ln", "-sf", `/usr/share/zoneinfo/${zone}`, localtime)) {
        ended.push({ name: `the machine in ${zone}`, code: "no such zone, or it could not be set", log: null });
        continue;
      }
      const id = `zone-${zone.replace(/\//g, "-")}`;
      ended.push(...(await Promise.all(both(id, `the cases without TZ, the machine in ${zone} (${fs.realpathSync(localtime)})`, unset))));
    }
  } finally {
    sudo("ln", "-sf", before, localtime);
  }
}
const grouped = process.env.GITHUB_ACTIONS === "true";
for (const { name, code, log } of ended) {
  console.log(grouped ? `::group::${name}: exit ${code}` : `── ${name}: exit ${code}`);
  if (log) process.stdout.write(fs.readFileSync(log));
  if (grouped) console.log("::endgroup::");
}
fs.rmSync(work, { recursive: true, force: true, maxRetries: 3 });
const failed = ended.filter((run) => run.code !== 0);
for (const { name, code } of ended) console.log(`${code === 0 ? "passed" : "FAILED"}  ${name}${code === 0 ? "" : ` (exit ${code})`}`);
console.log(failed.length ? `proof: ${failed.length} of ${ended.length} runs failed` : `proof: all ${ended.length} runs passed on ${process.platform}`);
// Not process.exit(): on macOS and Windows a pipe is written asynchronously,
// and the logs above must arrive whole.
process.exitCode = failed.length ? 1 : 0;
