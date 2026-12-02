# Sunphase

[English](README.md) · [日本語](README.jp.md) · [中文](README.zh.md)

A general-purpose, extensible date/time parser in Rust.
Calendar calculations use Chrono; pattern matching uses the rust-lang regex crate.
Cargo manages these dependencies automatically. No separate runtime, timezone
database, or language-specific installation is required.
English, Chinese, Hindi, Spanish, Modern Standard Arabic, French, Bengali, Portuguese, Indonesian, Urdu, Russian, German, Japanese, Nigerian Pidgin, Egyptian Arabic, Marathi, Vietnamese, Telugu, Swahili, Hausa, Korean, and universal dates.

## Install once

Requires Rust 1.88 or newer.

```toml
[dependencies]
sunphase = { git = "https://github.com/CubeEarthWorld/sunphase", tag = "v2.0" }
```

Cargo is Rust's standard build/package tool, normally included with Rust.
Add only Sunphase to your manifest; Cargo fetches and builds its dependencies.
After running `cargo fetch --locked` once, `cargo test --offline --locked` works
without network access. Applications built with Sunphase require no Rust or Cargo
installation on the end user's machine.

For smaller binaries that need only built-ins and basic custom patterns, set
`default-features = false`. All 21 languages, Unicode case folding and
`\d`, `\s`, `\w` remain available; optional Unicode property tables are omitted.

## Quick start

```rust
use sunphase::parse;
let results = parse("tomorrow at 3pm").unwrap();
println!("{}", results[0].date);
```

This convenience call uses the current **UTC** clock. Rust std does not expose
the machine's local timezone. For local wall time, a custom timezone, tests,
historical/future dates, or Wasm, supply the exact reference below. The parser
never silently guesses a local timezone.

## Any reference date or time

```rust
use sunphase::{DateTime, Options, parse_with};

let mut options = Options::new(DateTime::parse("2021-02-04T09:30:12.123456").unwrap());
options.languages = &["en"];
let results = parse_with("next Tuesday", &options).unwrap();
assert_eq!(results[0].date.to_string(), "2021-02-09 00:00:00");
```

`DateTime` / `NaiveDateTime` are convenient microsecond wall-clock types
backed by Chrono's checked Gregorian calendar. Create them from ISO text, Unix microseconds
(`DateTime::from_timestamp_micros`), calendar fields
(`NaiveDate::from_ymd_opt(...).and_hms_opt(...)`), or a caller-supplied standard
`SystemTime` (`DateTime::from_system_time(SystemTime::now())`). Negative Unix
values, leap years, fractional seconds, and fixed ISO offsets are supported.
Dates cover years −262142 through +262142. Precision is one microsecond;
longer fractional input is truncated to microseconds.

## 21 languages, same API

With reference `2025-02-08T11:05:00`, use the corresponding language code:

| Code | Language | Input | Result |
|---|---|---|---|
| `en` | English | `tomorrow at 3pm` | 2025-02-09 15:00 |
| `zh` | 中文 | `三月七号上午九点` | 2025-03-07 09:00 |
| `hi` | हिन्दी | `अगले सोमवार` | 2025-02-10 00:00 |
| `es` | Español | `mañana a las 15:00` | 2025-02-09 15:00 |
| `ar` | العربية | `غدا الساعة 3 مساء` | 2025-02-09 15:00 |
| `fr` | Français | `demain à 15h00` | 2025-02-09 15:00 |
| `bn` | বাংলা | `আগামীকাল বিকাল ৩টা` | 2025-02-09 15:00 |
| `pt` | Português | `amanhã às 15:00` | 2025-02-09 15:00 |
| `id` | Bahasa Indonesia | `besok pukul 15:00` | 2025-02-09 15:00 |
| `ur` | اردو | `کل شام 3 بجے` | 2025-02-09 15:00 |
| `ru` | Русский | `завтра в 15:00` | 2025-02-09 15:00 |
| `de` | Deutsch | `morgen um 15:00 Uhr` | 2025-02-09 15:00 |
| `ja` | 日本語 | `明日12時14分` | 2025-02-09 12:14 |
| `pcm` | Nigerian Pidgin | `tomorrow for 3pm` | 2025-02-09 15:00 |
| `arz` | مصري (Egyptian Arabic) | `بكرة الساعة 3 العصر` | 2025-02-09 15:00 |
| `mr` | मराठी | `उद्या दुपारी 3 वाजता` | 2025-02-09 15:00 |
| `vi` | Tiếng Việt | `ngày mai lúc 15:00` | 2025-02-09 15:00 |
| `te` | తెలుగు | `రేపు సాయంత్రం` | 2025-02-09 12:00 |
| `sw` | Kiswahili | `kesho saa 9 alasiri` | 2025-02-09 15:00 |
| `ha` | Hausa | `gobe da karfe 3 na yamma` | 2025-02-09 15:00 |
| `ko` | 한국어 | `내일 오후 3시` | 2025-02-09 15:00 |

