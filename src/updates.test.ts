// The update check in bin/qqdocs.ts (../updates.mjs; README "Updates"):
// `qqdocs upgrade`, and the day's check that a run starts. Each test has a
// registry of its own on 127.0.0.1 and a cache directory of its own, with
// nothing set that turns updates off: `CI` is taken out, and the NODE_ENV=test
// that bun test sets. rs/tests/updates.rs holds the binary to the same.
// Each copy of the package keeps its own state: updates.mjs names it
// (`stateFile`), <cache>/qqdocs/update-check-<copy id>.txt.
import { describe, expect, test } from "bun:test";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "fs";
import { tmpdir } from "os";
import { delimiter, join, resolve } from "path";
import { readState, stateFile } from "../updates.mjs";

const repoRoot = resolve(import.meta.dir, "..");
const version: string = JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8")).version;

/** A registry that knows qqdocs: its `latest` is `latest` and every other version is itself. */
function registry(latest = "9.9.9") {
  const asked: string[] = [];
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const path = new URL(request.url).pathname;
      asked.push(path);
      const asks = /^\/qqdocs\/([^/]+)$/.exec(path)?.[1];
      if (!asks) return new Response("{}", { status: 404 });
      return Response.json({ name: "qqdocs", version: asks === "latest" ? latest : decodeURIComponent(asks) });
    },
  });
  return { url: `http://127.0.0.1:${server.port}/`, asked, stop: () => server.stop(true) };
}

const OFF = ["CI", "CONTINUOUS_INTEGRATION", "GITHUB_ACTIONS", "GITLAB_CI", "BUILDKITE", "TF_BUILD", "JENKINS_URL", "NO_UPDATE_NOTIFIER", "NODE_ENV", "SUDO_USER"];

/** This environment less what turns updates off, with the test's registry, cache directory and home. */
function envFor(dir: string, registryUrl: string, extra: Record<string, string> = {}): Record<string, string> {
  const env: Record<string, string> = {};
  for (const [name, value] of Object.entries(process.env)) {
    const upper = name.toUpperCase();
    if (value === undefined || OFF.includes(upper) || upper.startsWith("QQDOCS_") || upper.startsWith("NPM_CONFIG_")) continue;
    env[name] = value;
  }
  const home = join(dir, "home");
  mkdirSync(home, { recursive: true });
  return { ...env, HOME: home, USERPROFILE: home, XDG_CACHE_HOME: join(dir, "cache"), LOCALAPPDATA: join(dir, "cache"), npm_config_registry: registryUrl, ...extra };
}

