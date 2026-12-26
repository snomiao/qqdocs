//! qqdocs — Rust entry point.
//!
//! Installed from npm, this binary is the command users run. A command runs
//! here once it has been ported and a parity test shows it behaves like the
//! TypeScript; until then it is handed back to the JavaScript the package
//! still ships, so nothing changes for users.

mod args;
mod clock;
mod commands;
mod env;
mod js_fallback;
mod json;
mod mcp;
mod project;
mod spoken;
// Update notices and `qqdocs upgrade` (README "Updates"). Unused here: its
// `poll` and the `version_on_disk` it reads, for long-running processes,
// which qqdocs has none of; `remember_environment` and `mark`, for a binary
// that puts a `.env` file's values into its own environment, which this one
// never does (env.rs only looks the token up in them); and `TEMPLATE`, which
// names the template version the file was copied from.
#[allow(dead_code)]
mod update_check;
mod url;
mod usage;
#[cfg(feature = "net")]
mod wire;
mod zone;

use std::io::Write as _;

use commands::{Command, Effects};
use env::{Env, HandBack};

/// The package's JavaScript entry, relative to the package root: what `bin`
/// in the published package.json names, run by bun (`#!/usr/bin/env bun`).
const JS_ENTRY: &str = "bin/qqdocs.ts";

/// `QQDOCS_NO_NATIVE=1` hands every command back to the JavaScript: the way
/// out for a user if a ported command misbehaves.
fn native() -> bool {
    std::env::var_os("QQDOCS_NO_NATIVE").is_none()
}

fn main() {
    // Arguments that are not Unicode are for the JavaScript to deal with.
    let args: Option<Vec<String>> = std::env::args_os().skip(1).map(|arg| arg.into_string().ok()).collect();
    // Before anything runs: starts the day's update check in the background
    // when it is due, and keeps the notice for after the output. Not for
    // `upgrade`, which checks for itself: its install must not meet one that
    // a background check would start.
    let config = update_check::Config {
        tool: "qqdocs",
        package: "qqdocs",
        current: env!("CARGO_PKG_VERSION"),
        root: js_fallback::package_root(),
        level: update_check::Level::Notify,
        interval: update_check::DAY,
    };
    let updates = match &args {
        Some(args) if update_check::is_upgrade(args) => None,
        _ => Some(update_check::start(&config)),
    };
    if let Some(args) = args.filter(|_| native()) {
        // updates.mjs, with node or bun: what the JavaScript's `upgrade` runs.
        if args.first().map(String::as_str) == Some("upgrade") && upgrade_args(&args[1..]) {
            std::process::exit(update_check::upgrade(&config, &args[1..]));
        }
        // One arm per ported command in `commands::parse`, added once its
        // parity cases (rs/parity.json) pass. `None` is every other command
        // and every spelling of a ported one that yargs has to answer.
        if let Some(command) = commands::parse(&args) {
            // bin/qqdocs.ts: no quota warning when any argument is "usage".
            let warns = !args.iter().any(|arg| arg == "usage");
            run(&command, warns, updates);
        }
    }
    js_fallback::run(JS_ENTRY)
}

/// Whether `qqdocs upgrade <rest>` is one the JavaScript's `upgrade` command
/// reads the same way: `--check` and `--to <version>`, in the plain
/// spellings of args.rs. Anything else, and the word `help` anywhere (see
/// `commands::parse`), is yargs's to answer.
fn upgrade_args(rest: &[String]) -> bool {
    const SPEC: args::Spec = args::Spec {
        options: &[args::Opt { long: "to", short: None, kind: args::Kind::Text }],
        flags: &[args::Flag { long: "check", short: None }],
    };
    !rest.iter().any(|arg| arg == "help") && args::parse(rest, &SPEC).is_some_and(|parsed| parsed.positionals.is_empty())
}

/// Runs a ported command to its end, or returns for the invocation to be
/// handed back. Nothing has been printed or written when it returns, and no
/// request that may change something has been sent.
///
/// A bug in a ported command must not cost the user their command: a panic
/// before the effects are carried out hands the invocation back too, unless
/// such a request is out. Then it would be sent again, and the command ends
/// here whatever happened.
fn run(command: &Command, warns: bool, updates: Option<update_check::Updates>) {
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let outcome = std::panic::catch_unwind(|| {
        let env = Env::startup()?;
        let effects = command.run(&env)?;
        Ok::<_, HandBack>((env, effects))
    });
    std::panic::set_hook(report);
    if let Ok(Ok((env, effects))) = outcome {
        finish(&env, &effects, warns, updates);
    }
    if mcp::committed() {
        spoken::write(&spoken::unreported("the binary failed on the answer (a bug in qqdocs)"));
        std::process::exit(1);
    }
}

/// Carries out what a successful command leaves to be done, in the order the
/// TypeScript gets to it, and ends the process.
fn finish(env: &Env, effects: &Effects, warns: bool, updates: Option<update_check::Updates>) -> ! {
    // `incrementUsage()` after each call, then `setCachedDoc()`.
    usage::record_calls(env, effects.calls);
    if let Some(document) = &effects.remember {
        commands::read::remember(env, document);
    }
    // `ls` on a terminal: `writeFile(syncCachePath(), …).catch(() => {})`,
    // after the calls that made ~/.qqdocs on a first run were counted.
    if let Some(entries) = &effects.sync_cache {
        commands::ls::write_sync_cache(env, entries);
    }
    // A closed pipe is ignored, as bun ignores it.
    let _ = std::io::stderr().write_all(effects.stderr.as_bytes());
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(effects.stdout.as_bytes()).and_then(|_| stdout.flush());
    drop(stdout);
    // A command that failed: yargs ends the program there.
    if let Some(report) = &effects.report {
        spoken::write(report);
    } else if warns && !effects.quiet {
        // `printUsageWarningIfNeeded(config.tier)`
        let _ = std::io::stderr().write_all(usage::warning(env).as_bytes());
    }
    // The update notice, which updates.mjs prints as the process exits, on
    // a terminal.
    if let Some(updates) = updates {
        updates.finish();
    }
    std::process::exit(i32::from(effects.report.is_some()))
}

#[cfg(test)]
mod tests {
    use super::upgrade_args;

    #[test]
    fn upgrade_takes_what_the_javascript_reads_the_same_way() {
        let words = |list: &[&str]| list.iter().map(|word| word.to_string()).collect::<Vec<_>>();
        for taken in [&[][..], &["--check"], &["--to", "1.2.3"], &["--to=next"], &["--check", "--to", "latest"]] {
            assert!(upgrade_args(&words(taken)), "{taken:?}");
        }
        for yargs in [&["--help"][..], &["-h"], &["help"], &["--to", "help"], &["--version"], &["--check", "--check"], &["--to"], &["--to="], &["--to", "--check"], &["--to", "1", "--to", "2"], &["now"], &["--check=true"], &["--check", "true"], &["--no-check"]] {
            assert!(!upgrade_args(&words(yargs)), "{yargs:?}");
        }
    }
}
