use crate::{Capture, Component, Language, Pattern};

// Latin letters, Latin-1 Supplement, Latin Extended-A/B (Ɓ/Ɗ/Ƙ/Ƴ), IPA Extensions (ɓ/ɗ),
// and combining diacritics; excludes digits and punctuation so `--no-default-features` builds cleanly.
const HA_LETTER: &str = "[a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]";
const WORD_CHAR: &str = "[0-9a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]";
const PREV_NUM_GUARD: &str = "[0-9.:/\\-a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]";
const PREV_DATE_GUARD: &str = "[0-9./\\-a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]";
const BARE_MIN_GUARD: &str = "(?i)(?:[:/\\-0-9a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]|\\.[0-9]|\\s+(?:ga|watan?|faburairu|fabrairu|febrairu|janairu|afirilu|afrilu|satumba|nuwamba|disamba|agusta|oktoba|maris|mayu|yuni|yuli|jan\\.?|fab\\.?|feb\\.?|mar\\.?|afi\\.?|afr\\.?|may\\.?|yun\\.?|yul\\.?|agu\\.?|sat\\.?|okt\\.?|nuw\\.?|dis\\.?|kwanaki|kwanuka|kwana|ranaku|rana|makonni|makwani|mako|satittuka|satuttuka|sati|watanni|shekarun|shekarori|shekaru|shekara)(?:[\\s,.:;!?]|$))";

const HA_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, HA_LETTER), ("guard1", false, HA_LETTER)];
const WORD_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, WORD_CHAR), ("guard1", false, WORD_CHAR)];

const WEEKDAYS: &[(&str, &[Component])] = &[
    ("litinin", &[Component::Weekday(1)]),
    ("littinin", &[Component::Weekday(1)]),
    ("lit.", &[Component::Weekday(1)]),
    ("lit", &[Component::Weekday(1)]),
    ("talata", &[Component::Weekday(2)]),
    ("tal.", &[Component::Weekday(2)]),
    ("tal", &[Component::Weekday(2)]),
    ("laraba", &[Component::Weekday(3)]),
    ("lar.", &[Component::Weekday(3)]),
    ("lar", &[Component::Weekday(3)]),
    ("alhamis", &[Component::Weekday(4)]),
    ("alhamisi", &[Component::Weekday(4)]),
    ("alhamishi", &[Component::Weekday(4)]),
    ("alh.", &[Component::Weekday(4)]),
    ("alh", &[Component::Weekday(4)]),
    ("jumma'a", &[Component::Weekday(5)]),
    ("jumma’a", &[Component::Weekday(5)]),
    ("jummaʼa", &[Component::Weekday(5)]),
    ("juma'a", &[Component::Weekday(5)]),
    ("juma’a", &[Component::Weekday(5)]),
    ("jumaʼa", &[Component::Weekday(5)]),
    ("jummaa", &[Component::Weekday(5)]),
    ("jumaa", &[Component::Weekday(5)]),
    ("jum.", &[Component::Weekday(5)]),
    ("jum", &[Component::Weekday(5)]),
    ("asabar", &[Component::Weekday(6)]),
    ("assabar", &[Component::Weekday(6)]),
    ("asabari", &[Component::Weekday(6)]),
    ("asa.", &[Component::Weekday(6)]),
    ("asa", &[Component::Weekday(6)]),
    ("asb.", &[Component::Weekday(6)]),
    ("asb", &[Component::Weekday(6)]),
    ("lahadi", &[Component::Weekday(7)]),
    ("lah.", &[Component::Weekday(7)]),
    ("lah", &[Component::Weekday(7)]),
];

const MONTHS: &[(&str, &[Component])] = &[
    ("janairu", &[Component::Month(1)]),
    ("jan.", &[Component::Month(1)]),
    ("jan", &[Component::Month(1)]),
    ("fabrairu", &[Component::Month(2)]),
    ("faburairu", &[Component::Month(2)]),
    ("febrairu", &[Component::Month(2)]),
    ("fab.", &[Component::Month(2)]),
    ("fab", &[Component::Month(2)]),
    ("feb.", &[Component::Month(2)]),
    ("feb", &[Component::Month(2)]),
    ("maris", &[Component::Month(3)]),
    ("mar.", &[Component::Month(3)]),
    ("mar", &[Component::Month(3)]),
    ("afirilu", &[Component::Month(4)]),
    ("afrilu", &[Component::Month(4)]),
    ("afi.", &[Component::Month(4)]),
    ("afi", &[Component::Month(4)]),
    ("afr.", &[Component::Month(4)]),
    ("afr", &[Component::Month(4)]),
    ("mayu", &[Component::Month(5)]),
    ("may.", &[Component::Month(5)]),
    ("may", &[Component::Month(5)]),
    ("yuni", &[Component::Month(6)]),
    ("yun.", &[Component::Month(6)]),
    ("yun", &[Component::Month(6)]),
    ("yuli", &[Component::Month(7)]),
    ("yul.", &[Component::Month(7)]),
    ("yul", &[Component::Month(7)]),
    ("agusta", &[Component::Month(8)]),
    ("agu.", &[Component::Month(8)]),
    ("agu", &[Component::Month(8)]),
    ("satumba", &[Component::Month(9)]),
    ("sat.", &[Component::Month(9)]),
    ("sat", &[Component::Month(9)]),
    ("oktoba", &[Component::Month(10)]),
    ("okt.", &[Component::Month(10)]),
    ("okt", &[Component::Month(10)]),
    ("nuwamba", &[Component::Month(11)]),
    ("nuw.", &[Component::Month(11)]),
    ("nuw", &[Component::Month(11)]),
    ("disamba", &[Component::Month(12)]),
    ("dis.", &[Component::Month(12)]),
    ("dis", &[Component::Month(12)]),
];

