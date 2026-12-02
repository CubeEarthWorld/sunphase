use crate::{Component, Language, Pattern};

const TASHKEEL: &str = "[\u{064B}-\u{065F}\u{0670}]*";

const WORD_CHAR: &str = "[0-9a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}]";
// Allow attached proclitics و (and) and ف (so/in) right before a token.
const WORD_NO_WF: &str =
    "[0-9a-zA-Z\u{0621}-\u{063A}\u{0640}\u{0642}-\u{0647}\u{0649}-\u{065F}\u{0670}-\u{06D3}]";
const DATE_GUARD0: &str = "[0-9./\\-\u{060D}a-zA-Z\u{0621}-\u{063A}\u{0640}\u{0642}-\u{0647}\u{0649}-\u{065F}\u{0670}-\u{06D3}]";
const DATE_GUARD1: &str = "(?:[0-9:/\u{060D}a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}]|\\.[0-9]|-[0-9]|/[0-9]|\\s*هـ)";
const TIME_GUARD0_WF: &str =
    "[0-9.:/\\-a-zA-Z\u{0621}-\u{063A}\u{0640}\u{0642}-\u{0647}\u{0649}-\u{065F}\u{0670}-\u{06D3}]";
const TIME_GUARD1: &str =
    "[0-9:a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{00B2}\u{00B3}]";
const SPOKEN_GUARD1: &str = "[0-9:a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{00B2}\u{00B3}%٪]|\\s*(?:جنيه|قرش|دولار|يورو|ريال|كيلو|جرام|متر|لتر|مليون)";
const YEAR_GUARD1: &str = "[0-9a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}]|\\s*هـ";

const MONTH_DAY_GUARD1: &str = "[0-9:a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}%٪]|\\.[0-9]|/[0-9]|-[0-9]|\\s*(?:دقيق[ةه]|دقا[يئ]ق|ثاني[ةه]|ثوان[يى]|ساع[ةه]|ساعات|[أإا]يام|يوم|[أإا]سابيع|[أإا]سبوع|[أإا]شهر|شهور|شهر|سنوات|سنين|[أإا]عوام|[aA]\\.?[mM]\\.?|[pP]\\.?[mM]\\.?|هـ|(?:سن[ةه]|عام[\u{064B}-\u{065F}]*(?:ا[\u{064B}-\u{065F}]*)?)(?:\\s*$|\\s+[^0-9\\s]|\\s+[0-9]{1,3}(?:[^0-9]|$)))";
const DAY_GUARD1: &str = "[:./\\-0-9a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}%٪]|\\s*(?:دقيق[ةه]|دقا[يئ]ق|ثاني[ةه]|ثوان[يى]|ساع[ةه]|ساعات|[أإا]يام|[أإا]سابيع|[أإا]سبوع|[أإا]شهر|شهور|شهر|سنوات|سنين|سن[ةه]|[أإا]عوام|عام|[aA]\\.?[mM]\\.?|[pP]\\.?[mM]\\.?|هـ|(?:من\\s+|في\\s+)?(?:شهر\\s+)?(?:يناير|فبراير|مارس|[أإا]بريل|مايو|يوني[وهة]|يولي[وهة]|[أإا]غسطس|سبتمبر|[أإا]كتوبر|نوفمبر|ديسمبر))";
const TODAY_DAY_GUARD2: &str = "\\s*(?:صباحا?|صباح[\u{064B}-\u{065F}]*ا|الصبح|صبح|عالصبح|مساء[\u{064B}-\u{065F}]*ا?|مسا|المسا|[ضظ]هر[\u{064B}-\u{065F}]*ا|ال[ضظ]هر|عال[ضظ]هر|عصر[\u{064B}-\u{065F}]*ا|العصر|عالعصر|المغرب|عالمغرب|ليل[\u{064B}-\u{065F}]*ا|بالليل|بليل|عالليل|الليل|العشا|عشا|فجر[\u{064B}-\u{065F}]*ا|الفجر|عالفجر|قبل\\s+ال[ضظ]هر|بعد\\s+ال[ضظ]هر|ص\\.?|م\\.?|[aA]\\.?[mM]\\.?|[pP]\\.?[mM]\\.?|ونص|و\\s+نص|وربع|و\\s+ربع|و[تث]ل[تث]|و\\s+[تث]ل[تث]|[إأا]لا\\s+(?:ربع|[تث]ل[تث])|بال[ضظ]بط)";
const OFFSET_SING_GUARD: &str = "\\s+(?:[0-9]|ما(?:\\s|$)|(?:ال)?(?:[أإا]?حد|[إأا][تث]نين|[تث]لا[تث]اء?|[أإا]ربعاء?|[أإا]ربع|خميس|جمع[ةه]|سبت)|النهارد[ةها]|انهارد[ةها]|نهارد[ةها]|بكر[ةها]|[إأا]مبارح|غد|غد[\u{064B}-\u{065F}]*ا|[أإا]مس|ال[أإا]مس|البارح[ةه]|يناير|فبراير|مارس|[أإا]بريل|مايو|يوني[وهة]|يولي[وهة]|[أإا]غسطس|سبتمبر|[أإا]كتوبر|نوفمبر|ديسمبر)";
const SPOKEN_MOD_NUM_GUARD: &str = "(?:[:/\\-0-9]|\\.[0-9]|\\s+(?:يناير|فبراير|مارس|[أإا]بريل|مايو|يوني[وهة]|يولي[وهة]|[أإا]غسطس|سبتمبر|[أإا]كتوبر|نوفمبر|ديسمبر|ساعات|ساع[ةه]|[أإا]يام|يوم|[أإا]سابيع|[أإا]سبوع|شهور|[أإا]شهر|شهر|سنين|سنوات|سن[ةه]|[أإا]عوام|عام|جنيه|دولار|كيلو|متر))";
const MONTH_NUM_GUARD: &str = "(?:[0-9:/\\-a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}]|\\s*(?:شهور|[أإا]شهر|ساعات|دقا[يئ]ق|[أإا]يام|[أإا]سابيع|سنين|سنوات))";

const WF_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, WORD_NO_WF), ("guard1", false, WORD_CHAR)];
const WF_TIME_GUARDS: &[(&str, bool, &str)] = &[
    ("guard0", true, TIME_GUARD0_WF),
    ("guard1", false, TIME_GUARD1),
];

/// Expands a compact Egyptian Arabic spec into a regex with optional tashkeel and common spelling variants.
fn arz_w(spec: &str) -> String {
    let mut out = String::with_capacity(spec.len() * 4);
    for ch in spec.chars() {
        match ch {
            ' ' => out.push_str("\\s+"),
            'A' => {
                out.push_str("[أإا]");
                out.push_str(TASHKEEL);
            }
            'M' => {
                out.push_str("[أإآا]");
                out.push_str(TASHKEEL);
            }
            'H' => {
                out.push_str("[ةه]");
                out.push_str(TASHKEEL);
            }
            'J' => {
                out.push_str("[ةها]");
                out.push_str(TASHKEEL);
            }
            'Y' | 'ى' => {
                out.push_str("[ىي]");
                out.push_str(TASHKEEL);
            }
            'T' => {
                out.push_str("[تث]");
                out.push_str(TASHKEEL);
            }
            'Z' => {
                out.push_str("[ضظ]");
                out.push_str(TASHKEEL);
            }
            '\u{0621}'..='\u{063A}' | '\u{0641}'..='\u{064A}' => {
                out.push(ch);
                out.push_str(TASHKEEL);
            }
            _ => out.push(ch),
        }
    }
    out
}

/// Builds a non-capturing alternation sorted longest-first so longer variants always win.
fn arz_alt(items: &[&str]) -> String {
    let mut sorted: Vec<&str> = items.to_vec();
    sorted.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    let mut out = String::from("(?:");
    for (i, item) in sorted.iter().enumerate() {
        if i > 0 {
            out.push('|');
        }
        out.push_str(&arz_w(item));
    }
    out.push(')');
    out
}

fn normalize_arz(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\u{0640}' | '\u{064B}'..='\u{065F}' | '\u{0670}' => {}
            'أ' | 'إ' | 'آ' | 'ٱ' => out.push('ا'),
            'ة' => out.push('ه'),
            'ى' => out.push('ي'),
            'ث' => out.push('ت'),
            'ظ' => out.push('ض'),
            _ => out.push(ch),
        }
    }
    out
}

fn arz_word_val(w: &str) -> Option<i32> {
    Some(match w {
        "صفر" => 0,
        "واحد" | "واحده" | "واحدا" | "الواحد" | "الواحده" | "احد" | "احدي" | "اول" | "اولي"
        | "الاول" | "الاولي" | "حادي" | "حاديه" | "الحادي" | "الحاديه" => {
            1
        }
        "اتنين" | "تنين" | "اتنان" | "اتنا" | "اتني" | "اتنتان" | "اتنتين" | "اتنتا" | "اتنتي"
        | "تنتان" | "تنتين" | "تاني" | "تانيه" | "التاني" | "التانيه" => {
            2
        }
        "تلات" | "تلاته" | "تلاتا" | "تالت" | "تالته" | "التالت" | "التالته" => {
            3
        }
        "اربع" | "اربعه" | "اربعا" | "رابع" | "رابعه" | "الرابع" | "الرابعه" => {
            4
        }
        "خمس" | "خمسه" | "خمسا" | "خامس" | "خامسه" | "الخامس" | "الخامسه" => {
            5
        }
        "ست" | "سته" | "ستا" | "سادس" | "سادسه" | "السادس" | "السادسه" => {
            6
        }
        "سبع" | "سبعه" | "سبعا" | "سابع" | "سابعه" | "السابع" | "السابعه" => {
            7
        }
        "تمن" | "تمان" | "تماني" | "تمانيه" | "تمانيا" | "تامن" | "تامنه" | "التامن"
        | "التامنه" => 8,
        "تسع" | "تسعه" | "تسعا" | "تاسع" | "تاسعه" | "التاسع" | "التاسعه" => {
            9
        }
        "عشر" | "عشره" | "عشرا" | "عاشر" | "عاشره" | "العاشر" | "العاشره" => {
            10
        }
        "حداشر" | "احداشر" => 11,
        "اتناشر" | "تناشر" => 12,
        "تلتاشر" | "تلاتاشر" => 13,
        "اربعتاشر" => 14,
        "خمستاشر" | "خماستاشر" => 15,
        "ستاشر" | "ستتاشر" => 16,
        "سبعتاشر" => 17,
        "تمنتاشر" | "تمانتاشر" => 18,
        "تسعتاشر" => 19,
        "عشرون" | "عشرين" | "العشرون" | "العشرين" => 20,
        "تلاتون" | "تلاتين" | "التلاتون" | "التلاتين" => 30,
        "اربعون" | "اربعين" | "الاربعون" | "الاربعين" => 40,
        "خمسون" | "خمسين" | "الخمسون" | "الخمسين" => 50,
        "ستون" | "ستين" | "الستون" | "الستين" => 60,
        "سبعون" | "سبعين" => 70,
        "تمانون" | "تمانين" => 80,
        "تسعون" | "تسعين" => 90,
        "ميه" | "مئه" | "مائه" => 100,
        _ => return None,
    })
}

