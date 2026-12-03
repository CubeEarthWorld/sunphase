#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
//! Multilingual component recognition, composition and calendar resolution.
//! Compile a [`Parser`] once and reuse it. Dates are timezone-free wall clocks;
//! ISO offsets are converted to UTC. Result offsets are UTF-8 byte offsets.
mod calendar;
use calendar::Duration;
pub use calendar::{DateError, DateTime, NaiveDate, NaiveDateTime};
pub use regex::{Captures, Error as PatternError, Match as Capture};
use regex::{Regex, RegexBuilder};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    sync::{LazyLock, Mutex},
};
pub mod languages;
mod resolve;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    Year(i32),
    YearOffset(i32),
    Month(i32),
    MonthOffset(i32),
    Day(i32),
    Weekday(i32),
    RelativeDay(i32),
    Week(i32, bool),
    Weekend,
    Time(i32, Option<i32>, Option<bool>),
    Meridiem(bool),
    Within(i32),
    Instant(NaiveDateTime),
    Nth(i32, i32, i32),
}
impl Component {
    fn slots(self) -> u8 {
        match self {
            Self::Year(_) | Self::YearOffset(_) => 1,
            Self::Month(_) | Self::MonthOffset(_) => 2,
            Self::Day(_) => 4,
            Self::Weekday(_) => 8,
            Self::Time(_, _, pm) => 16 | if pm.is_some() { 32 } else { 0 },
            Self::Meridiem(_) => 32,
            Self::RelativeDay(_) => 64,
            Self::Week(_, _) => 128,
            Self::Weekend => 136,
            Self::Nth(..) => 207,
            Self::Within(_) | Self::Instant(_) => 255,
        }
    }
    fn score(self) -> i32 {
        match self {
            Self::Year(_) => 4,
            Self::Instant(_) => 12,
            Self::Nth(..) => 10,
            Self::Meridiem(_) => 0,
            Self::Time(_, minute, _) => 2 + i32::from(minute.is_some()),
            _ => 3,
        }
    }
    fn valid(self) -> bool {
        match self {
            Self::Month(v) => (1..=12).contains(&v),
            Self::Day(v) => (1..=31).contains(&v),
            Self::Weekday(v) => (1..=7).contains(&v),
            Self::Within(v) => v >= 0,
            Self::Nth(n, w, m) => {
                (n == -1 || (1..=5).contains(&n)) && (1..=7).contains(&w) && (1..=12).contains(&m)
            }
            Self::Time(h, m, _) => (0..24).contains(&h) && m.is_none_or(|m| (0..60).contains(&m)),
            _ => true,
        }
    }
}

