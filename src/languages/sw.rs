use super::{parse_2_or_4_year, parse_ap, valid_h_ap};
use crate::{Capture, Captures, Component, Language, NaiveDateTime, Pattern};

const G_ALNUM: &str =
    r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]";

const ALNUM_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, G_ALNUM), ("guard1", false, G_ALNUM)];

const DATE_GUARDS: &[(&str, bool, &str)] = &[
    (
        "guard0",
        true,
        r"[0-9./\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]",
    ),
    (
        "guard1",
        false,
        r"(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]|\.[0-9]|-[0-9])",
    ),
];

const TIME_GUARDS: &[(&str, bool, &str)] = &[
    (
        "guard0",
        true,
        r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}.:/-]",
    ),
    ("guard1", false, G_ALNUM),
];

const HOUR_TIME_GUARDS: &[(&str, bool, &str)] = &[
    (
        "guard0",
        true,
        r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}.:/-]",
    ),
    (
        "guard1",
        false,
        r"(?:[0-9:a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]|\.[0-9]|\s*(?:a\.?\s*m\.?|p\.?\s*m\.?)(?:[^0-9a-zA-Z]|$)|\s+(?:zilizopita|ilopita|iliyopita|zijazo|ijayo|nzima|zaidi|pungufu|dakika|sekunde|siku|wiki|miezi|miaka)\b)",
    ),
];

const SPOKEN_TIME_GUARDS: &[(&str, bool, &str)] = &[
    (
        "guard0",
        true,
        r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}.:/-]",
    ),
    (
        "guard1",
        false,
        r"(?:[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]|\.[0-9]|\s*(?:a\.?\s*m\.?|p\.?\s*m\.?)(?:[^0-9a-zA-Z]|$)|\s+(?:zilizopita|ilopita|iliyopita|zijazo|ijayo|nzima)\b)",
    ),
];

const WD_ALL: &str = r"jumatatu|jumatano|jumamosi|jumapili|alhamisi|alkhamisi|alhamis|jumanne|ijumaa|ijuma|jtatu\.?|jmosi\.?|jpili\.?|jtano\.?|jnne\.?|alh\.?|iju\.?|ijm\.?|jtt\.?|jtn\.?|jnn\.?|jms\.?|jpl\.?";

const MONTH_NAME_COMPOUND: &str = r"septemba|februari|januari|desemba|disemba|novemba|aprili|agosti|oktoba|octoba|machi|julai|juni|mei|sept\.?|jan\.?|feb\.?|mac\.?|apr\.?|jun\.?|jul\.?|ago\.?|sep\.?|okt\.?|oct\.?|nov\.?|des\.?|dis\.?";

const MONTH_NAME_STANDALONE: &str = r"septemba|februari|januari|desemba|disemba|novemba|aprili|agosti|oktoba|octoba|machi|julai|juni|mei|sept\.?|jan\.?|feb\.?|apr\.?|jun\.?|jul\.?|sep\.?|okt\.?|nov\.?|des\.?|mac\.|ago\.|oct\.|dis\.";

const MONTH_NUM_TAIL: &str = r"kumi\s+na\s+(?:moja|mbili)|kwanza|mosi|pili|tatu|nne|tano|sita|saba|nane|tisa|kumi|1[0-2]|0?[1-9]";

const MONTH_NUM: &str = r"mwezi\s+wa\s+(?:kumi\s+na\s+(?:moja|mbili)|kwanza|mosi|pili|tatu|nne|tano|sita|saba|nane|tisa|kumi|1[0-2]|0?[1-9])";

const NUM_ANY: &str = r"(?:[0-9]+|(?:ishirini|thelathini|arobaini|arubaini|hamsini|sitini|sabini|themanini|tisini|kumi)(?:\s+na\s+(?:mmoja|moja|mosi|miwili|mawili|mbili|mitatu|matatu|tatu|minne|manne|nne|mitano|matano|tano|sita|saba|minane|manane|nane|tisa|kenda))?|mia(?:\s+moja)?|mmoja|moja|mosi|miwili|mawili|mbili|mitatu|matatu|tatu|minne|manne|nne|mitano|matano|tano|sita|saba|minane|manane|nane|tisa|kenda|sifuri|sufuri)";

const NUM_1_59: &str = r"(?:[0-9]{1,2}|(?:ishirini|thelathini|arobaini|arubaini|hamsini|kumi)(?:\s+na\s+(?:moja|mbili|tatu|nne|tano|sita|saba|nane|tisa))?|moja|mbili|tatu|nne|tano|sita|saba|nane|tisa)";

const HOUR_ANY: &str = r"(?:[0-9]{1,2}|ishirini(?:\s+na\s+(?:moja|mbili|tatu))?|kumi(?:\s+na\s+(?:moja|mbili|tatu|nne|tano|sita|saba|nane|tisa))?|moja|mbili|tatu|nne|tano|sita|saba|nane|tisa|sifuri|sufuri)";

const DAY_PART: &str = r"(?:[0-9]{1,2}|thelathini(?:\s+na\s+moja)?|ishirini(?:\s+na\s+(?:moja|mbili|tatu|nne|tano|sita|saba|nane|tisa))?|kumi(?:\s+na\s+(?:moja|mbili|tatu|nne|tano|sita|saba|nane|tisa))?|mosi|moja|mbili|tatu|nne|tano|sita|saba|nane|tisa)";