```rust
use sunphase::{DateTime, Options, Parser};
let parser = Parser::default();
let mut options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
options.languages = &["ja", "en", "zh"]; // mixed-language input
let input = "明日午後３時３０分";
let matches = parser.parse(input, &options).unwrap();
assert_eq!(matches[0].date.to_string(), "2025-02-09 15:30:00");
assert_eq!(&input[matches[0].start..matches[0].end], input);
```

Default languages: `en`, `ja`, `zh`. Restrict to one code or select any combination.
Caller-owned languages can override built-ins. Unknown codes are ignored;
universal dates and `10:10` remain available regardless of language selection.

## Features and examples

The original public parsing features are preserved with Rust APIs:

| Feature | Example | Behavior with the same February 8 reference |
|---|---|---|
| Relative day | `today`, `tomorrow`, `明日`, `三天后` | resolve against the supplied reference |
| Bare time | `10:10` | next occurrence: February 9 at 10:10 |
| Calendar composition | `next month on the 21st at 2pm` | March 21 at 14:00 |
| Named weekday | `next Tuesday`, `来週火曜14時14分` | shared weekday/week resolver |
| Nth weekday | `el tercer lunes de marzo` | March 17 |
| Range | `next week`, `march`, `3日以内` | one result per day with `range = true` |
| ISO datetime | `2025-03-07T10:10:00+09:00` | March 7 at 01:10 UTC |
| Date / time | `2025/03/07 10:10` | adjacent compatible components combine |
| Browser date | `Fri Mar 07 2025 10:10:00 GMT+0900` | March 7 at 01:10 UTC |
| Full-width digits | `明日午後３時３０分` | same date, original source positions |

### Ranges and week start

```rust
use sunphase::{DateTime, Options, parse_with};
let mut options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
options.languages = &["en"];
options.range = true;
options.week_start = 1; // ISO: Monday=1, Sunday=7 (default)
let week = parse_with("next week", &options).unwrap();
assert_eq!(week.len(), 7);
assert_eq!(week[0].date.to_string(), "2025-02-10 00:00:00");
```

Use `Parser::parse_ranges` to keep each range as one match instead of allocating
a result per day. `date` is its first day and `range_days` is its checked length.
With `range = false`, it returns the same point results as `parse`.

```rust
use sunphase::{DateTime, Options, Parser};
let mut options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
options.range = true;
let week = Parser::default().parse_ranges("next week", &options).unwrap();
assert_eq!(week.len(), 1);
assert_eq!(week[0].range_days, Some(7));
```

Range mode selects non-overlapping expressions and expands named week/month/
within-day spans. `Match.range_type` and `Match.range_days` expose their metadata.
Point mode selects the longest, most specific expression.

### Fixed timezone offset

```rust
use sunphase::{DateTime, Options, parse_with};
let mut options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
options.offset_minutes = 480; // UTC+8
assert_eq!(parse_with("明天", &options).unwrap()[0].date.to_string(),
           "2025-02-09 08:00:00");
```

`offset_minutes` shifts the resolved result; it does not load a timezone or
change the reference. Convert host-local time to reference wall-clock fields
in your application. Fixed offsets are supported; named timezone/DST rules
belong to the host.

## Extend without changing the engine

```rust
use sunphase::{Component, DateTime, Language, Options, Parser, Pattern};
let pattern = Pattern::custom(r"(?i)after ([0-9]+) sleeps", |captures, _| {
    Some(vec![Component::RelativeDay(captures.get(1)?.as_str().parse().ok()?)])
}).unwrap();
let parser = Parser {
    languages: vec![Language::new("demo", r"^\s*$", vec![pattern])],
};
let mut options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
options.languages = &["demo"];
assert_eq!(parser.parse("after 2 sleeps", &options).unwrap()[0].date.to_string(),
           "2025-02-10 00:00:00");
```

Vocabulary/patterns emit components; composition, validation, ranking and date
resolution stay shared. Built-ins initialize lazily once. Reuse `Parser` for
caller-owned extensions. The rust-lang regex engine avoids exponential
backtracking; [pattern syntax and extension details](docs/EXTENDING.md).

## Correctness and portability

Invalid calendar dates and times are rejected instead of overflowing. A bare
31st searches for the next month containing that day; February 29 without a
year selects the next leap year. Arithmetic is checked. Range expansion is
limited to 36,600 days per expression, with an explicit error above the limit.
Spans are **UTF-8 byte offsets into the original input**, including emoji and
full-width digits.
Native and `wasm32-unknown-unknown` use the same pure parser. `parse_with` works
without a host clock; convenience `parse` returns `ClockUnavailable` on Wasm.

## Run every example and test

```sh
cargo fetch --locked
cargo run --offline --locked --example usage
cargo test --offline --locked
cargo clippy --offline --all-targets --locked -- -D warnings
cargo check --offline --locked --target wasm32-unknown-unknown
cargo tree --offline --locked
```

Tests cover 250 parsing cases plus calendar,
Unicode, custom-pattern and input-boundary regressions. Fixtures are compiled
Rust data: no JSON parser, generator or Python install is needed to run them.
See [changes](CHANGELOG.md),
and [runnable multilingual examples](examples/usage.rs). BSD-3-Clause license.
