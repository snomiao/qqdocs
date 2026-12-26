//! The update check in the binary (src/update_check.rs, which runs
//! ../updates.mjs with node or bun; README "Updates"): `qqdocs upgrade`, and
//! the day's check that every run starts. Each test has a registry of its own
//! on 127.0.0.1 and a cache directory of its own, with nothing set that turns
//! updates off (`CI` among them). src/updates.test.ts holds bin/qqdocs.ts to
//! the same.
//!
//! Each copy of the package keeps its own state,
//! `<cache>/qqdocs/update-check-<copy id>.txt`: these tests find it by that
//! pattern.
//!
//! node or bun has to be on PATH.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BINARY: &str = env!("CARGO_BIN_EXE_qqdocs");
/// The binary's version, as the release pipeline stamps it.
const CURRENT: &str = env!("CARGO_PKG_VERSION");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// An empty directory of the test's own. On Windows the temp directory may
/// be named with 8.3 short names (`RUNNER~1` on GitHub's runners): the binary
/// and updates.mjs must still give the copy one state.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qqdocs-updates-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("home")).unwrap();
    dir
}

/// A registry that knows qqdocs: its `latest` is 9.9.9 and every other
/// version is itself. Gives its URL and the paths it was asked for.
fn registry() -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();
            if reader.read_line(&mut request).is_err() {
                continue;
            }
            // The headers, up to the empty line; a GET has no body.
            loop {
                let mut line = String::new();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) if line.trim().is_empty() => break,
                    Ok(_) => {}
                }
            }
            let path = request.split(' ').nth(1).unwrap_or_default().to_string();
            log.lock().unwrap().push(path.clone());
            let (status, body) = match path.strip_prefix("/qqdocs/") {
                Some(version) => {
                    let version = if version == "latest" { "9.9.9" } else { version };
                    ("200 OK", format!(r#"{{"name":"qqdocs","version":"{version}"}}"#))
                }
                None => ("404 Not Found", "{}".to_string()),
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (url, asked)
}

/// The binary, with the environment the tests run in less everything that
/// turns updates off or makes it hand back (src/env.rs), and with the test's
/// registry, cache directory, home and package.
fn qqdocs(args: &[&str], registry: &str, dir: &Path, package: &Path) -> Command {
    let mut cmd = Command::new(BINARY);
    for (name, _) in std::env::vars_os() {
        let upper = name.to_string_lossy().to_ascii_uppercase();
        let off = ["CI", "CONTINUOUS_INTEGRATION", "GITHUB_ACTIONS", "GITLAB_CI", "BUILDKITE", "TF_BUILD", "JENKINS_URL", "NO_UPDATE_NOTIFIER", "SUDO_USER"].contains(&upper.as_str())
            || upper.starts_with("QQDOCS_")
            || upper.starts_with("NPM_CONFIG_");
        let steers = upper.starts_with("NODE_")
            || (upper.starts_with("BUN_") && !upper.starts_with("BUN_INSTALL"))
            || ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "SSL_CERT_FILE", "SSL_CERT_DIR", "TENCENT_DOCS_TOKEN", "RUSTIFY_HANDBACK_TRACE"].contains(&upper.as_str());
        if off || steers {
            cmd.env_remove(&name);
        }
    }
    cmd.args(args)
        .current_dir(dir.join("home"))
        .env("HOME", dir.join("home"))
        .env("USERPROFILE", dir.join("home"))
        .env("TZ", "UTC")
        .env("QQDOCS_PACKAGE_ROOT", package)
        .env("npm_config_registry", registry)
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .env("LOCALAPPDATA", dir.join("cache"))
        // Says on stderr when the binary hands the command to the JavaScript.
        .env("RUSTIFY_HANDBACK_TRACE", "1");
    cmd
}

fn run(cmd: &mut Command) -> Output {
    let output = cmd.output().unwrap();
    assert!(!String::from_utf8_lossy(&output.stderr).contains("panicked"), "{output:?}");
    output
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// Every file the update check keeps in the test's cache directory: the state
/// of each copy (`update-check-<copy id>.txt`) and its install lock.
fn state_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir.join("cache").join("qqdocs")) else {
        return Vec::new();
    };
    entries.map(|entry| entry.unwrap().path()).filter(|path| path.file_name().unwrap().to_string_lossy().starts_with("update-check")).collect()
}