const DAY_ORD_PART: &str = r"(?:[0-9]{1,2}|thelathini(?:\s+na\s+moja)?|ishirini(?:\s+na\s+(?:moja|mbili|tatu|nne|tano|sita|saba|nane|tisa))?|kumi(?:\s+na\s+(?:moja|mbili|tatu|nne|tano|sita|saba|nane|tisa))?|kwanza|mosi|moja|pili|mbili|tatu|nne|tano|sita|saba|nane|tisa)";

const MER_WORD: &str = r"alfajiri|alfajir|asubuhi|adhuhuri|dhuhuri|mchana|alasiri|jioni|usiku";

const UNIT_ANY: &str = r"siku|wiki|majuma|juma|miezi|mwezi|miaka|mwaka";

const REL_DAYS: &[(&str, &[Component])] = &[
    ("kesho kutwa", &[Component::RelativeDay(2)]),
    ("keshokutwa", &[Component::RelativeDay(2)]),
    ("mtondogoo", &[Component::RelativeDay(4)]),
    ("mtondo", &[Component::RelativeDay(3)]),
    ("leo", &[Component::RelativeDay(0)]),
    ("kesho", &[Component::RelativeDay(1)]),
    ("jana", &[Component::RelativeDay(-1)]),
    ("juzi", &[Component::RelativeDay(-2)]),
];

const WEEKDAYS: &[(&str, &[Component])] = &[
    ("jumatatu", &[Component::Weekday(1)]),
    ("jtatu", &[Component::Weekday(1)]),
    ("jtatu.", &[Component::Weekday(1)]),
    ("jtt", &[Component::Weekday(1)]),
    ("jtt.", &[Component::Weekday(1)]),
    ("jumanne", &[Component::Weekday(2)]),
    ("jnne", &[Component::Weekday(2)]),
    ("jnne.", &[Component::Weekday(2)]),
    ("jnn", &[Component::Weekday(2)]),
    ("jnn.", &[Component::Weekday(2)]),
    ("jumatano", &[Component::Weekday(3)]),
    ("jtano", &[Component::Weekday(3)]),
    ("jtano.", &[Component::Weekday(3)]),
    ("jtn", &[Component::Weekday(3)]),
    ("jtn.", &[Component::Weekday(3)]),
    ("alhamisi", &[Component::Weekday(4)]),
    ("alkhamisi", &[Component::Weekday(4)]),
    ("alhamis", &[Component::Weekday(4)]),
    ("alh", &[Component::Weekday(4)]),
    ("alh.", &[Component::Weekday(4)]),
    ("ijumaa", &[Component::Weekday(5)]),
    ("ijuma", &[Component::Weekday(5)]),
    ("iju", &[Component::Weekday(5)]),
    ("iju.", &[Component::Weekday(5)]),
    ("ijm", &[Component::Weekday(5)]),
    ("ijm.", &[Component::Weekday(5)]),
    ("jumamosi", &[Component::Weekday(6)]),
    ("jmosi", &[Component::Weekday(6)]),
    ("jmosi.", &[Component::Weekday(6)]),
    ("jms", &[Component::Weekday(6)]),
    ("jms.", &[Component::Weekday(6)]),
    ("jumapili", &[Component::Weekday(7)]),
    ("jpili", &[Component::Weekday(7)]),
    ("jpili.", &[Component::Weekday(7)]),
    ("jpl", &[Component::Weekday(7)]),
    ("jpl.", &[Component::Weekday(7)]),
];

const MONTHS: &[(&str, &[Component])] = &[
    ("januari", &[Component::Month(1)]),
    ("jan.", &[Component::Month(1)]),
    ("jan", &[Component::Month(1)]),
    ("februari", &[Component::Month(2)]),
    ("feb.", &[Component::Month(2)]),
    ("feb", &[Component::Month(2)]),
    ("machi", &[Component::Month(3)]),
    ("mac.", &[Component::Month(3)]),
    ("mac", &[Component::Month(3)]),
    ("aprili", &[Component::Month(4)]),
    ("apr.", &[Component::Month(4)]),
    ("apr", &[Component::Month(4)]),
    ("mei", &[Component::Month(5)]),
    ("juni", &[Component::Month(6)]),
    ("jun.", &[Component::Month(6)]),
    ("jun", &[Component::Month(6)]),
    ("julai", &[Component::Month(7)]),
    ("jul.", &[Component::Month(7)]),
    ("jul", &[Component::Month(7)]),
    ("agosti", &[Component::Month(8)]),
    ("ago.", &[Component::Month(8)]),
    ("ago", &[Component::Month(8)]),
    ("septemba", &[Component::Month(9)]),
    ("sept.", &[Component::Month(9)]),
    ("sept", &[Component::Month(9)]),
    ("sep.", &[Component::Month(9)]),
    ("sep", &[Component::Month(9)]),
    ("oktoba", &[Component::Month(10)]),
    ("octoba", &[Component::Month(10)]),
    ("okt.", &[Component::Month(10)]),
    ("okt", &[Component::Month(10)]),
    ("oct.", &[Component::Month(10)]),
    ("oct", &[Component::Month(10)]),
    ("novemba", &[Component::Month(11)]),
    ("nov.", &[Component::Month(11)]),
    ("nov", &[Component::Month(11)]),
    ("desemba", &[Component::Month(12)]),
    ("disemba", &[Component::Month(12)]),
    ("des.", &[Component::Month(12)]),
    ("des", &[Component::Month(12)]),
    ("dis.", &[Component::Month(12)]),
    ("dis", &[Component::Month(12)]),
];