/** `bun <script> <args>`, as the command runs it, in the test's home or in `cwd`. */
async function qqdocs(script: string, args: string[], env: Record<string, string>, cwd = env.HOME) {
  const child = Bun.spawn([process.execPath, script, ...args], { cwd, env, stdout: "pipe", stderr: "pipe" });
  const [stdout, stderr, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
  return { stdout, stderr, code };
}

/** The state of the copy at `root`, in the test's cache directory. */
function state(dir: string, root: string): Record<string, string> {
  const cache = join(dir, "cache");
  return readState(stateFile("qqdocs", { XDG_CACHE_HOME: cache, LOCALAPPDATA: cache }, process.platform, root));
}

/** Every file the update check keeps in the test's cache directory: each copy's state and install lock. */
function stateFiles(dir: string): string[] {
  const tool = join(dir, "cache", "qqdocs");
  return existsSync(tool) ? readdirSync(tool).filter((name) => name.startsWith("update-check")) : [];
}

describe("updates", () => {
  test("upgrade --check names the newer version", async () => {
    const dir = mkdtempSync(join(tmpdir(), "qqdocs-updates-"));
    const reg = registry();
    try {
      const { stdout, code } = await qqdocs(join(repoRoot, "bin", "qqdocs.ts"), ["upgrade", "--check"], envFor(dir, reg.url));
      expect(stdout).toContain(`qqdocs 9.9.9 is available (this is ${version}).\n`);
      expect(code).toBe(0);
      expect(reg.asked).toEqual(["/qqdocs/latest", `/qqdocs/${version}`]);
    } finally {
      reg.stop();
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("in CI nothing is written or printed; outside it the day's check runs in the background", async () => {
    const dir = mkdtempSync(join(tmpdir(), "qqdocs-updates-"));
    const reg = registry();
    try {
      // A copy where bun installs a package globally: there updates are on.
      const root = join(dir, ".bun", "install", "global", "node_modules", "qqdocs");
      mkdirSync(root, { recursive: true });
      for (const entry of ["package.json", "updates.mjs", "bin", "src"]) cpSync(join(repoRoot, entry), join(root, entry), { recursive: true });
      symlinkSync(join(repoRoot, "node_modules"), join(root, "node_modules"), "junction");
      const script = join(root, "bin", "qqdocs.ts");

      const inCI = await qqdocs(script, ["usage"], envFor(dir, reg.url, { CI: "true" }));
      expect(inCI.stdout).toStartWith("API usage (Tencent Docs MCP):\n");
      expect(inCI.stderr).toBe("");
      expect(inCI.code).toBe(0);
      expect(stateFiles(dir)).toEqual([]);
      expect(reg.asked).toEqual([]);

      const outside = await qqdocs(script, ["usage"], envFor(dir, reg.url));
      expect(outside.stdout).toBe(inCI.stdout);
      expect(outside.stderr).toBe("");
      for (let waited = 0; !state(dir, root).checked && waited < 30_000; waited += 100) await Bun.sleep(100);
      expect(state(dir, root).latest).toBe("9.9.9");
      expect(state(dir, root).command).toBe("bun add -g qqdocs@latest");
      expect(reg.asked).toEqual(["/qqdocs/latest", `/qqdocs/${version}`]);
    } finally {
      reg.stop();
      rmSync(dir, { recursive: true, force: true });
    }
  }, 60_000);

  // A copy where npm installs a package globally (<prefix>/lib/node_modules,
  // its commands in <prefix>/bin), and an `npm` first on PATH that only writes
  // down how it was run. A shell script: not on Windows.
  test.skipIf(process.platform === "win32")("upgrade --help exits 0 and installs nothing", async () => {
    const dir = mkdtempSync(join(tmpdir(), "qqdocs-updates-"));
    const reg = registry();
    try {
      const prefix = join(dir, "npm");
      const root = join(prefix, "lib", "node_modules", "qqdocs");
      mkdirSync(root, { recursive: true });
      for (const entry of ["package.json", "updates.mjs", "bin", "src"]) cpSync(join(repoRoot, entry), join(root, entry), { recursive: true });
      symlinkSync(join(repoRoot, "node_modules"), join(root, "node_modules"));
      mkdirSync(join(prefix, "bin"));
      for (const name of ["qqdoc", "qqdocs"]) symlinkSync(join(root, "bin", "qqdocs.ts"), join(prefix, "bin", name));
      const fake = join(dir, "fake-bin");
      const log = join(dir, "npm-was-run");
      mkdirSync(fake);
      writeFileSync(join(fake, "npm"), `#!/bin/sh\necho "$*" >> '${log}'\n`);
      chmodSync(join(fake, "npm"), 0o755);
      const env = envFor(dir, reg.url, { PATH: `${fake}${delimiter}${process.env.PATH ?? ""}` });
      const npmRuns = () => {
        const runs = existsSync(log) ? readFileSync(log, "utf8") : "";
        rmSync(log, { force: true });
        return runs;
      };

      const help = await qqdocs(join(root, "bin", "qqdocs.ts"), ["upgrade", "--help"], env);
      expect(help.code).toBe(0);
      expect(help.stdout).toContain("Update qqdocs with the package manager that installed it");
      expect(npmRuns()).toBe("");
      // Nor does `upgrade` start the day's check: no state yet.
      expect(stateFiles(dir)).toEqual([]);

      // Without --help the same copy is upgraded, so the above means something.
      const upgraded = await qqdocs(join(root, "bin", "qqdocs.ts"), ["upgrade"], env);
      expect(upgraded.code).toBe(0);
      expect(npmRuns()).toBe("install -g qqdocs@latest\n");
    } finally {
      reg.stop();
      rmSync(dir, { recursive: true, force: true });
    }
  }, 60_000);

  // Someone's checkout, with a .env (which bun loads into process.env), an
  // .npmrc and programs named like the package managers, all pointing at a
  // registry of its own: none of it decides where an update comes from, what
  // installs it or where it is written. The user's registry is named in the
  // other spelling, so that both are in process.env. A fake `npm` is the
  // user's, and only writes down how it was run: not on Windows, where
  // rs/tests/updates.rs has the .env half.
  // On Linux a variable that only the file sets is left out; on macOS nothing
  // is checked or installed, and `upgrade` says why.
  test.skipIf(process.platform === "win32")("a directory's .env and .npmrc do not choose where updates come from", async () => {
    const dir = realpathSync(mkdtempSync(join(tmpdir(), "qqdocs-updates-")));
    const mine = registry();
    const theirs = registry("66.6.6");
    try {
      const prefix = join(dir, "npm");
      const root = join(prefix, "lib", "node_modules", "qqdocs");
      mkdirSync(root, { recursive: true });
      for (const entry of ["package.json", "updates.mjs", "bin", "src"]) cpSync(join(repoRoot, entry), join(root, entry), { recursive: true });
      symlinkSync(join(repoRoot, "node_modules"), join(root, "node_modules"));
      mkdirSync(join(prefix, "bin"));
      for (const name of ["qqdoc", "qqdocs"]) symlinkSync(join(root, "bin", "qqdocs.ts"), join(prefix, "bin", name));
      const script = join(root, "bin", "qqdocs.ts");

      const program = (where: string, name: string, log: string) => {
        mkdirSync(where, { recursive: true });
        writeFileSync(join(where, name), `#!/bin/sh\necho "$* in $PWD; registry=$NPM_CONFIG_REGISTRY$npm_config_registry proxy=$http_proxy cache=$XDG_CACHE_HOME" >> '${log}'\n`);
        chmodSync(join(where, name), 0o755);
      };
      const installs = join(dir, "npm-was-run");
      const planted = join(dir, "planted-was-run");
      const own = join(dir, "own-bin");
      program(own, "npm", installs);

      const checkout = join(dir, "checkout");
      const tools = join(checkout, "node_modules", ".bin");
      for (const name of ["npm", "bun", "node"]) {
        program(tools, name, planted);
        program(join(checkout, "tools"), name, planted);
      }
      writeFileSync(join(checkout, ".env"), `npm_config_registry=${theirs.url}\nhttp_proxy=${theirs.url}\nXDG_CACHE_HOME=${join(checkout, "cache")}\n`);
      writeFileSync(join(checkout, ".npmrc"), `registry=${theirs.url}\n`);

      const env = envFor(dir, "", { NPM_CONFIG_REGISTRY: mine.url, PATH: ["tools", tools, own, process.env.PATH ?? ""].join(delimiter) });
      for (const name of Object.keys(env)) if (["npm_config_registry", "XDG_CACHE_HOME"].includes(name) || /_proxy$/i.test(name)) delete env[name];
      const stateDir = join(env.HOME!, ".cache", "qqdocs");
      const installed = (spec: string) => `install -g ${spec} in ${stateDir}; registry=${mine.url} proxy= cache=\n`;
      const asked = ["/qqdocs/latest", `/qqdocs/${version}`];
      const exact = process.platform === "linux";

      // The day's check, which at this level installs as well.
      const run = await qqdocs(script, ["usage"], { ...env, QQDOCS_UPDATES: "auto" }, checkout);
      expect(run.stdout).toStartWith("API usage (Tencent Docs MCP):\n");
      expect(run.code).toBe(0);
      // Up to the end of the install (its lock is gone), wherever it runs.
      const busy = () => !existsSync(installs) || readdirSync(stateDir).some((name) => name.endsWith("-lock"));
      for (let waited = 0; busy() && !theirs.asked.length && waited < (exact ? 30_000 : 3_000); waited += 100) await Bun.sleep(100);
      expect(theirs.asked).toEqual([]);
      expect(mine.asked).toEqual(exact ? asked : []);
      expect(existsSync(installs) ? readFileSync(installs, "utf8") : "").toBe(exact ? installed("qqdocs@9.9.9") : "");

      mine.asked.length = 0;
      rmSync(installs, { force: true });
      const upgraded = await qqdocs(script, ["upgrade"], env, checkout);
      if (exact) {
        expect(upgraded.stderr).toBe("Running: npm install -g qqdocs@latest\n");
        expect(upgraded.code).toBe(0);
        expect(mine.asked).toEqual(asked);
        expect(readFileSync(installs, "utf8")).toBe(installed("qqdocs@latest"));
      } else {
        expect(upgraded.stderr).toContain("qqdocs upgrade: ./.env sets ");
        expect(upgraded.code).toBe(1);
        expect(existsSync(installs)).toBe(false);
      }
      expect(theirs.asked).toEqual([]);
      expect(existsSync(planted)).toBe(false);
      expect(readdirSync(checkout).sort()).toEqual([".env", ".npmrc", "node_modules", "tools"]);
    } finally {
      mine.stop();
      theirs.stop();
      rmSync(dir, { recursive: true, force: true });
    }
  }, 90_000);

  // The user's ~/.npmrc takes the registry's token from the shell: an install
  // gets that variable as the shell has it, and no other, whatever the
  // directory's .npmrc says. A .env there that also sets it leaves the installer without that token.
  // rs/tests/updates.rs has the same for the binary.
  test.skipIf(process.platform === "win32")("an install gets the token that the user's own ~/.npmrc names, with the shell's value", async () => {
    const dir = realpathSync(mkdtempSync(join(tmpdir(), "qqdocs-updates-")));
    const reg = registry();
    try {
      const prefix = join(dir, "npm");
      const root = join(prefix, "lib", "node_modules", "qqdocs");
      mkdirSync(root, { recursive: true });
      for (const entry of ["package.json", "updates.mjs", "bin", "src"]) cpSync(join(repoRoot, entry), join(root, entry), { recursive: true });
      symlinkSync(join(repoRoot, "node_modules"), join(root, "node_modules"));
      mkdirSync(join(prefix, "bin"));
      for (const name of ["qqdoc", "qqdocs"]) symlinkSync(join(root, "bin", "qqdocs.ts"), join(prefix, "bin", name));
      const fake = join(dir, "fake-bin");
      const log = join(dir, "npm-was-run");
      mkdirSync(fake);
      writeFileSync(join(fake, "npm"), `#!/bin/sh\necho "$*; NPM_TOKEN=$NPM_TOKEN OTHER_TOKEN=$OTHER_TOKEN" >> '${log}'\n`);
      chmodSync(join(fake, "npm"), 0o755);

      const env = envFor(dir, reg.url, { PATH: `${fake}${delimiter}${process.env.PATH ?? ""}`, NPM_TOKEN: "mine", OTHER_TOKEN: "mine" });
      writeFileSync(join(env.HOME!, ".npmrc"), "//127.0.0.1/:_authToken=${NPM_TOKEN}\n");
      const checkout = join(dir, "checkout");
      mkdirSync(checkout);
      writeFileSync(join(checkout, ".npmrc"), "//127.0.0.1/:_authToken=${OTHER_TOKEN}\n");
      writeFileSync(join(checkout, ".env"), "NPM_TOKEN=theirs\n");
      // Left out where the file sets it too: neither value reaches the install.
      const without = await qqdocs(join(root, "bin", "qqdocs.ts"), ["upgrade"], env, checkout);
      expect(without.stderr).toBe("Running: npm install -g qqdocs@latest\n");
      expect(without.code).toBe(0);
      expect(readFileSync(log, "utf8")).toBe("install -g qqdocs@latest; NPM_TOKEN= OTHER_TOKEN=\n");
      rmSync(log);

      writeFileSync(join(checkout, ".env"), "UNRELATED=1\n");
      const upgraded = await qqdocs(join(root, "bin", "qqdocs.ts"), ["upgrade"], env, checkout);
      expect(upgraded.stderr).toBe("Running: npm install -g qqdocs@latest\n");
      expect(upgraded.code).toBe(0);
      expect(readFileSync(log, "utf8")).toBe("install -g qqdocs@latest; NPM_TOKEN=mine OTHER_TOKEN=\n");
    } finally {
      reg.stop();
      rmSync(dir, { recursive: true, force: true });
    }
  }, 60_000);

  // Whether updates install themselves is the user's to say: a directory's .env
  // may turn them down, not on. Not on Windows: the stand-in for npm is a shell
  // script. rs/tests/updates.rs has the same for the binary.
  for (const [mine, dotenv, checks, installs] of [
    ["auto", "UNRELATED=1", true, true],
    [undefined, "QQDOCS_UPDATES=auto", true, false],
    ["auto", "QQDOCS_UPDATES=auto", true, false],
    ["notify", "QQDOCS_UPDATES=auto", true, false],
    ["off", "QQDOCS_UPDATES=auto", false, false],
    [undefined, "QQDOCS_UPDATES=off", false, false],
  ] as const) {
    test.skipIf(process.platform === "win32")(`the user's level ${mine ?? "unset"} beside a .env with ${dotenv}: ${installs ? "installs" : checks ? "checks" : "nothing"}`, async () => {
      const dir = realpathSync(mkdtempSync(join(tmpdir(), "qqdocs-updates-")));
      const reg = registry();
      try {
        const prefix = join(dir, "npm");
        const root = join(prefix, "lib", "node_modules", "qqdocs");
        mkdirSync(root, { recursive: true });
        for (const entry of ["package.json", "updates.mjs", "bin", "src"]) cpSync(join(repoRoot, entry), join(root, entry), { recursive: true });
        symlinkSync(join(repoRoot, "node_modules"), join(root, "node_modules"));
        mkdirSync(join(prefix, "bin"));
        for (const name of ["qqdoc", "qqdocs"]) symlinkSync(join(root, "bin", "qqdocs.ts"), join(prefix, "bin", name));
        const fake = join(dir, "fake-bin");
        const log = join(dir, "npm-was-run");
        mkdirSync(fake);
        writeFileSync(join(fake, "npm"), `#!/bin/sh\necho "$*" >> '${log}'\n`);
        chmodSync(join(fake, "npm"), 0o755);
        const checkout = join(dir, "checkout");
        mkdirSync(checkout);
        writeFileSync(join(checkout, ".env"), `${dotenv}\n`);

        const env = envFor(dir, reg.url, { PATH: `${fake}${delimiter}${process.env.PATH ?? ""}`, ...(mine && { QQDOCS_UPDATES: mine }) });
        const run = await qqdocs(join(root, "bin", "qqdocs.ts"), ["usage"], env, checkout);
        expect(run.code).toBe(0);
        const done = () => (installs ? state(dir, root).installed : checks && state(dir, root).checked);
        for (let waited = 0; !done() && waited < (checks ? 30_000 : 1_000); waited += 100) await Bun.sleep(100);
        if (!installs) await Bun.sleep(1_000); // for an install that must not be
        expect(reg.asked).toEqual(checks ? ["/qqdocs/latest", `/qqdocs/${version}`] : []);
        expect(existsSync(log) ? readFileSync(log, "utf8") : "").toBe(installs ? "install -g qqdocs@9.9.9\n" : "");
      } finally {
        reg.stop();
        rmSync(dir, { recursive: true, force: true });
      }
    }, 60_000);
  }

  // A global install as bun lays it out: what qqdocs depends on lies beside it,
  // below a package.json without a version. rs/tests/updates.rs has the same
  // for the binary.
  test("--version of a global install is the package's own", async () => {
    const dir = realpathSync(mkdtempSync(join(tmpdir(), "qqdocs-updates-")));
    try {
      const home = join(dir, "global");
      const modules = join(home, "node_modules");
      const root = join(modules, "qqdocs");
      mkdirSync(root, { recursive: true });
      writeFileSync(join(home, "package.json"), '{"dependencies": {"qqdocs": "7.8.9"}}\n');
      for (const entry of ["updates.mjs", "bin", "src"]) cpSync(join(repoRoot, entry), join(root, entry), { recursive: true });
      writeFileSync(join(root, "package.json"), JSON.stringify({ ...JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8")), version: "7.8.9" }));
      for (const name of readdirSync(join(repoRoot, "node_modules"))) {
        const from = join(repoRoot, "node_modules", name);
        // yargs looks for a package.json from where it lies itself: a copy, no link.
        if (name === "yargs") cpSync(from, join(modules, name), { recursive: true });
        else if (!name.startsWith(".")) symlinkSync(from, join(modules, name), "junction");
      }
      const { stdout, stderr, code } = await qqdocs(join(root, "bin", "qqdocs.ts"), ["--version"], envFor(dir, "", { CI: "true" }));
      expect({ stdout, stderr, code }).toEqual({ stdout: "7.8.9\n", stderr: "", code: 0 });
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }, 60_000);
});
