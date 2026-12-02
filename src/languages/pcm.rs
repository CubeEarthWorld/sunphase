use crate::{Capture, Captures, Component, Language, Pattern};

const G_ALNUM: &str = r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]";
const G_COLON_ALNUM: &str = r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}:]";
const G_TIME_PRE: &str = r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}.:/\-]";
const G_SPOKEN_PRE: &str = r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}.:/'’\-]";
const G_DATE_PRE: &str = r"[0-9./\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]";
const G_DATE_POST: &str = r"(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|\.[0-9]|-[0-9])";

const AMPM_PAT: &str = r"(?:a\.\s*m\.?|p\.\s*m\.?|am|pm)";

const MONTH_DAY_GUARD1: &str = concat!(
    r"(?:[0-9:/\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%$€₦]|\.[0-9]|\s+(?:a\.\s*m\.?|p\.\s*m\.?|am|pm|o['’]?clock|[oọóò]kl[oọóò]k|oclock|",
    r"(?:days?|weeks?|w[iíìị]ks?|months?|m[oọóò]nts?|years?|y[iíìị][aáàạ]s?|hours?|hrs?|minutes?|mins?|seconds?|secs?|percent|naira|kobo|ngn|dollars?|people|persons?|times|items|things|steps|pages|votes|goals|seats|cars|km|kg|cm|mm|mb|gb|kb)",
    r")(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))"
);

const AT_HOUR_GUARD1: &str = concat!(
    r"(?:[0-9:/\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%$€₦]|\.[0-9]|\s*(?:a\.\s*m\.?|p\.\s*m\.?|am|pm|o['’]?clock|[oọóò]kl[oọóò]k|oclock)|",
    r"\s+(?:days?|weeks?|w[iíìị]ks?|months?|m[oọóò]nts?|years?|y[iíìị][aáàạ]s?|hours?|hrs?|minutes?|mins?|seconds?|secs?|percent|naira|kobo|ngn|dollars?|people|persons?|times|items|things|steps|pages|votes|goals|seats|cars|km|kg|cm|mm|mb|gb|kb|st|nd|rd|th)",
    r"(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))"
);

const UNIT_NUM_GUARD1: &str = concat!(
    r"(?:[0-9:/\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%$€₦]|\.[0-9]|",
    r"\s+(?:days?|weeks?|w[iíìị]ks?|months?|m[oọóò]nts?|years?|y[iíìị][aáàạ]s?|hours?|hrs?|minutes?|mins?|seconds?|secs?|percent|naira|kobo|ngn|dollars?|people|persons?|times|items|things|steps|pages|votes|goals|seats|cars|km|kg|cm|mm|mb|gb|kb|st|nd|rd|th)",
    r"(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))"
);

const ORD_DAY_GUARD1: &str = concat!(
    r"(?:[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|",
    r"\s+(?:place|floor|time|times|person|anniversary|birthday|century|centuries|grade|class|position|prize|award|round|half|quarter|step|shot|goal|attempt|try|item|thing|man|woman|boy|girl|street|avenue|road)",
    r"(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{02AF}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))"
);

const CA: &str = r"[aáàạAÁÀẠ][\u{0300}\u{0301}\u{0323}]{0,2}";
const CE: &str = r"[eẹéèɛEẸÉÈƐ][\u{0300}\u{0301}\u{0323}]{0,2}";
const CI: &str = r"[iíìịIÍÌỊ][\u{0300}\u{0301}\u{0323}]{0,2}";
const CO: &str = r"[oọóòɔOỌÓÒƆ][\u{0300}\u{0301}\u{0323}]{0,2}";
const CU: &str = r"[uúùụUÚÙỤ][\u{0300}\u{0301}\u{0323}]{0,2}";