const WD_FULL: &str = "jumma['’ʼ]?a|juma['’ʼ]?a|jummaa|jumaa|alhamishi|alhamisi|alhamis|littinin|litinin|asabari|assabar|asabar|talata|laraba|lahadi";
const WD_ALL: &str = "jumma['’ʼ]?a|juma['’ʼ]?a|jummaa|jumaa|alhamishi|alhamisi|alhamis|littinin|litinin|asabari|assabar|asabar|talata|laraba|lahadi|lit\\.?|tal\\.?|lar\\.?|alh\\.?|jum\\.?|asa\\.?|asb\\.?|lah\\.?";
const MONTH_ALL: &str = "faburairu|fabrairu|febrairu|janairu|afirilu|afrilu|satumba|nuwamba|disamba|agusta|oktoba|maris|mayu|yuni|yuli|jan\\.?|fab\\.?|feb\\.?|mar\\.?|afi\\.?|afr\\.?|may\\.?|yun\\.?|yul\\.?|agu\\.?|sat\\.?|okt\\.?|nuw\\.?|dis\\.?";

const NUM_1_59: &str = "(?:[0-9]{1,2}|(?:ashirin|talatin|arba['’ʼ]?in|hamsin)(?:\\s+da\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara))?|goma\\s+sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|goma|guda\\s+[ɗƊd]aya|guda|[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)";
const NUM_ANY: &str = "(?:[0-9]+|(?:ashirin|talatin|arba['’ʼ]?in|hamsin|sittin|saba['’ʼ]?in|tamanin|tis['’ʼ]?in|casa['’ʼ]?in)(?:\\s+da\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara))?|goma\\s+sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|goma|guda\\s+[ɗƊd]aya|guda|[ɗƊd]ari|[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)";
const DAY_PART: &str = "(?:[0-9]{1,2}|talatin\\s+da\\s+[ɗƊd]aya|talatin|ashirin\\s+da\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|ashirin|goma\\s+sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|goma|farko|[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)";
const HOUR_1_23: &str = "(?:[0-9]{1,2}|ashirin\\s+da\\s+(?:[ɗƊd]aya|biyu|ukku|uku)|ashirin|goma\\s+sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|sha\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)|goma|[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara|sifili|sifiri)";
const HOUR_1_12: &str = "(?:1[0-2]|0?[1-9]|goma\\s+sha\\s+(?:[ɗƊd]aya|biyu)|sha\\s+(?:[ɗƊd]aya|biyu)|goma|[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|shidda|shida|bakwai|takwas|tara)";
const MERIDIEM_WORDS: &str = "(?:safiya|safe|asubahi|asuba|jijjifi|hantsi|rana|azahar|la['’ʼ]?asar|yammaci|yamma|magariba|magriba|dare|lisha)";
const DAY_WEEK_UNITS: &str =
    "(?:kwanaki|kwanuka|kwana|ranaku|rana|makonni|makwani|mako|satittuka|satuttuka|sati)";
const OFFSET_UNITS: &str = "(?:kwanaki|kwanuka|kwana|ranaku|rana|makonni|makwani|mako|satittuka|satuttuka|sati|watanni|wata|shekarun|shekarori|shekaru|shekara)";

fn ha_unit(w: &str) -> Option<i32> {
    Some(match w {
        "sifili" | "sifiri" => 0,
        "ɗaya" | "daya" | "guda" | "farko" => 1,
        "biyu" => 2,
        "uku" | "ukku" => 3,
        "huɗu" | "hudu" => 4,
        "biyar" => 5,
        "shida" | "shidda" => 6,
        "bakwai" => 7,
        "takwas" => 8,
        "tara" => 9,
        _ => return None,
    })
}

fn ha_tens(w: &str) -> Option<i32> {
    Some(match w {
        "goma" => 10,
        "ashirin" => 20,
        "talatin" => 30,
        "arba'in" | "arba’in" | "arbaʼin" | "arbain" => 40,
        "hamsin" => 50,
        "sittin" => 60,
        "saba'in" | "saba’in" | "sabaʼin" | "sabain" => 70,
        "tamanin" => 80,
        "tis'in" | "tis’in" | "tisʼin" | "tisin" | "casa'in" | "casa’in" | "casaʼin" | "casain" => {
            90
        }
        "ɗari" | "dari" => 100,
        _ => return None,
    })
}

fn parse_ha_num(s: &str) -> Option<i32> {
    if let Some(n) = crate::number(s) {
        return Some(n);
    }
    let lower = s.to_lowercase();
    let parts: Vec<&str> = lower.split_whitespace().collect();
    match parts.as_slice() {
        [w] => ha_unit(w).or_else(|| ha_tens(w)),
        ["guda", w] if matches!(*w, "ɗaya" | "daya") => Some(1),
        ["sha", u] => {
            let v = ha_unit(u)?;
            (1..=9).contains(&v).then_some(10 + v)
        }
        ["goma", "sha", u] => {
            let v = ha_unit(u)?;
            (1..=9).contains(&v).then_some(10 + v)
        }
        [t, "da", u] => {
            let tv = ha_tens(t)?;
            let uv = ha_unit(u)?;
            (tv >= 20 && (1..=9).contains(&uv)).then_some(tv + uv)
        }
        _ => None,
    }
}

fn lookup_weekday(s: &str) -> Option<i32> {
    WEEKDAYS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Weekday(n) => Some(*n),
            _ => None,
        })
}

fn lookup_month(s: &str) -> Option<i32> {
    MONTHS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Month(n) => Some(*n),
            _ => None,
        })
}

fn parse_ha_ord(s: &str) -> Option<i32> {
    let lower = s.to_lowercase();
    let trimmed = lower.trim();
    if matches!(
        trimmed,
        "ƙarshe"
            | "karshe"
            | "ƙarshen"
            | "karshen"
            | "na ƙarshe"
            | "na karshe"
            | "ta ƙarshe"
            | "ta karshe"
    ) {
        return Some(-1);
    }
    if matches!(
        trimmed,
        "farko"
            | "farkon"
            | "na farko"
            | "ta farko"
            | "na ɗaya"
            | "na daya"
            | "ta ɗaya"
            | "ta daya"
    ) {
        return Some(1);
    }
    let stripped = trimmed
        .strip_prefix("na ")
        .or_else(|| trimmed.strip_prefix("ta "))
        .unwrap_or(trimmed)
        .trim();
    let n = parse_ha_num(stripped)?;
    (1..=5).contains(&n).then_some(n)
}

