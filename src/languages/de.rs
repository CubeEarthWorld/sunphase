use super::{invalid_date_sentinel, parse_2_or_4_year};
use crate::{Capture, Component, Language, Pattern};

macro_rules! de_chars {
    () => {
        "a-zA-Z0-9äöüÄÖÜßẞÀ-ÖØ-öø-ÿ"
    };
}

macro_rules! word_end {
    () => {
        "(?:[^a-zA-Z0-9äöüÄÖÜßẞÀ-ÖØ-öø-ÿ]|$)"
    };
}

macro_rules! month_all {
    () => {
        "septembers?|novembers?|dezembers?|februars?|jaenners?|j[äÄ]nners?|januars?|oktobers?|augusts?|maerz|m[äÄ]rz|aprils?|feber|juni|juli|sept\\.?|jaen\\.?|j[äÄ]n\\.?|maer\\.?|m[äÄ]r\\.?|jan\\.?|feb\\.?|mrz\\.?|apr\\.?|mai|jun\\.?|jul\\.?|aug\\.?|sep\\.?|okt\\.?|nov\\.?|dez\\.?"
    };
}

macro_rules! wd_stem {
    () => {
        "donnerstag|mittwoch|sonnabend|dienstag|samstag|sonntag|montag|freitag"
    };
}

macro_rules! wd_all {
    () => {
        "donnerstags?|mittwochs?|sonnabends?|dienstags?|samstags?|sonntags?|montags?|freitags?|mon\\.|die\\.|mit\\.|don\\.|fre\\.|sam\\.|son\\.|mo\\.?|di\\.?|mi\\.?|do\\.?|fr\\.?|sa\\.?|(?-i:So|SO)\\.?"
    };
}

macro_rules! wd_nextlast {
    () => {
        "donnerstags?|mittwochs?|sonnabends?|dienstags?|samstags?|sonntags?|montags?|freitags?|mon\\.|die\\.|mit\\.|don\\.|fre\\.|sam\\.|son\\.|mo\\.?|di\\.?|mi\\.?|do\\.?|fr\\.?|sa\\.?|so\\.?"
    };
}

macro_rules! mod_next2 {
    () => {
        "(?:[üÜ]|ue)bern(?:[äÄ]|ae)chste[nrsm]?"
    };
}

macro_rules! mod_next1 {
    () => {
        "(?:(?:n[äÄ]|nae)chst|(?:komm|folg)end)e[nrsm]?"
    };
}

macro_rules! mod_past2 {
    () => {
        "vorletzte[nrsm]?"
    };
}

macro_rules! mod_past1 {
    () => {
        "(?:letzt|vergangen|vorig|vorherig)e[nrsm]?"
    };
}

macro_rules! mod_this {
    () => {
        "(?:dies|aktuell|laufend|gegenw(?:[äÄ]|ae)rtig|jetzig)e[nrsm]?"
    };
}

macro_rules! mod_all {
    () => {
        concat!(
            mod_next2!(),
            "|",
            mod_next1!(),
            "|",
            mod_past2!(),
            "|",
            mod_past1!(),
            "|",
            mod_this!()
        )
    };
}

macro_rules! num_any {
    () => {
        "(?:[0-9]+|einhundert|hundert|(?:ein|zwei|drei|vier|f(?:[üÜ]|ue)nf|sechs|sieben|acht|neun)und(?:zwanzig|drei(?:ß|ẞ|ss)ig|vierzig|f(?:[üÜ]|ue)nfzig|sechzig|siebzig|achtzig|neunzig)|zwanzig|drei(?:ß|ẞ|ss)ig|vierzig|f(?:[üÜ]|ue)nfzig|sechzig|siebzig|achtzig|neunzig|dreizehn|vierzehn|f(?:[üÜ]|ue)nfzehn|sechzehn|siebzehn|achtzehn|neunzehn|zw(?:[öÖ]|oe)lf|sieben|sechs|vier|f(?:[üÜ]|ue)nf|drei|acht|neun|zehn|zwei|zwo|ein(?:e[mnrs]?|s)?|elf|null)"
    };
}

macro_rules! num_1_59 {
    () => {
        "(?:[0-9]{1,2}|(?:ein|zwei|drei|vier|f(?:[üÜ]|ue)nf|sechs|sieben|acht|neun)und(?:zwanzig|drei(?:ß|ẞ|ss)ig|vierzig|f(?:[üÜ]|ue)nfzig)|zwanzig|drei(?:ß|ẞ|ss)ig|vierzig|f(?:[üÜ]|ue)nfzig|dreizehn|vierzehn|f(?:[üÜ]|ue)nfzehn|sechzehn|siebzehn|achtzehn|neunzehn|zw(?:[öÖ]|oe)lf|sieben|sechs|vier|f(?:[üÜ]|ue)nf|drei|acht|neun|zehn|zwei|zwo|ein(?:e[mnrs]?|s)?|elf)"
    };
}

macro_rules! h_0_23 {
    () => {
        "(?:[0-9]{1,2}|(?:ein|zwei|drei)undzwanzig|zwanzig|dreizehn|vierzehn|f(?:[üÜ]|ue)nfzehn|sechzehn|siebzehn|achtzehn|neunzehn|zw(?:[öÖ]|oe)lf|sieben|sechs|vier|f(?:[üÜ]|ue)nf|drei|acht|neun|zehn|zwei|zwo|eins?|elf|null)"
    };
}

macro_rules! h_0_23_no_bare_ein {
    () => {
        "(?:[0-9]{1,2}|(?:ein|zwei|drei)undzwanzig|zwanzig|dreizehn|vierzehn|f(?:[üÜ]|ue)nfzehn|sechzehn|siebzehn|achtzehn|neunzehn|zw(?:[öÖ]|oe)lf|sieben|sechs|vier|f(?:[üÜ]|ue)nf|drei|acht|neun|zehn|zwei|zwo|eins|elf|null)"
    };
}

macro_rules! h_1_12 {
    () => {
        "(?:1[0-2]|0?[1-9]|zw(?:[öÖ]|oe)lf|sieben|sechs|vier|f(?:[üÜ]|ue)nf|drei|acht|neun|zehn|zwei|zwo|eins?|elf)"
    };
}

macro_rules! word_ord_day {
    () => {
        "(?:(?:ein|zwei|drei|vier|f(?:[üÜ]|ue)nf|sechs|sieben|acht|neun)undzwanzigste[nrsm]?|einunddrei(?:ß|ẞ|ss)igste[nrsm]?|zwanzigste[nrsm]?|drei(?:ß|ẞ|ss)igste[nrsm]?|(?:dreizehn|vierzehn|f(?:[üÜ]|ue)nfzehn|sechzehn|siebzehn|achtzehn|neunzehn)te[nrsm]?|(?:erste|zweite|dritte|vierte|f(?:[üÜ]|ue)nfte|sechste|sieb(?:en)?te|achte|neunte|zehnte|elfte|zw(?:[öÖ]|oe)lfte)[nrsm]?)"
    };
}

macro_rules! pod_mer {
    () => {
        "(?:vormittags|nachmittags|morgens|mittags|abends|nachts|fr(?:[üÜ]|ue)h|am\\s+(?:Morgen|Vormittag|Mittag|Nachmittag|Abend)|in\\s+der\\s+(?:Fr(?:[üÜ]|ue)h|Nacht))"
    };
}

