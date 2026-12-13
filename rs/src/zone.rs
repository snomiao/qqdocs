//! The local day, as the TypeScript's `Date` has it.
//!
//! The call counter is kept per local day (`localDateStr()` in
//! src/index.ts: `getFullYear()`, `getMonth()` and `getDate()` of `new
//! Date()`). JavaScript takes the zone's name from TZ, or from the system
//! when TZ is not set, and the zone's rules from the time zone data of its
//! runtime: ICU's, which bun carries inside itself on Linux, and which it
//! reads from the system's ICU on macOS. This binary carries a time zone
//! database too (the `jiff-tzdb` crate), and the two are not of the same
//! edition. Where a country has changed its clocks between the editions,
//! they are apart by an hour or so for a stretch of time.
//!
//! So every zone name of the compiled-in database was compared with the
//! runtime (the test at the end of this file), and where the two read a
//! moment differently the stretch is listed below with how far apart they
//! are. Inside a listed stretch the binary works the day out both ways and
//! answers only where both give the same day; where they do not (the hour
//! or so around midnight), and for anything not compared at all, it hands
//! the invocation back.
//!
//! Not taken: a zone in another notation than its exact name (`JST-9`,
//! `:Asia/Tokyo`, `asia/tokyo`, a path), and a system whose zone cannot be
//! told the way ICU tells it (see `system_zone_name`).

use std::ops::Range;

use jiff::tz::TimeZone;
use jiff::Timestamp;

use crate::env::{HandBack, Res};

/// One stretch of time in which the runtime reads a zone differently: from
/// and until (RFC 3339), and by how many seconds the runtime's wall clock is
/// ahead of this binary's there (it is the same as this binary's where the
/// list leaves a number out). An empty list of seconds: apart by amounts
/// that were not measured, so the binary answers nothing in the stretch.
type Listed = (&'static str, &'static str, &'static str, &'static [i64]);