fn parse_ha_offset(val: i32, unit: &str) -> Option<Component> {
    let lower = unit.to_lowercase();
    if lower.starts_with("kwan") || lower.starts_with("ran") {
        Some(Component::RelativeDay(val))
    } else if lower.starts_with("mak") || lower.starts_with("sat") {
        Some(Component::Week(val, false))
    } else if lower.starts_with("wat") {
        Some(Component::MonthOffset(val))
    } else if lower.starts_with("shek") {
        Some(Component::YearOffset(val))
    } else {
        None
    }
}

fn parse_2_or_4_year(s: &str) -> Option<i32> {
    if s.len() != 2 && s.len() != 4 {
        return None;
    }
    let y = crate::number(s)?;
    Some(if s.len() == 2 {
        if y >= 70 { 1900 + y } else { 2000 + y }
    } else {
        y
    })
}

fn is_am_meridiem(m: &str) -> bool {
    matches!(
        m,
        "safe" | "safiya" | "asuba" | "asubahi" | "jijjifi" | "hantsi"
    )
}

fn apply_ha_meridiem(h: i32, mer: Option<&str>) -> Option<(i32, Option<bool>)> {
    let Some(raw) = mer else {
        return (0..24).contains(&h).then_some((h, None));
    };
    let lower = raw.to_lowercase();
    if is_am_meridiem(&lower) {
        if (0..=12).contains(&h) {
            Some((h, Some(false)))
        } else {
            None
        }
    } else if matches!(lower.as_str(), "dare" | "lisha") {
        if h == 12 || (0..=4).contains(&h) {
            Some((h, Some(false)))
        } else if (5..=11).contains(&h) {
            Some((h, Some(true)))
        } else if (17..=23).contains(&h) {
            Some((h, None))
        } else {
            None
        }
    } else if (1..=12).contains(&h) {
        Some((h, Some(true)))
    } else if (13..=23).contains(&h) {
        Some((h, None))
    } else {
        None
    }
}

fn subtract_minutes(h: i32, pm: Option<bool>, sub_min: i32, has_mer: bool) -> Option<Component> {
    if !(0..24).contains(&h) || !(1..60).contains(&sub_min) {
        return None;
    }
    let mut h24 = h;
    if let Some(is_pm) = pm {
        if is_pm && h24 < 12 {
            h24 += 12;
        } else if !is_pm && h24 == 12 {
            h24 = 0;
        }
    }
    let total = (h24 * 60 - sub_min).rem_euclid(24 * 60);
    let rh = total / 60;
    let rm = total % 60;
    let out_pm = if has_mer { Some(rh >= 12) } else { None };
    Some(Component::Time(rh, Some(rm), out_pm))
}

fn first_match<'t>(c: &crate::Captures<'t>, names: &[&str]) -> Option<Capture<'t>> {
    names.iter().find_map(|name| c.name(name))
}

fn triple_group<'t>(
    c: &crate::Captures<'t>,
    a: &str,
    b: &str,
    d: &str,
) -> Option<(&'t str, &'t str, &'t str)> {
    Some((
        c.name(a)?.as_str(),
        c.name(b)?.as_str(),
        c.name(d)?.as_str(),
    ))
}