macro_rules! ap_dot_pat {
    () => {
        "(?:a\\.\\s*m\\.?|p\\.\\s*m\\.?|pm)"
    };
}

macro_rules! unit_guard_words_no_uhr {
    () => {
        "Minuten?|Min\\.|Sekunden?|Sek\\.|Stunden?|Std\\.|Tag(?:es|en?)?|Wochen?|Monat(?:es|en?|s)?|Jahr(?:es|en?)?|Euro|Dollar|Cent|Prozent|Grad|km|kg|cm|mm|ml|Mal|Platz|Pl(?:[äÄ]|ae)tze|Liga|Klasse|Stock|Etage|Kapitel|Teil|Abschnitt|Absatz|Rang|Quartal|Auflage|Version"
    };
}

macro_rules! unit_guard_words {
    () => {
        concat!("Uhr|", unit_guard_words_no_uhr!())
    };
}

const DE_ALNUM: &str = concat!("[", de_chars!(), "]");
const TIME_GUARD0: &str = concat!("[.:/\\-", de_chars!(), "]");
const ALNUM_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, DE_ALNUM), ("guard1", false, DE_ALNUM)];
const GUARD_AM_FOLLOW: &str = "(?:[a-zA-Z0-9äöüÄÖÜßẞÀ-ÖØ-öø-ÿ]|\\s+(?:[A-ZÄÖÜ]|(?i:n[äÄ]chst|naechst|letzt|kommend|vergangen|vorig|erst|zweit|dritt|selb|gleich|montag|dienstag|mittwoch|donnerstag|freitag|samstag|sonnabend|sonntag|morgen|vormittag|mittag|nachmittag|abend|nacht|wochenende|anfang|ende|tag|datum)|[0-9]))";

const WEEKDAYS: &[(&str, &[Component])] = &[
    ("montag", &[Component::Weekday(1)]),
    ("montags", &[Component::Weekday(1)]),
    ("mon.", &[Component::Weekday(1)]),
    ("mo.", &[Component::Weekday(1)]),
    ("mo", &[Component::Weekday(1)]),
    ("dienstag", &[Component::Weekday(2)]),
    ("dienstags", &[Component::Weekday(2)]),
    ("die.", &[Component::Weekday(2)]),
    ("di.", &[Component::Weekday(2)]),
    ("di", &[Component::Weekday(2)]),
    ("mittwoch", &[Component::Weekday(3)]),
    ("mittwochs", &[Component::Weekday(3)]),
    ("mit.", &[Component::Weekday(3)]),
    ("mi.", &[Component::Weekday(3)]),
    ("mi", &[Component::Weekday(3)]),
    ("donnerstag", &[Component::Weekday(4)]),
    ("donnerstags", &[Component::Weekday(4)]),
    ("don.", &[Component::Weekday(4)]),
    ("do.", &[Component::Weekday(4)]),
    ("do", &[Component::Weekday(4)]),
    ("freitag", &[Component::Weekday(5)]),
    ("freitags", &[Component::Weekday(5)]),
    ("fre.", &[Component::Weekday(5)]),
    ("fr.", &[Component::Weekday(5)]),
    ("fr", &[Component::Weekday(5)]),
    ("samstag", &[Component::Weekday(6)]),
    ("samstags", &[Component::Weekday(6)]),
    ("sonnabend", &[Component::Weekday(6)]),
    ("sonnabends", &[Component::Weekday(6)]),
    ("sam.", &[Component::Weekday(6)]),
    ("sa.", &[Component::Weekday(6)]),
    ("sa", &[Component::Weekday(6)]),
    ("sonntag", &[Component::Weekday(7)]),
    ("sonntags", &[Component::Weekday(7)]),
    ("son.", &[Component::Weekday(7)]),
    ("so.", &[Component::Weekday(7)]),
    ("so", &[Component::Weekday(7)]),
];

const MONTHS: &[(&str, &[Component])] = &[
    ("januar", &[Component::Month(1)]),
    ("januars", &[Component::Month(1)]),
    ("jänner", &[Component::Month(1)]),
    ("jänners", &[Component::Month(1)]),
    ("jaenner", &[Component::Month(1)]),
    ("jaenners", &[Component::Month(1)]),
    ("jan.", &[Component::Month(1)]),
    ("jan", &[Component::Month(1)]),
    ("jän.", &[Component::Month(1)]),
    ("jän", &[Component::Month(1)]),
    ("jaen.", &[Component::Month(1)]),
    ("jaen", &[Component::Month(1)]),
    ("februar", &[Component::Month(2)]),
    ("februars", &[Component::Month(2)]),
    ("feber", &[Component::Month(2)]),
    ("feb.", &[Component::Month(2)]),
    ("feb", &[Component::Month(2)]),
    ("märz", &[Component::Month(3)]),
    ("maerz", &[Component::Month(3)]),
    ("mär.", &[Component::Month(3)]),
    ("mär", &[Component::Month(3)]),
    ("maer.", &[Component::Month(3)]),
    ("maer", &[Component::Month(3)]),
    ("mrz.", &[Component::Month(3)]),
    ("mrz", &[Component::Month(3)]),
    ("april", &[Component::Month(4)]),
    ("aprils", &[Component::Month(4)]),
    ("apr.", &[Component::Month(4)]),
    ("apr", &[Component::Month(4)]),
    ("mai", &[Component::Month(5)]),
    ("juni", &[Component::Month(6)]),
    ("jun.", &[Component::Month(6)]),
    ("jun", &[Component::Month(6)]),
    ("juli", &[Component::Month(7)]),
    ("jul.", &[Component::Month(7)]),
    ("jul", &[Component::Month(7)]),
    ("august", &[Component::Month(8)]),
    ("augusts", &[Component::Month(8)]),
    ("aug.", &[Component::Month(8)]),
    ("aug", &[Component::Month(8)]),
    ("september", &[Component::Month(9)]),
    ("septembers", &[Component::Month(9)]),
    ("sept.", &[Component::Month(9)]),
    ("sept", &[Component::Month(9)]),
    ("sep.", &[Component::Month(9)]),
    ("sep", &[Component::Month(9)]),
    ("oktober", &[Component::Month(10)]),
    ("oktobers", &[Component::Month(10)]),
    ("okt.", &[Component::Month(10)]),
    ("okt", &[Component::Month(10)]),
    ("november", &[Component::Month(11)]),
    ("novembers", &[Component::Month(11)]),
    ("nov.", &[Component::Month(11)]),
    ("nov", &[Component::Month(11)]),
    ("dezember", &[Component::Month(12)]),
    ("dezembers", &[Component::Month(12)]),
    ("dez.", &[Component::Month(12)]),
    ("dez", &[Component::Month(12)]),
];