const MERIDIEMS: &[(&str, &[Component])] = &[
    ("alfajiri", &[Component::Meridiem(false)]),
    ("alfajir", &[Component::Meridiem(false)]),
    ("asubuhi", &[Component::Meridiem(false)]),
    ("alasiri", &[Component::Meridiem(true)]),
    ("jioni", &[Component::Meridiem(true)]),
    ("usiku", &[Component::Meridiem(true)]),
];

fn lookup_weekday(s: &str) -> Option<i32> {
    WEEKDAYS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Weekday(n) => Some(*n),
            _ => None,
        })
}

fn lookup_month_name(s: &str) -> Option<i32> {
    MONTHS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Month(n) => Some(*n),
            _ => None,
        })
}

fn sw_unit_num(w: &str) -> Option<i32> {
    Some(match w {
        "sifuri" | "sufuri" => 0,
        "moja" | "mmoja" | "kwanza" | "mosi" => 1,
        "mbili" | "miwili" | "mawili" | "pili" => 2,
        "tatu" | "mitatu" | "matatu" => 3,
        "nne" | "minne" | "manne" => 4,
        "tano" | "mitano" | "matano" => 5,
        "sita" => 6,
        "saba" => 7,
        "nane" | "minane" | "manane" => 8,
        "tisa" | "kenda" => 9,
        _ => return None,
    })
}

fn sw_tens_num(w: &str) -> Option<i32> {
    Some(match w {
        "kumi" => 10,
        "ishirini" => 20,
        "thelathini" => 30,
        "arobaini" | "arubaini" => 40,
        "hamsini" => 50,
        "sitini" => 60,
        "sabini" => 70,
        "themanini" => 80,
        "tisini" => 90,
        _ => return None,
    })
}

fn parse_sw_num(s: &str) -> Option<i32> {
    if let Some(n) = crate::number(s) {
        return Some(n);
    }
    let lower = s.to_lowercase();
    let mut it = lower.split_whitespace();
    let first = it.next()?;
    match it.next() {
        None => match first {
            "mia" => Some(100),
            _ => sw_unit_num(first).or_else(|| sw_tens_num(first)),
        },
        Some("moja") if first == "mia" && it.next().is_none() => Some(100),
        Some("na") => {
            let third = it.next()?;
            if it.next().is_some() {
                return None;
            }
            let base = sw_tens_num(first)?;
            let unit = sw_unit_num(third)?;
            (1..=9).contains(&unit).then_some(base + unit)
        }
        _ => None,
    }
}

fn parse_sw_month_num(s: &str) -> Option<i32> {
    let lower = s.to_lowercase();
    let tail = lower
        .trim()
        .strip_prefix("mwezi")?
        .trim_start()
        .strip_prefix("wa")?
        .trim();
    let m = parse_sw_num(tail)?;
    (1..=12).contains(&m).then_some(m)
}

fn parse_sw_ord(s: &str) -> Option<i32> {
    if crate::eq_word(s, "mwisho") {
        return Some(-1);
    }
    let ord = parse_sw_num(s)?;
    (1..=5).contains(&ord).then_some(ord)
}

fn meridiem_to_pm(h: i32, mer: &str) -> Option<bool> {
    let lower = mer.to_lowercase();
    match lower.as_str() {
        "alfajiri" | "alfajir" | "asubuhi" => Some(false),
        "adhuhuri" | "dhuhuri" | "mchana" | "alasiri" | "jioni" => Some(true),
        "usiku" => Some(h != 12 && h != 0),
        _ => None,
    }
}

fn resolve_mer_or_ap(
    h: i32,
    mer: Option<Capture<'_>>,
    ap: Option<Capture<'_>>,
) -> Option<Option<bool>> {
    let pm = if let Some(m) = mer {
        Some(meridiem_to_pm(h, m.as_str())?)
    } else {
        parse_ap(ap)
    };
    valid_h_ap(h, pm).then_some(pm)
}

fn swahili_hour(n: i32, mer: &str) -> Option<(i32, bool)> {
    if !(1..=12).contains(&n) {
        return None;
    }
    let lower = mer.to_lowercase();
    match lower.as_str() {
        "alfajiri" | "alfajir" | "asubuhi" => Some(((n + 6) % 12, false)),
        "adhuhuri" | "dhuhuri" | "mchana" | "alasiri" | "jioni" => Some(((n + 6) % 12 + 12, true)),
        "usiku" => {
            let h24 = if n <= 5 { n + 18 } else { n - 6 };
            Some((h24, h24 >= 12))
        }
        _ => None,
    }
}

fn resolve_swahili_time_mer_or_ap(
    h: i32,
    mer: Option<Capture<'_>>,
    ap: Option<Capture<'_>>,
) -> Option<(i32, Option<bool>)> {
    if let Some(m) = mer {
        let (h24, pm) = swahili_hour(h, m.as_str())?;
        Some((h24, Some(pm)))
    } else {
        let pm = parse_ap(ap);
        valid_h_ap(h, pm).then_some((h, pm))
    }
}

fn impossible_date() -> Vec<Component> {
    vec![
        Component::Year(2025),
        Component::Month(2),
        Component::Day(31),
        Component::Time(0, Some(0), None),
    ]
}

/// Consume invalid `saa <bad> <meridiem>` spans as an impossible date so trailing
/// standalone noon keywords (`mchana`/`adhuhuri`) do not match separately.
fn invalid_saa_mer(mer: Option<Capture<'_>>) -> Option<Vec<Component>> {
    mer.map(|_| impossible_date())
}