fn parse_arz_num(s: &str) -> Option<i32> {
    let norm = normalize_arz(s.trim());
    if let Some(n) = crate::number(&norm) {
        return Some(n);
    }
    if let Some(rest) = norm.strip_prefix("ال")
        && let Some(n) = crate::number(rest.trim())
    {
        return Some(n);
    }
    let parts: Vec<&str> = norm.split_whitespace().collect();
    match parts.as_slice() {
        [single] => arz_word_val(single),
        [unit, ten] if matches!(*ten, "عشر" | "عشره") => {
            let u = arz_word_val(unit)?;
            (1..=9).contains(&u).then_some(10 + u)
        }
        [unit, w_dec] => {
            let dec = w_dec.strip_prefix('و')?;
            let u = arz_word_val(unit)?;
            let d = arz_word_val(dec)?;
            ((1..=9).contains(&u) && d >= 20 && d % 10 == 0).then_some(d + u)
        }
        [unit, "و", dec] => {
            let u = arz_word_val(unit)?;
            let d = arz_word_val(dec)?;
            ((1..=9).contains(&u) && d >= 20 && d % 10 == 0).then_some(d + u)
        }
        _ => None,
    }
}

fn lookup_month(s: &str) -> Option<i32> {
    let norm = normalize_arz(s.trim().trim_end_matches('.'));
    Some(match norm.as_str() {
        "يناير" | "ينا" => 1,
        "فبراير" | "فبر" => 2,
        "مارس" | "مار" => 3,
        "ابريل" | "ابر" => 4,
        "مايو" => 5,
        "يونيو" | "يونيه" | "يون" => 6,
        "يوليو" | "يوليه" | "يول" => 7,
        "اغسطس" | "اغس" => 8,
        "سبتمبر" | "سبت" => 9,
        "اكتوبر" | "اكت" => 10,
        "نوفمبر" | "نوف" => 11,
        "ديسمبر" | "ديس" => 12,
        _ => return None,
    })
}

fn lookup_weekday(s: &str) -> Option<i32> {
    let mut norm = normalize_arz(s.trim());
    if let Some(rest) = norm.strip_prefix("لل") {
        norm = format!("ال{rest}");
    }
    Some(match norm.as_str() {
        "الاتنين" | "اتنين" | "تنين" => 1,
        "التلاتاء" | "التلات" | "تلاتاء" | "تلات" => 2,
        "الاربعاء" | "الاربعا" | "الاربع" | "اربعاء" | "اربعا" | "اربع" => {
            3
        }
        "الخميس" | "خميس" => 4,
        "الجمعه" | "جمعه" => 5,
        "السبت" | "سبت" => 6,
        "الاحد" | "الحد" | "احد" | "حد" => 7,
        _ => return None,
    })
}