fn de_word_atom(w: &str) -> Option<i32> {
    Some(match w {
        "null" => 0,
        "ein" | "eine" | "einen" | "einem" | "einer" | "eines" | "eins" => 1,
        "zwei" | "zwo" => 2,
        "drei" => 3,
        "vier" => 4,
        "fünf" | "fuenf" => 5,
        "sechs" => 6,
        "sieben" => 7,
        "acht" => 8,
        "neun" => 9,
        "zehn" => 10,
        "elf" => 11,
        "zwölf" | "zwoelf" => 12,
        "dreizehn" => 13,
        "vierzehn" => 14,
        "fünfzehn" | "fuenfzehn" => 15,
        "sechzehn" => 16,
        "siebzehn" => 17,
        "achtzehn" => 18,
        "neunzehn" => 19,
        "zwanzig" => 20,
        "dreißig" | "dreissig" => 30,
        "vierzig" => 40,
        "fünfzig" | "fuenfzig" => 50,
        "sechzig" => 60,
        "siebzig" => 70,
        "achtzig" => 80,
        "neunzig" => 90,
        "hundert" | "einhundert" => 100,
        _ => return None,
    })
}

fn parse_de_num(s: &str) -> Option<i32> {
    if let Some(n) = crate::number(s) {
        return Some(n);
    }
    let lower = s.to_lowercase();
    if let Some(n) = de_word_atom(&lower) {
        return Some(n);
    }
    let (ones_s, tens_s) = lower.split_once("und")?;
    let ones = de_word_atom(ones_s)?;
    let tens = de_word_atom(tens_s)?;
    if !(1..=9).contains(&ones) || !(20..=90).contains(&tens) || tens % 10 != 0 {
        return None;
    }
    Some(tens + ones)
}

fn parse_de_ord_day_unbounded(s: &str) -> Option<i32> {
    if s.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        let lower = s.to_ascii_lowercase();
        let trimmed = lower.trim_end_matches(['e', 'n', 'r', 'm', 's', 't', '.']);
        return crate::number(trimmed);
    }
    let lower = s.to_lowercase();
    let stem = lower
        .trim_end_matches(['n', 'r', 'm', 's'])
        .strip_suffix('e')
        .unwrap_or(&lower);
    Some(match stem {
        "erst" => 1,
        "zweit" => 2,
        "dritt" => 3,
        "viert" => 4,
        "fünft" | "fuenft" => 5,
        "sechst" => 6,
        "siebt" | "siebent" => 7,
        "acht" => 8,
        "neunt" => 9,
        "zehnt" => 10,
        "elft" => 11,
        "zwölft" | "zwoelft" => 12,
        _ => {
            if let Some(base) = stem.strip_suffix("st") {
                parse_de_num(base)?
            } else if let Some(base) = stem.strip_suffix('t') {
                parse_de_num(base)?
            } else {
                parse_de_num(&lower)?
            }
        }
    })
}

fn parse_de_day_unbounded(s: &str) -> Option<i32> {
    if s.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        let lower = s.to_ascii_lowercase();
        let trimmed = lower.trim_end_matches(['e', 'n', 'r', 'm', 's', 't', '.']);
        crate::number(trimmed)
    } else {
        parse_de_ord_day_unbounded(s)
    }
}

fn parse_de_ord(s: &str) -> Option<i32> {
    let lower = s.to_lowercase();
    if lower.starts_with("letzt") {
        return Some(-1);
    }
    let d = parse_de_ord_day_unbounded(s)?;
    (1..=5).contains(&d).then_some(d)
}

fn parse_de_weekday(s: &str) -> Option<i32> {
    WEEKDAYS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Weekday(n) => Some(*n),
            _ => None,
        })
}

fn parse_de_month(s: &str) -> Option<i32> {
    MONTHS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Month(n) => Some(*n),
            _ => None,
        })
}

fn parse_de_mod_offset(s: &str) -> i32 {
    let lower = s.to_lowercase();
    if lower.starts_with("übern") || lower.starts_with("uebern") {
        2
    } else if lower.starts_with("nächst")
        || lower.starts_with("naechst")
        || lower.starts_with("kommend")
        || lower.starts_with("folgend")
    {
        1
    } else if lower.starts_with("vorletzt") {
        -2
    } else if lower.starts_with("letzt")
        || lower.starts_with("vergangen")
        || lower.starts_with("vorig")
        || lower.starts_with("vorherig")
    {
        -1
    } else {
        0
    }
}

fn parse_de_offset(value: i32, unit: &str) -> Option<Component> {
    let lower = unit.to_lowercase();
    if lower.starts_with("tag") {
        Some(Component::RelativeDay(value))
    } else if lower.starts_with("woch") {
        Some(Component::Week(value, false))
    } else if lower.starts_with("monat") {
        Some(Component::MonthOffset(value))
    } else if lower.starts_with("jahr") {
        Some(Component::YearOffset(value))
    } else {
        None
    }
}

fn pod_component(pod: &str) -> Option<Component> {
    let lower = pod.to_lowercase();
    if lower.starts_with("mitternacht") {
        Some(Component::Time(0, Some(0), None))
    } else if lower.starts_with("mittag") {
        Some(Component::Time(12, Some(0), None))
    } else if lower.contains("morgen")
        || lower.contains("vormittag")
        || lower.contains("früh")
        || lower.contains("frueh")
    {
        Some(Component::Meridiem(false))
    } else if lower.contains("nachmittag") || lower.contains("abend") || lower.contains("nacht") {
        Some(Component::Meridiem(true))
    } else {
        None
    }
}

fn apply_de_period(
    h: i32,
    base_h: i32,
    stepped_back: bool,
    mer: Option<Capture<'_>>,
    ap: Option<Capture<'_>>,
) -> Option<Option<bool>> {
    if let Some(ap_m) = ap {
        let is_pm = ap_m
            .as_str()
            .as_bytes()
            .first()?
            .eq_ignore_ascii_case(&b'p');
        if is_pm && !(1..=23).contains(&base_h) {
            return None;
        }
        if !is_pm && !(0..=12).contains(&base_h) {
            return None;
        }
        return Some(Some(if stepped_back && base_h == 12 {
            !is_pm
        } else {
            is_pm
        }));
    }
    let Some(mer_m) = mer else {
        return Some(None);
    };
    let m = mer_m.as_str().to_lowercase();
    if m.contains("vormittag") || m.contains("morgen") || m.contains("früh") || m.contains("frueh")
    {
        if !(0..=12).contains(&base_h) {
            return None;
        }
        Some(Some(false))
    } else if m.contains("mittag") {
        // Check "vormittags" already handled above.
        if !(1..=14).contains(&base_h) {
            return None;
        }
        Some(Some(!(stepped_back && base_h == 12)))
    } else if m.contains("nachmittag") || m.contains("abend") {
        if !(1..=23).contains(&base_h) {
            return None;
        }
        Some(Some(!(stepped_back && base_h == 12)))
    } else if m.contains("nacht") {
        if !(0..=23).contains(&base_h) {
            return None;
        }
        if stepped_back && base_h == 12 {
            Some(Some(true))
        } else if h == 0 || h == 12 || (1..=5).contains(&h) {
            Some(Some(false))
        } else {
            Some(Some(true))
        }
    } else {
        None
    }
}