pub type Builder = fn(&Captures<'_>, NaiveDateTime) -> Option<Vec<Component>>;

static GUARD_CACHE: LazyLock<Mutex<HashMap<&'static str, Regex>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static COLON_TIME_RE: LazyLock<Regex> = LazyLock::new(|| compile("([0-9]{1,2}):([0-9]{2})"));

fn compile_guard(s: &'static str) -> Regex {
    if let Some(re) = GUARD_CACHE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(s)
        .cloned()
    {
        return re;
    }
    let re = compile(&format!("^(?:{s})"));
    let mut cache = GUARD_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache.entry(s).or_insert(re).clone()
}

pub struct Pattern {
    name: &'static str,
    regex: Regex,
    guards: Vec<(usize, bool, Regex)>,
    captures: Vec<usize>,
    words: &'static [(&'static str, &'static [Component])],
    builder: Option<Builder>,
}
impl Pattern {
    pub(crate) fn new(
        name: &'static str,
        source: &str,
        guards: &[(&'static str, bool, &'static str)],
        words: &'static [(&'static str, &'static [Component])],
    ) -> Self {
        let regex = if name.ends_with("_colonTime") {
            COLON_TIME_RE.clone()
        } else {
            compile(source)
        };
        let captures = if words.is_empty() {
            regex
                .capture_names()
                .enumerate()
                .filter_map(|(idx, cname)| {
                    cname.is_none_or(|n| !n.starts_with("guard")).then_some(idx)
                })
                .collect()
        } else {
            Vec::new()
        };
        let guards = compile_guards(&regex, guards);
        Self {
            name,
            regex,
            guards,
            captures,
            words,
            builder: None,
        }
    }
    pub(crate) fn with_builder(
        name: &'static str,
        source: &str,
        guards: &[(&'static str, bool, &'static str)],
        builder: Builder,
    ) -> Self {
        let regex = compile(source);
        let guards = compile_guards(&regex, guards);
        Self {
            name,
            regex,
            guards,
            captures: Vec::new(),
            words: &[],
            builder: Some(builder),
        }
    }
    /// Add a component recognizer. Rust regex syntax deliberately excludes
    /// backtracking/lookaround. Use the builder to reject unwanted captures.
    pub fn custom(source: &str, builder: Builder) -> Result<Self, PatternError> {
        Ok(Self {
            name: "custom",
            regex: compile_checked(source)?,
            guards: vec![],
            captures: vec![],
            words: &[],
            builder: Some(builder),
        })
    }
    fn accepts(&self, c: &Captures<'_>, text: &str) -> bool {
        self.guards.iter().all(|(idx, behind, regex)| {
            let Some(m) = c.get(*idx) else {
                return true;
            };
            let at = m.start();
            if *behind {
                text[..at]
                    .chars()
                    .next_back()
                    .is_none_or(|ch| !regex.is_match(ch.encode_utf8(&mut [0; 4])))
            } else {
                !regex.is_match(&text[at..])
            }
        })
    }
}
fn compile_guards(
    regex: &Regex,
    guards: &[(&'static str, bool, &'static str)],
) -> Vec<(usize, bool, Regex)> {
    guards
        .iter()
        .map(|&(gname, behind, s)| {
            let idx = regex
                .capture_names()
                .position(|n| n == Some(gname))
                .expect("guard capture exists in pattern");
            (idx, behind, compile_guard(s))
        })
        .collect()
}
fn compile(s: &str) -> Regex {
    compile_checked(s).expect("valid language pattern")
}
fn compile_checked(s: &str) -> Result<Regex, PatternError> {
    if s.len() > 64 * 1024 {
        return Err(PatternError::Syntax("pattern exceeds 64 KiB".into()));
    }
    RegexBuilder::new(s)
        .nest_limit(64)
        .size_limit(8 * 1024 * 1024)
        .build()
}
pub struct Language {
    pub code: &'static str,
    glue: Regex,
    pub patterns: Vec<Pattern>,
}
impl Language {
    pub fn new(code: &'static str, glue: &str, patterns: Vec<Pattern>) -> Self {
        // Validate `glue` standalone first so unbalanced parens like `)|(?:` cannot escape `\A(?:...)\z`.
        let glue = compile_checked(glue)
            .and_then(|_| compile_checked(&format!(r"\A(?:{glue})\z")))
            .unwrap_or_else(|_| compile(r"\A[^\s\S]\z"));
        Self {
            code,
            glue,
            patterns,
        }
    }
    fn word(&self, suffix: &str, word: &str) -> Option<i32> {
        self.patterns
            .iter()
            .find(|p| p.name.ends_with(suffix))?
            .words
            .iter()
            .find(|(w, _)| eq_word(word, w))
            .and_then(|(_, cs)| match cs.first()? {
                Component::Month(n) | Component::Weekday(n) => Some(*n),
                _ => None,
            })
    }
}
const BUILTIN_CODES: [&str; 22] = [
    "en",
    "ja",
    "zh",
    "es",
    "hi",
    "ko",
    "ru",
    "ar",
    "fr",
    "bn",
    "pt",
    "id",
    "ur",
    "de",
    "pcm",
    "arz",
    "mr",
    "vi",
    "te",
    "sw",
    "ha",
    "universal",
];
static BUILTINS: [LazyLock<Language>; 22] = [
    LazyLock::new(languages::en::language),
    LazyLock::new(languages::ja::language),
    LazyLock::new(languages::zh::language),
    LazyLock::new(languages::es::language),
    LazyLock::new(languages::hi::language),
    LazyLock::new(languages::ko::language),
    LazyLock::new(languages::ru::language),
    LazyLock::new(languages::ar::language),
    LazyLock::new(languages::fr::language),
    LazyLock::new(languages::bn::language),
    LazyLock::new(languages::pt::language),
    LazyLock::new(languages::id::language),
    LazyLock::new(languages::ur::language),
    LazyLock::new(languages::de::language),
    LazyLock::new(languages::pcm::language),
    LazyLock::new(languages::arz::language),
    LazyLock::new(languages::mr::language),
    LazyLock::new(languages::vi::language),
    LazyLock::new(languages::te::language),
    LazyLock::new(languages::sw::language),
    LazyLock::new(languages::ha::language),
    LazyLock::new(languages::universal::language),
];
/// Parser with caller-owned languages; built-ins compile lazily once.
#[derive(Default)]
pub struct Parser {
    pub languages: Vec<Language>,
}
#[derive(Clone, Debug)]
pub struct Options<'a> {
    pub reference: NaiveDateTime,
    pub languages: &'a [&'a str],
    pub range: bool,
    pub week_start: u8,
    pub offset_minutes: i32,
}
impl Options<'_> {
    pub fn new(reference: NaiveDateTime) -> Self {
        Self {
            reference,
            languages: &["en", "ja", "zh"],
            range: false,
            week_start: 7,
            offset_minutes: 0,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub start: usize,
    pub end: usize,
    pub date: NaiveDateTime,
    pub range_type: Option<&'static str>,
    pub range_days: Option<i32>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    ClockUnavailable,
    InvalidWeekStart,
    DateOutOfRange,
    RangeTooLarge,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}

/// Parse with today's UTC clock and the default languages (en, ja, zh).
/// For local time, a historical clock, or Wasm, use [`parse_with`].
pub fn parse(text: &str) -> Result<Vec<Match>, Error> {
    parse_with(
        text,
        &Options::new(DateTime::now_utc().ok_or(Error::ClockUnavailable)?),
    )
}
/// Parse with explicit options. Built-ins are initialized once and reused.
pub fn parse_with(text: &str, options: &Options<'_>) -> Result<Vec<Match>, Error> {
    Parser::default().parse(text, options)
}
#[derive(Debug)]
enum CompVec {
    Inline([Component; 2], u8),
    Heap(Vec<Component>),
}
impl CompVec {
    fn from_slice(s: &[Component]) -> Self {
        if s.len() <= 2 {
            let mut buf = [Component::Weekend; 2];
            buf[..s.len()].copy_from_slice(s);
            Self::Inline(buf, s.len() as u8)
        } else {
            Self::Heap(s.to_vec())
        }
    }
    fn from_vec(v: Vec<Component>) -> Self {
        if v.len() <= 2 {
            Self::from_slice(&v)
        } else {
            Self::Heap(v)
        }
    }
    fn extend(&mut self, other: Self) {
        let slice = &*other;
        match self {
            Self::Inline(buf, len) if (*len as usize) + slice.len() <= 2 => {
                let start = *len as usize;
                buf[start..start + slice.len()].copy_from_slice(slice);
                *len += slice.len() as u8;
            }
            Self::Heap(v) => v.extend_from_slice(slice),
            Self::Inline(buf, len) => {
                let mut v = Vec::with_capacity((*len as usize) + slice.len());
                v.extend_from_slice(&buf[..*len as usize]);
                v.extend_from_slice(slice);
                *self = Self::Heap(v);
            }
        }
    }
}
impl std::ops::Deref for CompVec {
    type Target = [Component];
    fn deref(&self) -> &[Component] {
        match self {
            Self::Inline(buf, len) => &buf[..*len as usize],
            Self::Heap(v) => v,
        }
    }
}
impl<'a> IntoIterator for &'a CompVec {
    type Item = &'a Component;
    type IntoIter = std::slice::Iter<'a, Component>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Debug)]
struct Expression {
    start: usize,
    end: usize,
    slots: u8,
    score: i32,
    components: CompVec,
}
// Proved equivalent to slot-compatibility rules via Why3 (lib_opt.mlw).
const VALID_SLOTS: [u64; 4] = {
    let mut lut = [0u64; 4];
    let mut s = 0usize;
    while s < 256 {
        let ok = (s & 207) == 207
            || if s & 64 != 0 {
                s & !(64 | 16 | 32) == 0
            } else if s & 128 != 0 {
                s & !(128 | 8 | 16 | 32) == 0
            } else {
                true
            };
        if ok {
            lut[s >> 6] |= 1u64 << (s & 63);
        }
        s += 1;
    }
    lut
};
impl Expression {
    fn new(start: usize, end: usize, components: CompVec) -> Self {
        Self {
            start,
            end,
            slots: components.iter().fold(0, |s, c| s | c.slots()),
            score: components.iter().map(|c| c.score()).sum(),
            components,
        }
    }
    fn accepts(&self, other: &Self) -> bool {
        if self.slots & other.slots != 0 {
            return false;
        }
        let s = (self.slots | other.slots) as usize;
        (VALID_SLOTS[s >> 6] >> (s & 63)) & 1 != 0
    }
}
impl Parser {
    /// Return one match per day for date ranges.
    pub fn parse(&self, text: &str, options: &Options<'_>) -> Result<Vec<Match>, Error> {
        self.parse_impl(text, options, true)
    }
    /// Keep ranges compact: `range_days` is the number of consecutive days
    /// beginning at `date`. With `Options::range = false`, behaves like `parse`.
    /// The entire range is checked, including its final date after the offset.
    pub fn parse_ranges(&self, text: &str, options: &Options<'_>) -> Result<Vec<Match>, Error> {
        self.parse_impl(text, options, false)
    }
    fn parse_impl(
        &self,
        text: &str,
        options: &Options<'_>,
        expand: bool,
    ) -> Result<Vec<Match>, Error> {
        if ![1, 7].contains(&options.week_start) {
            return Err(Error::InvalidWeekStart);
        }
        if text.is_empty() {
            return Ok(vec![]);
        }
        let (normalized, digit_deltas) = normalize(text);
        let codes = if options.languages.is_empty() {
            &["en", "ja", "zh"][..]
        } else {
            options.languages
        };
        let mut candidates = Vec::new();
        let mut best: Option<(Match, usize, i32)> = None;
        let mut record = |m: Match, score: i32| {
            if options.range {
                candidates.push((m, score));
                return;
            }
            // Proved equivalent to min_by_key + encode_utf16 via Why3 (single_best_equiv, ascii_utf16_len_equiv).
            let len = utf16_len(&normalized[m.start..m.end]);
            let better = match &best {
                None => true,
                Some((b, b_len, b_score)) => {
                    len > *b_len
                        || (len == *b_len
                            && (score > *b_score || (score == *b_score && m.start < b.start)))
                }
            };
            if better {
                best = Some((m, len, score));
            }
        };
        let mut tokens: Vec<(Option<Expression>, usize)> = Vec::new();
        for (index, code) in codes
            .iter()
            .copied()
            .chain(std::iter::once("universal"))
            .enumerate()
        {
            if codes
                .iter()
                .position(|&c| c == code)
                .is_some_and(|first| first < index)
            {
                continue;
            }
            let language = self.languages.iter().find(|l| l.code == code).or_else(|| {
                let index = BUILTIN_CODES.iter().position(|&c| c == code)?;
                Some(&*BUILTINS[index])
            });
            let Some(lang) = language else { continue };
            tokens.clear();
            tokens.resize_with(lang.patterns.len(), || (None, 0));
            let mut last_end = 0;
            let mut current: Option<Expression> = None;
            loop {
                // Keep one candidate per pattern; skip spans already covered by a chosen token.
                for ((token, at), p) in tokens.iter_mut().zip(&lang.patterns) {
                    if token.as_ref().is_some_and(|t| t.start >= last_end) {
                        continue;
                    }
                    *token = None;
                    *at = (*at).max(last_end);
                    while *at < normalized.len() {
                        // Use find_at first to avoid allocating CaptureLocations on non-matches.
                        let Some(m) = p.regex.find_at(&normalized, *at) else {
                            *at = normalized.len();
                            break;
                        };
                        let Some(ch) = normalized[m.start()..].chars().next() else {
                            *at = normalized.len();
                            break;
                        };
                        *at = m.start()
                            + if ch.is_ascii_digit() {
                                normalized[m.start()..]
                                    .bytes()
                                    .take_while(|b| b.is_ascii_digit())
                                    .count()
                            } else if is_cjk_numeral(ch) {
                                normalized[m.start()..]
                                    .chars()
                                    .take_while(|&c| is_cjk_numeral(c))
                                    .map(char::len_utf8)
                                    .sum()
                            } else {
                                ch.len_utf8()
                            };
                        if m.is_empty() {
                            continue;
                        }
                        if normalized.as_bytes()[m.start()].is_ascii_digit()
                            && m.start() > 0
                            && normalized.as_bytes()[m.start() - 1].is_ascii_digit()
                        {
                            continue;
                        }
                        let cs =
                            if !p.words.is_empty() && p.guards.is_empty() && p.builder.is_none() {
                                let raw0 = m.as_str();
                                p.words
                                    .iter()
                                    .find(|(w, _)| eq_word(raw0, w))
                                    .map(|(_, cs)| CompVec::from_slice(cs))
                            } else {
                                let Some(c) = p.regex.captures_at(&normalized, m.start()) else {
                                    continue;
                                };
                                if !p.accepts(&c, &normalized) {
                                    continue;
                                }
                                if let Some(b) = p.builder {
                                    b(&c, options.reference).map(CompVec::from_vec)
                                } else {
                                    build(lang, p, &c, options.reference)
                                }
                            };
                        if let Some(cs) =
                            cs.filter(|cs| !cs.is_empty() && cs.iter().all(|c| c.valid()))
                        {
                            *token = Some(Expression::new(m.start(), m.end(), cs));
                            break;
                        }
                    }
                }
                let Some(index) = tokens
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (t, _))| Some((i, t.as_ref()?)))
                    .min_by_key(|(i, t)| (t.start, std::cmp::Reverse(t.end), *i))
                    .map(|(i, _)| i)
                else {
                    break;
                };
                let t = tokens[index].0.take().unwrap();
                last_end = t.end;
                if let Some(e) = current.as_mut() {
                    let gap = &normalized[e.end..t.start];
                    if e.accepts(&t) && (gap.is_empty() || lang.glue.is_match(gap)) {
                        e.end = t.end;
                        e.slots |= t.slots;
                        e.score += t.score;
                        e.components.extend(t.components);
                        continue;
                    }
                }
                if let Some(e) = current.replace(t)
                    && let Some(m) = resolve::resolve(&e, options)?
                {
                    record(m, e.score);
                }
            }
            if let Some(e) = current
                && let Some(m) = resolve::resolve(&e, options)?
            {
                record(m, e.score);
            }
        }
        if !options.range {
            if let Some((mut m, _, _)) = best {
                m.start = remap_span(m.start, &digit_deltas);
                m.end = remap_span(m.end, &digit_deltas);
                let offset = Duration::minutes(i64::from(options.offset_minutes));
                m.date = m
                    .date
                    .checked_add_signed(offset)
                    .ok_or(Error::DateOutOfRange)?;
                return Ok(vec![m]);
            }
            return Ok(vec![]);
        }
        if candidates.len() > 1 {
            candidates.sort_by_cached_key(|(m, s)| {
                (
                    std::cmp::Reverse(utf16_len(&normalized[m.start..m.end])),
                    std::cmp::Reverse(*s),
                    m.start,
                )
            });
        }
        let mut results = Vec::new();
        let mut accepted = [(0usize, 0usize); 8];
        let mut accepted_len = 0usize;
        let mut accepted_map: Option<BTreeMap<usize, usize>> = None;
        let check_overlap = candidates.len() > 1;
        let offset = Duration::minutes(i64::from(options.offset_minutes));
        for (mut m, _) in candidates {
            if check_overlap {
                if let Some(map) = accepted_map.as_mut() {
                    if map
                        .range(..=m.start)
                        .next_back()
                        .is_some_and(|(_, &e)| e > m.start)
                        || map.range(m.start..).next().is_some_and(|(&s, _)| s < m.end)
                    {
                        continue;
                    }
                    map.insert(m.start, m.end);
                } else {
                    if accepted[..accepted_len]
                        .iter()
                        .any(|&(s, e)| m.start < e && s < m.end)
                    {
                        continue;
                    }
                    if accepted_len < accepted.len() {
                        accepted[accepted_len] = (m.start, m.end);
                        accepted_len += 1;
                    } else {
                        let mut map: BTreeMap<usize, usize> = accepted.into_iter().collect();
                        map.insert(m.start, m.end);
                        accepted_map = Some(map);
                    }
                }
            }
            // Normalization changes UTF-8 widths. Return spans into the original.
            m.start = remap_span(m.start, &digit_deltas);
            m.end = remap_span(m.end, &digit_deltas);
            let days = m.range_days.or(match m.range_type {
                Some("week") => Some(7),
                Some("month") => Some(calendar::month_days(m.date.year(), m.date.month()) as i32),
                _ => None,
            });
            m.date = m
                .date
                .checked_add_signed(offset)
                .ok_or(Error::DateOutOfRange)?;
            if let Some(days) = days {
                if !(1..=36600).contains(&days) {
                    return Err(Error::RangeTooLarge);
                }
                if !expand {
                    m.date
                        .checked_add_signed(Duration::days(i64::from(days - 1)))
                        .ok_or(Error::DateOutOfRange)?;
                    m.range_days = Some(days);
                    results.push(m);
                    continue;
                }
                for i in 0..days {
                    results.push(Match {
                        date: m
                            .date
                            .checked_add_signed(Duration::days(i64::from(i)))
                            .ok_or(Error::DateOutOfRange)?,
                        range_type: None,
                        range_days: None,
                        ..m.clone()
                    });
                }
            } else {
                results.push(m);
            }
        }
        Ok(results)
    }
}
#[inline]
fn is_cjk_numeral(c: char) -> bool {
    matches!(
        c,
        '〇' | '零'
            | '一'
            | '二'
            | '三'
            | '四'
            | '五'
            | '六'
            | '七'
            | '八'
            | '九'
            | '十'
            | '百'
            | '千'
    )
}
fn normalize_digit(c: char) -> Option<char> {
    let offset = match c {
        '０'..='９' => c as u32 - '０' as u32,
        '٠'..='٩' => c as u32 - '٠' as u32,
        '۰'..='۹' => c as u32 - '۰' as u32,
        '०'..='९' => c as u32 - '०' as u32,
        '০'..='৯' => c as u32 - '০' as u32,
        '౦'..='౯' => c as u32 - '౦' as u32,
        _ => return None,
    };
    char::from_u32('0' as u32 + offset)
}
// Proved equivalent to encode_utf16().count() via Why3 (lib_opt.mlw).
#[inline]
fn utf16_len(s: &str) -> usize {
    if s.is_ascii() {
        s.len()
    } else {
        s.bytes()
            .map(|b| usize::from((b & 0xC0) != 0x80) + usize::from(b >= 0xF0))
            .sum()
    }
}
fn remap_span(pos: usize, deltas: &[(usize, usize)]) -> usize {
    let i = deltas.partition_point(|&(at, _)| at < pos);
    if i == 0 { pos } else { pos + deltas[i - 1].1 }
}
fn normalize(text: &str) -> (Cow<'_, str>, Vec<(usize, usize)>) {
    // Proved equivalent to full char scan via Why3 (lib_opt.mlw): ASCII has no non-ASCII digits.
    if text.is_ascii() {
        return (Cow::Borrowed(text), Vec::new());
    }
    let Some(first) = text.find(|c| normalize_digit(c).is_some()) else {
        return (Cow::Borrowed(text), Vec::new());
    };
    let mut normalized = String::with_capacity(text.len());
    normalized.push_str(&text[..first]);
    let mut deltas = Vec::new();
    let mut total_delta = 0usize;
    for c in text[first..].chars() {
        if let Some(ascii) = normalize_digit(c) {
            total_delta += c.len_utf8() - 1;
            deltas.push((normalized.len(), total_delta));
            normalized.push(ascii);
        } else {
            normalized.push(c);
        }
    }
    (Cow::Owned(normalized), deltas)
}
pub(crate) fn number(s: &str) -> Option<i32> {
    if s.is_empty() {
        return None;
    }
    if let Ok(n) = s.parse() {
        return Some(n);
    }
    let mut total = 0i32;
    let mut current = 0i32;
    for ch in s.chars() {
        let v = match ch {
            '〇' | '零' | '영' => 0,
            '一' | '일' => 1,
            '二' | '이' => 2,
            '三' | '삼' => 3,
            '四' | '사' => 4,
            '五' | '오' => 5,
            '六' | '육' => 6,
            '七' | '칠' => 7,
            '八' | '팔' => 8,
            '九' | '구' => 9,
            '十' | '십' => 10,
            '百' => 100,
            '千' => 1000,
            _ => i32::try_from(ch.to_digit(10)?).ok()?,
        };
        if v >= 10 {
            total = total.checked_add(current.max(1).checked_mul(v)?)?;
            current = 0;
        } else {
            current = current.checked_mul(10)?.checked_add(v)?;
        }
    }
    total.checked_add(current)
}
pub(crate) fn eq_word(raw: &str, target: &str) -> bool {
    if raw == target {
        true
    } else if raw.is_ascii() {
        raw.eq_ignore_ascii_case(target)
    } else if raw.chars().all(|c| !c.is_uppercase()) {
        false
    } else {
        raw.to_lowercase() == target
    }
}
fn build(
    lang: &Language,
    p: &Pattern,
    c: &Captures<'_>,
    reference: NaiveDateTime,
) -> Option<CompVec> {
    use Component::*;
    if !p.words.is_empty() {
        let raw0 = c.get(0).map_or("", |m| m.as_str());
        if let Some((_, cs)) = p.words.iter().find(|(w, _)| eq_word(raw0, w)) {
            return Some(CompVec::from_slice(cs));
        }
    }
    let get = |i| {
        let actual = *p.captures.get(i)?;
        c.get(actual).map(|m| m.as_str())
    };
    let n = |i| number(get(i)?);
    let word = |i| get(i).unwrap_or("").to_lowercase();
    let kind = p.name.split_once('_')?.1;
    let minute = || match get(2) {
        Some(value) => number(value).map(Some),
        None => Some(None),
    };
    let offset = |value: i32, unit: &str| match unit {
        "दिन" => RelativeDay(value),
        "साल" => YearOffset(value),
        "महीने" => MonthOffset(value),
        _ if unit.starts_with('д') => RelativeDay(value),
        _ if unit.starts_with("месяц") => MonthOffset(value),
        _ if unit.starts_with("год") || unit == "лет" => YearOffset(value),
        _ => Week(value, false),
    };
    let anchor = |w: &str| match w {
        "अगले" | "следующей" | "следующем" => 1,
        "पिछले" | "прошлой" | "прошлом" => -1,
        _ => 0,
    };
    let one = |c| CompVec::from_slice(&[c]);
    Some(match kind {
        "colonTime" => one(Time(n(1)?, Some(n(2)?), None)),
        "year" => one(Year(n(1)?)),
        "month" => one(Month(n(1)?)),
        "day" | "ordinalDay" | "dayOnly" => one(Day(n(1)?)),
        "baje" => one(Time(n(1)?, minute()?, None)),
        "offsetAhead" => one(offset(n(1)?, &word(2))),
        "offsetAgo" => one(offset(n(1)?.checked_neg()?, &word(2))),
        "offset" => {
            let v = if word(3) == "पहले" {
                n(1)?.checked_neg()?
            } else {
                n(1)?
            };
            one(offset(v, &word(2)))
        }
        "nextLastWeekday" => {
            let a = word(1);
            let next = a == "अगले" || a.starts_with("следующ");
            CompVec::from_slice(&[
                Week(if next { 1 } else { -1 }, false),
                Weekday(lang.word("_weekday", get(2)?)?),
            ])
        }
        "weekAnchor" | "monthAnchor" | "yearAnchor" => {
            let value = if lang.code == "es" {
                let full = word(0);
                if full.contains("pasad") {
                    -1
                } else if full.starts_with("est") {
                    0
                } else {
                    1
                }
            } else {
                anchor(&word(1))
            };
            one(match kind {
                "weekAnchor" => Week(value, true),
                "monthAnchor" => MonthOffset(value),
                _ => YearOffset(value),
            })
        }
        "dayMonth" => {
            let (month, day) = (lang.word("_month", get(2)?)?, n(1)?);
            if let Some(y) = n(3) {
                CompVec::from_slice(&[Month(month), Day(day), Year(y)])
            } else {
                CompVec::from_slice(&[Month(month), Day(day)])
            }
        }
        "dotDate" => CompVec::from_slice(&[Year(n(3)?), Month(n(2)?), Day(n(1)?)]),
        "date" => CompVec::from_slice(&[Year(n(1)?), Month(n(2)?), Day(n(3)?)]),
        "special" => {
            let mut d =
                NaiveDate::from_ymd_opt(reference.year(), 8, 10)?.and_hms_opt(11, 45, 14)?;
            if d < reference {
                d = NaiveDate::from_ymd_opt(reference.year() + 1, 8, 10)?
                    .and_hms_opt(11, 45, 14)?;
            }
            one(Instant(d))
        }
        "iso" => one(Instant(DateTime::parse(get(0)?).ok()?)),
        "rfc" => {
            let mut parts = get(0)?.split_whitespace();
            parts.next()?;
            let m = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]
            .iter()
            .position(|m| Some(*m) == parts.clone().next())?
                + 1;
            parts.next()?;
            let day: u32 = parts.next()?.parse().ok()?;
            let year: i32 = parts.next()?.parse().ok()?;
            let clock = parts.next()?;
            let zone = parts.next()?.strip_prefix("GMT")?;
            let s = format!("{year:04}-{m:02}-{day:02}T{clock}{zone}");
            one(Instant(DateTime::parse(&s).ok()?))
        }
        _ => return None,
    })
}