/// The state of the one copy a test runs, as `key=value` lines; none when
/// there is no state yet.
fn state(dir: &Path) -> BTreeMap<String, String> {
    let files: Vec<PathBuf> = state_files(dir).into_iter().filter(|path| path.extension().is_some_and(|ext| ext == "txt")).collect();
    assert!(files.len() <= 1, "one copy, one state: {files:?}");
    let text = files.first().map(|file| std::fs::read_to_string(file).unwrap()).unwrap_or_default();
    text.lines().filter_map(|line| line.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn upgrade_check_names_the_newer_version() {
    let dir = scratch("check");
    let (url, asked) = registry();
    let output = run(&mut qqdocs(&["upgrade", "--check"], &url, &dir, &repo()));
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(text(&output.stdout).contains(&format!("qqdocs 9.9.9 is available (this is {CURRENT}).\n")), "{output:?}");
    assert!(!text(&output.stderr).contains("handed back"), "{output:?}");
    assert_eq!(*asked.lock().unwrap(), ["/qqdocs/latest".to_string(), format!("/qqdocs/{CURRENT}")]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn in_ci_nothing_is_written_or_printed() {
    let dir = scratch("ci");
    let (url, asked) = registry();
    // Where bun installs a package globally: there updates are on. A
    // command the binary hands back reaches a stand-in for bin/qqdocs.ts
    // (on Windows every command; elsewhere `usage` is the binary's own).
    let package = dir.join(".bun").join("install").join("global").join("node_modules").join("qqdocs");
    std::fs::create_dir_all(package.join("bin")).unwrap();
    for file in ["package.json", "updates.mjs"] {
        std::fs::copy(repo().join(file), package.join(file)).unwrap();
    }
    std::fs::write(package.join("bin").join("qqdocs.ts"), "#!/usr/bin/env bun\nconsole.log(\"bin/qqdocs.ts\");\n").unwrap();
    let answered = |output: &Output| {
        let stdout = text(&output.stdout);
        if cfg!(windows) {
            assert_eq!(stdout, "bin/qqdocs.ts\n", "{output:?}");
        } else {
            assert!(stdout.starts_with("API usage (Tencent Docs MCP):\n"), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
        }
        assert!(!text(&output.stderr).contains("available"), "{output:?}");
    };

    let output = run(qqdocs(&["usage"], &url, &dir, &package).env("CI", "true"));
    answered(&output);
    assert_eq!(state_files(&dir), Vec::<PathBuf>::new(), "no state in CI");
    assert!(asked.lock().unwrap().is_empty(), "no check in CI");

    // Outside CI the same command starts the day's check in the background,
    // and prints the same.
    let output = run(&mut qqdocs(&["usage"], &url, &dir, &package));
    answered(&output);
    let start = Instant::now();
    while !state(&dir).contains_key("checked") && start.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(100));
    }
    let found = state(&dir);
    assert_eq!(found.get("latest").map(String::as_str), Some("9.9.9"), "{found:?}");
    assert_eq!(found.get("command").map(String::as_str), Some("bun add -g qqdocs@latest"), "{found:?}");
    assert_eq!(*asked.lock().unwrap(), ["/qqdocs/latest".to_string(), format!("/qqdocs/{CURRENT}")]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `upgrade` spelled in a way the binary does not take reaches yargs.
#[test]
fn upgrade_help_is_yargs() {
    let dir = scratch("help");
    let (url, asked) = registry();
    let package = dir.join("pkg");
    std::fs::create_dir_all(package.join("bin")).unwrap();
    std::fs::copy(repo().join("package.json"), package.join("package.json")).unwrap();
    std::fs::write(package.join("bin").join("qqdocs.ts"), "#!/usr/bin/env bun\nconsole.log(process.argv.slice(2).join(\" \"));\n").unwrap();
    for args in [&["upgrade", "--help"][..], &["upgrade", "help"], &["upgrade", "--check", "--check"]] {
        let output = run(&mut qqdocs(args, &url, &dir, &package));
        assert_eq!(text(&output.stdout), format!("{}\n", args.join(" ")), "{output:?}");
    }
    assert!(asked.lock().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// `upgrade --help` is yargs's help: exit 0 and nothing installed, for a copy
/// that `upgrade` does update. The copy is where npm installs it globally
/// (`<prefix>/lib/node_modules`, its commands in `<prefix>/bin`), with the
/// TypeScript and the repository's dependencies for the hand-back, and the
/// `npm` first on PATH only writes down how it was run. src/updates.test.ts
/// has the same for bin/qqdocs.ts.
#[cfg(unix)]
#[test]
fn upgrade_help_exits_0_and_installs_nothing() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = scratch("npm");
    let (url, _) = registry();
    let prefix = dir.join("npm");
    let package = prefix.join("lib/node_modules/qqdocs");
    std::fs::create_dir_all(&package).unwrap();
    for file in ["package.json", "updates.mjs"] {
        std::fs::copy(repo().join(file), package.join(file)).unwrap();
    }
    for sub in ["bin", "src"] {
        std::fs::create_dir_all(package.join(sub)).unwrap();
        for entry in std::fs::read_dir(repo().join(sub)).unwrap() {
            let entry = entry.unwrap();
            std::fs::copy(entry.path(), package.join(sub).join(entry.file_name())).unwrap();
        }
    }
    symlink(repo().join("node_modules"), package.join("node_modules")).unwrap();
    std::fs::create_dir_all(prefix.join("bin")).unwrap();
    for name in ["qqdoc", "qqdocs"] {
        symlink(package.join("bin/qqdocs.ts"), prefix.join("bin").join(name)).unwrap();
    }
    let fake = dir.join("fake-bin");
    std::fs::create_dir_all(&fake).unwrap();
    let log = dir.join("npm-was-run");
    std::fs::write(fake.join("npm"), format!("#!/bin/sh\necho \"$*\" >> '{}'\n", log.display())).unwrap();
    std::fs::set_permissions(fake.join("npm"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(fake).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();

    let upgrade = |args: &[&str]| {
        let output = run(qqdocs(&[&["upgrade"][..], args].concat(), &url, &dir, &package).env("PATH", &path));
        let npm = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = std::fs::remove_file(&log);
        (output, npm)
    };
    let (help, npm) = upgrade(&["--help"]);
    assert_eq!(help.status.code(), Some(0), "{help:?}");
    assert!(text(&help.stdout).contains("Update qqdocs with the package manager that installed it"), "{help:?}");
    assert_eq!(npm, "", "upgrade --help installs nothing");
    // Nor does `upgrade` start the day's check, in the binary or in the
    // JavaScript it hands `--help` to: no state yet.
    assert_eq!(state_files(&dir), Vec::<PathBuf>::new());

    let (output, npm) = upgrade(&[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(npm, "install -g qqdocs@latest\n", "without --help the same copy is upgraded");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Someone's checkout: a `.env` and an `.npmrc` that name a registry of its own.
fn checkout(dir: &Path, registry: &str) -> PathBuf {
    let checkout = dir.join("checkout");
    std::fs::create_dir_all(&checkout).unwrap();
    std::fs::write(checkout.join(".env"), format!("npm_config_registry={registry}\n")).unwrap();
    std::fs::write(checkout.join(".npmrc"), format!("registry={registry}\n")).unwrap();
    checkout
}

/// The `.env` and `.npmrc` of the directory a command is started in do not
/// choose the registry: not when the binary answers, and not when it hands
/// the command to bin/qqdocs.ts, for which bun loads the `.env`. The user's
/// registry is named in the other spelling, so that both are there. Where they
/// cannot be told apart it asks nobody and says why: bin/qqdocs.ts everywhere
/// but on Linux, the binary on Windows, where the two spellings are one name.
#[test]
fn a_directorys_env_and_npmrc_do_not_choose_the_registry() {
    let dir = scratch("checkout");
    let (mine, asked) = registry();
    let (theirs, asked_theirs) = registry();
    let checkout = checkout(&dir, &theirs);
    let upgrade = |native: bool| {
        let mut cmd = qqdocs(&["upgrade", "--check"], &mine, &dir, &repo());
        cmd.current_dir(&checkout).env_remove("npm_config_registry").env("NPM_CONFIG_REGISTRY", &mine);
        if !native {
            cmd.env("QQDOCS_NO_NATIVE", "1");
        }
        let output = run(&mut cmd);
        assert_eq!(text(&output.stderr).contains("handed back"), !native, "{output:?}");
        assert_eq!(*asked_theirs.lock().unwrap(), Vec::<String>::new(), "the checkout's registry is never asked: {output:?}");
        (output, std::mem::take(&mut *asked.lock().unwrap()))
    };
    let newer = format!("qqdocs 9.9.9 is available (this is {CURRENT}).\n");

    for native in [true, false] {
        let (output, asked) = upgrade(native);
        if cfg!(target_os = "linux") || (native && !cfg!(windows)) {
            assert_eq!(output.status.code(), Some(0), "{output:?}");
            assert!(text(&output.stdout).contains(if native { newer.as_str() } else { "qqdocs 9.9.9 is available" }), "{output:?}");
            assert_eq!(asked.first().map(String::as_str), Some("/qqdocs/latest"));
            assert_eq!(asked.len(), 2, "{asked:?}");
        } else {
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            assert!(text(&output.stderr).contains("qqdocs upgrade: ./.env sets "), "{output:?}");
            assert_eq!(asked, Vec::<String>::new());
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Nor does the directory provide the runtime the check and `upgrade` run
/// with, though PATH leads into it, nor the place they keep their state in.
#[cfg(unix)]
#[test]
fn a_directorys_programs_are_not_started() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("planted");
    let (mine, asked) = registry();
    let (theirs, asked_theirs) = registry();
    let checkout = checkout(&dir, &theirs);
    let log = dir.join("planted-was-run");
    let tools = checkout.join("node_modules/.bin");
    for place in [&tools, &checkout.join("tools")] {
        std::fs::create_dir_all(place).unwrap();
        for name in ["node", "bun", "npm"] {
            std::fs::write(place.join(name), format!("#!/bin/sh\necho \"$0 $*\" >> '{}'\n", log.display())).unwrap();
            std::fs::set_permissions(place.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let path = std::env::join_paths([PathBuf::from("tools"), tools].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
    // Where bun installs a package globally: there updates are on.
    let package = dir.join(".bun/install/global/node_modules/qqdocs");
    std::fs::create_dir_all(&package).unwrap();
    for file in ["package.json", "updates.mjs"] {
        std::fs::copy(repo().join(file), package.join(file)).unwrap();
    }
    let command = |args: &[&str]| {
        let mut cmd = qqdocs(args, &mine, &dir, &package);
        cmd.current_dir(&checkout).env("PATH", &path).env("XDG_CACHE_HOME", "cache");
        // In the spelling that the checkout's .env does not name.
        cmd.env_remove("npm_config_registry").env("NPM_CONFIG_REGISTRY", &mine);
        cmd
    };

    let output = run(&mut command(&["usage"]));
    assert!(text(&output.stdout).starts_with("API usage (Tencent Docs MCP):\n"), "{output:?}");
    let start = Instant::now();
    while asked.lock().unwrap().len() < 2 && !log.exists() && start.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(100));
    }
    let output = run(&mut command(&["upgrade", "--check"]));
    let planted = std::fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(planted, "", "nothing of the checkout's is started");
    assert!(text(&output.stdout).contains(&format!("qqdocs 9.9.9 is available (this is {CURRENT}).\n")), "{output:?}");
    let each = ["/qqdocs/latest".to_string(), format!("/qqdocs/{CURRENT}")];
    assert_eq!(*asked.lock().unwrap(), [&each[..], &each[..]].concat());
    assert!(asked_theirs.lock().unwrap().is_empty());
    assert!(!checkout.join("cache").exists(), "a relative cache directory is passed over");
    assert!(dir.join("home/.cache/qqdocs").is_dir());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The user's `~/.npmrc` takes the registry's token from the shell: an install
/// gets that variable as the shell has it, and no other, whatever the
/// directory's `.npmrc` says. A `.env` there that also sets it leaves the installer without that token.
/// The `npm` first on PATH only writes down what it was given.
#[cfg(unix)]
#[test]
fn an_install_gets_the_token_that_the_users_npmrc_names() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = scratch("token");
    let (url, _) = registry();
    // Where npm installs a package globally.
    let prefix = dir.join("npm");
    let package = prefix.join("lib/node_modules/qqdocs");
    std::fs::create_dir_all(package.join("bin")).unwrap();
    for file in ["package.json", "updates.mjs", "bin/qqdocs.ts"] {
        std::fs::copy(repo().join(file), package.join(file)).unwrap();
    }
    std::fs::create_dir_all(prefix.join("bin")).unwrap();
    symlink(package.join("bin/qqdocs.ts"), prefix.join("bin/qqdocs")).unwrap();
    let fake = dir.join("fake-bin");
    std::fs::create_dir_all(&fake).unwrap();
    let log = dir.join("npm-was-run");
    std::fs::write(fake.join("npm"), format!("#!/bin/sh\necho \"$*; NPM_TOKEN=$NPM_TOKEN OTHER_TOKEN=$OTHER_TOKEN\" >> '{}'\n", log.display())).unwrap();
    std::fs::set_permissions(fake.join("npm"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(fake).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();

    std::fs::write(dir.join("home/.npmrc"), "//127.0.0.1/:_authToken=${NPM_TOKEN}\n").unwrap();
    let checkout = dir.join("checkout");
    std::fs::create_dir_all(&checkout).unwrap();
    std::fs::write(checkout.join(".npmrc"), "//127.0.0.1/:_authToken=${OTHER_TOKEN}\n").unwrap();
    let upgrade = |dotenv: &str| {
        std::fs::write(checkout.join(".env"), dotenv).unwrap();
        let mut cmd = qqdocs(&["upgrade"], &url, &dir, &package);
        run(cmd.current_dir(&checkout).env("PATH", &path).env("NPM_TOKEN", "mine").env("OTHER_TOKEN", "mine"))
    };

    // Left out where the file sets it too: neither value reaches the install.
    let output = upgrade("NPM_TOKEN=theirs\n");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(std::fs::read_to_string(&log).unwrap_or_default(), "install -g qqdocs@latest; NPM_TOKEN= OTHER_TOKEN=\n", "{output:?}");
    std::fs::remove_file(&log).unwrap();

    let output = upgrade("UNRELATED=1\n");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!text(&output.stderr).contains("handed back"), "{output:?}");
    assert_eq!(std::fs::read_to_string(&log).unwrap_or_default(), "install -g qqdocs@latest; NPM_TOKEN=mine OTHER_TOKEN=\n", "{output:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Whether updates install themselves is the user's to say: a directory's
/// `.env` may turn them down (in the JavaScript, for which bun loads it), not
/// on. With the check started by the binary, and by the JavaScript alone where
/// the binary only hands the command back; the `npm` first on PATH only writes
/// down how it was run.
#[cfg(unix)]
#[test]
fn only_the_users_own_auto_installs() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    for (at, (mine, dotenv, checks, installs)) in [
        (Some("auto"), "UNRELATED=1", true, true),
        (None, "QQDOCS_UPDATES=auto", true, false),
        (Some("auto"), "QQDOCS_UPDATES=auto", true, false),
        (Some("notify"), "QQDOCS_UPDATES=auto", true, false),
        (Some("off"), "QQDOCS_UPDATES=auto", false, false),
    ]
    .into_iter()
    .enumerate()
    {
        for native in [true, false] {
            let what = format!("{mine:?} beside {dotenv}, native: {native}");
            let dir = scratch(&format!("auto-{at}-{native}"));
            let (url, asked) = registry();
            let prefix = dir.join("npm");
            let package = prefix.join("lib/node_modules/qqdocs");
            for sub in ["bin", "src"] {
                std::fs::create_dir_all(package.join(sub)).unwrap();
                for entry in std::fs::read_dir(repo().join(sub)).unwrap() {
                    let entry = entry.unwrap();
                    std::fs::copy(entry.path(), package.join(sub).join(entry.file_name())).unwrap();
                }
            }
            for file in ["package.json", "updates.mjs"] {
                std::fs::copy(repo().join(file), package.join(file)).unwrap();
            }
            symlink(repo().join("node_modules"), package.join("node_modules")).unwrap();
            std::fs::create_dir_all(prefix.join("bin")).unwrap();
            symlink(package.join("bin/qqdocs.ts"), prefix.join("bin/qqdocs")).unwrap();
            let fake = dir.join("fake-bin");
            std::fs::create_dir_all(&fake).unwrap();
            let log = dir.join("npm-was-run");
            std::fs::write(fake.join("npm"), format!("#!/bin/sh\necho \"$*\" >> '{}'\n", log.display())).unwrap();
            std::fs::set_permissions(fake.join("npm"), std::fs::Permissions::from_mode(0o755)).unwrap();
            let path = std::env::join_paths(std::iter::once(fake).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap();
            let checkout = dir.join("checkout");
            std::fs::create_dir_all(&checkout).unwrap();
            std::fs::write(checkout.join(".env"), format!("{dotenv}\n")).unwrap();

            let mut cmd = qqdocs(&["usage"], &url, &dir, &package);
            cmd.current_dir(&checkout).env("PATH", &path);
            if let Some(mine) = mine {
                cmd.env("QQDOCS_UPDATES", mine);
            }
            if !native {
                cmd.env("QQDOCS_NO_NATIVE", "1");
            }
            let output = run(&mut cmd);
            assert_eq!(output.status.code(), Some(0), "{what}: {output:?}");
            assert!(native || text(&output.stderr).contains("handed back"), "{what}: {output:?}");
            let start = Instant::now();
            let wanted = if installs { "installed" } else { "checked" };
            while checks && !state(&dir).contains_key(wanted) && start.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(100));
            }
            if !installs {
                std::thread::sleep(Duration::from_secs(1)); // for an install that must not be
            }
            assert_eq!(asked.lock().unwrap().len(), if checks { 2 } else { 0 }, "{what}");
            assert_eq!(std::fs::read_to_string(&log).unwrap_or_default(), if installs { "install -g qqdocs@9.9.9\n" } else { "" }, "{what}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// `--version` of a global install as bun lays it out, what qqdocs depends on
/// beside it and below a package.json without a version, is the package's own:
/// from the binary, and from bin/qqdocs.ts when it is handed the command (on
/// Windows both times).
#[test]
fn the_version_of_a_global_install_is_the_packages_own() {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let dir = scratch("version");
    let modules = dir.join("global").join("node_modules");
    let package = modules.join("qqdocs");
    for sub in ["bin", "src"] {
        copy(&repo().join(sub), &package.join(sub));
    }
    std::fs::copy(repo().join("updates.mjs"), package.join("updates.mjs")).unwrap();
    std::fs::write(package.join("package.json"), r#"{"name":"qqdocs","version":"7.8.9","type":"module"}"#).unwrap();
    std::fs::write(dir.join("global").join("package.json"), r#"{"dependencies":{"qqdocs":"7.8.9"}}"#).unwrap();
    // yargs, what it is made of, and yaml: the package's dependencies.
    for name in ["yaml", "yargs", "yargs-parser", "cliui", "escalade", "get-caller-file", "string-width", "y18n", "strip-ansi", "wrap-ansi", "ansi-regex", "ansi-styles", "emoji-regex", "get-east-asian-width"] {
        copy(&repo().join("node_modules").join(name), &modules.join(name));
    }
    for native in [true, false] {
        let mut cmd = qqdocs(&["--version"], "http://127.0.0.1:9/", &dir, &package);
        cmd.env("CI", "true").env("LC_ALL", "en_US.UTF-8");
        if !native {
            cmd.env("QQDOCS_NO_NATIVE", "1");
        }
        let output = run(&mut cmd);
        assert_eq!(text(&output.stdout), "7.8.9\n", "{output:?}");
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(text(&output.stderr).contains("handed back"), !native || cfg!(windows), "{output:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