/// What differs between bun 1.4.5 (ICU 78.3, the data inside it) and tzdb
/// 2026f (`jiff-tzdb` 1.0.0), found by `every_zone_is_read_as_the_runtime_reads_it`
/// on Linux.
#[cfg(not(target_os = "macos"))]
const READ_DIFFERENTLY_BY_THE_RUNTIME: &[Listed] = &[
    // Morocco, from September 2026 on: the runtime an hour ahead.
    ("Africa/Casablanca", "2026-09-20T01:00:00Z", "2099-12-31T10:05:09Z", &[3600]),
    ("Africa/El_Aaiun", "2026-09-20T01:00:00Z", "2099-12-31T10:05:09Z", &[3600]),
    // Colombia: the day in May 1992 on which summer time began.
    ("America/Bogota", "1992-05-02T05:00:00Z", "1992-05-02T13:52:59Z", &[-3600]),
    // Western Canada: every winter from November 2026 on. The compiled-in
    // database keeps these zones on summer time, the runtime's does not.
    ("America/Edmonton", "2026-11-01T08:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("America/Inuvik", "2026-11-01T08:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("America/Rainy_River", "2026-11-01T07:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("America/Vancouver", "2026-11-01T09:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("America/Winnipeg", "2026-11-01T07:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("America/Yellowknife", "2026-11-01T08:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("Canada/Central", "2026-11-01T07:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("Canada/Mountain", "2026-11-01T08:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    ("Canada/Pacific", "2026-11-01T09:00:00Z", "2099-12-31T10:05:09Z", &[-3600]),
    // Cuba: the winter of 2026, an hour apart as well.
    ("America/Havana", "2026-11-01T15:19:55Z", "2027-03-13T00:31:27Z", &[-3600]),
    ("Cuba", "2026-11-01T15:19:55Z", "2027-03-13T00:31:27Z", &[-3600]),
    // Iran: an hour of one night in May 1979.
    ("Asia/Tehran", "1979-05-25T20:30:00Z", "1979-05-25T21:30:01Z", &[-3600]),
    ("Iran", "1979-05-25T20:30:00Z", "1979-05-25T21:30:01Z", &[-3600]),
];

/// The same for macOS, where bun reads the system's ICU and the system's
/// edition of its data: what differs from tzdb 2026f in the editions of
/// `MACOS_EDITIONS_COMPARED`.
///
/// Taken over from onenote-cli's measurement (bun 1.4.4 on macOS 27.0.1,
/// which had 2026e in use and 2026f beside it), where how far apart the two
/// are was not recorded: in these stretches the binary answers nothing. The
/// test below runs on the Mac of the parity job and prints what it finds.
#[cfg(target_os = "macos")]
const READ_DIFFERENTLY_BY_THE_RUNTIME: &[Listed] = &[
    // Cuba: the winter of 2026, as on Linux (2026e; 2026f agrees).
    ("America/Havana", "2026-11-01T15:19:55Z", "2027-03-13T00:31:27Z", &[]),
    ("Cuba", "2026-11-01T15:19:55Z", "2027-03-13T00:31:27Z", &[]),
    // The four zones of the United States named by their rule: since tzdb
    // 2024b another name for America/Chicago and the like. macOS's ICU does
    // not know them under TZ and shows UTC (2026e and 2026f); every time.
    ("CST6CDT", "1970-01-01T03:00:17Z", "2099-12-31T10:05:09Z", &[]),
    ("EST5EDT", "1970-01-01T03:00:17Z", "2099-12-31T10:05:09Z", &[]),
    ("MST7MDT", "1970-01-01T03:00:17Z", "2099-12-31T10:05:09Z", &[]),
    ("PST8PDT", "1970-01-01T03:00:17Z", "2099-12-31T10:05:09Z", &[]),
];

/// How far the binary stays away from a listed stretch, on both sides. The
/// test steps through the years in strides shorter than this, so a stretch
/// can begin or end that much outside of what the test has seen.
const MARGIN: i64 = 3 * 86400;

/// The years over which the zones were compared, 1970 to 2099, as seconds
/// since 1970. Outside them nothing is known about the two databases.
const COMPARED: Range<i64> = 0..4_102_444_800;

/// How long ahead of the start the day has to be certain: the counter is
/// written when the command has ended, so a day that only one of the two
/// databases has begun by then would be counted wrongly.
const AHEAD: i64 = 15 * 60;

struct Stretch {
    during: Range<i64>,
    /// How far the runtime's wall clock is ahead of this binary's in the
    /// stretch, other than not at all. `None`: not known.
    apart: Option<Vec<i64>>,
}

/// A time zone of the database compiled into the binary, and the stretches
/// of time in which the runtime reads it differently.
pub struct Zone {
    zone: TimeZone,
    stretches: Vec<Stretch>,
}

impl Zone {
    /// A zone by the exact name it has in the database. The runtime also
    /// takes `asia/tokyo`; that is not taken here.
    fn named(name: &str) -> Option<Zone> {
        let zone = jiff::tz::TimeZoneDatabase::bundled().get(name).ok()?;
        if zone.iana_name() != Some(name) {
            return None;
        }
        let second = |time: &str| time.parse::<Timestamp>().ok().map(Timestamp::as_second);
        let stretches = READ_DIFFERENTLY_BY_THE_RUNTIME
            .iter()
            .filter(|(listed, ..)| *listed == name)
            .map(|(_, from, until, apart)| {
                Some(Stretch {
                    during: second(from)? - MARGIN..second(until)? + MARGIN,
                    apart: (!apart.is_empty()).then(|| apart.to_vec()),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Zone { zone, stretches })
    }

    /// UTC, for the tests of what keeps the day.
    #[cfg(test)]
    pub fn utc() -> Zone {
        Zone::named("UTC").unwrap()
    }

    /// `localDateStr()` at that moment: `YYYY-MM-DD`, when the runtime is
    /// known to give the same.
    pub fn day(&self, ms: i64) -> Res<String> {
        let second = ms.div_euclid(1000);
        if !COMPARED.contains(&second) {
            return Err(HandBack);
        }
        let instant = Timestamp::from_millisecond(ms).map_err(|_| HandBack)?;
        let local = self.zone.to_datetime(instant);
        let day = format!("{:04}-{:02}-{:02}", local.year(), local.month(), local.day());
        for stretch in self.stretches.iter().filter(|stretch| stretch.during.contains(&second)) {
            let apart = stretch.apart.as_ref().ok_or(HandBack)?;
            for seconds in apart {
                let theirs = local.checked_add(jiff::Span::new().seconds(*seconds)).map_err(|_| HandBack)?;
                if (theirs.year(), theirs.month(), theirs.day()) != (local.year(), local.month(), local.day()) {
                    return Err(HandBack);
                }
            }
        }
        Ok(day)
    }

    /// The day by this binary's data alone. Only for a command that has run
    /// for longer than `AHEAD`, past the time `Env::startup` vouched for.
    pub fn day_regardless(&self, ms: i64) -> Res<String> {
        let local = self.zone.to_datetime(Timestamp::from_millisecond(ms).map_err(|_| HandBack)?);
        Ok(format!("{:04}-{:02}-{:02}", local.year(), local.month(), local.day()))
    }

    /// `Ok` when the day is certain from `ms` on for a while (`AHEAD`).
    pub fn day_is_certain(&self, ms: i64) -> Res<()> {
        for minute in 0..=AHEAD / 60 {
            self.day(ms + minute * 60_000)?;
        }
        Ok(())
    }
}

/// The editions of the time zone database that macOS's own ICU has been
/// compared in, with the test at the end of this file.
///
/// bun on macOS uses the system's ICU (libicucore), which reads the data
/// from /var/db/timezone/icutz. That is a link to the edition the system
/// has installed (`…/tz/2026e.1.0/icutz`), and macOS moves it on by itself
/// as new editions come out, so two Macs can read a zone differently. On a
/// Mac whose edition is not listed here the binary leaves the day to the
/// runtime.
#[cfg(target_os = "macos")]
const MACOS_EDITIONS_COMPARED: [&str; 2] = ["2026e", "2026f"];

/// The edition of the data in a directory of ICU's time zone files, from
/// the name of the directory it lies in (`…/2026e.1.0/icutz`).
#[cfg(any(target_os = "macos", test))]
fn edition_of(icutz: &std::path::Path) -> Option<String> {
    if !std::fs::metadata(icutz.join("icutz44l.dat")).is_ok_and(|meta| meta.is_file()) {
        return None;
    }
    let version = icutz.parent()?.file_name()?.to_str()?;
    let edition = version.split('.').next()?;
    let (year, letter) = edition.split_at_checked(4)?;
    (year.bytes().all(|b| b.is_ascii_digit()) && letter.len() == 1 && letter.bytes().all(|b| b.is_ascii_lowercase())).then(|| edition.to_string())
}

/// The edition of the time zone data the runtime reads on this Mac: where
/// /var/db/timezone/icutz leads. Without it ICU falls back to data of its
/// own, of an edition that cannot be told from here.
#[cfg(target_os = "macos")]
fn system_edition() -> Option<String> {
    let target = std::fs::read_link("/var/db/timezone/icutz").ok()?;
    edition_of(&std::path::Path::new("/var/db/timezone").join(target))
}

/// `Ok` where the runtime's time zone data is of an edition that was
/// compared with the one compiled in. On Linux that is the data inside bun,
/// compared by the same test; on macOS, see `MACOS_EDITIONS_COMPARED`.
fn compared_data() -> Res<()> {
    #[cfg(target_os = "macos")]
    if !system_edition().is_some_and(|edition| MACOS_EDITIONS_COMPARED.contains(&edition.as_str())) {
        return Err(HandBack);
    }
    Ok(())
}

/// The zone `Date` uses for local time: the one TZ names, else the
/// system's.
pub fn local_zone() -> Res<Zone> {
    // Windows names its zones differently, and bun maps them by rules of its own.
    if cfg!(windows) {
        return Err(HandBack);
    }
    compared_data()?;
    let name = match std::env::var_os("TZ") {
        Some(tz) => tz.into_string().map_err(|_| HandBack)?,
        None => system_zone_name(&std::fs::canonicalize("/etc/localtime").map_err(|_| HandBack)?)?,
    };
    Zone::named(&name).ok_or(HandBack)
}

/// The zone of the system, as ICU tells it when TZ is not set: the path
/// /etc/localtime leads to, with every link followed (`realpath`), names it
/// after `/zoneinfo/` (`/usr/share/zoneinfo/Asia/Tokyo`, on macOS
/// `/private/var/db/timezone/tz/2026e.1.0/zoneinfo/Asia/Tokyo`). Where that
/// does not work ICU looks for a zone file with the same content, or falls
/// back to what the C library says; not taken here. Nor is a path that
/// names `/zoneinfo/` twice, or a zone in the `posix/` and `right/` trees,
/// whose prefix ICU cuts off.
fn system_zone_name(real: &std::path::Path) -> Res<String> {
    let real = real.to_str().ok_or(HandBack)?;
    let mut parts = real.split("/zoneinfo/");
    let (Some(_), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(HandBack);
    };
    if name.starts_with("posix/") || name.starts_with("right/") {
        return Err(HandBack);
    }
    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(iso: &str) -> i64 {
        iso.parse::<Timestamp>().unwrap().as_millisecond()
    }

    fn zoned(name: &str) -> Zone {
        Zone::named(name).unwrap()
    }

    #[test]
    fn the_local_day() {
        let at = ms("2026-11-27T07:31:00Z");
        assert_eq!(zoned("UTC").day(at).unwrap(), "2026-11-27");
        assert_eq!(zoned("Etc/GMT+7").day(at).unwrap(), "2026-11-27");
        assert_eq!(zoned("Etc/GMT+8").day(at).unwrap(), "2026-11-26");
        assert_eq!(zoned("Etc/GMT-14").day(at + 3 * 3_600_000).unwrap(), "2026-11-28");
        assert_eq!(zoned("Asia/Tokyo").day(ms("2026-12-31T15:00:00Z")).unwrap(), "2027-01-01");
        assert_eq!(zoned("Asia/Tokyo").day(ms("2026-12-31T14:59:59.999Z")).unwrap(), "2026-12-31");
        assert_eq!(zoned("America/New_York").day(ms("2028-03-01T04:59:59Z")).unwrap(), "2028-02-29");
        // Only the years that were compared.
        assert!(zoned("UTC").day(-1).is_err());
        assert!(zoned("UTC").day(4_102_444_800_000).is_err());
        assert_eq!(zoned("UTC").day(4_102_444_799_999).unwrap(), "2099-12-31");
        for name in ["asia/tokyo", "JST-9", ":Asia/Tokyo", "", "UTC ", "/usr/share/zoneinfo/UTC", "Mars/Olympus"] {
            assert!(Zone::named(name).is_none(), "{name:?}");
        }
    }

    #[test]
    fn a_listed_stretch_is_answered_where_both_give_the_same_day() {
        let zone = Zone {
            zone: Zone::named("Etc/GMT-1").unwrap().zone,
            stretches: vec![Stretch { during: 0..i64::MAX, apart: Some(vec![-3600]) }],
        };
        // 00:30 local is 23:30 of the day before in the runtime.
        assert!(zone.day(ms("2026-06-01T23:30:00Z")).is_err());
        assert_eq!(zone.day(ms("2026-06-01T00:30:00Z")).unwrap(), "2026-06-01");
        assert!(zone.day_is_certain(ms("2026-05-31T22:50:00Z")).is_err());
        assert!(zone.day_is_certain(ms("2026-05-31T22:30:00Z")).is_ok());
        let unknown = Zone { zone: Zone::named("UTC").unwrap().zone, stretches: vec![Stretch { during: 0..10_000_000_000, apart: None }] };
        assert!(unknown.day(ms("2026-06-01T12:00:00Z")).is_err());
    }

    #[test]
    fn the_system_zone_is_named_after_zoneinfo() {
        let name = |path: &str| system_zone_name(std::path::Path::new(path));
        assert_eq!(name("/usr/share/zoneinfo/Asia/Tokyo").unwrap(), "Asia/Tokyo");
        assert_eq!(name("/usr/share/zoneinfo/Etc/UTC").unwrap(), "Etc/UTC");
        assert_eq!(name("/private/var/db/timezone/tz/2026e.1.0/zoneinfo/America/New_York").unwrap(), "America/New_York");
        for odd in ["/etc/localtime", "/usr/share/zoneinfo", "/usr/share/zoneinfo/posix/Asia/Tokyo", "/usr/share/zoneinfo/right/UTC", "/a/zoneinfo/b/zoneinfo/UTC"] {
            assert!(name(odd).is_err(), "{odd}");
        }
    }

    /// The stride of the walk through the years: a day and a bit, so that
    /// every hour of the day comes up, and shorter than `MARGIN`, so that a
    /// stretch found by it, widened by the margin, is all of it.
    const STRIDE: i64 = 86400 + 7 * 3600 + 13 * 60 + 11;

    /// The moments asked about for one zone, in seconds: the years compared
    /// in strides, every clock change of the zone from both sides, and both
    /// ends of every listed stretch.
    fn moments(zone: &Zone) -> Vec<i64> {
        let mut moments = Vec::new();
        let mut at = COMPARED.start + 3 * 3600 + 17;
        while at < COMPARED.end {
            moments.push(at);
            at += STRIDE;
        }
        for change in zone.zone.following(Timestamp::from_second(COMPARED.start).unwrap()) {
            let at = change.timestamp().as_second();
            if at >= COMPARED.end {
                break;
            }
            for around in [-3600, -1, 0, 1, 3600] {
                moments.push(at + around);
            }
        }
        for stretch in &zone.stretches {
            for outside in [stretch.during.start - 3600, stretch.during.start - 1, stretch.during.end, stretch.during.end + 3600] {
                moments.push(outside);
            }
        }
        moments.retain(|at| COMPARED.contains(at));
        moments.sort_unstable();
        moments.dedup();
        moments
    }

    fn wall(zone: &TimeZone, second: i64) -> jiff::civil::DateTime {
        zone.to_datetime(Timestamp::from_second(second).unwrap())
    }

    fn written(local: jiff::civil::DateTime) -> String {
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", local.year(), local.month(), local.day(), local.hour(), local.minute(), local.second())
    }

    /// The runtime's answers (rs/parity/runtime-day.ts), started as
    /// `qqdocs` is: with the zone in TZ, in an empty directory.
    /// ICU_TIMEZONE_FILES_DIR, when the test has it, goes to the runtime too:
    /// on macOS it points the system's ICU at another edition of its data.
    fn ask_the_runtime(zone: &str, seconds: &[i64], fresh: bool, directory: &std::path::Path) -> Vec<String> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/parity/runtime-day.ts");
        let mut runtime = Command::new("bun")
            .arg(script)
            .current_dir(directory)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", directory)
            .env("TZ", zone)
            .envs(fresh.then_some(("FRESH", "1")))
            .envs(std::env::var_os("ICU_TIMEZONE_FILES_DIR").map(|dir| ("ICU_TIMEZONE_FILES_DIR", dir)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("this test needs bun on PATH");
        let asked: String = seconds.iter().map(|second| format!("{}\n", second * 1000)).collect();
        // The script reads every question before it answers the first.
        runtime.stdin.take().unwrap().write_all(asked.as_bytes()).unwrap();
        let output = runtime.wait_with_output().unwrap();
        assert!(output.status.success(), "bun failed for {zone}");
        let answers: Vec<String> = String::from_utf8(output.stdout).unwrap().lines().map(str::to_string).collect();
        assert_eq!(answers.len(), seconds.len(), "{zone}: as many answers as questions");
        answers
    }

    /// What came of comparing one zone with the runtime.
    struct Found {
        name: String,
        compared: usize,
        /// Moments read differently, and by how many seconds the runtime's
        /// wall clock was ahead there.
        differing: Vec<(i64, i64, String)>,
        /// Differences that went away when the runtime was asked afresh.
        remembered_wrongly: usize,
        /// A listed zone on which the runtime differs nowhere any more.
        listed_for_nothing: bool,
    }

    fn compare_with_the_runtime(name: &str, directory: &std::path::Path) -> Found {
        let zone = Zone::named(name).unwrap_or_else(|| panic!("{name}: not read"));
        let seconds = moments(&zone);
        let answers = ask_the_runtime(name, &seconds, false, directory);
        let suspects: Vec<(i64, String)> =
            seconds.iter().zip(&answers).filter(|(second, theirs)| written(wall(&zone.zone, **second)) != **theirs).map(|(second, _)| (*second, String::new())).collect();
        let again = ask_the_runtime(name, &suspects.iter().map(|(second, _)| *second).collect::<Vec<_>>(), true, directory);
        let mut differing = Vec::new();
        for ((second, _), theirs) in suspects.iter().zip(&again) {
            let mine = wall(&zone.zone, *second);
            if written(mine) == *theirs {
                continue;
            }
            let read: jiff::civil::DateTime = theirs.replace(' ', "T").parse().unwrap_or_else(|_| panic!("{name}: the runtime wrote {theirs:?}"));
            let ahead = read.duration_since(mine).as_secs();
            differing.push((*second, ahead, format!("{} here, {theirs} in the runtime", written(mine))));
        }
        let listed_for_nothing = !zone.stretches.is_empty() && differing.is_empty();
        Found { name: name.to_string(), compared: seconds.len(), remembered_wrongly: suspects.len() - differing.len(), differing, listed_for_nothing }
    }

    /// Every zone name in the database compiled into the binary, against the
    /// JavaScript runtime (bun, which has to be on PATH): the local time
    /// every 31 hours from 1970 to 2099, and around every clock change.
    /// Where the two differ, the zone, the stretch of time and how far apart
    /// they are have to be listed in `READ_DIFFERENTLY_BY_THE_RUNTIME`, so
    /// that the binary does not answer a day that the runtime reads
    /// otherwise.
    ///
    /// When this fails because the runtime or the `jiff-tzdb` crate has
    /// moved to another edition of the time zone database, put the lines it
    /// prints into the list. It takes a minute or two.
    #[cfg(unix)]
    #[test]
    fn every_zone_is_read_as_the_runtime_reads_it() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Mutex;
        let names: Vec<String> = jiff::tz::TimeZoneDatabase::bundled().available().map(|name| name.as_str().to_string()).collect();
        assert!(names.len() > 500, "the database has {} zones", names.len());
        let directory = std::env::temp_dir().join(format!("qqdocs-zones-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let next = AtomicUsize::new(0);
        let found: Mutex<Vec<Found>> = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(8) {
                scope.spawn(|| {
                    while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let zone = compare_with_the_runtime(name, &directory);
                        found.lock().unwrap().push(zone);
                    }
                });
            }
        });
        let _ = std::fs::remove_dir_all(&directory);

        let mut found = found.into_inner().unwrap();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        let compared: usize = found.iter().map(|zone| zone.compared).sum();
        let remembered: usize = found.iter().map(|zone| zone.remembered_wrongly).sum();
        println!("{} zones, {compared} local times compared with the runtime ({remembered} read right only when asked afresh)", found.len());
        assert!(found.len() == names.len() && compared > 10_000_000, "too little was compared: {} zones, {compared} answers", found.len());
        for zone in found.iter().filter(|zone| zone.listed_for_nothing) {
            println!("{} is listed as read differently, but this runtime agrees on it everywhere", zone.name);
        }
        let mut wrong = Vec::new();
        for zone in &found {
            let listed = Zone::named(&zone.name).unwrap();
            // Moments that differ less than 400 days apart are one stretch:
            // a difference that comes back every winter is one line.
            let mut stretches: Vec<(i64, i64, Vec<i64>, &str, bool)> = Vec::new();
            for (second, ahead, example) in &zone.differing {
                let covered = listed.stretches.iter().any(|stretch| stretch.during.contains(second) && stretch.apart.as_ref().is_none_or(|apart| apart.contains(ahead)));
                match stretches.last_mut() {
                    Some((_, until, aheads, _, all_covered)) if second - *until <= 400 * 86400 => {
                        *until = second + 1;
                        if !aheads.contains(ahead) {
                            aheads.push(*ahead);
                        }
                        *all_covered &= covered;
                    }
                    _ => stretches.push((*second, second + 1, vec![*ahead], example.as_str(), covered)),
                }
            }
            for (from, until, aheads, example, covered) in stretches {
                if !covered {
                    let iso = |second: i64| Timestamp::from_second(second).unwrap().to_string();
                    wrong.push(format!("    (\"{}\", \"{}\", \"{}\", &{aheads:?}), // e.g. {example}", zone.name, iso(from), iso(until)));
                }
            }
        }
        assert!(wrong.is_empty(), "the runtime reads these differently, and they are not listed in READ_DIFFERENTLY_BY_THE_RUNTIME:\n{}", wrong.join("\n"));
        // On macOS the binary answers only where the system's edition of the
        // data is one that was compared (compared_data).
        #[cfg(target_os = "macos")]
        {
            let edition = match std::env::var_os("ICU_TIMEZONE_FILES_DIR") {
                Some(dir) => edition_of(std::path::Path::new(&dir)),
                None => system_edition(),
            };
            println!("the runtime's time zone data here: edition {}", edition.as_deref().unwrap_or("unknown"));
            match edition {
                Some(edition) => assert!(
                    MACOS_EDITIONS_COMPARED.contains(&edition.as_str()),
                    "every zone agrees with edition {edition} of the time zone data, which this Mac's ICU reads; the binary leaves the day to the runtime on a Mac with it until {edition:?} is added to MACOS_EDITIONS_COMPARED"
                ),
                None => panic!("the edition of this Mac's time zone data cannot be told (/var/db/timezone/icutz), and the binary leaves the day to the runtime here"),
            }
        }
    }

    #[test]
    fn the_edition_of_icus_data_is_the_name_of_its_directory() {
        let root = std::env::temp_dir().join(format!("qqdocs-editions-{}", std::process::id()));
        let make = |version: &str, with_data: bool| {
            let icutz = root.join(version).join("icutz");
            std::fs::create_dir_all(&icutz).unwrap();
            if with_data {
                std::fs::write(icutz.join("icutz44l.dat"), b"").unwrap();
            }
            icutz
        };
        assert_eq!(edition_of(&make("2026e.1.0", true)).as_deref(), Some("2026e"));
        assert_eq!(edition_of(&make("2027a", true)).as_deref(), Some("2027a"));
        assert_eq!(edition_of(&make("2026f.1.0", false)), None);
        for odd in ["26e.1.0", "2026.1.0", "2026ee.1.0", "2026E.1.0", "latest"] {
            assert_eq!(edition_of(&make(odd, true)), None, "{odd}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