#[cfg(test)]
mod static_tests {
    use super::*;
    use chrono::Datelike;
    use std::collections::HashSet;

    #[test]
    fn builtin_languages_and_patterns_satisfy_invariants() {
        const LIVE_BUILD_KINDS: &[&str] = &[
            "colonTime",
            "year",
            "month",
            "day",
            "ordinalDay",
            "dayOnly",
            "baje",
            "offsetAhead",
            "offsetAgo",
            "offset",
            "nextLastWeekday",
            "weekAnchor",
            "monthAnchor",
            "yearAnchor",
            "dayMonth",
            "dotDate",
            "date",
            "special",
            "iso",
            "rfc",
        ];

        assert_eq!(BUILTIN_CODES.len(), BUILTINS.len());
        let mut seen_codes = HashSet::new();
        for (&code, lazy_lang) in BUILTIN_CODES.iter().zip(BUILTINS.iter()) {
            assert!(seen_codes.insert(code), "duplicate language code: {code}");
            let lang = &**lazy_lang;
            assert_eq!(lang.code, code);
            assert!(!lang.patterns.is_empty(), "{code} has no patterns");

            let mut seen_names = HashSet::new();
            let prefix = format!("{code}_");
            for p in &lang.patterns {
                assert!(
                    seen_names.insert(p.name),
                    "duplicate pattern name: {}",
                    p.name
                );
                assert!(
                    p.name.starts_with(&prefix),
                    "pattern {} missing prefix {prefix}",
                    p.name
                );
                let src = p.regex.as_str();
                assert!(
                    !src.contains(".*") && !src.contains(".+"),
                    "pattern {} contains greedy wildcard .* or .+: {src}",
                    p.name
                );
                for &(w, cs) in p.words {
                    assert!(!w.is_empty(), "empty word in {}", p.name);
                    assert!(
                        !cs.is_empty(),
                        "empty components for word {w} in {}",
                        p.name
                    );
                    assert!(
                        cs.iter().all(|c| c.valid()),
                        "invalid component for word {w} in {}",
                        p.name
                    );
                }
                if p.builder.is_none() && p.words.is_empty() {
                    let kind = p
                        .name
                        .split_once('_')
                        .expect("pattern name has underscore")
                        .1;
                    assert!(
                        LIVE_BUILD_KINDS.contains(&kind),
                        "pattern {} has unhandled build() kind: {kind}",
                        p.name
                    );
                }
            }
        }
    }

    #[test]
    fn valid_slots_lut_matches_reference_exhaustively() {
        for s in 0u8..=u8::MAX {
            let expected = (s & 207) == 207
                || if s & 64 != 0 {
                    s & !(64 | 16 | 32) == 0
                } else if s & 128 != 0 {
                    s & !(128 | 8 | 16 | 32) == 0
                } else {
                    true
                };
            let actual = (VALID_SLOTS[(s as usize) >> 6] >> (s & 63)) & 1 != 0;
            assert_eq!(actual, expected, "VALID_SLOTS mismatch for slot mask {s}");
        }
    }

    #[test]
    fn month_days_matches_chrono_across_boundaries() {
        for y in [
            -262142, -400, -100, -4, -1, 0, 1, 1900, 2000, 2024, 2025, 2100, 2400, 262142,
        ] {
            for m in 1u32..=12 {
                let expected = u32::from(
                    chrono::NaiveDate::from_ymd_opt(y, m, 1)
                        .unwrap()
                        .num_days_in_month(),
                );
                assert_eq!(calendar::month_days(y, m), expected, "y={y} m={m}");
            }
        }
    }
}
