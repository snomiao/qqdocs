#!/usr/bin/env bun
// What the JavaScript runtime makes of local time, for the test in
// rs/src/zone.rs that compares every time zone the binary reads with it
// (`cargo test` in rs/).
//
//   TZ=<zone> bun rs/parity/runtime-day.ts < questions > answers
//
// It is started once per zone with TZ set, as `qqdocs` is. One question a
// line, the milliseconds since 1970; one answer a line, the local time as
// localDateStr() in src/index.ts reads it (getFullYear, getMonth, getDate),
// with the time of day after it: `YYYY-MM-DD HH:MM:SS`.
//
// With FRESH set, the zone is set again before every question: the runtime
// remembers the clock changes it has come across, and a process that asks
// thousands of questions in a row can get one wrong that a process asking
// one (`qqdocs`) gets right. The test asks again so for what differs.

import { setTimeZone } from "bun:jsc";

const zone = process.env.TZ;
if (!zone) throw new Error("TZ has to name the zone");
const fresh = Boolean(process.env.FRESH);

const pad = (n: number) => String(n).padStart(2, "0");
const answers: string[] = [];
for (const line of (await Bun.stdin.text()).split("\n")) {
  if (!line) continue;
  if (fresh) setTimeZone(zone);
  const d = new Date(Number(line));
  answers.push(`${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`);
}
// Bun.write waits until everything is written; console.log may not.
await Bun.write(Bun.stdout, answers.map((answer) => `${answer}\n`).join(""));