fn parse_colon_hms_mer(c: &Captures<'_>, _: NaiveDateTime) -> Option<Vec<Component>> {
    let h = crate::number(c.name("h")?.as_str())?;
    let m = crate::number(c.name("m")?.as_str())?;
    if let Some(sm) = c.name("s")
        && !(0..60).contains(&crate::number(sm.as_str())?)
    {
        return None;
    }
    let pm = resolve_mer_or_ap(h, c.name("mer"), None)?;
    Some(vec![Component::Time(h, Some(m), pm)])
}

fn subtract_minutes(h: i32, min: i32, pm: Option<bool>) -> Option<Component> {
    if !(0..24).contains(&h) || !(1..=59).contains(&min) {
        return None;
    }
    if let Some(p) = pm {
        let mut h24 = h;
        if p && h24 < 12 {
            h24 += 12;
        } else if !p && h24 == 12 {
            h24 = 0;
        }
        let total = (h24 * 60 - min).rem_euclid(24 * 60);
        let new_h = total / 60;
        Some(Component::Time(new_h, Some(total % 60), Some(new_h >= 12)))
    } else {
        let total = (h * 60 - min).rem_euclid(24 * 60);
        Some(Component::Time(total / 60, Some(total % 60), None))
    }
}

fn parse_sw_offset(value: i32, unit: &str) -> Option<Component> {
    match unit.to_lowercase().as_str() {
        "siku" => Some(Component::RelativeDay(value)),
        "wiki" | "juma" | "majuma" => Some(Component::Week(value, false)),
        "mwezi" | "miezi" => Some(Component::MonthOffset(value)),
        "mwaka" | "miaka" => Some(Component::YearOffset(value)),
        _ => None,
    }
}