fn parse_nth_ord(s: &str) -> Option<i32> {
    let norm = normalize_arz(s.trim());
    Some(match norm.as_str() {
        "اول" | "اولي" | "الاول" | "الاولي" => 1,
        "تاني" | "تانيه" | "التاني" | "التانيه" => 2,
        "تالت" | "تالته" | "التالت" | "التالته" => 3,
        "رابع" | "رابعه" | "الرابع" | "الرابعه" => 4,
        "خامس" | "خامسه" | "الخامس" | "الخامسه" => 5,
        "اخر" | "الاخير" | "الاخيره" => -1,
        _ => return None,
    })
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

#[derive(Clone, Copy)]
enum ArzMeridiem {
    Am,
    Pm,
    Night,
    Midnight,
}

fn classify_meridiem(raw: &str) -> Option<ArzMeridiem> {
    let low = raw.trim().to_ascii_lowercase();
    let trimmed = low.trim_end_matches('.');
    if matches!(trimmed, "am" | "a.m") {
        return Some(ArzMeridiem::Am);
    }
    if matches!(trimmed, "pm" | "p.m") {
        return Some(ArzMeridiem::Pm);
    }
    let norm = normalize_arz(raw.trim());
    let clean: String = norm
        .trim_end_matches('.')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Some(match clean.as_str() {
        "ص" | "صباحا" | "صباح" | "الصباح" | "في الصباح" | "الصبح" | "صبح" | "في الصبح"
        | "عالصبح" | "فجرا" | "فجر" | "الفجر" | "عالفجر" | "قبل الضهر" | "ق.ض" => {
            ArzMeridiem::Am
        }
        "م" | "مساءا" | "مساء" | "مسا" | "المساء" | "في المساء" | "ضهرا" | "الضهر" | "عالضهر"
        | "بعد الضهر" | "ب.ض" | "عصرا" | "عصر" | "العصر" | "عالعصر" | "مغرب" | "المغرب"
        | "عالمغرب" => ArzMeridiem::Pm,
        "ليلا" | "ليل" | "الليل" | "في الليل" | "بالليل" | "بليل" | "عالليل" | "عشا" | "العشا"
        | "في العشا" => ArzMeridiem::Night,
        "منتصف الليل" | "نصف الليل" | "نص الليل" => ArzMeridiem::Midnight,
        _ => return None,
    })
}

fn resolve_meridiem_pm(kind: ArzMeridiem, h: i32) -> bool {
    match kind {
        ArzMeridiem::Am | ArzMeridiem::Midnight => false,
        ArzMeridiem::Pm => true,
        // 1..=4 بالليل means 1-4 AM; 5..=11 بالليل means 5-11 PM; 12 بالليل means midnight.
        ArzMeridiem::Night => (5..=11).contains(&h),
    }
}

fn valid_h_ap(
    h: i32,
    ap: Option<ArzMeridiem>,
    has_prefix_or_colon: bool,
    raw_ap: Option<&str>,
) -> bool {
    if !(0..24).contains(&h) {
        return false;
    }
    if let Some(ap_str) = raw_ap {
        let norm = normalize_arz(ap_str.trim())
            .trim_end_matches('.')
            .to_string();
        if matches!(norm.as_str(), "ص" | "م") && !has_prefix_or_colon && !(1..=12).contains(&h) {
            return false;
        }
    }
    match ap {
        Some(ArzMeridiem::Am) => (0..=12).contains(&h),
        Some(ArzMeridiem::Midnight) => h == 12 || h == 0,
        Some(ArzMeridiem::Night) => (1..=12).contains(&h),
        Some(ArzMeridiem::Pm) => (1..=23).contains(&h),
        None => true,
    }
}

fn apply_meridiem_to_24h(h: i32, kind: ArzMeridiem) -> i32 {
    let pm = resolve_meridiem_pm(kind, h);
    if pm && h < 12 {
        h + 12
    } else if !pm && h == 12 {
        0
    } else {
        h
    }
}

fn parse_offset_unit(unit: &str, val: i32) -> Option<Component> {
    let norm = normalize_arz(unit.trim());
    Some(match norm.as_str() {
        "يوم" | "يوما" | "يومان" | "يومين" | "ايام" => {
            Component::RelativeDay(val)
        }
        "اسبوع" | "اسبوعا" | "اسبوعان" | "اسبوعين" | "اسابيع" => {
            Component::Week(val, false)
        }
        "شهر" | "شهرا" | "شهران" | "شهرين" | "اشهر" | "شهور" => {
            Component::MonthOffset(val)
        }
        "سنه" | "سنتان" | "سنتين" | "سنوات" | "سنين" | "عام" | "عاما" | "عامان" | "عامين"
        | "اعوام" => Component::YearOffset(val),
        _ => return None,
    })
}

fn cap_triple<'t>(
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

fn strip_minute_unit(s: &str) -> &str {
    s.strip_suffix(" دقيقه")
        .or_else(|| s.strip_suffix(" دقايق"))
        .or_else(|| s.strip_suffix(" دقائق"))
        .unwrap_or(s)
        .trim()
}

fn is_compound_number_tail(s: &str) -> bool {
    let norm = normalize_arz(s.trim());
    let clean: String = norm.split_whitespace().collect::<Vec<_>>().join(" ");
    let base = strip_minute_unit(&clean);
    matches!(
        base,
        "وعشرين"
            | "و عشرين"
            | "وعشرون"
            | "و عشرون"
            | "وتلاتين"
            | "و تلاتين"
            | "وتلاتون"
            | "و تلاتون"
            | "واربعين"
            | "و اربعين"
            | "واربعون"
            | "و اربعون"
            | "وخمسين"
            | "و خمسين"
            | "وخمسون"
            | "و خمسون"
    )
}

fn parse_half_mod(clean: &str) -> Option<i32> {
    let after_half = clean
        .strip_prefix("النصف")
        .or_else(|| clean.strip_prefix("نصف"))
        .or_else(|| clean.strip_prefix("النص"))
        .or_else(|| clean.strip_prefix("نص"))?
        .trim();
    if after_half.is_empty() {
        return Some(30);
    }
    let rest = strip_minute_unit(after_half);
    Some(match rest {
        "وخمس" | "و خمس" | "وخمسه" | "و خمسه" => 35,
        "الا خمس" | "الا خمسه" => 25,
        _ => return None,
    })
}

fn parse_mod_minutes(s: &str) -> Option<(i32, i32)> {
    let norm = normalize_arz(s.trim());
    let words: Vec<&str> = norm.split_whitespace().collect();
    if words.is_empty() {
        return None;
    }
    let first = words[0];
    if matches!(first, "تماما" | "تمام" | "بالضبط" | "ضبطا" | "ضبط") {
        return Some((1, 0));
    }
    if first == "الا" {
        let rest = words[1..].join(" ");
        let m = match rest.as_str() {
            "ربع" | "ربعا" | "الربع" => 15,
            "تلت" | "تلتا" | "التلت" => 20,
            "دقيقه" | "دقيقه واحده" => 1,
            "دقيقتين" | "دقيقتان" => 2,
            _ => parse_arz_num(strip_minute_unit(&rest))?,
        };
        return (1..60).contains(&m).then_some((-1, m));
    }
    let after_w = if first == "و" {
        words[1..].join(" ")
    } else {
        let stripped = first.strip_prefix('و')?;
        if words.len() == 1 {
            stripped.to_string()
        } else {
            format!("{stripped} {}", words[1..].join(" "))
        }
    };
    let clean = after_w.trim();
    if let Some(m) = parse_half_mod(clean) {
        return Some((1, m));
    }
    let m = match clean {
        "ربع" | "الربع" => 15,
        "تلت" | "التلت" => 20,
        "دقيقه" | "دقيقه واحده" => 1,
        "دقيقتين" | "دقيقتان" => 2,
        _ => parse_arz_num(strip_minute_unit(clean))?,
    };
    (1..60).contains(&m).then_some((1, m))
}

fn parse_anchor_offset(s: &str) -> Option<i32> {
    let norm = normalize_arz(s.trim());
    let clean: String = norm.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(match clean.as_str() {
        "الجاي" | "الجايه" | "اللي جاي" | "اللي جايه" | "جاي" | "جايه" | "القادم" | "القادمه"
        | "قادم" | "قادمه" | "المقبل" | "المقبله" | "مقبل" | "مقبله" | "التالي" | "التاليه"
        | "تالي" | "تاليه" | "الاتي" | "الاتيه" => 1,
        "اللي فات" | "اللي فاتت" | "الفات" | "الفاتت" | "فات" | "فاتت" | "الماضي" | "الماضيه"
        | "ماضي" | "ماضيه" | "السابق" | "السابقه" | "سابق" | "سابقه" | "الفائت" | "الفائته"
        | "فائت" | "فائته" | "الاخير" | "الاخيره" | "اللي عدي" | "اللي عدت" => {
            -1
        }
        "ده" | "دا" | "دي" | "هذا" | "هذه" | "الحالي" | "الحاليه" | "الجاري" | "الجاريه" => {
            0
        }
        _ => return None,
    })
}

pub fn language() -> Language {
    let month_stand_alt = arz_alt(&[
        "يناير",
        "فبراير",
        "مارس",
        "Aبريل",
        "مايو",
        "يونيH",
        "يونيو",
        "يوليH",
        "يوليو",
        "Aغسطس",
        "سبتمبر",
        "Aكتوبر",
        "نوفمبر",
        "ديسمبر",
        "ينا\\.",
        "فبر\\.",
        "مار\\.",
        "Aبر\\.",
        "يون\\.",
        "يول\\.",
        "Aغس\\.",
        "سبت\\.",
        "Aكت\\.",
        "نوف\\.",
        "ديس\\.",
    ]);
    let month_ctx_alt = month_stand_alt.clone();

    let wd_def = arz_alt(&[
        "الAحد",
        "الحد",
        "للحد",
        "الATنYن",
        "للATنYن",
        "الTلاTاء",
        "الTلاT",
        "للTلاT",
        "الAربعاء",
        "الAربعا",
        "الAربع",
        "للAربع",
        "الخميس",
        "للخميس",
        "الجمعH",
        "للجمعH",
        "السبت",
        "للسبت",
    ]);
    let wd_bare_safe = arz_alt(&["TلاTاء", "Aربعاء", "Aربعا", "خميس", "جمعH", "سبت"]);
    let wd_bare_ambig = arz_alt(&["Aحد", "حد", "ATنYن", "تنYن", "TلاT", "Aربع"]);
    let wd_bare = format!("(?:{wd_bare_safe}|{wd_bare_ambig})");
    let wd_any = format!("(?:{wd_def}|{wd_bare})");

    let unit_1_9 = arz_alt(&[
        "TلاTH",
        "TلاTا",
        "AربعH",
        "Aربعا",
        "خمسH",
        "خمسا",
        "ستH",
        "ستا",
        "سبعH",
        "سبعا",
        "TمانYH",
        "Tمانيا",
        "TمانY",
        "تسعH",
        "تسعا",
        "واحدH",
        "واحدا",
        "واحد",
        "ATنYن",
        "تنYن",
        "TلاT",
        "Aربع",
        "خمس",
        "ست",
        "سبع",
        "Tمن",
        "Tمان",
        "تسع",
        "AحدY",
        "Aحد",
        "عشرH",
        "عشرا",
        "عشر",
    ]);
    let teen_11_19 = format!(
        "(?:{}|(?:{}|{})\\s+{})",
        arz_alt(&[
            "Aحداشر",
            "حداشر",
            "Aتناشر",
            "تناشر",
            "Tلاتاشر",
            "Tلتاشر",
            "Aربعتاشر",
            "خماستاشر",
            "خمستاشر",
            "ستتاشر",
            "ستاشر",
            "سبعتاشر",
            "Tمانتاشر",
            "Tمنتاشر",
            "تسعتاشر",
            "AحدY عشرH",
            "AحدY عشر",
            "Aحد عشرH",
            "Aحد عشر",
        ]),
        arz_w("ATن(?:ا|Y|تا|تY)"),
        arz_alt(&[
            "TلاTH",
            "AربعH",
            "خمسH",
            "ستH",
            "سبعH",
            "TمانYH",
            "TمانY",
            "تسعH",
            "TلاT",
            "Aربع",
            "خمس",
            "ست",
            "سبع",
            "Tمان",
            "تسع",
        ]),
        arz_alt(&["عشرH", "عشر"]),
    );
    let dec_20_50 = arz_alt(&[
        "عشرون",
        "عشرين",
        "TلاTون",
        "TلاTين",
        "Aربعون",
        "Aربعين",
        "خمسون",
        "خمسين",
    ]);
    let dec_20_90 = arz_alt(&[
        "عشرون",
        "عشرين",
        "TلاTون",
        "TلاTين",
        "Aربعون",
        "Aربعين",
        "خمسون",
        "خمسين",
        "ستون",
        "ستين",
        "سبعون",
        "سبعين",
        "Tمانون",
        "Tمانين",
        "تسعون",
        "تسعين",
        "مائH",
        "مئH",
        "ميH",
    ]);
    let num_1_59 = format!(
        "(?:[0-9]{{1,2}}|(?:{unit_1_9}\\s+{}\\s*{dec_20_50})|{teen_11_19}|{dec_20_50}|{unit_1_9})",
        arz_w("و")
    );
    let num_any = format!(
        "(?:[0-9]+|(?:{unit_1_9}\\s+{}\\s*{dec_20_90})|{teen_11_19}|{dec_20_90}|{unit_1_9}|{})",
        arz_w("و"),
        arz_w("صفر")
    );

    let ord_stem = arz_alt(&[
        "حادYH",
        "حادY",
        "TانYH",
        "TانY",
        "TالTH",
        "TالT",
        "رابعH",
        "رابع",
        "خامسH",
        "خامس",
        "سادسH",
        "سادس",
        "سابعH",
        "سابع",
        "TامنH",
        "Tامن",
        "تاسعH",
        "تاسع",
        "واحدH",
        "AولY",
        "Aول",
    ]);
    let ord_20_30 = format!(
        "(?:{})?{}",
        arz_w("ال"),
        arz_alt(&["عشرون", "عشرين", "TلاTون", "TلاTين"])
    );
    let ord_21_31 = format!(
        "(?:{})?{ord_stem}\\s+{}\\s*{ord_20_30}",
        arz_w("ال"),
        arz_w("و")
    );
    let ord_11_19 = format!(
        "(?:{})?{ord_stem}\\s+{}",
        arz_w("ال"),
        arz_alt(&["عشرH", "عشر"])
    );
    let ord_1_10 = format!(
        "(?:{})?{}",
        arz_w("ال"),
        arz_alt(&[
            "عاشرH",
            "عاشر",
            "AولY",
            "Aول",
            "واحدH",
            "TانYH",
            "TانY",
            "TالTH",
            "TالT",
            "رابعH",
            "رابع",
            "خامسH",
            "خامس",
            "سادسH",
            "سادس",
            "سابعH",
            "سابع",
            "TامنH",
            "Tامن",
            "تاسعH",
            "تاسع",
            "عشرH",
        ])
    );
    let ord_1_31 = format!("(?:{ord_21_31}|{ord_11_19}|{ord_20_30}|{ord_1_10})");
    let day_card_words = format!(
        "(?:(?:{unit_1_9}\\s+{}\\s*{})|{teen_11_19}|{}|{unit_1_9})",
        arz_w("و"),
        arz_alt(&["عشرون", "عشرين", "TلاTون", "TلاTين"]),
        arz_alt(&["عشرون", "عشرين", "TلاTون", "TلاTين"]),
    );
    let day_part = format!(
        "(?:{ord_1_31}|(?:{}(?:ـ\\s*|\\s*))?[0-9]{{1,2}}|{day_card_words})",
        arz_w("ال")
    );

    let hour_ord = format!(
        "{}(?:{}\\s+{}|{})",
        arz_w("ال"),
        arz_alt(&["حادYH", "TانYH"]),
        arz_alt(&["عشرH", "عشر"]),
        arz_alt(&[
            "واحدH",
            "TانYH",
            "TالTH",
            "رابعH",
            "خامسH",
            "سادسH",
            "سابعH",
            "TامنH",
            "تاسعH",
            "عاشرH",
        ])
    );
    let hour_bare = format!(
        "(?:[0-9]{{1,2}}|{})",
        arz_alt(&[
            "Aثنا عشرH",
            "Aثنا عشر",
            "AثنY عشرH",
            "AثنY عشر",
            "Aثنتا عشرH",
            "Aثنتا عشر",
            "AثنتY عشرH",
            "AثنتY عشر",
            "AحدY عشرH",
            "AحدY عشر",
            "Aحد عشرH",
            "Aحد عشر",
            "Aحداشر",
            "حداشر",
            "Aتناشر",
            "تناشر",
            "واحدH",
            "واحد",
            "ATنYن",
            "تنYن",
            "TلاTH",
            "AربعH",
            "خمسH",
            "ستH",
            "سبعH",
            "TمانYH",
            "تسعH",
            "عشرH",
            "صفر",
        ])
    );
    let hour_with_ord = format!("(?:{hour_ord}|{hour_bare})");

    let mod_next = arz_alt(&[
        "اللY جاYH",
        "اللY جاY",
        "الجاYH",
        "الجاY",
        "جاYH",
        "جاY",
        "القادمH",
        "القادم",
        "قادمH",
        "قادم",
        "المقبلH",
        "المقبل",
        "مقبلH",
        "مقبل",
        "التالYH",
        "التالY",
        "تالYH",
        "تالY",
        "الMتYH",
        "الMتY",
    ]);
    let mod_last = arz_alt(&[
        "اللY فاتت",
        "اللY فات",
        "اللY عدت",
        "اللY عدY",
        "الفاتت",
        "الفات",
        "فاتت",
        "فات",
        "الماضYH",
        "الماضY",
        "ماضYH",
        "ماضY",
        "السابقH",
        "السابق",
        "سابقH",
        "سابق",
        "الفائتH",
        "الفائت",
        "فائتH",
        "فائت",
        "الAخيرH",
        "الAخير",
    ]);
    let mod_this = arz_alt(&[
        "الحالYH",
        "الحالY",
        "الجارYH",
        "الجارY",
        "دH",
        "دا",
        "دY",
        "هذا",
        "هذه",
    ]);

    let half_mod = format!(
        "(?:{}(?:\\s*(?:{}\\s*{}(?:\\s+{})?|{}\\s+{}(?:\\s+{})?))?)",
        arz_alt(&["النصف", "نصف", "النص", "نص"]),
        arz_w("و"),
        arz_alt(&["خمسH", "خمس"]),
        arz_alt(&["دقاYق", "دقائق", "دقيقH"]),
        arz_w("Aلا"),
        arz_alt(&["خمسH", "خمس"]),
        arz_alt(&["دقاYق", "دقائق", "دقيقH"]),
    );
    let make_time_mod = |g_add: &str, g_sub: &str| {
        format!(
            "(?:{}|{}\\s*(?:{half_mod}|{}|{}|{}|(?:{num_1_59})(?:\\s*{}|(?P<{g_add}>)))|{}\\s+(?:{}|(?:{num_1_59})(?:\\s*{}|(?P<{g_sub}>))))",
            arz_alt(&["بالZبط", "Zبطا", "Zبط", "تماما", "تمام"]),
            arz_w("و"),
            arz_alt(&["الربع", "ربعا", "ربع"]),
            arz_alt(&["الTلت", "Tلتا", "Tلت"]),
            arz_alt(&["دقيقتين", "دقيقتان", "دقيقH واحدH", "دقيقH"]),
            arz_alt(&["دقاYق", "دقائق", "دقيقH"]),
            arz_w("Aلا"),
            arz_alt(&[
                "الربع",
                "ربعا",
                "ربع",
                "الTلت",
                "Tلتا",
                "Tلت",
                "دقيقتين",
                "دقيقتان",
                "دقيقH واحدH",
                "دقيقH",
            ]),
            arz_alt(&["دقاYق", "دقائق", "دقيقH"]),
        )
    };
    let time_mod1 = make_time_mod("guard2", "guard3");
    let time_mod2 = make_time_mod("guard4", "guard5");

    let time_ap = format!(
        "(?:{}|[aA]\\.?\\s*[mM]\\.?|[pP]\\.?\\s*[mM]\\.?)",
        arz_alt(&[
            "منتصف اللYل",
            "نصف اللYل",
            "نص اللYل",
            "قبل الZهر",
            "بعد الZهر",
            "فY الصباح",
            "فY الصبح",
            "فY المساء",
            "فY اللYل",
            "فY العشا",
            "باللYل",
            "بلYل",
            "صباحا",
            "صباح",
            "الصباح",
            "الصبح",
            "صبح",
            "فجرا",
            "الفجر",
            "فجر",
            "مساءا",
            "مساء",
            "مسا",
            "المساء",
            "Zهرا",
            "الZهر",
            "عصرا",
            "العصر",
            "عصر",
            "المغرب",
            "مغرب",
            "لYلا",
            "اللYل",
            "لYل",
            "العشا",
            "عشا",
            "ق\\.Z\\.?",
            "ب\\.Z\\.?",
            "ص\\.?",
            "م\\.?",
        ])
    );

    let mer_word_only = arz_alt(&[
        "فY الصباح",
        "فY الصبح",
        "فY المساء",
        "فY اللYل",
        "فY العشا",
        "قبل الZهر",
        "بعد الZهر",
        "عالصبح",
        "عالفجر",
        "عالعصر",
        "عالمغرب",
        "عالليل",
        "باللYل",
        "بلYل",
        "صباحا",
        "صباح",
        "الصباح",
        "الصبح",
        "صبح",
        "فجرا",
        "الفجر",
        "مساءا",
        "مساء",
        "مسا",
        "المساء",
        "عصرا",
        "العصر",
        "المغرب",
        "لYلا",
        "اللYل",
        "العشا",
        "عشا",
    ]);

    let miladi = arz_alt(&["ميلادYH", "ميلادY", "م\\.?"]);

    let within_next = arz_alt(&[
        "اللY جايين",
        "الجايين",
        "جايين",
        "الجاYH",
        "الجاY",
        "القادمH",
        "القادم",
        "القادمين",
        "المقبلH",
        "المقبل",
        "التالYH",
        "التالY",
    ]);

    let glue_words = arz_alt(&[
        "فY",
        "عند",
        "من",
        "علY",
        "ع",
        "تمام",
        "الساعH",
        "الموافق",
        "بتاريخ",
        "تاريخ",
    ]);
    let glue =
        format!("[\\s,\u{060C}]+(?:{glue_words}(?:[\\s,\u{060C}]+{glue_words})*[\\s,\u{060C}]+)?");

    Language::new(
        "arz",
        &glue,
        vec![
            Pattern::with_builder(
                "arz_numericDate",
                &format!(
                    "(?P<guard0>)(?:(?P<iy>[0-9]{{4}})[-/.\u{060D}](?P<im>[0-9]{{1,2}})[-/.\u{060D}](?P<id>[0-9]{{1,2}})|(?P<sd>[0-9]{{1,2}})/(?P<sm>[0-9]{{1,2}})/(?P<sy>[0-9]{{2,4}})|(?P<dd>[0-9]{{1,2}})-(?P<dm>[0-9]{{1,2}})-(?P<dy>[0-9]{{2,4}})|(?P<pd>[0-9]{{1,2}})\\.(?P<pm>[0-9]{{1,2}})\\.(?P<py>[0-9]{{2,4}})|(?P<ad>[0-9]{{1,2}})\u{060D}(?P<am>[0-9]{{1,2}})\u{060D}(?P<ay>[0-9]{{2,4}})|{}\\s+(?P<pm_d>[0-9]{{1,2}})/(?P<pm_m>1[0-2]|0?[1-9])|(?P<yd>[0-9]{{1,2}})/(?P<ym>0[1-9]|1[0-2]))(?P<guard1>)",
                    arz_alt(&["بتاريخ", "تاريخ", "يوم"])
                ),
                &[
                    ("guard0", true, DATE_GUARD0),
                    ("guard1", false, DATE_GUARD1),
                ],
                |c, _| {
                    if let Some((ys, ms, ds)) = cap_triple(c, "iy", "im", "id") {
                        return Some(vec![
                            Component::Year(crate::number(ys)?),
                            Component::Month(crate::number(ms)?),
                            Component::Day(crate::number(ds)?),
                        ]);
                    }
                    if let Some(d) = c.name("pm_d") {
                        return Some(vec![
                            Component::Month(crate::number(c.name("pm_m")?.as_str())?),
                            Component::Day(crate::number(d.as_str())?),
                        ]);
                    }
                    if let Some(yd) = c.name("yd") {
                        return Some(vec![
                            Component::Month(crate::number(c.name("ym")?.as_str())?),
                            Component::Day(crate::number(yd.as_str())?),
                        ]);
                    }
                    let (ds, ms, ys) = cap_triple(c, "sd", "sm", "sy")
                        .or_else(|| cap_triple(c, "dd", "dm", "dy"))
                        .or_else(|| cap_triple(c, "pd", "pm", "py"))
                        .or_else(|| cap_triple(c, "ad", "am", "ay"))?;
                    Some(vec![
                        Component::Year(parse_2_or_4_year(ys)?),
                        Component::Month(crate::number(ms)?),
                        Component::Day(crate::number(ds)?),
                    ])
                },
            ),
            Pattern::with_builder(
                "arz_nthWeekday",
                &format!(
                    "(?P<guard0>)(?:{}\\s+)?(?:(?P<ord1>{})\\s+(?:{}\\s+)?(?P<wd1>{wd_any})\\s+(?:{}|{})\\s+(?:{}\\s+)?(?P<mo1>{month_ctx_alt})|(?P<wd2>{wd_def})\\s+(?P<ord2>{})\\s+(?:{}|{})\\s+(?:{}\\s+)?(?P<mo2>{month_ctx_alt}))(?P<guard1>)",
                    arz_w("يوم"),
                    arz_alt(&[
                        "AولY",
                        "Aول",
                        "TانYH",
                        "TانY",
                        "TالTH",
                        "TالT",
                        "رابعH",
                        "رابع",
                        "خامسH",
                        "خامس",
                        "الAخيرH",
                        "الAخير",
                        "Mخر",
                    ]),
                    arz_w("يوم"),
                    arz_w("من"),
                    arz_w("فY"),
                    arz_w("شهر"),
                    arz_alt(&[
                        "الAولY",
                        "الAول",
                        "الTانYH",
                        "الTانY",
                        "الTالTH",
                        "الTالT",
                        "الرابعH",
                        "الرابع",
                        "الخامسH",
                        "الخامس",
                        "الAخيرH",
                        "الAخير",
                    ]),
                    arz_w("من"),
                    arz_w("فY"),
                    arz_w("شهر"),
                ),
                WF_GUARDS,
                |c, _| {
                    let (ord_s, wd_s, mo_s) = if let Some(o1) = c.name("ord1") {
                        (
                            o1.as_str(),
                            c.name("wd1")?.as_str(),
                            c.name("mo1")?.as_str(),
                        )
                    } else {
                        (
                            c.name("ord2")?.as_str(),
                            c.name("wd2")?.as_str(),
                            c.name("mo2")?.as_str(),
                        )
                    };
                    Some(vec![Component::Nth(
                        parse_nth_ord(ord_s)?,
                        lookup_weekday(wd_s)?,
                        lookup_month(mo_s)?,
                    )])
                },
            ),
            Pattern::with_builder(
                "arz_dayMonth",
                &format!(
                    "(?P<guard0>)(?:{}\\s+)?(?P<d>{day_part})(?:\\s+(?:(?:{}\\s+)?(?:{}|{})\\s+)?(?:(?:{}\\s+)?(?P<m1>{month_ctx_alt})|{}\\s+(?P<mnum>1[0-2]|0?[1-9])(?P<guard3>))|[-/](?P<m2>{month_ctx_alt}))(?P<guard1>)(?:(?:\\s*[,،]\\s*|\\s+(?:{}\\s+)?)(?:{}|{})\\s+(?P<y1>[0-9]{{4}})(?:\\s*{miladi})?|(?:\\s*[,،]\\s*|\\s+|[-/])(?P<y2>(?:1[0-9]|2[01])[0-9]{{2}})(?:\\s*{miladi})?)?(?P<guard2>)",
                    arz_alt(&["اليوم", "يوم", "بتاريخ", "تاريخ"]),
                    arz_w("يوم"),
                    arz_w("من"),
                    arz_w("فY"),
                    arz_w("شهر"),
                    arz_w("شهر"),
                    arz_w("من"),
                    arz_w("سنH"),
                    arz_w("عام"),
                ),
                &[
                    ("guard0", true, WORD_NO_WF),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, YEAR_GUARD1),
                    ("guard3", false, MONTH_NUM_GUARD),
                ],
                |c, _| {
                    let d = parse_arz_num(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return None;
                    }
                    let m = if let Some(mm) = c.name("m1").or_else(|| c.name("m2")) {
                        lookup_month(mm.as_str())?
                    } else {
                        crate::number(c.name("mnum")?.as_str())?
                    };
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y1").or_else(|| c.name("y2")) {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "arz_monthDay",
                &format!(
                    "(?P<guard0>)(?:{}\\s+)?(?P<m>{month_ctx_alt})\\s+(?:{}\\s+)?(?P<d>[0-9]{{1,2}})(?P<guard1>)(?:(?:\\s*[,،]\\s*|\\s+(?:{}\\s+)?(?:(?:{}|{})\\s+)?)(?P<y>(?:1[0-9]|2[01])[0-9]{{2}})(?:\\s*{miladi})?)?(?P<guard2>)",
                    arz_w("شهر"),
                    arz_w("يوم"),
                    arz_w("من"),
                    arz_w("سنH"),
                    arz_w("عام"),
                ),
                &[
                    ("guard0", true, WORD_NO_WF),
                    ("guard1", false, MONTH_DAY_GUARD1),
                    ("guard2", false, YEAR_GUARD1),
                ],
                |c, _| {
                    let m = lookup_month(c.name("m")?.as_str())?;
                    let d = crate::number(c.name("d")?.as_str())?;
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y") {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "arz_monthYear",
                &format!(
                    "(?P<guard0>)(?:(?:{}\\s+)?(?P<m>{month_ctx_alt})(?:\\s+(?:{}\\s+)?(?:{}|{})\\s+(?P<y1>[0-9]{{4}})|(?:\\s*[,،]\\s*|\\s+)(?P<y2>(?:1[0-9]|2[01])[0-9]{{2}}))|{}\\s+(?P<mnum>1[0-2]|0?[1-9])(?:\\s+(?:{}\\s+)?(?:{}|{})\\s+(?P<y3>[0-9]{{4}})|(?:\\s*[,،]\\s*|\\s+)(?P<y4>(?:1[0-9]|2[01])[0-9]{{2}})))(?:\\s*{miladi})?(?P<guard1>)",
                    arz_w("شهر"),
                    arz_w("من"),
                    arz_w("سنH"),
                    arz_w("عام"),
                    arz_w("شهر"),
                    arz_w("من"),
                    arz_w("سنH"),
                    arz_w("عام"),
                ),
                &[("guard0", true, WORD_NO_WF), ("guard1", false, YEAR_GUARD1)],
                |c, _| {
                    let m = if let Some(mm) = c.name("m") {
                        lookup_month(mm.as_str())?
                    } else {
                        crate::number(c.name("mnum")?.as_str())?
                    };
                    let y = crate::number(
                        c.name("y1")
                            .or_else(|| c.name("y2"))
                            .or_else(|| c.name("y3"))
                            .or_else(|| c.name("y4"))?
                            .as_str(),
                    )?;
                    Some(vec![Component::Month(m), Component::Year(y)])
                },
            ),
            Pattern::with_builder(
                "arz_namedYear",
                &format!(
                    "(?P<guard0>)(?:{}|{})\\s+(?P<y>[0-9]{{4}})(?:\\s*{miladi})?(?P<guard1>)",
                    arz_w("سنH"),
                    arz_w("عام"),
                ),
                &[("guard0", true, WORD_NO_WF), ("guard1", false, YEAR_GUARD1)],
                |c, _| Some(vec![Component::Year(crate::number(c.name("y")?.as_str())?)]),
            ),
            Pattern::with_builder(
                "arz_partOfDay",
                &format!(
                    "(?P<guard0>)(?P<pod>{})(?P<guard1>)",
                    arz_alt(&[
                        "بعد بكرJ الصبح",
                        "بعد بكرJ الفجر",
                        "بعد بكرJ الZهر",
                        "بعد بكرJ العصر",
                        "بعد بكرJ المغرب",
                        "بعد بكرJ باللYل",
                        "بعد بكرJ بلYل",
                        "بعد بكرJ مساء",
                        "Aول Aمبارح الصبح",
                        "Aول Aمبارح الفجر",
                        "Aول Aمبارح الZهر",
                        "Aول Aمبارح العصر",
                        "Aول Aمبارح المغرب",
                        "Aول Aمبارح باللYل",
                        "Aول Aمبارح بلYل",
                        "اللYلH اللY فاتت",
                        "اللYلH الماضYH",
                        "اللYلH الفائتH",
                        "اللYلH السابقH",
                        "لYلH البارحH",
                        "لYلH Aمبارح",
                        "مساء البارحH",
                        "صباح البارحH",
                        "مساء Aمبارح",
                        "صباح Aمبارح",
                        "Aمبارح باللYل",
                        "Aمبارح بلYل",
                        "Aمبارح اللYل",
                        "Aمبارح الصبح",
                        "Aمبارح الفجر",
                        "Aمبارح الZهر",
                        "Aمبارح العصر",
                        "Aمبارح المغرب",
                        "Aمبارح مساء",
                        "النهاردJ باللYل",
                        "النهاردJ بلYل",
                        "النهاردJ الصبح",
                        "النهاردJ الفجر",
                        "النهاردJ الZهر",
                        "النهاردJ العصر",
                        "النهاردJ المغرب",
                        "النهاردJ مساء",
                        "AنهاردJ باللYل",
                        "AنهاردJ بلYل",
                        "AنهاردJ الصبح",
                        "AنهاردJ الفجر",
                        "AنهاردJ الZهر",
                        "AنهاردJ العصر",
                        "AنهاردJ المغرب",
                        "نهاردJ باللYل",
                        "نهاردJ بلYل",
                        "نهاردJ الصبح",
                        "بكرJ باللYل",
                        "بكرJ بلYل",
                        "بكرJ اللYل",
                        "بكرJ الصبح",
                        "بكرJ الفجر",
                        "بكرJ الZهر",
                        "بكرJ العصر",
                        "بكرJ المغرب",
                        "بكرJ المساء",
                        "بكرJ مساء",
                        "بكرJ مسا",
                        "اللYلH دY",
                        "هذا الصباح",
                        "هذا المساء",
                        "هذه اللYلH",
                        "لYلH اليوم",
                        "مساء اليوم",
                        "صباح اليوم",
                        "Zهر اليوم",
                        "عصر اليوم",
                        "مساء الغد",
                        "صباح الغد",
                        "لYلH Aمس",
                        "مساء Aمس",
                        "صباح Aمس",
                        "مساء غد",
                        "صباح غد",
                        "لYلH غد",
                        "اللYلH",
                    ])
                ),
                WF_GUARDS,
                |c, _| {
                    let norm = normalize_arz(c.name("pod")?.as_str());
                    let clean: String = norm.split_whitespace().collect::<Vec<_>>().join(" ");
                    let day = if clean.starts_with("بعد بكر") {
                        2
                    } else if clean.starts_with("اول امبارح") {
                        -2
                    } else if clean.contains("فاتت")
                        || clean.contains("الماضيه")
                        || clean.contains("الفائته")
                        || clean.contains("السابقه")
                        || clean.contains("امبارح")
                        || clean.contains("امس")
                        || clean.contains("البارحه")
                    {
                        -1
                    } else if clean.contains("بكر") || clean.contains("غد") {
                        1
                    } else {
                        0
                    };
                    let pm =
                        !clean.contains("صباح") && !clean.contains("صبح") && !clean.contains("فجر");
                    Some(vec![Component::RelativeDay(day), Component::Meridiem(pm)])
                },
            ),
            Pattern::with_builder(
                "arz_relativeDayPhrase",
                &format!(
                    "(?P<guard0>)(?P<rel>{})(?P<guard1>)",
                    arz_alt(&[
                        "اليوم اللY جاY",
                        "اليوم اللY فات",
                        "اليوم الجاY",
                        "اليوم التالY",
                        "اليوم القادم",
                        "اليوم المقبل",
                        "اليوم السابق",
                        "اليوم الماضY",
                        "بعد بكرJ",
                        "بعد الغد",
                        "بعد غدا",
                        "بعد غد",
                        "AولYت Aمبارح",
                        "Aولت Aمبارح",
                        "Aول Aمبارح",
                        "قبل Aمبارح",
                        "Aول البارحH",
                        "قبل البارحH",
                        "Aول الAمس",
                        "قبل الAمس",
                        "الAمس الAول",
                        "Aمس الAول",
                        "Aول Aمس",
                        "قبل Aمس",
                        "يوم الغد",
                        "يوم غد",
                        "النهار دH",
                        "النهار دا",
                        "اليوم دH",
                        "اليوم دا",
                        "هذا اليوم",
                    ])
                ),
                WF_GUARDS,
                |c, _| {
                    let norm = normalize_arz(c.name("rel")?.as_str());
                    let clean: String = norm.split_whitespace().collect::<Vec<_>>().join(" ");
                    let off = if clean.starts_with("بعد") {
                        2
                    } else if clean.contains("اول") || clean.starts_with("قبل") {
                        -2
                    } else if clean.contains("جاي")
                        || clean.contains("التالي")
                        || clean.contains("القادم")
                        || clean.contains("المقبل")
                        || clean.contains("غد")
                    {
                        1
                    } else if clean.contains("فات")
                        || clean.contains("السابق")
                        || clean.contains("الماضي")
                    {
                        -1
                    } else {
                        0
                    };
                    Some(vec![Component::RelativeDay(off)])
                },
            ),
            Pattern::with_builder(
                "arz_relativeDay",
                &format!(
                    "(?:(?P<guard0>)(?P<wf>{})|(?P<guard2>)(?P<bare>{}))(?P<guard1>)",
                    arz_alt(&[
                        "النهاردJ",
                        "AنهاردJ",
                        "نهاردJ",
                        "بكرJ",
                        "Aمبارح",
                        "بالAمس",
                        "البارحH",
                        "الAمس",
                        "اليوم",
                        "الغد",
                        "غدا",
                        "Aمس",
                    ]),
                    arz_alt(&["امس", "غد"]),
                ),
                &[
                    ("guard0", true, WORD_NO_WF),
                    ("guard2", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    let raw = c.name("wf").or_else(|| c.name("bare"))?.as_str();
                    let norm = normalize_arz(raw);
                    let off = match norm.as_str() {
                        "النهارده" | "النهاردا" | "انهارده" | "انهاردا" | "نهارده" | "نهاردا"
                        | "اليوم" => 0,
                        "بكره" | "بكرا" | "غد" | "غدا" | "الغد" => 1,
                        "امبارح" | "امس" | "الامس" | "بالامس" | "البارحه" => {
                            -1
                        }
                        _ => return None,
                    };
                    Some(vec![Component::RelativeDay(off)])
                },
            ),
            Pattern::with_builder(
                "arz_doubleAnchor",
                &format!(
                    "(?P<guard0>)(?:(?P<u1>{})\\s+(?:(?:{}|{}|{})\\s+)?(?:(?P<n1>{})\\s+{}|(?P<p1>{})\\s+(?:{}\\s+)?{})|(?P<n2>{})\\s+(?P<u2>{})\\s+{}|(?P<p2>{})\\s+(?P<u3>{})\\s+(?:{}\\s+)?{})(?P<guard1>)",
                    arz_alt(&["الAسبوع", "الشهر", "السنH", "العام"]),
                    arz_w("الذY"),
                    arz_w("التY"),
                    arz_w("اللY"),
                    arz_w("بعد"),
                    arz_alt(&[
                        "الجاYH",
                        "الجاY",
                        "القادمH",
                        "القادم",
                        "المقبلH",
                        "المقبل",
                        "التالYH",
                        "التالY"
                    ]),
                    arz_w("قبل"),
                    arz_w("اللY"),
                    arz_alt(&[
                        "فاتت",
                        "فات",
                        "الماضYH",
                        "الماضY",
                        "السابقH",
                        "السابق",
                        "الفائتH",
                        "الفائت"
                    ]),
                    arz_w("بعد"),
                    arz_alt(&["الAسبوع", "الشهر", "السنH", "العام"]),
                    arz_alt(&["الجاYH", "الجاY", "القادمH", "القادم", "المقبلH", "المقبل"]),
                    arz_w("قبل"),
                    arz_alt(&["الAسبوع", "الشهر", "السنH", "العام"]),
                    arz_w("اللY"),
                    arz_alt(&["فاتت", "فات", "الماضYH", "الماضY", "السابقH", "السابق"]),
                ),
                WF_GUARDS,
                |c, _| {
                    let off = if c.name("n1").or_else(|| c.name("n2")).is_some() {
                        2
                    } else {
                        -2
                    };
                    let u = normalize_arz(
                        c.name("u1")
                            .or_else(|| c.name("u2"))
                            .or_else(|| c.name("u3"))?
                            .as_str(),
                    );
                    Some(vec![match u.as_str() {
                        "الاسبوع" => Component::Week(off, true),
                        "الشهر" => Component::MonthOffset(off),
                        _ => Component::YearOffset(off),
                    }])
                },
            ),
            Pattern::with_builder(
                "arz_weekend",
                &format!(
                    "(?P<guard0>)(?:{}|{})(?:\\s+(?:(?P<past>{mod_last})|{mod_next}|{mod_this}))?(?P<guard1>)",
                    arz_alt(&[
                        "عطلH نهايH الAسبوع",
                        "عطلH Mخر الAسبوع",
                        "نهايH الAسبوع",
                        "Mخر الAسبوع",
                    ]),
                    arz_alt(&["الويك اند", "الويك Aند", "الويكند", "ويك اند", "ويكند"]),
                ),
                WF_GUARDS,
                |c, _| {
                    if c.name("past").is_some() {
                        Some(vec![Component::Week(-1, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "arz_anchor",
                &format!(
                    "(?P<guard0>)(?:(?P<pre>{})\\s+(?P<u1>{})|(?P<u2>{})\\s+(?P<post>(?:{mod_next}|{mod_last}|{mod_this})))(?P<guard1>)",
                    arz_alt(&["هذا", "هذه"]),
                    arz_alt(&["الAسبوع", "الشهر", "السنH", "العام"]),
                    arz_alt(&["الAسبوع", "الشهر", "السنH", "العام"]),
                ),
                WF_GUARDS,
                |c, _| {
                    let (u_s, off) = if let Some(u1) = c.name("u1") {
                        (u1.as_str(), 0)
                    } else {
                        (
                            c.name("u2")?.as_str(),
                            parse_anchor_offset(c.name("post")?.as_str())?,
                        )
                    };
                    let u = normalize_arz(u_s);
                    Some(vec![match u.as_str() {
                        "الاسبوع" => Component::Week(off, true),
                        "الشهر" => Component::MonthOffset(off),
                        _ => Component::YearOffset(off),
                    }])
                },
            ),
            Pattern::with_builder(
                "arz_within",
                &format!(
                    "(?P<guard0>)(?:(?:{}|{}\\s+{})\\s+(?:(?:{})\\s+(?:{}ـ?\\s*)?(?P<n2>{num_any})\\s+(?:{within_next})|(?P<sing_one>{})(?:\\s+{within_next})?|(?P<dual1>{})(?:\\s+{within_next})?|(?:{}ـ?\\s*)?(?P<n1>{num_any})\\s+(?P<u1>{})(?:\\s+{within_next})?|(?P<sing>{})(?:\\s+{within_next})?)|(?:{}ـ?\\s*)?(?P<n3>{num_any})\\s+(?P<u3>{})\\s+{within_next}|(?P<dual2>{})\\s+{within_next})(?P<guard1>)",
                    arz_alt(&["فY خلال", "خلال"]),
                    arz_w("فY"),
                    arz_alt(&["Zرف", "غضون"]),
                    arz_alt(&["الAيام", "الAسابيع"]),
                    arz_w("ال"),
                    arz_alt(&["يوم واحد", "يوما واحدا", "Aسبوع واحد", "Aسبوعا واحدا"]),
                    arz_alt(&[
                        "اليومين",
                        "الAسبوعين",
                        "يومان",
                        "يومين",
                        "Aسبوعان",
                        "Aسبوعين"
                    ]),
                    arz_w("ال"),
                    arz_alt(&["Aيام", "يوما", "يوم", "Aسابيع", "Aسبوعا", "Aسبوع"]),
                    arz_alt(&["يوم", "Aسبوع"]),
                    arz_w("ال"),
                    arz_alt(&["Aيام", "Aسابيع"]),
                    arz_alt(&["اليومين", "الAسبوعين", "يومين", "Aسبوعين"]),
                ),
                WF_GUARDS,
                |c, _| {
                    if let Some(s) = c.name("sing_one").or_else(|| c.name("sing")) {
                        let days = if normalize_arz(s.as_str()).starts_with("يوم") {
                            1
                        } else {
                            7
                        };
                        return Some(vec![Component::Within(days)]);
                    }
                    if let Some(d) = c.name("dual1").or_else(|| c.name("dual2")) {
                        let days = if normalize_arz(d.as_str()).contains("يوم") {
                            2
                        } else {
                            14
                        };
                        return Some(vec![Component::Within(days)]);
                    }
                    if let Some(n2) = c.name("n2") {
                        let n = parse_arz_num(n2.as_str())?;
                        let full = normalize_arz(c.get(0)?.as_str());
                        let days = if full.contains("اسابيع") {
                            n.checked_mul(7)?
                        } else {
                            n
                        };
                        return Some(vec![Component::Within(days)]);
                    }
                    let (n_m, u_m) = if let Some(n1) = c.name("n1") {
                        (n1, c.name("u1")?)
                    } else {
                        (c.name("n3")?, c.name("u3")?)
                    };
                    let n = parse_arz_num(n_m.as_str())?;
                    let u = normalize_arz(u_m.as_str());
                    let days = if matches!(u.as_str(), "اسبوع" | "اسبوعا" | "اسابيع")
                    {
                        n.checked_mul(7)?
                    } else {
                        n
                    };
                    Some(vec![Component::Within(days)])
                },
            ),
            Pattern::with_builder(
                "arz_offset",
                &format!(
                    "(?P<guard0>)(?:(?P<fdir>{})\\s+(?:(?P<fsing_one>{})|(?P<fdual>{})|(?P<fn>{num_any})\\s+(?P<fu>{})|(?P<fsing>{})(?P<guard2>))(?:\\s+{})?|(?P<pdir>{})\\s+(?:(?P<psing_one>{})|(?P<pdual>{})|(?P<pn>{num_any})\\s+(?P<pu>{})|(?P<psing>{})(?P<guard3>))(?:\\s+(?:{}|{}))?|(?:(?P<bdual>{})|(?P<bn>{num_any})\\s+(?P<bu>{})|(?P<bsing>{}))\\s+(?:(?P<bfut>{})|(?P<bpast>{})))(?P<guard1>)",
                    arz_alt(&["كمان", "بعد"]),
                    arz_alt(&[
                        "يوم واحد",
                        "يوما واحدا",
                        "Aسبوع واحد",
                        "Aسبوعا واحدا",
                        "شهر واحد",
                        "شهرا واحدا",
                        "سنH واحدH",
                        "عام واحد",
                        "عاما واحدا",
                    ]),
                    arz_alt(&[
                        "يومين ATنYن",
                        "يومان اثنان",
                        "Aسبوعين ATنYن",
                        "شهرين ATنYن",
                        "سنتين ATنتYن",
                        "عامين ATنYن",
                        "يومان",
                        "يومين",
                        "Aسبوعان",
                        "Aسبوعين",
                        "شهران",
                        "شهرين",
                        "سنتان",
                        "سنتين",
                        "عامان",
                        "عامين",
                    ]),
                    arz_alt(&[
                        "Aيام",
                        "يوما",
                        "يوم",
                        "Aسابيع",
                        "Aسبوعا",
                        "Aسبوع",
                        "Aشهر",
                        "شهور",
                        "شهرا",
                        "شهر",
                        "سنوات",
                        "سنين",
                        "سنH",
                        "Aعوام",
                        "عاما",
                        "عام",
                    ]),
                    arz_alt(&["يوم", "Aسبوع", "شهر", "سنH", "عام"]),
                    arz_alt(&["من دلوقتY", "من الMن", "من النهارJ", "من النهاردJ"]),
                    arz_alt(&["منذ", "قبل", "من"]),
                    arz_alt(&[
                        "يوم واحد",
                        "يوما واحدا",
                        "Aسبوع واحد",
                        "Aسبوعا واحدا",
                        "شهر واحد",
                        "شهرا واحدا",
                        "سنH واحدH",
                        "عام واحد",
                        "عاما واحدا",
                    ]),
                    arz_alt(&[
                        "يومين ATنYن",
                        "يومان اثنان",
                        "Aسبوعين ATنYن",
                        "شهرين ATنYن",
                        "سنتين ATنتYن",
                        "عامين ATنYن",
                        "يومان",
                        "يومين",
                        "Aسبوعان",
                        "Aسبوعين",
                        "شهران",
                        "شهرين",
                        "سنتان",
                        "سنتين",
                        "عامان",
                        "عامين",
                    ]),
                    arz_alt(&[
                        "Aيام",
                        "يوما",
                        "يوم",
                        "Aسابيع",
                        "Aسبوعا",
                        "Aسبوع",
                        "Aشهر",
                        "شهور",
                        "شهرا",
                        "شهر",
                        "سنوات",
                        "سنين",
                        "سنH",
                        "Aعوام",
                        "عاما",
                        "عام",
                    ]),
                    arz_alt(&["يوم", "Aسبوع", "شهر", "سنH", "عام"]),
                    arz_alt(&[
                        "فاتوا",
                        "فاتو",
                        "فاتت",
                        "فات",
                        "عدوا",
                        "عدو",
                        "عدت",
                        "عدY",
                        "مضوا",
                        "مضو",
                        "مضت",
                        "مضY",
                        "خلت"
                    ]),
                    arz_alt(&["من دلوقتY", "من الMن"]),
                    arz_alt(&[
                        "يومان",
                        "يومين",
                        "Aسبوعان",
                        "Aسبوعين",
                        "شهران",
                        "شهرين",
                        "سنتان",
                        "سنتين",
                        "عامان",
                        "عامين"
                    ]),
                    arz_alt(&[
                        "Aيام",
                        "يوما",
                        "يوم",
                        "Aسابيع",
                        "Aسبوعا",
                        "Aسبوع",
                        "Aشهر",
                        "شهور",
                        "شهرا",
                        "شهر",
                        "سنوات",
                        "سنين",
                        "سنH",
                        "Aعوام",
                        "عاما",
                        "عام",
                    ]),
                    arz_alt(&["يوم", "Aسبوع", "شهر", "سنH", "عام"]),
                    arz_alt(&["من دلوقتY", "من الMن", "لقدام", "قدام"]),
                    arz_alt(&[
                        "فاتوا",
                        "فاتو",
                        "فاتت",
                        "فات",
                        "عدوا",
                        "عدو",
                        "عدت",
                        "عدY",
                        "مضوا",
                        "مضو",
                        "مضت",
                        "مضY",
                        "خلت",
                        "قبل كدJ",
                    ]),
                ),
                &[
                    ("guard0", true, WORD_NO_WF),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, OFFSET_SING_GUARD),
                    ("guard3", false, OFFSET_SING_GUARD),
                ],
                |c, _| {
                    if let Some(s) = c.name("fsing_one").or_else(|| c.name("fsing")) {
                        let unit = s.as_str().split_whitespace().next()?;
                        return Some(vec![parse_offset_unit(unit, 1)?]);
                    }
                    if let Some(d) = c.name("fdual") {
                        let unit = d.as_str().split_whitespace().next()?;
                        return Some(vec![parse_offset_unit(unit, 2)?]);
                    }
                    if let Some(n) = c.name("fn") {
                        let val = parse_arz_num(n.as_str())?;
                        return Some(vec![parse_offset_unit(c.name("fu")?.as_str(), val)?]);
                    }
                    if let Some(s) = c.name("psing_one").or_else(|| c.name("psing")) {
                        let unit = s.as_str().split_whitespace().next()?;
                        return Some(vec![parse_offset_unit(unit, -1)?]);
                    }
                    if let Some(d) = c.name("pdual") {
                        let unit = d.as_str().split_whitespace().next()?;
                        return Some(vec![parse_offset_unit(unit, -2)?]);
                    }
                    if let Some(n) = c.name("pn") {
                        let val = parse_arz_num(n.as_str())?.checked_neg()?;
                        return Some(vec![parse_offset_unit(c.name("pu")?.as_str(), val)?]);
                    }
                    let neg = c.name("bpast").is_some();
                    if let Some(s) = c.name("bsing") {
                        let val = if neg { -1 } else { 1 };
                        return Some(vec![parse_offset_unit(s.as_str(), val)?]);
                    }
                    if let Some(d) = c.name("bdual") {
                        let val = if neg { -2 } else { 2 };
                        return Some(vec![parse_offset_unit(d.as_str(), val)?]);
                    }
                    let bn = c.name("bn")?;
                    let raw = parse_arz_num(bn.as_str())?;
                    let val = if neg { raw.checked_neg()? } else { raw };
                    Some(vec![parse_offset_unit(c.name("bu")?.as_str(), val)?])
                },
            ),
            Pattern::with_builder(
                "arz_nextLastWeekday",
                &format!(
                    "(?P<guard0>)(?:(?P<pre>{})\\s+(?:{}\\s+)?(?P<wd1>{wd_any})|(?:{}\\s+)?(?P<wd2>{wd_any})\\s+(?:(?P<dbl_next>(?:{}\\s+)?{}\\s+{})|(?P<dbl_prev>(?:{}\\s+)?{}\\s+(?:{}\\s+)?{})|(?P<post>(?:{mod_next}|{mod_last}|{mod_this}))))(?P<guard1>)",
                    arz_alt(&["هذا", "هذه"]),
                    arz_w("يوم"),
                    arz_w("يوم"),
                    arz_w("اللY"),
                    arz_w("بعد"),
                    arz_alt(&["الجاYH", "الجاY", "القادمH", "القادم"]),
                    arz_w("اللY"),
                    arz_w("قبل"),
                    arz_w("اللY"),
                    arz_alt(&["فاتت", "فات", "الماضYH", "الماضY", "السابقH", "السابق"]),
                ),
                WF_GUARDS,
                |c, _| {
                    let (wd_s, off) = if let Some(wd1) = c.name("wd1") {
                        (wd1.as_str(), 0)
                    } else if c.name("dbl_next").is_some() {
                        (c.name("wd2")?.as_str(), 2)
                    } else if c.name("dbl_prev").is_some() {
                        (c.name("wd2")?.as_str(), -2)
                    } else {
                        (
                            c.name("wd2")?.as_str(),
                            parse_anchor_offset(c.name("post")?.as_str())?,
                        )
                    };
                    let wd = lookup_weekday(wd_s)?;
                    if off == 0 {
                        Some(vec![Component::Weekday(wd)])
                    } else {
                        Some(vec![Component::Week(off, false), Component::Weekday(wd)])
                    }
                },
            ),
            Pattern::with_builder(
                "arz_weekday",
                &format!(
                    "(?:(?P<guard0>)(?P<def>(?:{}\\s+)?{wd_def})|(?P<guard2>)(?:(?:{}\\s+)?(?P<bare>{wd_bare_safe})|{}\\s+(?P<ambig>{wd_bare_ambig})))(?P<guard1>)",
                    arz_w("يوم"),
                    arz_w("يوم"),
                    arz_w("يوم"),
                ),
                &[
                    ("guard0", true, WORD_NO_WF),
                    ("guard2", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    let raw = c
                        .name("def")
                        .or_else(|| c.name("bare"))
                        .or_else(|| c.name("ambig"))?
                        .as_str();
                    let cleaned = raw.split_whitespace().last().unwrap_or(raw);
                    Some(vec![Component::Weekday(lookup_weekday(cleaned)?)])
                },
            ),
            Pattern::with_builder(
                "arz_month",
                &format!(
                    "(?P<guard0>)(?:(?:{}\\s+)?(?P<m>{month_stand_alt})(?P<guard1>)|{}\\s+(?P<mnum>1[0-2]|0?[1-9])(?P<guard2>))",
                    arz_w("شهر"),
                    arz_w("شهر"),
                ),
                &[
                    ("guard0", true, WORD_NO_WF),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, MONTH_NUM_GUARD),
                ],
                |c, _| {
                    let m = if let Some(mm) = c.name("m") {
                        lookup_month(mm.as_str())?
                    } else {
                        crate::number(c.name("mnum")?.as_str())?
                    };
                    Some(vec![Component::Month(m)])
                },
            ),
            Pattern::with_builder(
                "arz_day",
                &format!(
                    "(?P<guard0>)(?:{}\\s+(?P<d1>(?:{}ـ?\\s*)?[0-9]{{1,2}})|{}\\s+{}ـ?\\s*(?P<d2>[0-9]{{1,2}})|(?:{}|{})\\s+(?P<d3>{ord_1_31})|{}\\s+(?P<d3c>{day_card_words})|(?P<d4>{ord_1_31}|{day_card_words}|(?:{}ـ?\\s*)?[0-9]{{1,2}})\\s+{}\\s+{}(?:\\s+(?P<cur1>{}))?|{}\\s+(?P<d5>[0-9]{{1,2}})(?P<guard2>))(?P<in_month>\\s+{}\\s+{}(?:\\s+(?P<cur2>{}))?)?(?P<guard1>)",
                    arz_alt(&["يوم", "بتاريخ", "تاريخ"]),
                    arz_w("ال"),
                    arz_w("اليوم"),
                    arz_w("ال"),
                    arz_w("اليوم"),
                    arz_alt(&["يوم", "بتاريخ", "تاريخ"]),
                    arz_alt(&["يوم", "بتاريخ", "تاريخ"]),
                    arz_w("ال"),
                    arz_alt(&["من", "فY"]),
                    arz_w("الشهر"),
                    arz_alt(&[
                        "الحالY",
                        "الجارY",
                        "الجاY",
                        "اللY جاY",
                        "اللY فات",
                        "الماضY",
                        "دH",
                        "دا"
                    ]),
                    arz_w("اليوم"),
                    arz_alt(&["من", "فY"]),
                    arz_w("الشهر"),
                    arz_alt(&[
                        "الحالY",
                        "الجارY",
                        "الجاY",
                        "اللY جاY",
                        "اللY فات",
                        "الماضY",
                        "دH",
                        "دا"
                    ]),
                ),
                &[
                    ("guard0", true, WORD_NO_WF),
                    ("guard1", false, DAY_GUARD1),
                    ("guard2", false, TODAY_DAY_GUARD2),
                ],
                |c, _| {
                    let raw = c
                        .name("d1")
                        .or_else(|| c.name("d2"))
                        .or_else(|| c.name("d3"))
                        .or_else(|| c.name("d3c"))
                        .or_else(|| c.name("d4"))
                        .or_else(|| c.name("d5"))?
                        .as_str();
                    if c.name("d3c").is_some()
                        && c.name("in_month").is_none()
                        && matches!(
                            normalize_arz(raw).as_str(),
                            "واحد" | "واحده" | "واحدا" | "احد" | "احدي"
                        )
                    {
                        return None;
                    }
                    let d = parse_arz_num(raw)?;
                    if !(1..=31).contains(&d) {
                        return None;
                    }
                    let mut out = vec![Component::Day(d)];
                    if let Some(cur) = c.name("cur1").or_else(|| c.name("cur2")) {
                        let off = parse_anchor_offset(cur.as_str())?;
                        out.push(Component::MonthOffset(off));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "arz_fixedTime",
                &format!(
                    "(?P<guard0>)(?P<ft>{})(?P<guard1>)",
                    arz_alt(&[
                        "منتصف اللYل",
                        "نصف اللYل",
                        "عنص اللYل",
                        "نص اللYل",
                        "منتصف النهار",
                        "نصف النهار",
                        "نص النهار",
                        "وقت الZهر",
                        "الZهيرH",
                        "عالZهرYH",
                        "الZهرYH",
                        "عالZهر",
                        "الZهر",
                    ])
                ),
                WF_GUARDS,
                |c, _| {
                    let norm = normalize_arz(c.name("ft")?.as_str());
                    let h = if norm.contains("الليل") { 0 } else { 12 };
                    Some(vec![Component::Time(h, Some(0), None)])
                },
            ),
            Pattern::with_builder(
                "arz_timeAmPm",
                &format!(
                    "(?P<guard0>)(?:(?P<saa>(?:{}\\s+)?(?:ع)?{})\\s+)?(?P<h>[0-9]{{1,2}})(?::(?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?)?(?:\\s*{})?\\s*(?P<ap>{time_ap})(?P<guard1>)",
                    arz_w("تمام"),
                    arz_w("الساعH"),
                    arz_alt(&["بالZبط", "Zبطا", "Zبط", "تماما", "تمام"]),
                ),
                WF_TIME_GUARDS,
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
                    let ap_str = c.name("ap")?.as_str();
                    let kind = classify_meridiem(ap_str)?;
                    let has_ctx = c.name("saa").is_some() || m.is_some();
                    if !valid_h_ap(h, Some(kind), has_ctx, Some(ap_str)) {
                        return None;
                    }
                    let pm = resolve_meridiem_pm(kind, h);
                    Some(vec![Component::Time(h, m, Some(pm))])
                },
            ),
            Pattern::with_builder(
                "arz_hmsTime",
                &format!(
                    "(?P<guard0>)(?:(?:{}\\s+)?(?P<saa>(?:ع)?{})\\s+(?P<hc>[0-9]{{1,2}}):(?P<mc>[0-9]{{2}})(?::(?P<sc>[0-9]{{2}}))?|(?P<h>[0-9]{{1,2}}):(?P<m>[0-9]{{2}}):(?P<s>[0-9]{{2}}))(?:\\s*{})?(?P<guard1>)",
                    arz_w("تمام"),
                    arz_w("الساعH"),
                    arz_alt(&["بالZبط", "Zبطا", "Zبط", "تماما", "تمام"]),
                ),
                &[
                    ("guard0", true, TIME_GUARD0_WF),
                    ("guard1", false, TIME_GUARD1),
                ],
                |c, _| {
                    let (hs, ms, ss) = if let Some(hc) = c.name("hc") {
                        (
                            hc.as_str(),
                            c.name("mc")?.as_str(),
                            c.name("sc").map(|x| x.as_str()),
                        )
                    } else {
                        (
                            c.name("h")?.as_str(),
                            c.name("m")?.as_str(),
                            Some(c.name("s")?.as_str()),
                        )
                    };
                    if let Some(s_str) = ss
                        && !(0..60).contains(&crate::number(s_str)?)
                    {
                        return None;
                    }
                    Some(vec![Component::Time(
                        crate::number(hs)?,
                        Some(crate::number(ms)?),
                        None,
                    )])
                },
            ),
            Pattern::with_builder(
                "arz_spokenTime",
                &format!(
                    "(?P<guard0>)(?:(?P<saa>(?:{}\\s+)?(?:ع)?{})\\s+(?P<h1>{hour_with_ord})(?:\\s*(?P<mod1>{time_mod1}))?(?:\\s*(?P<ap1>{time_ap}))?|(?P<h2>{hour_bare})(?:\\s*(?P<mod2>{time_mod2})(?:\\s*(?P<ap2>{time_ap}))?|\\s*(?P<ap3>{time_ap})))(?P<guard1>)",
                    arz_w("تمام"),
                    arz_w("الساعH"),
                ),
                &[
                    ("guard0", true, TIME_GUARD0_WF),
                    ("guard1", false, SPOKEN_GUARD1),
                    ("guard2", false, SPOKEN_MOD_NUM_GUARD),
                    ("guard3", false, SPOKEN_MOD_NUM_GUARD),
                    ("guard4", false, SPOKEN_MOD_NUM_GUARD),
                    ("guard5", false, SPOKEN_MOD_NUM_GUARD),
                ],
                |c, _| {
                    let (raw_h, mod_m, ap_m, has_saa) = if let Some(h1) = c.name("h1") {
                        (h1.as_str(), c.name("mod1"), c.name("ap1"), true)
                    } else {
                        (
                            c.name("h2")?.as_str(),
                            c.name("mod2"),
                            c.name("ap2").or_else(|| c.name("ap3")),
                            false,
                        )
                    };
                    let h = parse_arz_num(raw_h)?;
                    let ap = match ap_m {
                        Some(m) => Some((classify_meridiem(m.as_str())?, m.as_str())),
                        None => None,
                    };
                    let is_digit_h = raw_h.bytes().all(|b| b.is_ascii_digit());
                    if !valid_h_ap(h, ap.map(|x| x.0), has_saa, ap.map(|x| x.1)) {
                        return None;
                    }
                    if let Some((_, ap_raw)) = ap {
                        let norm_ap = normalize_arz(ap_raw.trim());
                        if matches!(norm_ap.trim_end_matches('.'), "ص" | "م")
                            && !has_saa
                            && !is_digit_h
                        {
                            return None;
                        }
                    }
                    if let Some(mm) = mod_m
                        && !has_saa
                        && !is_digit_h
                        && is_compound_number_tail(mm.as_str())
                    {
                        return None;
                    }
                    let (sign, delta_m) = match mod_m {
                        Some(mm) => parse_mod_minutes(mm.as_str())?,
                        None => (1, 0),
                    };
                    if let Some((kind, _)) = ap {
                        let h24 = apply_meridiem_to_24h(h, kind);
                        if mod_m.is_none() {
                            let pm_flag = if h24 == 0 { Some(false) } else { None };
                            return Some(vec![Component::Time(h24, None, pm_flag)]);
                        }
                        let total = (h24 * 60 + sign * delta_m).rem_euclid(24 * 60);
                        let res_h = total / 60;
                        let res_m = total % 60;
                        let pm_flag = if res_h == 0 { Some(false) } else { None };
                        return Some(vec![Component::Time(res_h, Some(res_m), pm_flag)]);
                    }
                    if mod_m.is_none() {
                        return Some(vec![Component::Time(h, None, None)]);
                    }
                    if sign < 0 {
                        let total = (h * 60 - delta_m).rem_euclid(24 * 60);
                        Some(vec![Component::Time(total / 60, Some(total % 60), None)])
                    } else {
                        Some(vec![Component::Time(h, Some(delta_m), None)])
                    }
                },
            ),
            Pattern::with_builder(
                "arz_meridiem",
                &format!("(?P<guard0>)(?P<mer>{mer_word_only})(?P<guard1>)"),
                WF_GUARDS,
                |c, _| {
                    let kind = classify_meridiem(c.name("mer")?.as_str())?;
                    let pm = !matches!(kind, ArzMeridiem::Am);
                    Some(vec![Component::Meridiem(pm)])
                },
            ),
            Pattern::new("arz_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
        ],
    )
}
