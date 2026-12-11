// The update check in bin/qqdocs.ts (../updates.mjs; README "Updates"):
// `qqdocs upgrade`, and the day's check that a run starts. Each test has a
// registry of its own on 127.0.0.1 and a cache directory of its own, with
// nothing set that turns updates off: `CI` is taken out, and the NODE_ENV=test
// that bun test sets. rs/tests/updates.rs holds the binary to the same.
// Each copy of the package keeps its own state: updates.mjs names it
// (`stateFile`), <cache>/qqdocs/update-check-<copy id>.txt.
import { describe, expect, test } from "bun:test";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "fs";
import { tmpdir } from "os";
import { delimiter, join, resolve } from "path";
import { readState, stateFile } from "../updates.mjs";

const repoRoot = resolve(import.meta.dir, "..");
const version: string = JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8")).version;

/** A registry that knows qqdocs: its `latest` is 9.9.9 and every other version is itself. */
function registry() {
  const asked: string[] = [];
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const path = new URL(request.url).pathname;
      asked.push(path);
      const asks = /^\/qqdocs\/([^/]+)$/.exec(path)?.[1];
      if (!asks) return new Response("{}", { status: 404 });
      return Response.json({ name: "qqdocs", version: asks === "latest" ? "9.9.9" : decodeURIComponent(asks) });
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

/** `bun <script> <args>`, as the command runs it, in the test's home. */
async function qqdocs(script: string, args: string[], env: Record<string, string>) {
  const child = Bun.spawn([process.execPath, script, ...args], { cwd: env.HOME, env, stdout: "pipe", stderr: "pipe" });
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
});