pub fn language() -> Language {
    let spoken_time_re = format!(
        r"(?i)(?P<guard0>)(?:dakika\s+(?P<dm>{NUM_1_59})\s+(?P<ddir>kabla|baada)\s+ya\s+saa\s+(?P<dh>{HOUR_ANY})(?:\s+(?:(?:za|ya)\s+)?(?P<dmer>{MER_WORD})|\s*(?P<dap>a\.?\s*m\.?|p\.?\s*m\.?))?|saa\s+(?P<h>{HOUR_ANY})(?:\s+(?:(?:za|ya)\s+)?(?P<pre_mer>{MER_WORD}))?\s+(?:(?P<kw>kamili|na\s+nusu|na\s+robo|kasorobo|kasoro\s+robo)|(?:na\s+)?dakika\s+(?P<add_m>{NUM_1_59})|kasoro\s+(?:dakika\s+)?(?P<sub_m>{NUM_1_59}))(?:\s+(?:(?:za|ya)\s+)?(?P<mer>{MER_WORD})|\s*(?P<ap>a\.?\s*m\.?|p\.?\s*m\.?))?)(?P<guard1>)"
    );

    Language::new(
        "sw",
        r"(?i)(?:[\s,]+|\b(?:katika|kwenye|mnamo|majira|mida|wakati|ifikapo|hapo|kwa|mwa|cha|vya|ya|wa|za|la)\b)+",
        vec![
            Pattern::with_builder(
                "sw_partOfDay",
                r"(?i)(?P<guard0>)(?:(?P<day1>kesho\s+kutwa|keshokutwa|leo|kesho|jana|juzi)\s+(?P<pod1>alfajiri|alfajir|asubuhi|mchana|alasiri|jioni|usiku)|(?P<pod2>alfajiri|alfajir|asubuhi|mchana|alasiri|jioni|usiku)\s+(?:(?P<hii>hii|huu)|(?:wa|ya)\s+(?P<day2>kesho\s+kutwa|keshokutwa|leo|kesho|jana|juzi)))(?P<guard1>)",
                &[
                    ("guard0", true, G_ALNUM),
                    (
                        "guard1",
                        false,
                        r"(?:[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]|\s+wa\s+manane\b)",
                    ),
                ],
                |c, _| {
                    let (day_s, pod_s) = if let Some(d1) = c.name("day1") {
                        (Some(d1.as_str()), c.name("pod1")?.as_str())
                    } else {
                        (c.name("day2").map(|m| m.as_str()), c.name("pod2")?.as_str())
                    };
                    let offset = match day_s {
                        None => 0,
                        Some(d) => match d.to_lowercase().as_str() {
                            "leo" => 0,
                            "kesho" => 1,
                            "jana" => -1,
                            "juzi" => -2,
                            _ => 2,
                        },
                    };
                    let pod_lower = pod_s.to_lowercase();
                    let pm = !matches!(pod_lower.as_str(), "alfajiri" | "alfajir" | "asubuhi");
                    Some(vec![
                        Component::RelativeDay(offset),
                        Component::Meridiem(pm),
                    ])
                },
            ),
            Pattern::with_builder(
                "sw_relativeDayPhrase",
                r"(?i)(?P<guard0>)(?:siku\s+ya\s+leo|kesho\s+kutwa)(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let full = c.get(0)?.as_str();
                    let offset = if full.as_bytes()[0].eq_ignore_ascii_case(&b'k') {
                        2
                    } else {
                        0
                    };
                    Some(vec![Component::RelativeDay(offset)])
                },
            ),
            Pattern::new(
                "sw_relativeDay",
                r"(?i)(?P<guard0>)(keshokutwa|mtondogoo|mtondo|kesho|jana|juzi|leo)(?P<guard1>)",
                ALNUM_GUARDS,
                REL_DAYS,
            ),
            Pattern::with_builder(
                "sw_nthWeekday",
                &format!(
                    r"(?i)(?P<guard0>)(?:siku\s+ya\s+)?(?P<wd>{WD_ALL})\s+(?:ya|wa)\s+(?P<ord>kwanza|pili|tatu|nne|tano|mwisho|[1-5])\s+(?:ya|wa|katika|kwenye)\s+(?:(?P<mo_num>{MONTH_NUM})|(?:mwezi\s+(?:wa\s+)?)?(?P<mo_name>{MONTH_NAME_COMPOUND}))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let wd = lookup_weekday(c.name("wd")?.as_str())?;
                    let ord = parse_sw_ord(c.name("ord")?.as_str())?;
                    let mo = if let Some(mn) = c.name("mo_num") {
                        parse_sw_month_num(mn.as_str())?
                    } else {
                        lookup_month_name(c.name("mo_name")?.as_str())?
                    };
                    Some(vec![Component::Nth(ord, wd, mo)])
                },
            ),
            Pattern::with_builder(
                "sw_nextLastWeekday",
                &format!(
                    r"(?i)(?P<guard0>)(?:siku\s+ya\s+)?(?P<wd>{WD_ALL})\s+(?:ya\s+)?(?:(?P<next>ijayo|inayokuja|inayofuata)|(?P<prev>iliyopita|ilopita|iliopita|iliyotangulia)|(?P<this>hii))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let wd = lookup_weekday(c.name("wd")?.as_str())?;
                    if c.name("this").is_some() {
                        Some(vec![Component::Weekday(wd)])
                    } else {
                        let off = if c.name("prev").is_some() { -1 } else { 1 };
                        Some(vec![Component::Week(off, false), Component::Weekday(wd)])
                    }
                },
            ),
            Pattern::with_builder(
                "sw_sikuWeekday",
                &format!(r"(?i)(?P<guard0>)siku\s+ya\s+(?P<wd>{WD_ALL})(?P<guard1>)"),
                ALNUM_GUARDS,
                |c, _| {
                    Some(vec![Component::Weekday(lookup_weekday(
                        c.name("wd")?.as_str(),
                    )?)])
                },
            ),
            Pattern::with_builder(
                "sw_weekend",
                r"(?i)(?P<guard0>)(?:(?P<base>wikiendi|wikendi|(?:mwishoni|mwisho)\s+(?:mwa|wa)\s+(?:wiki|juma))(?:\s+(?:(?P<past>iliyopita|ilopita|iliopita|iliyotangulia|uliopita|ulopita|uliotangulia|lililopita|lilopita)|(?P<next>hii|hili|huu|ijayo|lijalo|ujao|inayokuja|inayofuata|unaokuja|unaofuata)))?)(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    if c.name("past").is_some() {
                        Some(vec![Component::Week(-1, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "sw_weekAnchor",
                r"(?i)(?P<guard0>)(?:(?:wiki|juma)\s+(?:(?P<next>ijayo|lijalo|inayokuja|inayofuata|ujao)|(?P<prev>iliyopita|ilopita|iliopita|lililopita|lilopita|iliyotangulia|uliopita)|(?P<this>hii|hili)))(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let off = if c.name("next").is_some() {
                        1
                    } else if c.name("prev").is_some() {
                        -1
                    } else {
                        0
                    };
                    Some(vec![Component::Week(off, true)])
                },
            ),
            Pattern::with_builder(
                "sw_monthAnchor",
                r"(?i)(?P<guard0>)mwezi\s+(?:(?P<next>ujao|unaokuja|unaofuata)|(?P<prev>uliopita|ulopita|uliotangulia)|(?P<this>huu))(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let off = if c.name("next").is_some() {
                        1
                    } else if c.name("prev").is_some() {
                        -1
                    } else {
                        0
                    };
                    Some(vec![Component::MonthOffset(off)])
                },
            ),
            Pattern::with_builder(
                "sw_yearAnchor",
                r"(?i)(?P<guard0>)(?:(?P<mwakani>mwakani)|mwaka\s+(?:(?P<next>ujao|unaokuja|unaofuata|kesho)|(?P<prev2>(?:wa\s+)?juzi)|(?P<prev>uliopita|ulopita|uliotangulia|(?:wa\s+)?jana)|(?P<this>huu)))(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let off = if c.name("mwakani").is_some() || c.name("next").is_some() {
                        1
                    } else if c.name("prev2").is_some() {
                        -2
                    } else if c.name("prev").is_some() {
                        -1
                    } else {
                        0
                    };
                    Some(vec![Component::YearOffset(off)])
                },
            ),
            Pattern::with_builder(
                "sw_within",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:ndani\s+ya(?:\s+muda\s+wa)?|(?:katika|kwa)\s+muda\s+wa)\s+(?P<u1>siku|wiki|majuma|juma)\s+(?P<n1>{NUM_ANY})(?:\s+(?:zijazo|ijayo|yajayo|lijalo|zinazokuja|inayokuja))?|(?:katika|kwenye|kwa)\s+(?P<u2>siku|wiki|majuma|juma)\s+(?P<n2>{NUM_ANY})\s+(?:zijazo|ijayo|yajayo|lijalo|zinazokuja|inayokuja))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let (u_s, n_s) = if let Some(u1) = c.name("u1") {
                        (u1.as_str(), c.name("n1")?.as_str())
                    } else {
                        (c.name("u2")?.as_str(), c.name("n2")?.as_str())
                    };
                    let mut n = parse_sw_num(n_s)?;
                    if !u_s.eq_ignore_ascii_case("siku") {
                        n = n.checked_mul(7)?;
                    }
                    Some(vec![Component::Within(n)])
                },
            ),
            Pattern::with_builder(
                "sw_offset",
                &format!(
                    r"(?i)(?P<guard0>)(?:baada\s+ya\s+(?P<fu1>{UNIT_ANY})\s+(?P<fn1>{NUM_ANY})|(?P<fu2>{UNIT_ANY})\s+(?P<fn2>{NUM_ANY})\s+(?:zijazo|ijayo|ujao|ujayo|lijalo|yajayo|zinazokuja|inayokuja|unaokuja|yanayokuja|zinazofuata|inayofuata|unaofuata|yanayofuata|kuanzia\s+sasa|tangu\s+sasa|kutoka\s+sasa|baadaye)|(?P<pu>{UNIT_ANY})\s+(?P<pn>{NUM_ANY})\s+(?:zilizopita|iliyopita|uliopita|lililopita|yaliyopita|zilopita|ilopita|ulopita|lilopita|yalopita|ziliopita|iliopita|zilizotangulia|iliyotangulia|uliyotangulia|kabla(?:\s+ya\s+sasa)?|nyuma))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let (neg, u_s, n_s) = if let Some(u) = c.name("fu1") {
                        (false, u.as_str(), c.name("fn1")?.as_str())
                    } else if let Some(u) = c.name("fu2") {
                        (false, u.as_str(), c.name("fn2")?.as_str())
                    } else {
                        (true, c.name("pu")?.as_str(), c.name("pn")?.as_str())
                    };
                    let raw = parse_sw_num(n_s)?;
                    let val = if neg { raw.checked_neg()? } else { raw };
                    Some(vec![parse_sw_offset(val, u_s)?])
                },
            ),
            Pattern::with_builder(
                "sw_dayMonth",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:siku\s+ya\s+)?tarehe\s+(?:ya\s+)?(?P<dt>{DAY_ORD_PART})|(?P<db>{DAY_PART}))(?:\s+(?:ya\s+)?(?P<mo_num>{MONTH_NUM})|(?:\s+(?:ya\s+)?(?:mwezi\s+(?:wa\s+)?)?|\s*[-/]\s*)(?P<mo_name>{MONTH_NAME_COMPOUND}))(?P<guard1>)(?:(?:\s*,?\s*mwaka(?:\s+wa)?\s+(?P<y1>[0-9]{{4}}))|(?:\s*,\s*|\s+|[-/])(?P<y2>(?:1[89]|2[01])[0-9]{{2}}))?(?P<guard2>)"
                ),
                &[
                    ("guard0", true, DATE_GUARDS[0].2),
                    ("guard1", false, G_ALNUM),
                    (
                        "guard2",
                        false,
                        r"[0-9:a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]",
                    ),
                ],
                |c, _| {
                    let d_s = c.name("dt").or_else(|| c.name("db"))?.as_str();
                    let d = parse_sw_num(d_s)?;
                    if !(1..=31).contains(&d) {
                        return Some(impossible_date());
                    }
                    let m = if let Some(mn) = c.name("mo_num") {
                        parse_sw_month_num(mn.as_str())?
                    } else {
                        lookup_month_name(c.name("mo_name")?.as_str())?
                    };
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y1").or_else(|| c.name("y2")) {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "sw_monthDay",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<mo_num>{MONTH_NUM})|(?:mwezi\s+(?:wa\s+)?)?(?P<mo_name>{MONTH_NAME_COMPOUND}))\s+(?:(?P<tar>tarehe\s+(?:ya\s+)?)(?P<dt>{DAY_ORD_PART})|(?P<db>[0-9]{{1,2}}))(?P<guard1>)(?:(?:\s*,?\s*mwaka(?:\s+wa)?\s+(?P<y1>[0-9]{{4}}))|(?:\s*,\s*|\s+)(?P<y2>(?:1[89]|2[01])[0-9]{{2}}))?(?P<guard2>)"
                ),
                &[
                    ("guard0", true, G_ALNUM),
                    (
                        "guard1",
                        false,
                        r"(?:[0-9:/\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}%€$]|\.[0-9]|\s*(?:a\.?\s*m\.?|p\.?\s*m\.?)\b|\s+(?:dakika|sekunde|siku|wiki|mwezi|miezi|mwaka|miaka|mara|km|kg)\b)",
                    ),
                    (
                        "guard2",
                        false,
                        r"[0-9:a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]",
                    ),
                ],
                |c, _| {
                    let m = if let Some(mn) = c.name("mo_num") {
                        parse_sw_month_num(mn.as_str())?
                    } else {
                        lookup_month_name(c.name("mo_name")?.as_str())?
                    };
                    let d = parse_sw_num(c.name("dt").or_else(|| c.name("db"))?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return c.name("tar").map(|_| impossible_date());
                    }
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y1").or_else(|| c.name("y2")) {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "sw_monthYear",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<mo_num>{MONTH_NUM})|(?:mwezi\s+(?:wa\s+)?)?(?P<mo_name>{MONTH_NAME_COMPOUND}))(?:\s*,?\s*mwaka(?:\s+wa)?\s+(?P<y1>[0-9]{{4}})|(?:\s*,\s*|\s+)(?P<y2>(?:1[89]|2[01])[0-9]{{2}}))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, G_ALNUM),
                    (
                        "guard1",
                        false,
                        r"[0-9:a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]",
                    ),
                ],
                |c, _| {
                    let m = if let Some(mn) = c.name("mo_num") {
                        parse_sw_month_num(mn.as_str())?
                    } else {
                        lookup_month_name(c.name("mo_name")?.as_str())?
                    };
                    let y = crate::number(c.name("y1").or_else(|| c.name("y2"))?.as_str())?;
                    Some(vec![Component::Month(m), Component::Year(y)])
                },
            ),
            Pattern::with_builder(
                "sw_namedYear",
                r"(?i)(?P<guard0>)mwaka(?:\s+wa)?\s+(?P<y>[0-9]{4})(?P<guard1>)",
                &[
                    ("guard0", true, G_ALNUM),
                    (
                        "guard1",
                        false,
                        r"[0-9:a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]",
                    ),
                ],
                |c, _| Some(vec![Component::Year(crate::number(c.name("y")?.as_str())?)]),
            ),
            Pattern::with_builder(
                "sw_numericDate",
                r"(?i)(?P<guard0>)(?:(?P<tar>tarehe\s+)?(?:(?P<iy>[0-9]{4})[-/.](?P<im>[0-9]{1,2})[-/.](?P<id>[0-9]{1,2})|(?P<sd>[0-9]{1,2})/(?P<sm>[0-9]{1,2})/(?P<sy>[0-9]{2,4})|(?P<dd>[0-9]{1,2})-(?P<dm>[0-9]{1,2})-(?P<dy>[0-9]{2,4})|(?P<pd>[0-9]{1,2})\.(?P<pm>[0-9]{1,2})\.(?P<py>[0-9]{2,4}))|tarehe\s+(?P<td>[0-9]{1,2})/(?P<tm>1[0-2]|0?[1-9])|(?P<yd>[0-9]{1,2})/(?P<ym>0[1-9]|1[0-2]))(?P<guard1>)",
                DATE_GUARDS,
                |c, _| {
                    if let Some(iy) = c.name("iy") {
                        Some(vec![
                            Component::Year(crate::number(iy.as_str())?),
                            Component::Month(crate::number(c.name("im")?.as_str())?),
                            Component::Day(crate::number(c.name("id")?.as_str())?),
                        ])
                    } else if let Some(td) = c.name("td") {
                        Some(vec![
                            Component::Month(crate::number(c.name("tm")?.as_str())?),
                            Component::Day(crate::number(td.as_str())?),
                        ])
                    } else if let Some(yd) = c.name("yd") {
                        Some(vec![
                            Component::Month(crate::number(c.name("ym")?.as_str())?),
                            Component::Day(crate::number(yd.as_str())?),
                        ])
                    } else {
                        let (ds, ms, ys) = if let Some(sd) = c.name("sd") {
                            (sd.as_str(), c.name("sm")?.as_str(), c.name("sy")?.as_str())
                        } else if let Some(dd) = c.name("dd") {
                            (dd.as_str(), c.name("dm")?.as_str(), c.name("dy")?.as_str())
                        } else {
                            (
                                c.name("pd")?.as_str(),
                                c.name("pm")?.as_str(),
                                c.name("py")?.as_str(),
                            )
                        };
                        Some(vec![
                            Component::Year(parse_2_or_4_year(ys)?),
                            Component::Month(crate::number(ms)?),
                            Component::Day(crate::number(ds)?),
                        ])
                    }
                },
            ),
            Pattern::with_builder(
                "sw_dayOnly",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:siku\s+ya\s+)?tarehe\s+(?:ya\s+)?(?P<d1>{DAY_ORD_PART})|siku\s+ya\s+(?P<d2>[0-9]{{1,2}}|mosi))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, G_ALNUM),
                    (
                        "guard1",
                        false,
                        r"(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]|\.[0-9]|-[0-9a-zA-Z])",
                    ),
                ],
                |c, _| {
                    let d = parse_sw_num(c.name("d1").or_else(|| c.name("d2"))?.as_str())?;
                    (1..=31).contains(&d).then(|| vec![Component::Day(d)])
                },
            ),
            Pattern::with_builder(
                "sw_fixedTime",
                r"(?i)(?P<guard0>)(?:usiku\s+wa\s+manane|manane|adhuhuri|dhuhuri|mchana)(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let full = c.get(0)?.as_str().to_lowercase();
                    let h = if full.ends_with("manane") { 0 } else { 12 };
                    Some(vec![Component::Time(h, Some(0), None)])
                },
            ),
            Pattern::with_builder(
                "sw_spokenTime",
                &spoken_time_re,
                SPOKEN_TIME_GUARDS,
                |c, _| {
                    if let Some(dm) = c.name("dm") {
                        let m = parse_sw_num(dm.as_str())?;
                        let raw_h = parse_sw_num(c.name("dh")?.as_str())?;
                        let Some((h, pm)) =
                            resolve_swahili_time_mer_or_ap(raw_h, c.name("dmer"), c.name("dap"))
                        else {
                            return invalid_saa_mer(c.name("dmer"));
                        };
                        if !(1..=59).contains(&m) {
                            return None;
                        }
                        if c.name("ddir")?.as_str().eq_ignore_ascii_case("kabla") {
                            return Some(vec![subtract_minutes(h, m, pm)?]);
                        }
                        return Some(vec![Component::Time(h, Some(m), pm)]);
                    }
                    let raw_h = parse_sw_num(c.name("h")?.as_str())?;
                    if c.name("pre_mer").is_some()
                        && (c.name("mer").is_some() || c.name("ap").is_some())
                    {
                        return None;
                    }
                    let mer = c.name("mer").or_else(|| c.name("pre_mer"));
                    let ap = if mer.is_some() { None } else { c.name("ap") };
                    let Some((h, pm)) = resolve_swahili_time_mer_or_ap(raw_h, mer, ap) else {
                        return invalid_saa_mer(mer);
                    };
                    if let Some(kw) = c.name("kw") {
                        let lower = kw.as_str().to_lowercase();
                        return Some(vec![if lower == "kamili" {
                            Component::Time(h, Some(0), pm)
                        } else if lower.ends_with("nusu") {
                            Component::Time(h, Some(30), pm)
                        } else if lower.starts_with("na") {
                            Component::Time(h, Some(15), pm)
                        } else {
                            subtract_minutes(h, 15, pm)?
                        }]);
                    }
                    if let Some(add_m) = c.name("add_m") {
                        let m = parse_sw_num(add_m.as_str())?;
                        return (1..=59).contains(&m).then_some(vec![Component::Time(
                            h,
                            Some(m),
                            pm,
                        )]);
                    }
                    let sub_m = parse_sw_num(c.name("sub_m")?.as_str())?;
                    Some(vec![subtract_minutes(h, sub_m, pm)?])
                },
            ),
            Pattern::with_builder(
                "sw_timeAmPm",
                r"(?i)(?P<guard0>)(?:saa\s+)?(?P<h>[0-9]{1,2})(?::(?P<m>[0-9]{2})(?::(?P<s>[0-9]{2}))?)?\s*(?P<ap>a\.?\s*m\.?|p\.?\s*m\.?)(?P<guard1>)",
                TIME_GUARDS,
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = match c.name("m") {
                        Some(mm) => Some(crate::number(mm.as_str())?),
                        None => None,
                    };
                    if let Some(sm) = c.name("s")
                        && !(0..60).contains(&crate::number(sm.as_str())?)
                    {
                        return None;
                    }
                    let ap = parse_ap(c.name("ap"));
                    if !valid_h_ap(h, ap) {
                        return None;
                    }
                    Some(vec![Component::Time(h, m, ap)])
                },
            ),
            Pattern::with_builder(
                "sw_saaColonTime",
                &format!(
                    r"(?i)(?P<guard0>)saa\s+(?P<h>[0-9]{{1,2}}):(?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?(?:\s+(?:kamili|(?:(?:za|ya)\s+)?(?P<mer>{MER_WORD})))?(?P<guard1>)"
                ),
                TIME_GUARDS,
                parse_colon_hms_mer,
            ),
            Pattern::with_builder(
                "sw_colonMeridiem",
                &format!(
                    r"(?i)(?P<guard0>)(?P<h>[0-9]{{1,2}}):(?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?\s+(?:(?:za|ya)\s+)?(?P<mer>{MER_WORD})(?P<guard1>)"
                ),
                TIME_GUARDS,
                parse_colon_hms_mer,
            ),
            Pattern::with_builder(
                "sw_hmsTime",
                r"(?P<guard0>)(?P<h>[0-9]{1,2}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})(?P<guard1>)",
                &[
                    ("guard0", true, G_ALNUM),
                    (
                        "guard1",
                        false,
                        r"[0-9:a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}]",
                    ),
                ],
                parse_colon_hms_mer,
            ),
            Pattern::with_builder(
                "sw_saaHour",
                &format!(
                    r"(?i)(?P<guard0>)saa\s+(?P<h>{HOUR_ANY})(?:\s+(?:(?:za|ya)\s+)?(?P<mer>{MER_WORD}))?(?P<guard1>)"
                ),
                HOUR_TIME_GUARDS,
                |c, _| {
                    let raw_h = parse_sw_num(c.name("h")?.as_str())?;
                    let Some((h, pm)) = resolve_swahili_time_mer_or_ap(raw_h, c.name("mer"), None)
                    else {
                        return invalid_saa_mer(c.name("mer"));
                    };
                    Some(vec![Component::Time(h, None, pm)])
                },
            ),
            Pattern::new(
                "sw_weekday",
                &format!(r"(?i)(?P<guard0>)({WD_ALL})(?P<guard1>)"),
                ALNUM_GUARDS,
                WEEKDAYS,
            ),
            Pattern::with_builder(
                "sw_monthOrd",
                &format!(
                    r"(?i)(?P<guard0>)(?:mwezi\s+wa\s+(?P<tail>{MONTH_NUM_TAIL})|mwezi(?:\s+wa)?\s+(?P<name>{MONTH_NAME_STANDALONE}))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let m = if let Some(tail) = c.name("tail") {
                        parse_sw_num(tail.as_str())?
                    } else {
                        lookup_month_name(c.name("name")?.as_str())?
                    };
                    (1..=12).contains(&m).then(|| vec![Component::Month(m)])
                },
            ),
            Pattern::new(
                "sw_month",
                &format!(r"(?i)(?P<guard0>)({MONTH_NAME_STANDALONE})(?P<guard1>)"),
                ALNUM_GUARDS,
                MONTHS,
            ),
            Pattern::new(
                "sw_meridiem",
                r"(?i)(?P<guard0>)(alfajiri|alfajir|asubuhi|alasiri|jioni|usiku)(?P<guard1>)",
                ALNUM_GUARDS,
                MERIDIEMS,
            ),
            Pattern::new("sw_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
        ],
    )
}