fn fold_pcm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ('\u{0300}'..='\u{036F}').contains(&ch) {
            continue;
        }
        let mapped = match ch {
            'ẹ' | 'Ẹ' | 'é' | 'É' | 'è' | 'È' | 'ê' | 'Ê' | 'ɛ' | 'Ɛ' => 'e',
            'ọ' | 'Ọ' | 'ó' | 'Ó' | 'ò' | 'Ò' | 'ô' | 'Ô' | 'ɔ' | 'Ɔ' => 'o',
            'á' | 'Á' | 'à' | 'À' | 'â' | 'Â' | 'ạ' | 'Ạ' => 'a',
            'í' | 'Í' | 'ì' | 'Ì' | 'î' | 'Î' | 'ị' | 'Ị' => 'i',
            'ú' | 'Ú' | 'ù' | 'Ù' | 'û' | 'Û' | 'ụ' | 'Ụ' => 'u',
            'ń' | 'Ń' | 'ǹ' | 'Ǹ' | 'ñ' | 'Ñ' => 'n',
            'ṣ' | 'Ṣ' => 's',
            '’' | '‘' => '\'',
            c => c.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

fn pcm_word_num(w: &str) -> Option<i32> {
    Some(match w {
        "zero" | "ziro" => 0,
        "one" | "wan" | "won" | "first" | "fest" => 1,
        "two" | "tu" | "second" | "sekond" => 2,
        "three" | "tiri" | "tre" | "tri" | "third" | "tod" => 3,
        "four" | "fourth" | "fot" => 4,
        "five" | "faiv" | "fayv" | "faif" | "fifth" | "fift" => 5,
        "six" | "sis" | "siks" | "sixth" | "sikst" | "sist" => 6,
        "seven" | "sevin" | "sevun" | "seventh" | "sevint" => 7,
        "eight" | "et" | "eit" | "eht" | "eighth" | "etth" => 8,
        "nine" | "nain" | "nayn" | "ninth" | "naint" => 9,
        "ten" | "tenth" | "tent" => 10,
        "eleven" | "ilevin" | "ilevun" | "eleventh" => 11,
        "twelve" | "twelv" | "twelf" | "twelfth" => 12,
        "thirteen" | "tatin" | "tetin" | "thirteenth" => 13,
        "fourteen" | "fotin" | "fourteenth" => 14,
        "fifteen" | "fiftin" | "fifteenth" => 15,
        "sixteen" | "sikstin" | "sistin" | "sixteenth" => 16,
        "seventeen" | "sevintin" | "seventeenth" => 17,
        "eighteen" | "eitin" | "etin" | "eighteenth" => 18,
        "nineteen" | "naintin" | "nayntin" | "nineteenth" => 19,
        "twenty" | "twenti" | "twentieth" => 20,
        "thirty" | "tati" | "teti" | "thirtieth" => 30,
        "forty" | "foti" => 40,
        "fifty" | "fifti" => 50,
        "sixty" | "siksti" => 60,
        "seventy" | "sevinti" => 70,
        "eighty" | "eti" => 80,
        "ninety" | "nainti" => 90,
        "hundred" | "hondred" => 100,
        _ => return None,
    })
}

fn parse_pcm_num(s: &str) -> Option<i32> {
    if let Some(n) = crate::number(s) {
        return Some(n);
    }
    if s.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        let lower = s.to_ascii_lowercase();
        for suffix in ["st", "nd", "rd", "th"] {
            if let Some(stem) = lower.strip_suffix(suffix) {
                return crate::number(stem);
            }
        }
        return None;
    }
    let folded = fold_pcm(s);
    let mut parts = folded.split([' ', '-']).filter(|p| !p.is_empty());
    let first = parts.next()?;
    match parts.next() {
        None => pcm_word_num(first),
        Some(second) if parts.next().is_none() => {
            if matches!(second, "hundred" | "hondred") {
                let mult = if matches!(first, "a" | "an") {
                    1
                } else {
                    pcm_word_num(first)?
                };
                return mult.checked_mul(100);
            }
            let tens = pcm_word_num(first)?;
            let unit = pcm_word_num(second)?;
            if matches!(tens, 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90) && (1..=9).contains(&unit) {
                Some(tens + unit)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_pcm_count(s: &str) -> Option<i32> {
    let folded = fold_pcm(s);
    if matches!(folded.as_str(), "a" | "an") {
        return Some(1);
    }
    parse_pcm_num(s)
}

fn parse_pcm_day(s: &str) -> Option<i32> {
    let d = parse_pcm_num(s)?;
    (1..=31).contains(&d).then_some(d)
}

fn parse_pcm_month(s: &str) -> Option<i32> {
    let key = fold_pcm(s.trim_end_matches('.'));
    Some(match key.as_str() {
        "january" | "januari" | "janwari" | "jan" => 1,
        "february" | "febuari" | "febwari" | "febuary" | "feb" => 2,
        "march" | "mach" | "mar" => 3,
        "april" | "epril" | "apr" => 4,
        "may" => 5,
        "june" | "jun" => 6,
        "july" | "julai" | "julay" | "jul" => 7,
        "august" | "ogost" | "aug" => 8,
        "september" | "septemba" | "sept" | "sep" => 9,
        "october" | "oktoba" | "oct" => 10,
        "november" | "novemba" | "nov" => 11,
        "december" | "disemba" | "dec" => 12,
        _ => return None,
    })
}

fn parse_pcm_weekday(s: &str) -> Option<i32> {
    let key = fold_pcm(s.trim_end_matches('.'));
    Some(match key.as_str() {
        "monday" | "monde" | "mande" | "mondi" | "mon" => 1,
        "tuesday" | "tusday" | "tuzday" | "tusde" | "tuzde" | "tuzdi" | "tues" | "tue" => 2,
        "wednesday" | "wensday" | "wensde" | "wenesde" | "wednesde" | "wed" => 3,
        "thursday" | "tosday" | "tosde" | "tasde" | "thurs" | "thur" | "thu" => 4,
        "friday" | "fraide" | "frayde" | "fradi" | "fri" => 5,
        "saturday" | "satoday" | "satode" | "satede" | "satde" | "satdi" | "sat" => 6,
        "sunday" | "sonday" | "sonde" | "sande" | "sondi" | "sun" => 7,
        _ => return None,
    })
}

fn parse_pcm_ord(s: &str) -> Option<i32> {
    match fold_pcm(s).as_str() {
        "last" | "las" => Some(-1),
        _ => {
            let n = parse_pcm_num(s)?;
            (1..=5).contains(&n).then_some(n)
        }
    }
}

fn parse_pcm_offset(value: i32, unit: &str) -> Option<Component> {
    let key = fold_pcm(unit);
    if key.starts_with('d') {
        Some(Component::RelativeDay(value))
    } else if key.starts_with('w') {
        Some(Component::Week(value, false))
    } else if key.starts_with('m') {
        Some(Component::MonthOffset(value))
    } else if key.starts_with('y') {
        Some(Component::YearOffset(value))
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum MerKind {
    Morning,
    Afternoon,
    Evening,
    Night,
}

fn parse_mer_kind(s: &str) -> Option<MerKind> {
    let key = fold_pcm(s);
    if key.ends_with("morning") || key.ends_with("monin") || key.ends_with("moning") {
        Some(MerKind::Morning)
    } else if key.ends_with("afternoon") || key.ends_with("aftanun") || key.ends_with("afternun") {
        Some(MerKind::Afternoon)
    } else if key.ends_with("evening") || key.ends_with("ivnin") || key.ends_with("ivning") {
        Some(MerKind::Evening)
    } else if key.ends_with("night") || key.ends_with("nait") || key.ends_with("nite") {
        Some(MerKind::Night)
    } else {
        None
    }
}

fn mer_is_pm(kind: MerKind) -> bool {
    !matches!(kind, MerKind::Morning)
}

fn mer_pm_for_hour(h: i32, kind: MerKind) -> Option<bool> {
    match kind {
        MerKind::Morning => (0..=12).contains(&h).then_some(false),
        MerKind::Afternoon | MerKind::Evening => (1..=23).contains(&h).then_some(true),
        // In Pidgin, "12 for night" = 00:00 and "1..4 for night" = 01:00..04:00, while 5..11 = PM.
        MerKind::Night => {
            if h == 0 || h == 12 || (1..=4).contains(&h) {
                Some(false)
            } else if (5..=11).contains(&h) || (17..=23).contains(&h) {
                Some(true)
            } else {
                None
            }
        }
    }
}

fn parse_ap(m: Option<Capture<'_>>) -> Option<bool> {
    m.map(|v| {
        v.as_str()
            .as_bytes()
            .first()
            .is_some_and(|b| b.eq_ignore_ascii_case(&b'p'))
    })
}

fn shift_clock(h: i32, delta_min: i32, ap: Option<bool>) -> Option<Component> {
    if let Some(is_pm) = ap {
        if !(1..=12).contains(&h) {
            return None;
        }
        let h24 = match (h, is_pm) {
            (12, false) => 0,
            (12, true) => 12,
            (v, true) => v + 12,
            (v, false) => v,
        };
        let total = delta_min.checked_add(h24 * 60)?.rem_euclid(24 * 60);
        let out_h = total / 60;
        let out_m = total % 60;
        Some(Component::Time(out_h, Some(out_m), Some(out_h >= 12)))
    } else {
        if !(0..24).contains(&h) {
            return None;
        }
        let total = delta_min.checked_add(h * 60)?.rem_euclid(24 * 60);
        Some(Component::Time(total / 60, Some(total % 60), None))
    }
}

fn resolve_spoken_hour(raw: &str) -> Option<i32> {
    let key = fold_pcm(raw);
    if matches!(key.as_str(), "midnight" | "midnait" | "midnite") {
        Some(0)
    } else if matches!(key.as_str(), "noon" | "midday" | "midde") {
        Some(12)
    } else {
        parse_pcm_num(raw)
    }
}

fn resolve_mer_ap(
    h: i32,
    ap_cap: Option<Capture<'_>>,
    mer_cap: Option<Capture<'_>>,
) -> Option<Option<bool>> {
    if ap_cap.is_some() {
        if !(1..=12).contains(&h) {
            return None;
        }
        return Some(parse_ap(ap_cap));
    }
    if let Some(mer_m) = mer_cap {
        let kind = parse_mer_kind(mer_m.as_str())?;
        return Some(Some(mer_pm_for_hour(h, kind)?));
    }
    Some(None)
}

fn parse_rel_day_str(raw: &str) -> i32 {
    let s = fold_pcm(raw);
    if s.contains("after") || s.starts_with("next") {
        2
    } else if s.contains("before") {
        -2
    } else if s.contains("tomo") || s.contains("tumo") {
        1
    } else if s.contains("yest") {
        -1
    } else {
        0
    }
}

fn parse_pod(c: &Captures<'_>) -> Option<(i32, MerKind)> {
    if c.name("tonight").is_some() {
        return Some((0, MerKind::Night));
    }
    if c.name("last_n").is_some() {
        return Some((-1, MerKind::Night));
    }
    if let Some(m) = c.name("dp_mer") {
        return Some((0, parse_mer_kind(m.as_str())?));
    }
    let day = parse_rel_day_str(c.name("rel_pod")?.as_str());
    let kind = parse_mer_kind(c.name("rp_mer")?.as_str())?;
    Some((day, kind))
}

pub fn language() -> Language {
    let alnum_guards = [("guard0", true, G_ALNUM), ("guard1", false, G_ALNUM)];

    // Note: "fo"/"fọ" is excluded from numerals because it is a common Pidgin spelling of "for".
    let word_1_9 = format!(
        r"(?:seven|s{CE}v(?:{CI}|[uU])n|three|tiri|four|five|faiv|fayv|faif|eight|eit|nine|nain|nayn|siks|six|sis|one|wan|won|two|tu|tre|tri|et)"
    );
    let word_1_59 = format!(
        r"(?:(?:twenty|tw{CE}nti|thirty|tati|t{CE}ti|forty|f{CO}ti|fifty|fifti)(?:[-\s]+{word_1_9})?|nineteen|naintin|nayntin|eighteen|eitin|etin|seventeen|sevintin|sixteen|sikstin|sistin|fifteen|fiftin|fourteen|f{CO}tin|thirteen|tatin|tetin|twelve|tw{CE}lv|twelf|eleven|il{CE}v(?:{CI}|[uU])n|ten|t{CE}n|{word_1_9})"
    );
    let word_any = format!(
        r"(?:(?:a|an|one|wan)\s+(?:hundred|h{CO}ndr{CE}d)|(?:twenty|tw{CE}nti|thirty|tati|t{CE}ti|forty|f{CO}ti|fifty|fifti|sixty|siksti|seventy|sevinti|eighty|eti|ninety|nainti)(?:[-\s]+{word_1_9})?|hundred|h{CO}ndr{CE}d|{word_1_59}|a|an)"
    );
    let num_1_59 = format!(r"(?:[0-9]{{1,2}}|{word_1_59})");
    let num_count = format!(r"(?:[0-9]+|{word_any})");

    let word_ord_1_9 = format!(
        r"(?:first|f{CE}st|second|s{CE}k{CO}nd|third|t{CO}d|fourth|f{CO}t|fifth|fift|sixth|sikst|sist|seventh|s{CE}vint|eighth|etth|ninth|naint)"
    );
    let word_ord_10_19 = r"(?:nineteenth|eighteenth|seventeenth|sixteenth|fifteenth|fourteenth|thirteenth|twelfth|eleventh|tenth|t[eẹ]nt)";
    let word_ord_1_31 = format!(
        r"(?:(?:thirty|tati)[-\s]+(?:first|f{CE}st)|thirtieth|(?:twenty|tw{CE}nti)[-\s]+{word_ord_1_9}|twentieth|{word_ord_10_19}|{word_ord_1_9})"
    );
    let dig_ord_1_31 =
        r"(?:31st|30th|2[4-9]th|23rd|22nd|21st|20th|1[0-9]th|0?[4-9]th|0?3rd|0?2nd|0?1st)";
    let day_part = format!(r"(?:{dig_ord_1_31}|[0-9]{{1,2}}|{word_ord_1_31})");

    let hour_1_23 = format!(
        r"(?:[0-9]{{1,2}}|(?:twenty|tw{CE}nti)[-\s]+(?:one|wan|two|tu|three|tiri|tre)|twenty|tw{CE}nti|nineteen|naintin|eighteen|eitin|etin|seventeen|sevintin|sixteen|sikstin|fifteen|fiftin|fourteen|f{CO}tin|thirteen|tatin|twelve|tw{CE}lv|eleven|il{CE}v(?:{CI}|[uU])n|ten|t{CE}n|{word_1_9}|zero|ziro)"
    );
    let hour_1_12 = format!(
        r"(?:1[0-2]|0?[1-9]|twelve|tw{CE}lv|eleven|il{CE}v(?:{CI}|[uU])n|ten|t{CE}n|{word_1_9})"
    );
    let spoken_hour_target = format!(r"(?:midnight|midnait|midnite|noon|midday|midde|{hour_1_23})");
    let spoken_to_target = format!(r"(?:midnight|midnait|midnite|noon|midday|midde|{hour_1_12})");

    let month_all = format!(
        r"(?:september|septemba|s{CE}pt{CE}mb{CA}|sept\.?|sep\.?|november|novemba|nov{CE}mb{CA}|nov\.?|december|disemba|d{CI}s{CE}mb{CA}|dec\.?|february|febuari|febwari|febuary|f{CE}bw{CA}r{CI}|f{CE}bu{CA}r{CI}|feb\.?|january|januari|janwari|j{CA}nw{CA}r{CI}|jan\.?|october|oktoba|{CO}kt{CO}b{CA}|oct\.?|august|ogost|{CO}g{CO}st|aug\.?|march|mach|m{CA}ch|mar\.?|april|epril|apr\.?|june|jun\.?|july|julai|julay|jul\.?|may)"
    );
    let wd_all = format!(
        r"(?:wednesday|wednesde|wensday|wensde|w{CE}nsd{CE}|wenesde|wed\.?|thursday|thurs\.?|thur\.?|thu\.?|t{CO}sday|t{CO}sd{CE}|t{CA}sde|saturday|satoday|satode|s{CA}t{CO}d{CE}|satede|satde|satdi|sat\.?|tuesday|tues\.?|tue\.?|tuzday|tusday|tuzde|tusde|tuzdi|monday|monde|m{CO}nd{CE}|mande|mondi|mon\.?|friday|fraide|frayde|fradi|fri\.?|sunday|sonday|sonde|s{CO}nd{CE}|sande|sondi|sun\.?)"
    );

    let today_kw = format!(
        r"(?:today|todey|t{CO}d{CE}y|t{CO}d{CE}|tidey|tide|tudey|tude|(?:dis|this|d{CI}s)\s+day)"
    );
    let tomorrow_kw =
        format!(r"(?:tomorrow|tomorow|tomoro|tumoro|t{CO}m{CO}r{CO}|tumo|tomo|t{CO}m{CO})");
    let yesterday_kw =
        format!(r"(?:yestaday|yesterday|yestiday|yesterde|y{CE}st{CA}d{CE}|yestade|yestide)");
    let rel_day_any = format!(
        r"(?:next[-\s]+{tomorrow_kw}|(?:(?:di|the)\s+)?day\s+after\s+{tomorrow_kw}|(?:(?:di|the)\s+)?day\s+before\s+{yesterday_kw}|{tomorrow_kw}|{yesterday_kw}|{today_kw})"
    );

    let mer_kw = format!(
        r"(?:morning|m{CO}n{CI}ng?|afternoon|{CA}ft{CA}n{CU}n|afternun|evening|{CI}vn{CI}ng?|night|n{CA}{CI}t|nite)"
    );
    let oclock_kw = format!(r"(?:o['’]?clock|{CO}kl{CO}k|oclock)");

    let unit_anchor_w = format!(r"(?:week|w{CI}k)");
    let unit_anchor_m = format!(r"(?:month|m{CO}nt)");
    let unit_anchor_y = format!(r"(?:year|y{CI}{CA})");
    let unit_anchor = format!(r"(?:{unit_anchor_w}|{unit_anchor_m}|{unit_anchor_y})");
    let unit_offset = format!(r"(?:days?|weeks?|w{CI}ks?|months?|m{CO}nts?|years?|y{CI}{CA}s?)");

    let glue = format!(
        r"(?i)(?:[\s,@\-–—]+|[\s,@\-–—]+(?:for|f{CO}|at|by|on|in|inside|insaid|of|di|the|dis|na)(?:[\s,@\-–—]+(?:for|f{CO}|at|by|on|in|inside|insaid|of|di|the|dis|na))*[\s,@\-–—]+)+"
    );

    let part_of_day_prefix = format!(
        r"(?:(?P<tonight>tonight|tonait|tonite|t{CO}n{CA}{CI}t)|(?P<last_n>(?:last|las)\s+(?:night|n{CA}{CI}t|nite))|(?P<dis_pod>(?:dis|this|d{CI}s)\s+(?P<dp_mer>{mer_kw}))|(?P<rel_pod>{rel_day_any})\s+(?:(?:for|f{CO}|in(?:\s+(?:di|the))?)\s+)?(?P<rp_mer>{mer_kw}))"
    );

    Language::new(
        "pcm",
        &glue,
        vec![
            Pattern::with_builder(
                "pcm_nthWeekday",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:di|the)\s+)?(?P<ord>1st|first|f{CE}st|2nd|second|s{CE}k{CO}nd|3rd|third|t{CO}d|4th|fourth|f{CO}t|5th|fifth|fift|last|las)\s+(?P<wd>{wd_all})\s+(?:of|for|f{CO}|in|inside|insaid)(?:\s+(?:di|the)\s+month\s+of)?\s+(?P<mo>{month_all})(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| {
                    let ord = parse_pcm_ord(c.name("ord")?.as_str())?;
                    let wd = parse_pcm_weekday(c.name("wd")?.as_str())?;
                    let mo = parse_pcm_month(c.name("mo")?.as_str())?;
                    Some(vec![Component::Nth(ord, wd, mo)])
                },
            ),
            Pattern::with_builder(
                "pcm_partOfDayTime",
                &format!(
                    r"(?i)(?P<guard0>){part_of_day_prefix}(?:\s+(?:(?P<prep>at|by)\s+|(?:for|f{CO}|on)\s+)|\s+)(?P<h>{hour_1_23})(?::(?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?)?(?:\s*(?P<ap>{AMPM_PAT})|\s*(?P<oclock>{oclock_kw}))?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, G_ALNUM),
                    ("guard1", false, UNIT_NUM_GUARD1),
                ],
                |c, _| {
                    let (day, kind) = parse_pod(c)?;
                    let h = parse_pcm_num(c.name("h")?.as_str())?;
                    let has_colon = c.name("m").is_some();
                    let has_ap = c.name("ap").is_some();
                    let has_prep = c.name("prep").is_some();
                    let has_oclock = c.name("oclock").is_some();
                    // Bare integer without at/by, :MM, am/pm, or o'clock must not swallow "3" in "tomorrow morning 3 days".
                    if !has_colon && !has_ap && !has_prep && !has_oclock {
                        return None;
                    }
                    let m = match c.name("m") {
                        Some(mm) => Some(crate::number(mm.as_str())?),
                        None => has_oclock.then_some(0),
                    };
                    if let Some(sm) = c.name("s")
                        && !(0..60).contains(&crate::number(sm.as_str())?)
                    {
                        return None;
                    }
                    let pm = if has_ap {
                        if !(1..=12).contains(&h) {
                            return None;
                        }
                        let is_pm = parse_ap(c.name("ap"))?;
                        let expected = mer_pm_for_hour(h, kind)?;
                        if is_pm != expected {
                            return None;
                        }
                        Some(is_pm)
                    } else {
                        Some(mer_pm_for_hour(h, kind)?)
                    };
                    Some(vec![Component::RelativeDay(day), Component::Time(h, m, pm)])
                },
            ),
            Pattern::with_builder(
                "pcm_partOfDay",
                &format!(r"(?i)(?P<guard0>){part_of_day_prefix}(?P<guard1>)"),
                &alnum_guards,
                |c, _| {
                    let (day, kind) = parse_pod(c)?;
                    Some(vec![
                        Component::RelativeDay(day),
                        Component::Meridiem(mer_is_pm(kind)),
                    ])
                },
            ),
            Pattern::with_builder(
                "pcm_relativeDay",
                &format!(r"(?i)(?P<guard0>)(?P<rel>{rel_day_any})(?P<guard1>)"),
                &alnum_guards,
                |c, _| {
                    Some(vec![Component::RelativeDay(parse_rel_day_str(
                        c.name("rel")?.as_str(),
                    ))])
                },
            ),
            Pattern::with_builder(
                "pcm_nextLastWeekday",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<pre_mod>(?:dis|this|d{CI}s)\s+past|last|las|(?:(?:dis|this|d{CI}s)\s+)?(?:next|n{CE}kst|nekst|coming)|dis|this|d{CI}s)\s+(?P<pre_wd>{wd_all})|(?P<post_wd>{wd_all})\s+(?P<post_mod>wey\s+(?:dey|de)\s+come|wey\s+(?:don\s+)?pass))(?:\s+(?:(?:for|f{CO}|in(?:\s+(?:di|the))?)\s+)?(?P<pod>{mer_kw})(?:(?:\s+(?:at|by|for|f{CO}|on))?\s+(?P<h>{hour_1_12})(?::(?P<m>[0-9]{{2}}))?\s*(?P<ap>{AMPM_PAT}))?)?(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| {
                    let (mod_s, wd_s) = if let Some(m) = c.name("pre_mod") {
                        (fold_pcm(m.as_str()), c.name("pre_wd")?.as_str())
                    } else {
                        (
                            fold_pcm(c.name("post_mod")?.as_str()),
                            c.name("post_wd")?.as_str(),
                        )
                    };
                    let wd = parse_pcm_weekday(wd_s)?;
                    let mut out = if mod_s.contains("past")
                        || mod_s.starts_with("las")
                        || mod_s.contains("pass")
                    {
                        vec![Component::Week(-1, false), Component::Weekday(wd)]
                    } else if mod_s.contains("next")
                        || mod_s.contains("nekst")
                        || mod_s.contains("coming")
                        || mod_s.contains("come")
                    {
                        vec![Component::Week(1, false), Component::Weekday(wd)]
                    } else {
                        // Emit Weekday(wd) (not Week(0, false)) so "dis <weekday>" resolves forward.
                        vec![Component::Weekday(wd)]
                    };
                    if let Some(pod) = c.name("pod") {
                        let kind = parse_mer_kind(pod.as_str())?;
                        if let Some(hm) = c.name("h") {
                            let h = parse_pcm_num(hm.as_str())?;
                            if !(1..=12).contains(&h) {
                                return None;
                            }
                            let m = match c.name("m") {
                                Some(mm) => Some(crate::number(mm.as_str())?),
                                None => None,
                            };
                            let is_pm = parse_ap(c.name("ap"))?;
                            let expected = mer_pm_for_hour(h, kind)?;
                            if is_pm != expected {
                                return None;
                            }
                            out.push(Component::Time(h, m, Some(is_pm)));
                        } else {
                            out.push(Component::Meridiem(mer_is_pm(kind)));
                        }
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "pcm_weekend",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<past>(?:(?:dis|this|d{CI}s)\s+past|last|las)\s+(?:week[-\s]?end|wik{CE}nd)|(?:week[-\s]?end|wik{CE}nd)\s+wey\s+(?:don\s+)?pass)|(?:(?:(?:dis|this|d{CI}s)\s+)?(?:next|n{CE}kst|nekst|coming)|dis|this|d{CI}s)?\s*(?:week[-\s]?end|wik{CE}nd)(?:\s+wey\s+(?:dey|de)\s+come)?)(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| {
                    if c.name("past").is_some() {
                        Some(vec![Component::Week(-1, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "pcm_anchor",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:di\s+)?(?P<after_u>{unit_anchor})\s+after\s+next|upper\s+(?P<up_u>{unit_anchor})|(?P<pre_mod>(?:dis|this|d{CI}s)\s+past|last|las|previous|(?:(?:dis|this|d{CI}s)\s+)?(?:next|n{CE}kst|nekst|coming)|dis|this|d{CI}s|current)\s+(?P<pre_u>{unit_anchor})|(?P<post_u>{unit_anchor})\s+(?P<post_mod>wey\s+(?:dey|de)\s+come|wey\s+(?:don\s+)?pass))(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| {
                    let (offset, unit_s) = if let Some(u) =
                        c.name("after_u").or_else(|| c.name("up_u"))
                    {
                        (2, fold_pcm(u.as_str()))
                    } else if let Some(m) = c.name("pre_mod") {
                        let ms = fold_pcm(m.as_str());
                        let off =
                            if ms.contains("past") || ms.starts_with("las") || ms == "previous" {
                                -1
                            } else if ms.contains("next")
                                || ms.contains("nekst")
                                || ms.contains("coming")
                            {
                                1
                            } else {
                                0
                            };
                        (off, fold_pcm(c.name("pre_u")?.as_str()))
                    } else {
                        let ms = fold_pcm(c.name("post_mod")?.as_str());
                        let off = if ms.contains("pass") { -1 } else { 1 };
                        (off, fold_pcm(c.name("post_u")?.as_str()))
                    };
                    let comp = if unit_s.starts_with('w') {
                        Component::Week(offset, true)
                    } else if unit_s.starts_with('m') {
                        Component::MonthOffset(offset)
                    } else {
                        Component::YearOffset(offset)
                    };
                    Some(vec![comp])
                },
            ),
            Pattern::with_builder(
                "pcm_within",
                &format!(
                    r"(?i)(?P<guard0>)(?:within\s+(?:(?:di|the)\s+)?(?:(?:next|n{CE}kst|nekst|coming)\s+)?(?P<n1>{num_count})\s+(?P<u1>days?|weeks?|w{CI}ks?)|(?:in|for|f{CO}|inside|insaid)\s+(?:(?:di|the)\s+)?(?:next|n{CE}kst|nekst|coming)\s+(?P<n2>{num_count})\s+(?P<u2>days?|weeks?|w{CI}ks?))(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| {
                    let (ns, us) = if let Some(n1) = c.name("n1") {
                        (n1.as_str(), c.name("u1")?.as_str())
                    } else {
                        (c.name("n2")?.as_str(), c.name("u2")?.as_str())
                    };
                    let n = parse_pcm_count(ns)?;
                    let days = if fold_pcm(us).starts_with('w') {
                        n.checked_mul(7)?
                    } else {
                        n
                    };
                    Some(vec![Component::Within(days)])
                },
            ),
            Pattern::with_builder(
                "pcm_offset",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:in|inside|insaid)\s+(?P<fn1>{num_count})\s+(?P<fu1>{unit_offset})(?:(?:'s?|’s?)\s+time|\s+time)?|(?P<fn2>{num_count})\s+(?P<fu2>{unit_offset})\s+(?:from\s+now|wey\s+(?:dey|de)\s+come|later)|(?P<fn3>{num_count})\s+(?P<fu3>{unit_offset})(?:(?:'s?|’s?)\s+time|\s+time)|after\s+(?P<fn4>{num_count})\s+(?P<fu4>{unit_offset})|(?P<pn1>{num_count})\s+(?P<pu1>{unit_offset})\s+(?:ago|back|before|don\s+pass|wey\s+(?:don\s+)?pass))(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| {
                    // Never treat "go" after a unit as "ago" ("next week go sweet" uses "go" as future marker).
                    let (neg, ns, us) = if let Some(n) = c.name("fn1") {
                        (false, n.as_str(), c.name("fu1")?.as_str())
                    } else if let Some(n) = c.name("fn2") {
                        (false, n.as_str(), c.name("fu2")?.as_str())
                    } else if let Some(n) = c.name("fn3") {
                        (false, n.as_str(), c.name("fu3")?.as_str())
                    } else if let Some(n) = c.name("fn4") {
                        (false, n.as_str(), c.name("fu4")?.as_str())
                    } else {
                        (true, c.name("pn1")?.as_str(), c.name("pu1")?.as_str())
                    };
                    let raw = parse_pcm_count(ns)?;
                    let val = if neg { raw.checked_neg()? } else { raw };
                    Some(vec![parse_pcm_offset(val, us)?])
                },
            ),
            Pattern::with_builder(
                "pcm_numericDate",
                r"(?P<guard0>)(?:(?P<iy>[0-9]{4})[-/.](?P<im>[0-9]{1,2})[-/.](?P<id>[0-9]{1,2})|(?P<sd>[0-9]{1,2})/(?P<sm>[0-9]{1,2})/(?P<sy>[0-9]{2,4})|(?P<dd>[0-9]{1,2})-(?P<dm>[0-9]{1,2})-(?P<dy>[0-9]{2,4})|(?P<pd>[0-9]{1,2})\.(?P<pm>[0-9]{1,2})\.(?P<py>[0-9]{2,4})|(?P<yd>[0-9]{1,2})/(?P<ym>0[1-9]|1[0-2]))(?P<guard1>)",
                &[("guard0", true, G_DATE_PRE), ("guard1", false, G_DATE_POST)],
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
                "pcm_dayMonth",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:di|the)\s+)?(?P<d>{day_part})(?:\s+(?:of|for|f{CO})\s+|\s+|[-/])(?P<m>{month_all})(?P<guard1>)(?:(?:\s*,\s*|\s+(?:of|in)\s+|\s+|[-/])(?P<y>(?:1[89]|2[01])[0-9]{{2}}))?(?P<guard2>)"
                ),
                &[
                    ("guard0", true, G_ALNUM),
                    ("guard1", false, G_ALNUM),
                    ("guard2", false, G_COLON_ALNUM),
                ],
                |c, _| {
                    let d = parse_pcm_day(c.name("d")?.as_str())?;
                    let m = parse_pcm_month(c.name("m")?.as_str())?;
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y") {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "pcm_monthDay",
                &format!(
                    r"(?i)(?P<guard0>)(?P<m>{month_all})(?:\s+(?:di|the))?\s+(?P<d>{day_part})(?P<guard1>)(?:(?:\s*,\s*|\s+(?:of|in)\s+|\s+)(?P<y>(?:1[89]|2[01])[0-9]{{2}}))?(?P<guard2>)"
                ),
                &[
                    ("guard0", true, G_ALNUM),
                    ("guard1", false, MONTH_DAY_GUARD1),
                    ("guard2", false, G_COLON_ALNUM),
                ],
                |c, _| {
                    let m = parse_pcm_month(c.name("m")?.as_str())?;
                    let d = parse_pcm_day(c.name("d")?.as_str())?;
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y") {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "pcm_monthYear",
                &format!(
                    r"(?i)(?P<guard0>)(?P<m>{month_all})(?:\s*,\s*|\s+(?:of|for|f{CO}|in)\s+|\s+)(?P<y>(?:1[89]|2[01])[0-9]{{2}})(?P<guard1>)"
                ),
                &[("guard0", true, G_ALNUM), ("guard1", false, G_COLON_ALNUM)],
                |c, _| {
                    Some(vec![
                        Component::Month(parse_pcm_month(c.name("m")?.as_str())?),
                        Component::Year(crate::number(c.name("y")?.as_str())?),
                    ])
                },
            ),
            Pattern::with_builder(
                "pcm_namedYear",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:for|f{CO}|in|inside|insaid)\s+)?{unit_anchor_y}\s+(?P<y>[0-9]{{4}})(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| Some(vec![Component::Year(crate::number(c.name("y")?.as_str())?)]),
            ),
            Pattern::with_builder(
                "pcm_hmsTime",
                &format!(
                    r"(?i)(?P<guard0>)(?P<h>[0-9]{{1,2}}):(?P<m>[0-9]{{2}}):(?P<s>[0-9]{{2}})(?:\s*(?P<ap>{AMPM_PAT})|\s+(?:(?:for|f{CO}|in|by)\s+(?:di\s+|the\s+)?)?(?P<mer>{mer_kw}))?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, G_TIME_PRE),
                    ("guard1", false, G_COLON_ALNUM),
                ],
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = crate::number(c.name("m")?.as_str())?;
                    let s = crate::number(c.name("s")?.as_str())?;
                    if !(0..60).contains(&s) {
                        return None;
                    }
                    let pm = resolve_mer_ap(h, c.name("ap"), c.name("mer"))?;
                    Some(vec![Component::Time(h, Some(m), pm)])
                },
            ),
            Pattern::with_builder(
                "pcm_colonPartOfDay",
                &format!(
                    r"(?i)(?P<guard0>)(?P<h>[0-9]{{1,2}}):(?P<m>[0-9]{{2}})\s*(?:(?:(?:for|f{CO}|in|by)\s+(?:di\s+|the\s+)?)?(?P<mer>{mer_kw})|(?P<fixed>midnight|midnait|midnite|noon|midday|midde)|{oclock_kw})(?P<guard1>)"
                ),
                &[("guard0", true, G_TIME_PRE), ("guard1", false, G_ALNUM)],
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = crate::number(c.name("m")?.as_str())?;
                    if let Some(fixed) = c.name("fixed") {
                        let k = fold_pcm(fixed.as_str());
                        if h != 12 {
                            return None;
                        }
                        let pm = Some(!k.starts_with("midn"));
                        return Some(vec![Component::Time(12, Some(m), pm)]);
                    }
                    let pm = if let Some(mer) = c.name("mer") {
                        Some(mer_pm_for_hour(h, parse_mer_kind(mer.as_str())?)?)
                    } else {
                        None
                    };
                    Some(vec![Component::Time(h, Some(m), pm)])
                },
            ),
            Pattern::with_builder(
                "pcm_timeAmPm",
                &format!(
                    r"(?i)(?P<guard0>)(?P<h>{hour_1_12}|[0-9]{{1,2}})(?::(?P<m>[0-9]{{2}}))?\s*(?P<ap>{AMPM_PAT})(?P<guard1>)"
                ),
                &[("guard0", true, G_TIME_PRE), ("guard1", false, G_ALNUM)],
                |c, _| {
                    let h = parse_pcm_num(c.name("h")?.as_str())?;
                    if !(1..=12).contains(&h) {
                        return None;
                    }
                    let m = match c.name("m") {
                        Some(mm) => Some(crate::number(mm.as_str())?),
                        None => None,
                    };
                    Some(vec![Component::Time(h, m, parse_ap(c.name("ap")))])
                },
            ),
            Pattern::with_builder(
                "pcm_spokenTime",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:half|haf)\s+past\s+(?P<hp>{spoken_hour_target})|(?:(?:a|one|wan)\s+)?(?:quarter|kw{CA}t{CA}|kw{CO}t{CA})\s+past\s+(?P<qp>{spoken_hour_target})|(?:(?:a|one|wan)\s+)?(?:quarter|kw{CA}t{CA}|kw{CO}t{CA})\s+to\s+(?P<qt>{spoken_hour_target})|(?P<mp_m>{num_1_59})\s+(?:minutes?|mins?)\s+past\s+(?P<mp_h>{spoken_hour_target})|(?P<mp_m2>{num_1_59})\s+past\s+(?P<mp_h2>{spoken_hour_target})|(?P<mt_m>{num_1_59})\s+(?:minutes?|mins?)\s+to\s+(?P<mt_h>{spoken_hour_target})|(?P<mt_m2>{num_1_59})\s+to\s+(?P<mt_h2>{spoken_to_target})|12(?:\s*{oclock_kw})?\s+(?P<fh_kw>midnight|midnait|midnite|noon|midday|midde)|(?P<oc_h>{hour_1_23})\s*{oclock_kw}|(?:don\s+)?clock\s+(?P<clk_v>{hour_1_23})|(?P<hm_h>{hour_1_12})\s+(?:(?:for|f{CO}|in|by)\s+(?:di\s+|the\s+)?)?(?P<hm_mer>{mer_kw}))(?:\s*(?P<ap>{AMPM_PAT})|\s+(?:(?:for|f{CO}|in|by)\s+(?:di\s+|the\s+)?)?(?P<mer>{mer_kw}))?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, G_SPOKEN_PRE),
                    ("guard1", false, UNIT_NUM_GUARD1),
                ],
                |c, _| {
                    if let Some(fh) = c.name("fh_kw") {
                        let h = if fold_pcm(fh.as_str()).starts_with("midn") {
                            0
                        } else {
                            12
                        };
                        return Some(vec![Component::Time(h, Some(0), None)]);
                    }
                    if let Some(hp) = c.name("hp") {
                        let h = resolve_spoken_hour(hp.as_str())?;
                        let pm = resolve_mer_ap(h, c.name("ap"), c.name("mer"))?;
                        return Some(vec![shift_clock(h, 30, pm)?]);
                    }
                    if let Some(qp) = c.name("qp") {
                        let h = resolve_spoken_hour(qp.as_str())?;
                        let pm = resolve_mer_ap(h, c.name("ap"), c.name("mer"))?;
                        return Some(vec![shift_clock(h, 15, pm)?]);
                    }
                    if let Some(qt) = c.name("qt") {
                        let h = resolve_spoken_hour(qt.as_str())?;
                        let pm = resolve_mer_ap(h, c.name("ap"), c.name("mer"))?;
                        return Some(vec![shift_clock(h, -15, pm)?]);
                    }
                    if let Some(ms) = c.name("mp_m").or_else(|| c.name("mp_m2")) {
                        let min = parse_pcm_num(ms.as_str())?;
                        if !(1..=59).contains(&min) {
                            return None;
                        }
                        let hs = c.name("mp_h").or_else(|| c.name("mp_h2"))?.as_str();
                        let h = resolve_spoken_hour(hs)?;
                        let pm = resolve_mer_ap(h, c.name("ap"), c.name("mer"))?;
                        return Some(vec![shift_clock(h, min, pm)?]);
                    }
                    if let Some(ms) = c.name("mt_m").or_else(|| c.name("mt_m2")) {
                        let min = parse_pcm_num(ms.as_str())?;
                        if !(1..=59).contains(&min) {
                            return None;
                        }
                        let hs = c.name("mt_h").or_else(|| c.name("mt_h2"))?.as_str();
                        let h = resolve_spoken_hour(hs)?;
                        let pm = resolve_mer_ap(h, c.name("ap"), c.name("mer"))?;
                        return Some(vec![shift_clock(h, -min, pm)?]);
                    }
                    if let Some(oh) = c.name("oc_h").or_else(|| c.name("clk_v")) {
                        let h = parse_pcm_num(oh.as_str())?;
                        let pm = resolve_mer_ap(h, c.name("ap"), c.name("mer"))?;
                        return Some(vec![Component::Time(h, Some(0), pm)]);
                    }
                    let h = parse_pcm_num(c.name("hm_h")?.as_str())?;
                    let kind = parse_mer_kind(c.name("hm_mer")?.as_str())?;
                    let pm = Some(mer_pm_for_hour(h, kind)?);
                    Some(vec![Component::Time(h, None, pm)])
                },
            ),
            Pattern::new(
                "pcm_fixedTime",
                r"(?i)(?P<guard0>)(midnight|midnait|midnite|mid-night|noon|midday|midde|mid-day)(?P<guard1>)",
                &alnum_guards,
                &[
                    ("midnight", &[Component::Time(0, Some(0), None)]),
                    ("midnait", &[Component::Time(0, Some(0), None)]),
                    ("midnite", &[Component::Time(0, Some(0), None)]),
                    ("mid-night", &[Component::Time(0, Some(0), None)]),
                    ("noon", &[Component::Time(12, Some(0), None)]),
                    ("midday", &[Component::Time(12, Some(0), None)]),
                    ("midde", &[Component::Time(12, Some(0), None)]),
                    ("mid-day", &[Component::Time(12, Some(0), None)]),
                ],
            ),
            Pattern::with_builder(
                "pcm_atHour",
                &format!(r"(?i)(?P<guard0>)(?:at|by)\s+(?P<h>{hour_1_23})(?P<guard1>)"),
                &[("guard0", true, G_ALNUM), ("guard1", false, AT_HOUR_GUARD1)],
                |c, _| {
                    let h = parse_pcm_num(c.name("h")?.as_str())?;
                    (1..=23)
                        .contains(&h)
                        .then(|| vec![Component::Time(h, None, None)])
                },
            ),
            Pattern::with_builder(
                "pcm_meridiem",
                &format!(
                    r"(?i)(?P<guard0>)(?:for|f{CO}|in|by|of)\s+(?:(?:di|the)\s+)?(?P<m>{mer_kw})(?P<guard1>)"
                ),
                &alnum_guards,
                |c, _| {
                    let kind = parse_mer_kind(c.name("m")?.as_str())?;
                    Some(vec![Component::Meridiem(mer_is_pm(kind))])
                },
            ),
            Pattern::with_builder(
                "pcm_ordinalDay",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<d1>{dig_ord_1_31})|(?:on|for|f{CO})\s+(?:di|the)\s+(?P<d2>[0-9]{{1,2}}))(?P<guard1>)"
                ),
                &[("guard0", true, G_ALNUM), ("guard1", false, ORD_DAY_GUARD1)],
                |c, _| {
                    let raw = c.name("d1").or_else(|| c.name("d2"))?.as_str();
                    Some(vec![Component::Day(parse_pcm_day(raw)?)])
                },
            ),
            Pattern::with_builder(
                "pcm_weekday",
                &format!(r"(?i)(?P<guard0>)(?P<wd>{wd_all})(?P<guard1>)"),
                &alnum_guards,
                |c, _| {
                    Some(vec![Component::Weekday(parse_pcm_weekday(
                        c.name("wd")?.as_str(),
                    )?)])
                },
            ),
            Pattern::with_builder(
                "pcm_month",
                &format!(r"(?i)(?P<guard0>)(?P<mo>{month_all})(?P<guard1>)"),
                &alnum_guards,
                |c, _| {
                    Some(vec![Component::Month(parse_pcm_month(
                        c.name("mo")?.as_str(),
                    )?)])
                },
            ),
            Pattern::new("pcm_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
        ],
    )
}