pub fn language() -> Language {
    Language::new(
        "ha",
        r"(?i)(?:[\s,]+(?:(?:da|a|na|ta|ga|cikin|misalin|wajen|lokacin|[ɗƊd]aidai)[\s,]+)*)",
        vec![
            Pattern::with_builder(
                "ha_partOfDay",
                "(?i)(?P<guard0>)(?:(?P<d_yau>daren\\s+(?:yau|nan)|yau\\s+da\\s+dare|wannan\\s+daren?)|(?P<d_jiya>daren\\s+jiya|jiya\\s+da\\s+dare)|(?P<d_gobe>daren\\s+gobe|gobe\\s+da\\s+dare)|(?P<e_yau>yammacin\\s+(?:yau|nan)|yammar\\s+yau|yau\\s+da\\s+(?:yamma|rana)|wannan\\s+yammac[ia]|wannan\\s+yamma)|(?P<e_gobe>yammacin\\s+gobe|yammar\\s+gobe|gobe\\s+da\\s+(?:yamma|rana))|(?P<e_jiya>yammacin\\s+jiya|yammar\\s+jiya|jiya\\s+da\\s+(?:yamma|rana))|(?P<m_yau>safiyar\\s+(?:yau|nan)|safen\\s+yau|yau\\s+da\\s+(?:safiya|safe|asubahi|asuba)|wannan\\s+safiyar?)|(?P<m_gobe>safiyar\\s+gobe|safen\\s+gobe|gobe\\s+da\\s+(?:safiya|safe|asubahi|asuba))|(?P<m_jiya>safiyar\\s+jiya|safen\\s+jiya|jiya\\s+da\\s+(?:safiya|safe|asubahi|asuba)))(?P<guard1>)",
                HA_GUARDS,
                |c, _| {
                    if c.name("d_yau").is_some() || c.name("e_yau").is_some() {
                        Some(vec![Component::RelativeDay(0), Component::Meridiem(true)])
                    } else if c.name("d_gobe").is_some() || c.name("e_gobe").is_some() {
                        Some(vec![Component::RelativeDay(1), Component::Meridiem(true)])
                    } else if c.name("d_jiya").is_some() || c.name("e_jiya").is_some() {
                        Some(vec![Component::RelativeDay(-1), Component::Meridiem(true)])
                    } else if c.name("m_yau").is_some() {
                        Some(vec![Component::RelativeDay(0), Component::Meridiem(false)])
                    } else if c.name("m_gobe").is_some() {
                        Some(vec![Component::RelativeDay(1), Component::Meridiem(false)])
                    } else {
                        Some(vec![Component::RelativeDay(-1), Component::Meridiem(false)])
                    }
                },
            ),
            Pattern::with_builder(
                "ha_relativeDayPhrase",
                "(?i)(?P<guard0>)(?:(?P<m2>shekara[nr]\\s+jiya)|(?P<m1>jiyan\\s+nan|ranar\\s+jiya)|(?P<p0>yau\\s+[ɗƊd]in\\s+nan|ranar\\s+yau)|(?P<p1>gobe\\s+[ɗƊd]in\\s+nan|ranar\\s+gobe|washe\\s+gari))(?P<guard1>)",
                HA_GUARDS,
                |c, _| {
                    let offset = if c.name("m2").is_some() {
                        -2
                    } else if c.name("m1").is_some() {
                        -1
                    } else if c.name("p0").is_some() {
                        0
                    } else {
                        1
                    };
                    Some(vec![Component::RelativeDay(offset)])
                },
            ),
            Pattern::new(
                "ha_relativeDay",
                "(?i)(?P<guard0>)(shekaranjiya|washegari|jiya|gobe|jibi|gata|yau)(?P<guard1>)",
                HA_GUARDS,
                &[
                    ("yau", &[Component::RelativeDay(0)]),
                    ("gobe", &[Component::RelativeDay(1)]),
                    ("washegari", &[Component::RelativeDay(1)]),
                    ("jibi", &[Component::RelativeDay(2)]),
                    ("gata", &[Component::RelativeDay(3)]),
                    ("jiya", &[Component::RelativeDay(-1)]),
                    ("shekaranjiya", &[Component::RelativeDay(-2)]),
                ],
            ),
            Pattern::with_builder(
                "ha_nthWeekday",
                &format!(
                    "(?i)(?P<guard0>)(?:(?:ranar\\s+)?(?P<wd1>{WD_FULL})\\s+(?:ta|na)\\s+(?P<ord1>farko|[ɗƊd]aya|1|biyu|2|ukku|uku|3|hu[ɗƊd]u|4|biyar|5|[ƙƘk]arshe)\\s+(?:ta|na|a(?:\\s+cikin)?|cikin|ga)\\s+(?:watan\\s+)?(?P<mo1>{MONTH_ALL})|(?:ranar\\s+)?(?P<ord2>farkon|na\\s+farko|ta\\s+farko|farko|[ƙƘk]arshen|na\\s+[ƙƘk]arshe|ta\\s+[ƙƘk]arshe|[ƙƘk]arshe|(?:na|ta)\\s+(?:[ɗƊd]aya|biyu|ukku|uku|hu[ɗƊd]u|biyar|[1-5]))\\s+(?:ranar\\s+)?(?P<wd2>{WD_FULL})\\s+(?:ta|na|a(?:\\s+cikin)?|cikin|ga)\\s+(?:watan\\s+)?(?P<mo2>{MONTH_ALL}))(?P<guard1>)"
                ),
                HA_GUARDS,
                |c, _| {
                    let (ord_s, wd_s, mo_s) = if let Some(wd) = c.name("wd1") {
                        (
                            c.name("ord1")?.as_str(),
                            wd.as_str(),
                            c.name("mo1")?.as_str(),
                        )
                    } else {
                        (
                            c.name("ord2")?.as_str(),
                            c.name("wd2")?.as_str(),
                            c.name("mo2")?.as_str(),
                        )
                    };
                    let ord = parse_ha_ord(ord_s)?;
                    let wd = lookup_weekday(wd_s)?;
                    let mo = lookup_month(mo_s)?;
                    Some(vec![Component::Nth(ord, wd, mo)])
                },
            ),
            Pattern::with_builder(
                "ha_weekWeekday",
                &format!(
                    "(?i)(?P<guard0>)(?:ranar\\s+)?(?P<wd>{WD_ALL})\\s+(?:ta|na|a(?:\\s+cikin)?|cikin)\\s+(?:(?P<this>wannan\\s+(?:makon?|satin?)(?:\\s+nan)?|(?:makon|satin)\\s+nan)|(?P<next>(?:makon?|satin?)(?:\\s+nan)?\\s+(?:mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|na\\s+gaba)|(?:makon|satin)\\s+gobe)|(?P<prev>(?:makon?|satin?)\\s+(?:da\\s+(?:ya|ta)\\s+(?:gabata|wuce|shige)|na\\s+baya)|(?:makon|satin)\\s+jiya))(?P<guard1>)"
                ),
                HA_GUARDS,
                |c, _| {
                    let wd = lookup_weekday(c.name("wd")?.as_str())?;
                    let offset = if c.name("next").is_some() {
                        1
                    } else if c.name("prev").is_some() {
                        -1
                    } else {
                        0
                    };
                    Some(vec![Component::Week(offset, true), Component::Weekday(wd)])
                },
            ),
            Pattern::with_builder(
                "ha_nextLastWeekday",
                &format!(
                    "(?i)(?P<guard0>)(?:(?:ranar\\s+)?(?P<nwd>{WD_ALL})\\s+(?:[ɗƊd]in\\s+)?(?:mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|ta\\s+gaba|na\\s+gaba)|(?:ranar\\s+)?(?P<lwd>{WD_ALL})\\s+(?:[ɗƊd]in\\s+)?(?:da\\s+(?:ta|ya)\\s+(?:gabata|wuce|shige)|ta\\s+baya|na\\s+baya)|wannan\\s+(?:ranar\\s+)?(?P<twd1>{WD_ALL})(?:\\s+(?:[ɗƊd]in\\s+)?nan)?|(?:ranar\\s+)?(?P<twd2>{WD_ALL})\\s+(?:[ɗƊd]in\\s+)?(?:nan|(?:ta|na)\\s+yanzu)|ranar\\s+(?P<rwd>{WD_ALL}))(?P<guard1>)"
                ),
                HA_GUARDS,
                |c, _| {
                    if let Some(m) = c.name("nwd") {
                        let wd = lookup_weekday(m.as_str())?;
                        Some(vec![Component::Week(1, false), Component::Weekday(wd)])
                    } else if let Some(m) = c.name("lwd") {
                        let wd = lookup_weekday(m.as_str())?;
                        Some(vec![Component::Week(-1, false), Component::Weekday(wd)])
                    } else {
                        let m = first_match(c, &["twd1", "twd2", "rwd"])?;
                        Some(vec![Component::Weekday(lookup_weekday(m.as_str())?)])
                    }
                },
            ),
            Pattern::with_builder(
                "ha_weekend",
                "(?i)(?P<guard0>)(?:(?P<past>[ƙƘk]arshen\\s+(?:mako|sati)\\s+(?:da\\s+(?:ya|ta)\\s+(?:gabata|wuce|shige)|na\\s+baya|jiya))|(?P<next>(?:wannan\\s+)?[ƙƘk]arshen\\s+(?:mako|sati)(?:\\s+(?:nan|mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|na\\s+gaba))?))(?P<guard1>)",
                HA_GUARDS,
                |c, _| {
                    if c.name("past").is_some() {
                        Some(vec![Component::Week(-1, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "ha_anchor",
                "(?i)(?P<guard0>)(?:(?P<w1>(?:makon?|satin?)(?:\\s+nan)?\\s+(?:mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|na\\s+gaba)|(?:makon|satin)\\s+gobe)|(?P<w_1>(?:makon?|satin?)\\s+(?:da\\s+(?:ya|ta)\\s+(?:gabata|wuce|shige)|na\\s+baya)|(?:makon|satin)\\s+jiya)|(?P<w0>wannan\\s+(?:makon?|satin?)(?:\\s+nan)?|(?:makon|satin)\\s+nan|(?:mako|sati)\\s+na\\s+yanzu|(?:makon|satin)\\s+yanzu)|(?P<m1>watan?(?:\\s+nan)?\\s+(?:mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|na\\s+gaba)|watan\\s+gobe)|(?P<m_1>watan?\\s+(?:da\\s+(?:ya|ta)\\s+(?:gabata|wuce|shige)|na\\s+baya)|watan\\s+jiya)|(?P<m0>wannan\\s+watan?(?:\\s+nan)?|watan\\s+nan|wata\\s+na\\s+yanzu|watan\\s+yanzu)|(?P<y1>shekarar?(?:\\s+nan)?\\s+(?:mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|ta\\s+gaba|na\\s+gaba)|ba[ɗƊd]i)|(?P<y_1>shekarar?\\s+(?:da\\s+(?:ta|ya)\\s+(?:gabata|wuce|shige)|ta\\s+baya|na\\s+baya)|bara)|(?P<y0>wannan\\s+shekarar?(?:\\s+nan)?|shekarar\\s+nan|shekara\\s+ta\\s+yanzu|shekarar\\s+yanzu|bana))(?P<guard1>)",
                HA_GUARDS,
                |c, _| {
                    let comp = if c.name("w0").is_some() {
                        Component::Week(0, true)
                    } else if c.name("w1").is_some() {
                        Component::Week(1, true)
                    } else if c.name("w_1").is_some() {
                        Component::Week(-1, true)
                    } else if c.name("m0").is_some() {
                        Component::MonthOffset(0)
                    } else if c.name("m1").is_some() {
                        Component::MonthOffset(1)
                    } else if c.name("m_1").is_some() {
                        Component::MonthOffset(-1)
                    } else if c.name("y0").is_some() {
                        Component::YearOffset(0)
                    } else if c.name("y1").is_some() {
                        Component::YearOffset(1)
                    } else {
                        Component::YearOffset(-1)
                    };
                    Some(vec![comp])
                },
            ),
            Pattern::with_builder(
                "ha_within",
                &format!(
                    "(?i)(?P<guard0>)(?:a\\s+)?cikin\\s+(?:wa[ɗƊd]annan\\s+)?(?:(?P<u1>{DAY_WEEK_UNITS})\\s+(?P<n1>{NUM_ANY})|(?P<n2>{NUM_ANY})\\s+(?P<u2>{DAY_WEEK_UNITS}))(?:\\s+(?:masu|mai)\\s+zuwa)?(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let (u_s, n_s) = if let Some(u) = c.name("u1") {
                        (u.as_str(), c.name("n1")?.as_str())
                    } else {
                        (c.name("u2")?.as_str(), c.name("n2")?.as_str())
                    };
                    let n = parse_ha_num(n_s)?;
                    let lower = u_s.to_lowercase();
                    let days = if lower.starts_with("mak") || lower.starts_with("sat") {
                        n.checked_mul(7)?
                    } else {
                        n
                    };
                    Some(vec![Component::Within(days)])
                },
            ),
            Pattern::with_builder(
                "ha_offset",
                &format!(
                    "(?i)(?P<guard0>)(?:(?:nan\\s+da|bayan)\\s+(?:(?P<fu1>{OFFSET_UNITS})\\s+(?P<fn1>{NUM_ANY})|(?P<fn2>{NUM_ANY})\\s+(?P<fu2>{OFFSET_UNITS}))|(?:(?P<su1>{OFFSET_UNITS})\\s+(?P<sn1>{NUM_ANY})|(?P<sn2>{NUM_ANY})\\s+(?P<su2>{OFFSET_UNITS}))\\s+(?:(?P<sf>masu\\s+zuwa|mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|na\\s+gaba|ta\\s+gaba|nan\\s+gaba)|(?P<sp>da\\s+(?:suka|ya|ta)\\s+(?:wuce|gabata|shige|shu[ɗƊd]e)|na\\s+baya|ta\\s+baya|baya)))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let (neg, u_s, n_s) = if let Some(u) = c.name("fu1") {
                        (false, u.as_str(), c.name("fn1")?.as_str())
                    } else if let Some(n) = c.name("fn2") {
                        (false, c.name("fu2")?.as_str(), n.as_str())
                    } else {
                        let neg = c.name("sp").is_some();
                        if let Some(u) = c.name("su1") {
                            (neg, u.as_str(), c.name("sn1")?.as_str())
                        } else {
                            (neg, c.name("su2")?.as_str(), c.name("sn2")?.as_str())
                        }
                    };
                    let raw = parse_ha_num(n_s)?;
                    let val = if neg { raw.checked_neg()? } else { raw };
                    Some(vec![parse_ha_offset(val, u_s)?])
                },
            ),
            Pattern::with_builder(
                "ha_dayMonth",
                &format!(
                    "(?i)(?P<guard0>)(?:ranar\\s+(?:(?:ta|na)\\s+)?|rana\\s+(?:ta|na)\\s+)?(?P<d>{DAY_PART})(?:\\s+ga(?:\\s+watan)?\\s+|\\s+(?:na|ta|a(?:\\s+cikin)?|cikin)\\s+watan\\s+|\\s+watan\\s+|\\s+|[-/])(?P<m>{MONTH_ALL})(?P<guard1>)(?:(?:(?:\\s*,?\\s*(?:na|a|cikin)?\\s*shekarar?\\s*|\\s+(?:na|ta|a)\\s+)(?P<y1>[0-9]{{4}}))|(?:\\s*,\\s*|\\s+|[-/])(?P<y2>(?:1[89]|20|21)[0-9]{{2}}))?(?P<guard2>)"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                    (
                        "guard2",
                        false,
                        "[0-9a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]|:[0-9]",
                    ),
                ],
                |c, _| {
                    let d = parse_ha_num(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return None;
                    }
                    let m = lookup_month(c.name("m")?.as_str())?;
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y1").or_else(|| c.name("y2")) {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "ha_monthDay",
                &format!(
                    "(?i)(?P<guard0>)(?:watan\\s+)?(?P<m>{MONTH_ALL})(?:\\s+ranar\\s+|\\s+rana\\s+(?:ta|na)\\s+|\\s+(?:na|ta)\\s+|\\s+|[-/])(?P<d>[0-9]{{1,2}})(?P<guard1>)(?:(?:(?:\\s*,?\\s*(?:na|a|cikin)?\\s*shekarar?\\s*|\\s+(?:na|ta|a)\\s+)(?P<y1>[0-9]{{4}}))|(?:\\s*,\\s*|\\s+|[-/])(?P<y2>(?:1[89]|20|21)[0-9]{{2}}))?(?P<guard2>)"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    (
                        "guard1",
                        false,
                        "(?i)(?:[:0-9a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}%]|\\.[0-9]|/[0-9]{1,2}(?:[^0-9]|$)|-[0-9]{1,2}[-/]|\\s*(?:a\\.?\\s*m\\.?|p\\.?\\s*m\\.?)|\\s+na\\s+(?:safiya|safe|asubahi|asuba|jijjifi|hantsi|rana|azahar|la['’ʼ]?asar|yammaci|yamma|magariba|magriba|dare|lisha)|\\s*(?:kwanaki|kwanuka|kwana|makonni|mako|satittuka|sati|watanni|wata|shekaru|shekara|mintuna|minti|sa'a|sa'o'i)(?:[\\s,.:;!?]|$))",
                    ),
                    (
                        "guard2",
                        false,
                        "[0-9a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]|:[0-9]",
                    ),
                ],
                |c, _| {
                    let m = lookup_month(c.name("m")?.as_str())?;
                    let d = crate::number(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return None;
                    }
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y1").or_else(|| c.name("y2")) {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "ha_monthYear",
                &format!(
                    "(?i)(?P<guard0>)(?:watan\\s+)?(?P<m>{MONTH_ALL})(?:(?:\\s*,?\\s*(?:na|a|cikin)?\\s*shekarar?\\s*|\\s+(?:na|ta)\\s+)(?P<y1>[0-9]{{4}})|(?:\\s*,\\s*|\\s+)(?P<y2>(?:1[89]|20|21)[0-9]{{2}}))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    (
                        "guard1",
                        false,
                        "[0-9a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]|:[0-9]",
                    ),
                ],
                |c, _| {
                    let m = lookup_month(c.name("m")?.as_str())?;
                    let y = crate::number(c.name("y1").or_else(|| c.name("y2"))?.as_str())?;
                    Some(vec![Component::Month(m), Component::Year(y)])
                },
            ),
            Pattern::with_builder(
                "ha_namedYear",
                "(?i)(?P<guard0>)shekarar?\\s+(?P<y>[0-9]{4})(?P<guard1>)",
                WORD_GUARDS,
                |c, _| Some(vec![Component::Year(crate::number(c.name("y")?.as_str())?)]),
            ),
            Pattern::with_builder(
                "ha_watanMonth",
                &format!("(?i)(?P<guard0>)watan\\s+(?P<m>{MONTH_ALL})(?P<guard1>)"),
                HA_GUARDS,
                |c, _| Some(vec![Component::Month(lookup_month(c.name("m")?.as_str())?)]),
            ),
            Pattern::new(
                "ha_month",
                &format!("(?i)(?P<guard0>)({MONTH_ALL})(?P<guard1>)"),
                HA_GUARDS,
                MONTHS,
            ),
            Pattern::new(
                "ha_weekday",
                &format!("(?i)(?P<guard0>)({WD_ALL})(?P<guard1>)"),
                HA_GUARDS,
                WEEKDAYS,
            ),
            Pattern::with_builder(
                "ha_day",
                &format!(
                    "(?i)(?P<guard0>)(?:(?:ranar\\s+(?:(?:ta|na)\\s+)?|rana\\s+(?:ta|na)\\s+)?(?P<d1>{DAY_PART})\\s+ga\\s+watan\\s+(?:(?P<next>mai\\s+zuwa|da\\s+(?:ke|ake)\\s+(?:zuwa|tafe)|na\\s+gaba)|(?P<prev>da\\s+(?:ya|ta)\\s+(?:gabata|wuce|shige)|na\\s+baya|jiya)|(?P<this>nan|yanzu))|(?:ranar\\s+(?:(?:ta|na)\\s+)?|rana\\s+(?:ta|na)\\s+)?(?P<d2>{DAY_PART})\\s+ga\\s+wata|(?:ranar\\s+(?:(?:ta|na)\\s+)?|rana\\s+(?:ta|na)\\s+)(?P<d3>{DAY_PART}))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    (
                        "guard1",
                        false,
                        "(?:[0-9:/\\-a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]|\\.[0-9])",
                    ),
                ],
                |c, _| {
                    let raw = first_match(c, &["d1", "d2", "d3"])?.as_str();
                    let d = parse_ha_num(raw)?;
                    if !(1..=31).contains(&d) {
                        return None;
                    }
                    let mut out = vec![Component::Day(d)];
                    if c.name("d1").is_some() {
                        let mo = if c.name("next").is_some() {
                            1
                        } else if c.name("prev").is_some() {
                            -1
                        } else {
                            0
                        };
                        out.push(Component::MonthOffset(mo));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "ha_numericDate",
                "(?P<guard0>)(?:(?P<iy>[0-9]{4})[-/.](?P<im>[0-9]{1,2})[-/.](?P<id>[0-9]{1,2})|(?P<sd>[0-9]{1,2})/(?P<sm>[0-9]{1,2})/(?P<sy>[0-9]{2,4})|(?P<dd>[0-9]{1,2})-(?P<dm>[0-9]{1,2})-(?P<dy>[0-9]{2,4})|(?P<pd>[0-9]{1,2})\\.(?P<pm>[0-9]{1,2})\\.(?P<py>[0-9]{2,4})|(?P<yd>[0-9]{1,2})/(?P<ym>0[1-9]|1[0-2]))(?P<guard1>)",
                &[
                    ("guard0", true, PREV_DATE_GUARD),
                    (
                        "guard1",
                        false,
                        "(?:[0-9/a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]|:[0-9]|\\.[0-9]|-[0-9])",
                    ),
                ],
                |c, _| {
                    if let Some(iy) = c.name("iy") {
                        Some(vec![
                            Component::Year(crate::number(iy.as_str())?),
                            Component::Month(crate::number(c.name("im")?.as_str())?),
                            Component::Day(crate::number(c.name("id")?.as_str())?),
                        ])
                    } else if let Some(yd) = c.name("yd") {
                        Some(vec![
                            Component::Month(crate::number(c.name("ym")?.as_str())?),
                            Component::Day(crate::number(yd.as_str())?),
                        ])
                    } else {
                        let (ds, ms, ys) = triple_group(c, "sd", "sm", "sy")
                            .or_else(|| triple_group(c, "dd", "dm", "dy"))
                            .or_else(|| triple_group(c, "pd", "pm", "py"))?;
                        Some(vec![
                            Component::Year(parse_2_or_4_year(ys)?),
                            Component::Month(crate::number(ms)?),
                            Component::Day(crate::number(ds)?),
                        ])
                    }
                },
            ),
            Pattern::with_builder(
                "ha_noonMidnight",
                "(?i)(?P<guard0>)(?:(?P<midnight>tsakiyar\\s+dare|tsakar\\s+dare|tsaka\\s+dare)|(?P<noon>tsakar\\s+rana|tsaka\\s+rana|rana))(?P<guard1>)",
                HA_GUARDS,
                |c, _| {
                    let h = if c.name("midnight").is_some() { 0 } else { 12 };
                    Some(vec![Component::Time(h, Some(0), None)])
                },
            ),
            Pattern::with_builder(
                "ha_timeAmPm",
                "(?i)(?P<guard0>)(?:[ƙƘk]arfe\\s+)?(?P<h>[0-9]{1,2})(?::(?P<m>[0-9]{2})(?::(?P<s>[0-9]{2}))?)?\\s*(?:(?P<am>a\\.?\\s*m\\.?)|(?P<pm>p\\.?\\s*m\\.?))(?P<guard1>)",
                &[
                    ("guard0", true, PREV_NUM_GUARD),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    if !(1..=12).contains(&h) {
                        return None;
                    }
                    let m = match c.name("m") {
                        Some(mm) => Some(crate::number(mm.as_str())?),
                        None => None,
                    };
                    if let Some(sm) = c.name("s")
                        && !(0..60).contains(&crate::number(sm.as_str())?)
                    {
                        return None;
                    }
                    Some(vec![Component::Time(h, m, Some(c.name("pm").is_some()))])
                },
            ),
            Pattern::with_builder(
                "ha_karfeColon",
                &format!(
                    "(?i)(?P<guard0>)(?:[ƙƘk]arfe\\s+(?P<h1>[0-9]{{1,2}}):(?P<m1>[0-9]{{2}})(?::(?P<s1>[0-9]{{2}}))?(?:\\s+(?:na|da)\\s+(?P<mer1>{MERIDIEM_WORDS}))?|(?P<h2>[0-9]{{1,2}}):(?P<m2>[0-9]{{2}})(?::(?P<s2>[0-9]{{2}}))?\\s+(?:na|da)\\s+(?P<mer2>{MERIDIEM_WORDS}))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, PREV_NUM_GUARD),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    let (hs, ms, ss, mer) = if let Some(h1) = c.name("h1") {
                        (
                            h1.as_str(),
                            c.name("m1")?.as_str(),
                            c.name("s1").map(|v| v.as_str()),
                            c.name("mer1").map(|v| v.as_str()),
                        )
                    } else {
                        (
                            c.name("h2")?.as_str(),
                            c.name("m2")?.as_str(),
                            c.name("s2").map(|v| v.as_str()),
                            Some(c.name("mer2")?.as_str()),
                        )
                    };
                    let raw_h = crate::number(hs)?;
                    let m = crate::number(ms)?;
                    if let Some(s_str) = ss
                        && !(0..60).contains(&crate::number(s_str)?)
                    {
                        return None;
                    }
                    let (h, pm) = apply_ha_meridiem(raw_h, mer)?;
                    Some(vec![Component::Time(h, Some(m), pm)])
                },
            ),
            Pattern::with_builder(
                "ha_sauraTime",
                &format!(
                    "(?i)(?P<guard0>)(?:saura\\s+(?:(?P<sq1>kuwata|kwata)|(?:minti|mintuna)\\s+(?P<sm1>{NUM_1_59}))\\s+[ƙƘk]arfe\\s+(?P<sh1>{HOUR_1_23})(?:\\s+(?:na|da)\\s+(?P<smer1>{MERIDIEM_WORDS}))?|[ƙƘk]arfe\\s+(?P<sh2>{HOUR_1_23})\\s+(?:saura|ba)\\s+(?:(?P<sq2>kuwata|kwata)|(?:minti|mintuna)\\s+(?P<sm2>{NUM_1_59})|(?P<sm3>{NUM_1_59}))(?:\\s+(?:na|da)\\s+(?P<smer2>{MERIDIEM_WORDS}))?|(?P<sh3>{HOUR_1_12})\\s+(?:saura|ba)\\s+(?P<sq3>kuwata|kwata)\\s+(?:na|da)\\s+(?P<smer3>{MERIDIEM_WORDS}))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, PREV_NUM_GUARD),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    let (hs, sub_min, mer) = if let Some(sh1) = c.name("sh1") {
                        let m = if c.name("sq1").is_some() {
                            15
                        } else {
                            parse_ha_num(c.name("sm1")?.as_str())?
                        };
                        (sh1.as_str(), m, c.name("smer1").map(|v| v.as_str()))
                    } else if let Some(sh2) = c.name("sh2") {
                        let m = if c.name("sq2").is_some() {
                            15
                        } else {
                            parse_ha_num(c.name("sm2").or_else(|| c.name("sm3"))?.as_str())?
                        };
                        (sh2.as_str(), m, c.name("smer2").map(|v| v.as_str()))
                    } else {
                        (c.name("sh3")?.as_str(), 15, Some(c.name("smer3")?.as_str()))
                    };
                    let raw_h = parse_ha_num(hs)?;
                    let (h, pm) = apply_ha_meridiem(raw_h, mer)?;
                    Some(vec![subtract_minutes(h, pm, sub_min, mer.is_some())?])
                },
            ),
            Pattern::with_builder(
                "ha_karfeSpoken",
                &format!(
                    "(?i)(?P<guard0>)(?:[ƙƘk]arfe\\s+(?P<kh>{HOUR_1_23})\\s+(?:da\\s+(?:(?P<kfrac>rabi|kuwata|kwata)|(?:minti|mintuna)\\s+(?P<km1>{NUM_1_59})|(?P<km2>{NUM_1_59})(?P<guard_bare>))|(?:[ɗƊd]aidai|cib))(?:\\s+(?:na|da)\\s+(?P<kmer>{MERIDIEM_WORDS}))?(?:\\s+(?:[ɗƊd]aidai|cib))?|[ƙƘk]arfe\\s+(?P<mh>{HOUR_1_23})\\s+(?:na|da)\\s+(?P<mmer>{MERIDIEM_WORDS})(?:\\s+(?:[ɗƊd]aidai|cib))?|(?P<bh>{HOUR_1_12})(?:\\s+da\\s+(?:(?P<bfrac>rabi|kuwata|kwata)|(?:minti|mintuna)\\s+(?P<bm1>{NUM_1_59})))?\\s+(?:na|da)\\s+(?P<bmer>{MERIDIEM_WORDS})(?:\\s+(?:[ɗƊd]aidai|cib))?)(?P<guard1>)"
                ),
                &[
                    ("guard0", true, PREV_NUM_GUARD),
                    ("guard1", false, WORD_CHAR),
                    ("guard_bare", false, BARE_MIN_GUARD),
                ],
                |c, _| {
                    if let Some(kh) = c.name("kh") {
                        let raw_h = parse_ha_num(kh.as_str())?;
                        let min = if let Some(frac) = c.name("kfrac") {
                            if frac.as_str().eq_ignore_ascii_case("rabi") {
                                30
                            } else {
                                15
                            }
                        } else if let Some(m_cap) = c.name("km1").or_else(|| c.name("km2")) {
                            let mv = parse_ha_num(m_cap.as_str())?;
                            if !(1..60).contains(&mv) {
                                return None;
                            }
                            mv
                        } else {
                            0
                        };
                        let mer = c.name("kmer").map(|v| v.as_str());
                        let (h, pm) = apply_ha_meridiem(raw_h, mer)?;
                        Some(vec![Component::Time(h, Some(min), pm)])
                    } else if let Some(mh) = c.name("mh") {
                        let raw_h = parse_ha_num(mh.as_str())?;
                        let mer = Some(c.name("mmer")?.as_str());
                        let (h, pm) = apply_ha_meridiem(raw_h, mer)?;
                        Some(vec![Component::Time(h, None, pm)])
                    } else {
                        let raw_h = parse_ha_num(c.name("bh")?.as_str())?;
                        let min = if let Some(frac) = c.name("bfrac") {
                            Some(if frac.as_str().eq_ignore_ascii_case("rabi") {
                                30
                            } else {
                                15
                            })
                        } else if let Some(bm1) = c.name("bm1") {
                            let mv = parse_ha_num(bm1.as_str())?;
                            if !(1..60).contains(&mv) {
                                return None;
                            }
                            Some(mv)
                        } else {
                            None
                        };
                        let mer = Some(c.name("bmer")?.as_str());
                        let (h, pm) = apply_ha_meridiem(raw_h, mer)?;
                        Some(vec![Component::Time(h, min, pm)])
                    }
                },
            ),
            Pattern::with_builder(
                "ha_karfeSimple",
                &format!("(?i)(?P<guard0>)[ƙƘk]arfe\\s+(?P<h>{HOUR_1_23})(?P<guard1>)"),
                &[
                    ("guard0", true, WORD_CHAR),
                    (
                        "guard1",
                        false,
                        "(?:[:0-9a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]|\\.[0-9])",
                    ),
                ],
                |c, _| {
                    let h = parse_ha_num(c.name("h")?.as_str())?;
                    (0..24)
                        .contains(&h)
                        .then(|| vec![Component::Time(h, None, None)])
                },
            ),
            Pattern::with_builder(
                "ha_hmsTime",
                "(?P<guard0>)(?P<h>[0-9]{1,2}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})(?P<guard1>)",
                &[
                    ("guard0", true, PREV_NUM_GUARD),
                    (
                        "guard1",
                        false,
                        "[0-9:a-zA-Z\\u{00C0}-\\u{00D6}\\u{00D8}-\\u{00F6}\\u{00F8}-\\u{00FF}\\u{0100}-\\u{02AF}\\u{0300}-\\u{036F}]",
                    ),
                ],
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = crate::number(c.name("m")?.as_str())?;
                    let s = crate::number(c.name("s")?.as_str())?;
                    if !(0..60).contains(&s) {
                        return None;
                    }
                    Some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::new("ha_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
            Pattern::with_builder(
                "ha_meridiem",
                "(?i)(?P<guard0>)(?:(?P<am>(?:(?:na|da)\\s+)?(?:safiya|safe|asubahi|asuba|jijjifi|hantsi))|(?P<pm>(?:na|da)\\s+(?:rana|azahar|la['’ʼ]?asar|yammaci|yamma|magariba|magriba|dare|lisha)|azahar|la['’ʼ]?asar|yammaci|yamma|magariba|magriba|dare|lisha))(?P<guard1>)",
                HA_GUARDS,
                |c, _| Some(vec![Component::Meridiem(c.name("pm").is_some())]),
            ),
        ],
    )
}