pub fn language() -> Language {
    Language::new(
        "de",
        r"(?i)(?:[\s,@]+|(?:um|am|an|im|in|ab|gegen|etwa|circa|ca\.?|den|dem|der|die|das|des|zu|zum|zur)(?:\s+|,|$))+",
        vec![
            Pattern::with_builder(
                "de_nthWeekday",
                concat!(
                    "(?i)(?P<guard0>)(?:d(?:er|en|em|as)\\s+)?(?P<ord>[1-5]\\.|[1-5]te[nrsm]?|erste[nrsm]?|zweite[nrsm]?|dritte[nrsm]?|vierte[nrsm]?|f(?:[üÜ]|ue)nfte[nrsm]?|letzte[nrsm]?)\\s+(?P<wd>",
                    wd_nextlast!(),
                    ")\\s+(?:im(?:\\s+Monat)?|des(?:\\s+Monats)?|in|von|vom)\\s+(?P<mo>",
                    month_all!(),
                    ")(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let ord = parse_de_ord(c.name("ord")?.as_str())?;
                    let wd = parse_de_weekday(c.name("wd")?.as_str())?;
                    let mo = parse_de_month(c.name("mo")?.as_str())?;
                    Some(vec![Component::Nth(ord, wd, mo)])
                },
            ),
            Pattern::with_builder(
                "de_partOfDay",
                r"(?i)(?P<guard0>)(?:(?P<rel>(?:[üÜ]|ue)ber(?:[üÜ]|ue)bermorgen|vorvorgestern|(?:[üÜ]|ue)bermorgen|vorgestern|gestern|morgen|heute?)\s+(?P<pod>vormittags?|nachmittags?|mitternachts?|morgens?|mittags?|abends?|nachts?|fr(?:[üÜ]|ue)h)|(?P<dmod>(?:heutig|gestrig|morgig|dies|letzt|vergangen|vorig)e[nrsm]?)\s+(?P<dpod>Vormittag|Nachmittag|Mitternacht|Morgen|Mittag|Abend|Nacht|Fr(?:[üÜ]|ue)h))(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let (day, pod_str) = if let Some(rel) = c.name("rel") {
                        let r = rel.as_str().to_lowercase();
                        let d = if r.starts_with("überüber") || r.starts_with("ueberueber") {
                            3
                        } else if r.starts_with("vorvor") {
                            -3
                        } else if r.starts_with("über") || r.starts_with("ueber") {
                            2
                        } else if r.starts_with("vor") {
                            -2
                        } else if r.starts_with("gest") {
                            -1
                        } else if r.starts_with("morg") {
                            1
                        } else {
                            0
                        };
                        (d, c.name("pod")?.as_str())
                    } else {
                        let m = c.name("dmod")?.as_str().to_lowercase();
                        let d = if m.starts_with("morgig") {
                            1
                        } else if m.starts_with("gestrig")
                            || m.starts_with("letzt")
                            || m.starts_with("vergangen")
                            || m.starts_with("vorig")
                        {
                            -1
                        } else {
                            0
                        };
                        (d, c.name("dpod")?.as_str())
                    };
                    Some(vec![Component::RelativeDay(day), pod_component(pod_str)?])
                },
            ),
            Pattern::new(
                "de_relativeDay",
                r"(?i)(?P<guard0>)((?:[üÜ]ber[üÜ]bermorgen|ueberuebermorgen)|vorvorgestern|(?:[üÜ]|ue)bermorgen|vorgestern|gestern|morgen|heute)(?P<guard1>)",
                ALNUM_GUARDS,
                &[
                    ("heute", &[Component::RelativeDay(0)]),
                    ("morgen", &[Component::RelativeDay(1)]),
                    ("übermorgen", &[Component::RelativeDay(2)]),
                    ("uebermorgen", &[Component::RelativeDay(2)]),
                    ("überübermorgen", &[Component::RelativeDay(3)]),
                    ("ueberuebermorgen", &[Component::RelativeDay(3)]),
                    ("gestern", &[Component::RelativeDay(-1)]),
                    ("vorgestern", &[Component::RelativeDay(-2)]),
                    ("vorvorgestern", &[Component::RelativeDay(-3)]),
                ],
            ),
            Pattern::with_builder(
                "de_weekdayPartOfDay",
                concat!(
                    "(?i)(?P<guard0>)(?:(?P<mod>",
                    mod_all!(),
                    ")\\s+)?(?P<wd>",
                    wd_stem!(),
                    ")(?:\\s*-\\s*|\\s+)?(?P<pod>vormittags?|nachmittags?|mitternachts?|morgens?|mittags?|abends?|nachts?|fr(?:[üÜ]|ue)h)(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let wd = parse_de_weekday(c.name("wd")?.as_str())?;
                    let pod = pod_component(c.name("pod")?.as_str())?;
                    let mut out = Vec::new();
                    if let Some(m) = c.name("mod") {
                        let off = parse_de_mod_offset(m.as_str());
                        if off != 0 {
                            out.push(Component::Week(off, false));
                        }
                    }
                    out.push(Component::Weekday(wd));
                    out.push(pod);
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "de_nextLastWeekday",
                concat!(
                    "(?i)(?P<guard0>)(?:(?P<wd_w>",
                    wd_nextlast!(),
                    ")\\s+(?:in\\s+)?(?:der\\s+)?(?P<wmod>",
                    mod_all!(),
                    ")\\s+Woche|(?P<mod>",
                    mod_all!(),
                    ")\\s+(?P<wd>",
                    wd_nextlast!(),
                    "))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    if let Some(wd_w) = c.name("wd_w") {
                        let wd = parse_de_weekday(wd_w.as_str())?;
                        let off = parse_de_mod_offset(c.name("wmod")?.as_str());
                        return Some(vec![Component::Week(off, true), Component::Weekday(wd)]);
                    }
                    let wd = parse_de_weekday(c.name("wd")?.as_str())?;
                    let off = parse_de_mod_offset(c.name("mod")?.as_str());
                    if off == 0 {
                        Some(vec![Component::Weekday(wd)])
                    } else {
                        Some(vec![Component::Week(off, false), Component::Weekday(wd)])
                    }
                },
            ),
            Pattern::with_builder(
                "de_weekend",
                concat!(
                    "(?i)(?P<guard0>)(?:(?P<mod>",
                    mod_all!(),
                    ")\\s+)?Wochenendes?(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let off = c.name("mod").map_or(0, |m| parse_de_mod_offset(m.as_str()));
                    if !(0..2).contains(&off) {
                        Some(vec![Component::Week(off, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "de_anchor",
                concat!(
                    "(?i)(?P<guard0>)(?:(?P<mod>",
                    mod_all!(),
                    ")\\s+(?P<u>Woche|Monat(?:es|s)?|Jahr(?:es|e)?)|(?P<heuer>heuer)|(?P<vorjahr>Vorjahr(?:es)?))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    if c.name("heuer").is_some() {
                        return Some(vec![Component::YearOffset(0)]);
                    }
                    if c.name("vorjahr").is_some() {
                        return Some(vec![Component::YearOffset(-1)]);
                    }
                    let off = parse_de_mod_offset(c.name("mod")?.as_str());
                    let u = c.name("u")?.as_str().to_lowercase();
                    Some(vec![if u.starts_with("woch") {
                        Component::Week(off, true)
                    } else if u.starts_with("monat") {
                        Component::MonthOffset(off)
                    } else {
                        Component::YearOffset(off)
                    }])
                },
            ),
            Pattern::with_builder(
                "de_monthNextLast",
                concat!(
                    "(?i)(?P<guard0>)(?P<mod>",
                    mod_next1!(),
                    "|",
                    mod_past1!(),
                    "|",
                    mod_this!(),
                    ")\\s+(?P<mo>",
                    month_all!(),
                    ")(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, reference| {
                    let mo = parse_de_month(c.name("mo")?.as_str())?;
                    let off = parse_de_mod_offset(c.name("mod")?.as_str());
                    if off == 0 {
                        return Some(vec![Component::Month(mo)]);
                    }
                    let ref_m = reference.month() as i32;
                    let y_off = if off < 0 {
                        if mo < ref_m { 0 } else { -1 }
                    } else if mo > ref_m {
                        0
                    } else {
                        1
                    };
                    Some(vec![Component::YearOffset(y_off), Component::Month(mo)])
                },
            ),
            Pattern::with_builder(
                "de_within",
                concat!(
                    "(?i)(?P<guard0>)(?:(?:innerhalb(?:\\s+von)?|binnen)\\s+(?:de[nr]\\s+(?:(?:n[äÄ]|nae)chsten|kommenden)\\s+)?(?P<n1>",
                    num_any!(),
                    ")\\s+(?P<u1>Tag(?:es|en?)?|Wochen?)|(?:in|f(?:[üÜ]|ue)r|w(?:[äÄ]|ae)hrend|im\\s+Laufe|(?:[üÜ]|ue)ber)\\s+de[nr]\\s+(?:(?:n[äÄ]|nae)chsten|kommenden)\\s+(?P<n2>",
                    num_any!(),
                    ")\\s+(?P<u2>Tag(?:es|en?)?|Wochen?))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let (n_s, u_s) = if let Some(n1) = c.name("n1") {
                        (n1.as_str(), c.name("u1")?.as_str())
                    } else {
                        (c.name("n2")?.as_str(), c.name("u2")?.as_str())
                    };
                    let mut n = parse_de_num(n_s)?;
                    if u_s.to_lowercase().starts_with("woch") {
                        n = n.checked_mul(7)?;
                    }
                    Some(vec![Component::Within(n)])
                },
            ),
            Pattern::with_builder(
                "de_offset",
                concat!(
                    "(?i)(?P<guard0>)(?:(?:in|nach)\\s+(?P<fn1>",
                    num_any!(),
                    ")\\s+(?P<fu1>Tag(?:es|en?)?|Wochen?|Monat(?:es|en?|s)?|Jahr(?:es|en?)?)|(?P<fn2>",
                    num_any!(),
                    ")\\s+(?P<fu2>Tag(?:es|en?)?|Wochen?|Monat(?:es|en?|s)?|Jahr(?:es|en?)?)\\s+(?:sp(?:[äÄ]|ae)ter|ab\\s+(?:jetzt|heute)|von\\s+(?:jetzt|heute)\\s+an)|vor\\s+(?P<pn1>",
                    num_any!(),
                    ")\\s+(?P<pu1>Tag(?:es|en?)?|Wochen?|Monat(?:es|en?|s)?|Jahr(?:es|en?)?)|(?P<pn2>",
                    num_any!(),
                    ")\\s+(?P<pu2>Tag(?:es|en?)?|Wochen?|Monat(?:es|en?|s)?|Jahr(?:es|en?)?)\\s+(?:vorher|zuvor|fr(?:[üÜ]|ue)her|her|zur(?:[üÜ]|ue)ck))(?P<guard1>)"
                ),
                ALNUM_GUARDS,
                |c, _| {
                    let (neg, n_s, u_s) = if let Some(n) = c.name("fn1") {
                        (false, n.as_str(), c.name("fu1")?.as_str())
                    } else if let Some(n) = c.name("fn2") {
                        (false, n.as_str(), c.name("fu2")?.as_str())
                    } else if let Some(n) = c.name("pn1") {
                        (true, n.as_str(), c.name("pu1")?.as_str())
                    } else {
                        (true, c.name("pn2")?.as_str(), c.name("pu2")?.as_str())
                    };
                    let raw = parse_de_num(n_s)?;
                    let val = if neg { raw.checked_neg()? } else { raw };
                    Some(vec![parse_de_offset(val, u_s)?])
                },
            ),
            Pattern::with_builder(
                "de_dayMonth",
                concat!(
                    "(?i)(?P<guard0>)(?P<d>[0-9]{1,2}(?:\\.|te[nrsm]?)?|",
                    word_ord_day!(),
                    ")(?:\\s+des\\s+Monats\\s+|\\s+|\\s*[-/]\\s*)(?P<m>",
                    month_all!(),
                    ")(?P<guard1>)(?:(?:\\s*(?:im\\s+Jahr(?:e)?|des\\s+Jahres)\\s+|\\s*,\\s*|\\s+|[-/])(?P<y>(?:1[0-9]|2[0-9])[0-9]{2})(?P<guard2>))?"
                ),
                &[
                    ("guard0", true, concat!("[./\\-", de_chars!(), "]")),
                    ("guard1", false, DE_ALNUM),
                    (
                        "guard2",
                        false,
                        concat!(
                            "(?i)(?:[%€$",
                            de_chars!(),
                            "]|:[0-9]|\\.[0-9]|-[0-9]|\\s*(?:Euro|Dollar|Prozent|Uhr|km|kg|Mal)",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    let d = parse_de_day_unbounded(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return Some(invalid_date_sentinel());
                    }
                    let m = parse_de_month(c.name("m")?.as_str())?;
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(y_m) = c.name("y") {
                        out.push(Component::Year(crate::number(y_m.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "de_monthDay",
                concat!(
                    "(?i)(?P<guard0>)(?P<m>",
                    month_all!(),
                    ")\\s+(?P<d>[0-9]{1,2}(?:\\.|te[nrsm]?)?)(?:(?:\\s*,\\s*|\\s+)(?P<y>(?:1[0-9]|2[0-9])[0-9]{2})(?P<guard2>)|(?P<guard1>))"
                ),
                &[
                    ("guard0", true, DE_ALNUM),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[:/\\-%€$",
                            de_chars!(),
                            "]|\\.[0-9]|\\s*(?:",
                            unit_guard_words!(),
                            ")",
                            word_end!(),
                            ")"
                        ),
                    ),
                    (
                        "guard2",
                        false,
                        concat!(
                            "(?i)(?:[%€$",
                            de_chars!(),
                            "]|:[0-9]|\\.[0-9]|-[0-9]|\\s*(?:Euro|Dollar|Prozent|Uhr|km|kg|Mal)",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    let m = parse_de_month(c.name("m")?.as_str())?;
                    let d = parse_de_day_unbounded(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return Some(invalid_date_sentinel());
                    }
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(y_m) = c.name("y") {
                        out.push(Component::Year(crate::number(y_m.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "de_monthYear",
                concat!(
                    "(?i)(?P<guard0>)(?P<m>",
                    month_all!(),
                    ")(?:\\s+(?:des\\s+Jahres|im\\s+Jahr(?:e)?)\\s+|\\s*,\\s*|\\s+)(?P<y>(?:1[0-9]|2[0-9])[0-9]{2})(?P<guard1>)"
                ),
                &[
                    ("guard0", true, DE_ALNUM),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[%€$",
                            de_chars!(),
                            "]|:[0-9]|\\.[0-9]|-[0-9]|\\s*(?:Euro|Dollar|Prozent|Uhr|km|kg|Mal)",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    let m = parse_de_month(c.name("m")?.as_str())?;
                    let y = crate::number(c.name("y")?.as_str())?;
                    Some(vec![Component::Month(m), Component::Year(y)])
                },
            ),
            Pattern::with_builder(
                "de_namedYear",
                "(?i)(?P<guard0>)(?:im\\s+Jahr(?:e)?|Jahr(?:es)?)\\s+(?P<y>(?:1[0-9]|2[0-9])[0-9]{2})(?P<guard1>)",
                &[
                    ("guard0", true, DE_ALNUM),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[:/\\-%€$",
                            de_chars!(),
                            "]|\\.[0-9]|\\s*(?:",
                            unit_guard_words!(),
                            ")",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| Some(vec![Component::Year(crate::number(c.name("y")?.as_str())?)]),
            ),
            Pattern::with_builder(
                "de_numericDate",
                r"(?P<guard0>)(?:(?P<iy>[0-9]{4})[-/.](?P<im>[0-9]{1,2})[-/.](?P<id>[0-9]{1,2})|(?P<pd>[0-9]{1,2})\.(?P<pm>[0-9]{1,2})\.(?P<py>[0-9]{2,4})|(?P<sd>[0-9]{1,2})/(?P<sm>[0-9]{1,2})/(?P<sy>[0-9]{2,4})|(?P<dd>[0-9]{1,2})-(?P<dm>[0-9]{1,2})-(?P<dy>[0-9]{2,4})|(?P<dmd>[0-9]{1,2})\.(?P<dmm>0?[1-9]|1[0-2])\.(?P<guard_dm>)|(?P<yd>[0-9]{1,2})/(?P<ym>0[1-9]|1[0-2])(?P<guard_dm2>))(?P<guard1>)",
                &[
                    ("guard0", true, concat!("[./\\-", de_chars!(), "]")),
                    (
                        "guard1",
                        false,
                        concat!("(?:[:/", de_chars!(), "]|\\.[0-9]|-[0-9])"),
                    ),
                    (
                        "guard_dm",
                        false,
                        concat!(
                            "(?i)(?:[:/.\\-",
                            de_chars!(),
                            "]|\\s*(?:Uhr|Euro|Dollar|Prozent|km|kg|cm|mm|Grad|Abschnitt|Absatz|Kapitel|Auflage|Version)",
                            word_end!(),
                            ")"
                        ),
                    ),
                    (
                        "guard_dm2",
                        false,
                        concat!(
                            "(?i)(?:[:/.\\-%€$",
                            de_chars!(),
                            "]|\\s*(?:",
                            unit_guard_words!(),
                            ")",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    if let Some(iy) = c.name("iy") {
                        let y = crate::number(iy.as_str())?;
                        let m = crate::number(c.name("im")?.as_str())?;
                        let d = crate::number(c.name("id")?.as_str())?;
                        Some(vec![
                            Component::Year(y),
                            Component::Month(m),
                            Component::Day(d),
                        ])
                    } else if let Some(dmd) = c.name("dmd") {
                        let d = crate::number(dmd.as_str())?;
                        let m = crate::number(c.name("dmm")?.as_str())?;
                        Some(vec![Component::Month(m), Component::Day(d)])
                    } else if let Some(yd) = c.name("yd") {
                        let d = crate::number(yd.as_str())?;
                        let m = crate::number(c.name("ym")?.as_str())?;
                        Some(vec![Component::Month(m), Component::Day(d)])
                    } else {
                        let (ds, ms, ys) = if let Some(pd) = c.name("pd") {
                            (pd.as_str(), c.name("pm")?.as_str(), c.name("py")?.as_str())
                        } else if let Some(sd) = c.name("sd") {
                            (sd.as_str(), c.name("sm")?.as_str(), c.name("sy")?.as_str())
                        } else {
                            (
                                c.name("dd")?.as_str(),
                                c.name("dm")?.as_str(),
                                c.name("dy")?.as_str(),
                            )
                        };
                        let y = parse_2_or_4_year(ys)?;
                        let m = crate::number(ms)?;
                        let d = crate::number(ds)?;
                        Some(vec![
                            Component::Year(y),
                            Component::Month(m),
                            Component::Day(d),
                        ])
                    }
                },
            ),
            Pattern::with_builder(
                "de_spokenTime",
                concat!(
                    "(?i)(?P<guard0>)(?:(?:(?:um|gegen)\\s+)?(?P<vhm>[0-9]{1,2}|",
                    num_1_59!(),
                    ")\\s+(?:Minuten?\\s+)?(?P<vhdir>vor|nach)\\s+halb\\s+(?P<vhh>",
                    h_1_12!(),
                    ")(?:\\s*Uhr)?(?:\\s*(?P<vhmer>",
                    pod_mer!(),
                    ")|\\s*(?P<vhap>",
                    ap_dot_pat!(),
                    "))?|(?:(?:um|gegen)\\s+)?(?P<dv>dreiviertel|viertel)\\s+(?:(?P<vdir>vor|nach)\\s+)?(?P<vh>Mitternacht|Mittag|",
                    h_1_12!(),
                    ")(?:\\s*Uhr)?(?:\\s*(?P<vmer>",
                    pod_mer!(),
                    ")|\\s*(?P<vap>",
                    ap_dot_pat!(),
                    "))?|(?:(?:um|gegen)\\s+)?halb\\s+(?P<hh>",
                    h_1_12!(),
                    ")(?:\\s*Uhr)?(?:\\s*(?P<hmer>",
                    pod_mer!(),
                    ")|\\s*(?P<hap>",
                    ap_dot_pat!(),
                    "))?|(?P<mpm>[0-9]{1,2}|",
                    num_1_59!(),
                    ")\\s+(?:Minuten?\\s+)?(?P<mdir>vor|nach)\\s+(?P<mh>Mitternacht|Mittag|",
                    h_1_12!(),
                    ")(?:\\s*Uhr)?(?:\\s*(?P<mmer>",
                    pod_mer!(),
                    ")|\\s*(?P<map>",
                    ap_dot_pat!(),
                    "))?|(?:punkt|genau)\\s+(?P<ph>",
                    h_0_23!(),
                    ")(?:\\s*Uhr)?(?:\\s*(?P<pmer>",
                    pod_mer!(),
                    ")|\\s*(?P<pap>",
                    ap_dot_pat!(),
                    "))?)(?P<guard1>)"
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[",
                            de_chars!(),
                            ":]|\\.[0-9]|\\.\\s*(?:",
                            month_all!(),
                            ")|\\s*(?:",
                            unit_guard_words_no_uhr!(),
                            ")",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    if let Some(vhm) = c.name("vhm") {
                        let min_off = parse_de_num(vhm.as_str())?;
                        if !(1..=29).contains(&min_off) {
                            return None;
                        }
                        let base_h = parse_de_num(c.name("vhh")?.as_str())?;
                        if !(1..=12).contains(&base_h) {
                            return None;
                        }
                        let is_vor = c.name("vhdir")?.as_str().eq_ignore_ascii_case("vor");
                        let h = (base_h - 1).rem_euclid(24);
                        let min = if is_vor { 30 - min_off } else { 30 + min_off };
                        let pm = apply_de_period(h, base_h, true, c.name("vhmer"), c.name("vhap"))?;
                        return Some(vec![Component::Time(h, Some(min), pm)]);
                    }
                    if let Some(dv) = c.name("dv") {
                        let is_drei = dv.as_str().to_lowercase().starts_with("drei");
                        let vdir = c.name("vdir").map(|m| m.as_str().to_lowercase());
                        if is_drei && vdir.is_some() {
                            return None;
                        }
                        let vh = c.name("vh")?.as_str();
                        let is_noon = vh.eq_ignore_ascii_case("mittag");
                        let is_mid = vh.eq_ignore_ascii_case("mitternacht");
                        let base_h = if is_noon {
                            12
                        } else if is_mid {
                            0
                        } else {
                            let h = parse_de_num(vh)?;
                            if !(1..=12).contains(&h) {
                                return None;
                            }
                            h
                        };
                        let (h, min, stepped_back) = if is_drei {
                            ((base_h - 1).rem_euclid(24), 45, true)
                        } else {
                            match vdir.as_deref() {
                                Some("nach") => (base_h, 15, false),
                                Some("vor") => ((base_h - 1).rem_euclid(24), 45, true),
                                _ => ((base_h - 1).rem_euclid(24), 15, true),
                            }
                        };
                        let pm = if is_noon {
                            if c.name("vmer").is_some() || c.name("vap").is_some() {
                                return None;
                            }
                            Some(!stepped_back)
                        } else if is_mid {
                            if c.name("vmer").is_some() || c.name("vap").is_some() {
                                return None;
                            }
                            if stepped_back {
                                Some(true)
                            } else {
                                Some(false)
                            }
                        } else {
                            apply_de_period(h, base_h, stepped_back, c.name("vmer"), c.name("vap"))?
                        };
                        return Some(vec![Component::Time(h, Some(min), pm)]);
                    }
                    if let Some(hh) = c.name("hh") {
                        let base_h = parse_de_num(hh.as_str())?;
                        if !(1..=12).contains(&base_h) {
                            return None;
                        }
                        let h = (base_h - 1).rem_euclid(24);
                        let pm = apply_de_period(h, base_h, true, c.name("hmer"), c.name("hap"))?;
                        return Some(vec![Component::Time(h, Some(30), pm)]);
                    }
                    if let Some(mpm) = c.name("mpm") {
                        let min = parse_de_num(mpm.as_str())?;
                        if !(1..=59).contains(&min) {
                            return None;
                        }
                        let mh = c.name("mh")?.as_str();
                        let is_noon = mh.eq_ignore_ascii_case("mittag");
                        let is_mid = mh.eq_ignore_ascii_case("mitternacht");
                        let base_h = if is_noon {
                            12
                        } else if is_mid {
                            0
                        } else {
                            let h = parse_de_num(mh)?;
                            if !(1..=12).contains(&h) {
                                return None;
                            }
                            h
                        };
                        let is_vor = c.name("mdir")?.as_str().eq_ignore_ascii_case("vor");
                        let (h, final_m) = if is_vor {
                            ((base_h - 1).rem_euclid(24), 60 - min)
                        } else {
                            (base_h, min)
                        };
                        let pm = if is_noon {
                            if c.name("mmer").is_some() || c.name("map").is_some() {
                                return None;
                            }
                            Some(!is_vor)
                        } else if is_mid {
                            if c.name("mmer").is_some() || c.name("map").is_some() {
                                return None;
                            }
                            if is_vor { Some(true) } else { Some(false) }
                        } else {
                            apply_de_period(h, base_h, is_vor, c.name("mmer"), c.name("map"))?
                        };
                        return Some(vec![Component::Time(h, Some(final_m), pm)]);
                    }
                    let ph = c.name("ph")?.as_str();
                    let h = parse_de_num(ph)?;
                    if !(0..24).contains(&h) {
                        return None;
                    }
                    let pm = apply_de_period(h, h, false, c.name("pmer"), c.name("pap"))?;
                    Some(vec![Component::Time(h, Some(0), pm)])
                },
            ),
            Pattern::with_builder(
                "de_leadingNightTime",
                concat!(
                    "(?i)(?P<guard0>)(?:nachts|in\\s+der\\s+Nacht)\\s+(?:um\\s+)?(?P<h>",
                    h_0_23!(),
                    ")(?::(?P<m>[0-9]{2}))?(?:\\s*Uhr)?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, DE_ALNUM),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[",
                            de_chars!(),
                            ":]|\\.[0-9]|\\.\\s*(?:",
                            month_all!(),
                            ")|\\s*(?:",
                            unit_guard_words_no_uhr!(),
                            ")",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    let h = parse_de_num(c.name("h")?.as_str())?;
                    let min = match c.name("m") {
                        Some(mm) => crate::number(mm.as_str())?,
                        None => 0,
                    };
                    let pm = if h == 0 || h == 12 || (1..=5).contains(&h) {
                        Some(false)
                    } else {
                        Some(true)
                    };
                    Some(vec![Component::Time(h, Some(min), pm)])
                },
            ),
            Pattern::with_builder(
                "de_uhrMinTime",
                concat!(
                    "(?i)(?P<guard0>)(?P<h>",
                    h_0_23!(),
                    ")\\s*Uhr\\s+(?P<m>[0-9]{1,2}|",
                    num_1_59!(),
                    ")(?P<guard_min>)(?:\\s*(?P<mer>",
                    pod_mer!(),
                    ")|\\s*(?P<ap>",
                    ap_dot_pat!(),
                    "))?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    (
                        "guard_min",
                        false,
                        concat!(
                            "(?i)(?:[0-9:]|\\.[0-9]|\\.\\s*(?:",
                            month_all!(),
                            ")|\\s*(?:",
                            unit_guard_words!(),
                            ")",
                            word_end!(),
                            ")"
                        ),
                    ),
                    ("guard1", false, DE_ALNUM),
                ],
                |c, _| {
                    let h = parse_de_num(c.name("h")?.as_str())?;
                    let m = parse_de_num(c.name("m")?.as_str())?;
                    if !(0..24).contains(&h) || !(0..60).contains(&m) {
                        return None;
                    }
                    let pm = apply_de_period(h, h, false, c.name("mer"), c.name("ap"))?;
                    Some(vec![Component::Time(h, Some(m), pm)])
                },
            ),
            Pattern::with_builder(
                "de_uhrTime",
                concat!(
                    "(?i)(?P<guard0>)(?P<h>",
                    h_0_23!(),
                    ")\\s*Uhr(?:\\s+punkt)?(?:\\s*(?P<mer>",
                    pod_mer!(),
                    ")|\\s*(?P<ap>",
                    ap_dot_pat!(),
                    "))?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[",
                            de_chars!(),
                            "]|\\s+(?:[6-9][0-9]|sechzig|siebzig|achtzig|neunzig)\\s*(?:[^0-9:a-zA-ZäöüÄÖÜßẞÀ-ÖØ-öø-ÿ\\s]|$))"
                        ),
                    ),
                ],
                |c, _| {
                    let h = parse_de_num(c.name("h")?.as_str())?;
                    if !(0..24).contains(&h) {
                        return None;
                    }
                    let pm = apply_de_period(h, h, false, c.name("mer"), c.name("ap"))?;
                    Some(vec![Component::Time(h, Some(0), pm)])
                },
            ),
            Pattern::with_builder(
                "de_timeAmPm",
                concat!(
                    "(?i)(?P<guard0>)(?P<h>[0-9]{1,2})(?::(?P<m>[0-9]{2})(?::(?P<s>[0-9]{2}))?)?\\s*(?:(?P<ap_dot>",
                    ap_dot_pat!(),
                    ")(?P<guard1>)|(?P<ap_am>am)(?P<guard_am>))"
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    ("guard1", false, DE_ALNUM),
                    ("guard_am", false, GUARD_AM_FOLLOW),
                ],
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
                    let is_pm = c
                        .name("ap_dot")
                        .is_some_and(|v| v.as_str().as_bytes()[0].eq_ignore_ascii_case(&b'p'));
                    let valid_h = if is_pm {
                        if m.is_some() {
                            (1..=23).contains(&h)
                        } else {
                            (1..=12).contains(&h)
                        }
                    } else {
                        (0..=12).contains(&h)
                    };
                    valid_h.then_some(vec![Component::Time(h, m, Some(is_pm))])
                },
            ),
            Pattern::with_builder(
                "de_colonDotTime",
                concat!(
                    "(?i)(?P<guard0>)(?:(?P<dh>[0-9]{1,2})\\.(?P<dm>[0-9]{2})\\s*Uhr(?:\\s*(?P<dmer>",
                    pod_mer!(),
                    ")|\\s*(?P<dap>",
                    ap_dot_pat!(),
                    "))?(?P<guard1>)|(?P<ch>[0-9]{1,2}):(?P<cm>[0-9]{2})(?::(?P<cs>[0-9]{2}))?(?:\\s*Uhr)?(?:\\s*(?P<cmer>",
                    pod_mer!(),
                    ")|\\s*(?P<cap>",
                    ap_dot_pat!(),
                    "))?(?P<guard2>))"
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    ("guard1", false, DE_ALNUM),
                    ("guard2", false, concat!("(?:[", de_chars!(), "]|:[0-9])")),
                ],
                |c, _| {
                    if let Some(dh) = c.name("dh") {
                        let h = crate::number(dh.as_str())?;
                        let m = crate::number(c.name("dm")?.as_str())?;
                        let pm = apply_de_period(h, h, false, c.name("dmer"), c.name("dap"))?;
                        return Some(vec![Component::Time(h, Some(m), pm)]);
                    }
                    let h = crate::number(c.name("ch")?.as_str())?;
                    let m = crate::number(c.name("cm")?.as_str())?;
                    if let Some(sm) = c.name("cs")
                        && !(0..60).contains(&crate::number(sm.as_str())?)
                    {
                        return None;
                    }
                    let pm = apply_de_period(h, h, false, c.name("cmer"), c.name("cap"))?;
                    Some(vec![Component::Time(h, Some(m), pm)])
                },
            ),
            Pattern::with_builder(
                "de_umHour",
                concat!(
                    "(?i)(?P<guard0>)um\\s+(?P<h>",
                    h_0_23_no_bare_ein!(),
                    ")(?:\\s*(?P<mer>",
                    pod_mer!(),
                    "))?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, DE_ALNUM),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[",
                            de_chars!(),
                            ".:/\\-]|\\s*(?:%|€|\\$|",
                            unit_guard_words!(),
                            "|Dinge|Sachen|Punkte|Schritte|Stellen|Personen|Leute|Teilnehmer|F(?:[äÄ]|ae)lle|Fragen|Prozentpunkte)",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    let h = parse_de_num(c.name("h")?.as_str())?;
                    if !(0..24).contains(&h) {
                        return None;
                    }
                    let pm = apply_de_period(h, h, false, c.name("mer"), None)?;
                    Some(vec![Component::Time(h, None, pm)])
                },
            ),
            Pattern::with_builder(
                "de_fixedTime",
                r"(?i)(?P<guard0>)(?:mitternachts|Mitternacht|(?:am\s+|zu\s+)?Mittag)(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let s = c.get(0)?.as_str().to_lowercase();
                    let h = if s.contains("mitternacht") { 0 } else { 12 };
                    Some(vec![Component::Time(h, Some(0), None)])
                },
            ),
            Pattern::with_builder(
                "de_meridiem",
                r"(?i)(?P<guard0>)(?:(?:am(?:\s+(?:fr(?:[üÜ]|ue)hen|sp(?:[äÄ]|ae)ten))?|des)\s+(?P<m1>Morgen|Vormittag|Nachmittag|Abend)|in\s+der\s+(?P<m2>Fr(?:[üÜ]|ue)h|Nacht)|des\s+(?P<m3>Morgens|Vormittags|Nachmittags|Abends|Nachts)|(?P<m4>vormittags|nachmittags|morgens|mittags|abends|nachts))(?P<guard1>)",
                ALNUM_GUARDS,
                |c, _| {
                    let s = c
                        .name("m1")
                        .or_else(|| c.name("m2"))
                        .or_else(|| c.name("m3"))
                        .or_else(|| c.name("m4"))?
                        .as_str()
                        .to_lowercase();
                    let pm = !(s.starts_with("morgen")
                        || s.starts_with("vormittag")
                        || s.starts_with("früh")
                        || s.starts_with("frueh"));
                    Some(vec![Component::Meridiem(pm)])
                },
            ),
            Pattern::with_builder(
                "de_day",
                concat!(
                    "(?i)(?P<guard0>)(?:(?:(?:am|ab|bis(?:\\s+zum)?|den|der|dem|des|vom|zum|jeden)\\s+)?(?P<d1>[0-9]{1,2})\\.\\s+des\\s+Monats|(?:am|ab|bis(?:\\s+zum)?|den|der|dem|des|vom|zum|jeden)\\s+(?P<d2>[0-9]{1,2}\\.|[0-9]{1,2}te[nrsm]?|",
                    word_ord_day!(),
                    ")|(?P<d3>[0-9]{1,2}te[nrsm]?))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, concat!("[./\\-", de_chars!(), "]")),
                    (
                        "guard1",
                        false,
                        concat!(
                            "(?i)(?:[:/",
                            de_chars!(),
                            "]|\\.[0-9]|\\s*(?:",
                            month_all!(),
                            "|",
                            wd_all!(),
                            "|",
                            unit_guard_words!(),
                            "|Weltkrieg|Jahrhundert|Jahrtausend|Blick|Schritt|Anlauf|Versuch|Gedanken)",
                            word_end!(),
                            ")"
                        ),
                    ),
                ],
                |c, _| {
                    let raw = c
                        .name("d1")
                        .or_else(|| c.name("d2"))
                        .or_else(|| c.name("d3"))?
                        .as_str();
                    let d = parse_de_day_unbounded(raw)?;
                    (1..=31).contains(&d).then(|| vec![Component::Day(d)])
                },
            ),
            Pattern::new(
                "de_weekday",
                concat!("(?i)(?P<guard0>)(", wd_all!(), ")(?P<guard1>)"),
                ALNUM_GUARDS,
                WEEKDAYS,
            ),
            Pattern::new(
                "de_month",
                concat!("(?i)(?P<guard0>)(", month_all!(), ")(?P<guard1>)"),
                ALNUM_GUARDS,
                MONTHS,
            ),
            Pattern::new("de_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
        ],
    )
}
