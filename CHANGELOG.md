# 2.1.0 (2026-12-03)
- Replace `ISO` regex and triple-parsing in `NaiveDateTime::parse` with a pure-ASCII byte parser (13.5x faster, supports unsigned 5-6 digit years, removes `LazyLock<Regex>`).
- Prefilter pattern scans with `Regex::find_at` before `captures_at` and fast-path unguarded word-table patterns, cutting per-call heap allocations by 80-99% and speeding up parsing by 1.4x-3.7x.
- Fix greedy `.*` and unvalidated weekday in `universal_rfc`, preventing cross-line match swallowing and quadratic scans.
- Skip contiguous CJK numeral runs in `parse_impl`, eliminating quadratic scans and rejecting invalid kanji-number suffixes (`九九月`, `百五日`, `五十時`).
- Spill `range = true` overlap checks past 8 matches to a `BTreeMap` for $O(N \log N)$ scaling on large documents.
- Apply Why3-verified (21/21 Z3 goals) optimizations: closed-form `is_leap`/`month_days`, O(1) `next_leap_year` and day-only rollover, direct `nth` day arithmetic, branchless `VALID_SLOTS` LUT, `normalize` ASCII fast path, and byte-level `utf16_len`.
- Remove ~110 lines of unreachable legacy `build()` arms, deduplicate shared helpers across language modules (`ar`/`arz`, `parse_2_or_4_year`, `cap_triple`, `parse_ap`, `invalid_date_sentinel`), and exclude `tests/**` from packaged crate `include` (-822 KB).
- Strengthen static checks: `#![forbid(unsafe_code)]`, `[lints.rust]`/`[lints.clippy]`, compile-time `const` calendar assertions, static invariant tests across all 22 languages / 617 patterns, and CI `clippy --no-default-features` + `cargo doc -D warnings`.

# 2.0.0 (2026-12-03)
- Add 14 built-in languages (`ar`, `fr`, `bn`, `pt`, `id`, `ur`, `de`, `pcm`, `arz`, `mr`, `vi`, `te`, `sw`, `ha`), bringing total built-in coverage to 21 languages plus `universal`.
- Generalize input digit normalization and `remap_span` for fullwidth, Arabic-Indic, Extended Arabic-Indic, Devanagari, Bengali, and Telugu digits.
- Audit and expand existing 7 languages (`en`, `ja`, `zh`, `es`, `hi`, `ko`, `ru`) and `universal` boundary guards.
- Add `Pattern::with_builder` and shared language parsing helpers (`src/languages/mod.rs`).
- Optimize hot paths with Why3-verified streaming best-candidate tracking, ASCII `utf16_len` fast path, allocation-free day search, and single-format `NaiveDateTime::parse` dispatch.
- Harden `Language::new` against invalid or empty-matching glue regexes, reject out-of-range `within` spans early, guard German `ap_m` byte indexing, handle decomposed Vietnamese `kìa` only in the tail, and prevent overflow in `pcm` minute shifts.

# 1.2.0 (2026-11-26)
- Harden `Pattern::accepts` against non-participating optional guard groups.
- Use `checked_neg` for negated numeric offsets in `build()`.
- Delegate `NaiveDateTime::to_rfc3339` directly to Chrono's formatter and
  document its UTC `+00:00` / `0000..=9999` year contract.
- Preserve first-match tie-breaking in `!options.range` mode.

# 1.1.0 (2026-11-26)
- Share compiled guard and `colonTime` regexes across built-in languages,
  reducing cold initialization memory allocations.
- Replace per-token heap `Vec<Component>` and range `BTreeMap` allocations with
  inline component storage and stack-allocated overlap checks; skip sorting and
  overlap checks when `range = false` or at most one candidate exists.
- Precompute pattern capture indices and avoid unnecessary lowercase string
  allocations during word lookup.
- Simplify weekday offset arithmetic and `Expression::accepts` bitmask logic
  with equivalence verified in Why3 (Z3 4.13.3).
- Reject uppercase trailing letters in `en_ordinalDay`, `en_timeAmPm`,
  `es_dayMonth`, and `ru_dayMonth` guards.

# 1.0.1 (2026-11-01)
- Remove redundant candidate storage, field validation and ISO normalization;
  keep built-in glue anchoring in the shared language constructor.
- Resolve calendar-week weekdays against `week_start` for past weeks too.
  For example, on 2025-02-08, `先週火曜14時` is 2025-01-28 at 14:00;
  unqualified `last Tuesday` still means the most recent Tuesday.
- Reject overflowing minutes instead of treating them as omitted.
- Require custom-language glue to match the entire gap between tokens.
- Keep one pending token per pattern and index selected spans to avoid
  redundant overlapping searches and quadratic range overlap checks.
- Remove the unused JSON copy of all 250 compiled Rust test cases.

# 1.0.0 (2026-10-07)

- Multilingual natural-language date and time parsing in Rust.
- Seven languages, universal dates, composition and custom language builders.
- Chrono-backed Gregorian calendar and rust-lang regex pattern matching.
- Microsecond wall clocks, arbitrary reference dates and fixed ISO offsets.
- Convenient `parse`, configurable `parse_with` and multilingual examples.
- Checked date arithmetic, invalid-date rejection and bounded ranges.
- Compact range results with checked endpoints through `Parser::parse_ranges`.
- English and Spanish ordinal weekdays share the validated weekday resolver.
- Correct month-end searches, Korean offsets and Sino-Korean numerals.
- Original UTF-8 spans survive emoji and full-width digits.
- Correct sub-microsecond rounding before the Unix epoch.
- Bounded pattern compilation with Unicode properties and scoped flags.
- Native and Wasm support; Rust 1.88 minimum, tested in CI.
