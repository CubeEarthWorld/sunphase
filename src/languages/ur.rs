use crate::{Component, Language, Pattern};

const TASHKEEL: &str = "[\u{064B}-\u{065F}\u{0670}]*";

const UR_LETTER: &str = "[a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]";
const WORD_CHAR: &str = "[0-9a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]";
const DATE_GUARD0: &str = "[0-9./\\-\u{060D}a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]";
const DATE_GUARD1: &str = "(?:[0-9:/\u{060D}a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]|\\.[0-9]|-[0-9])";
const TIME_GUARD0: &str = "[0-9.:/\\-a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]";
const TIME_GUARD1: &str = "[0-9:a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]";
const YEAR_GUARD1: &str = "[0-9:a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]";

const LETTER_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, UR_LETTER), ("guard1", false, UR_LETTER)];
const NUM_UR_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, WORD_CHAR), ("guard1", false, UR_LETTER)];
const TIME_GUARDS: &[(&str, bool, &str)] = &[
    ("guard0", true, TIME_GUARD0),
    ("guard1", false, TIME_GUARD1),
];

const WEEKDAYS: &[(&str, &[Component])] = &[
    ("پیر", &[Component::Weekday(1)]),
    ("سوموار", &[Component::Weekday(1)]),
    ("سوم وار", &[Component::Weekday(1)]),
    ("دوشنبہ", &[Component::Weekday(1)]),
    ("منگل", &[Component::Weekday(2)]),
    ("منگلوار", &[Component::Weekday(2)]),
    ("منگل وار", &[Component::Weekday(2)]),
    ("بدھ", &[Component::Weekday(3)]),
    ("بدہ", &[Component::Weekday(3)]),
    ("بدھوار", &[Component::Weekday(3)]),
    ("بدھ وار", &[Component::Weekday(3)]),
    ("جمعرات", &[Component::Weekday(4)]),
    ("جمعہ رات", &[Component::Weekday(4)]),
    ("جمعه رات", &[Component::Weekday(4)]),
    ("جمعہ المبارک", &[Component::Weekday(5)]),
    ("جمعۃ المبارک", &[Component::Weekday(5)]),
    ("جمعہ", &[Component::Weekday(5)]),
    ("جمعے", &[Component::Weekday(5)]),
    ("جمعه", &[Component::Weekday(5)]),
    ("ہفتہ", &[Component::Weekday(6)]),
    ("ہفتے", &[Component::Weekday(6)]),
    ("ہفته", &[Component::Weekday(6)]),
    ("ھفتہ", &[Component::Weekday(6)]),
    ("ھفتے", &[Component::Weekday(6)]),
    ("سنیچر", &[Component::Weekday(6)]),
    ("شنیچر", &[Component::Weekday(6)]),
    ("اتوار", &[Component::Weekday(7)]),
    ("یکشنبہ", &[Component::Weekday(7)]),
];

const MONTHS: &[(&str, &[Component])] = &[
    ("جنوری", &[Component::Month(1)]),
    ("فروری", &[Component::Month(2)]),
    ("فبروری", &[Component::Month(2)]),
    ("مارچ", &[Component::Month(3)]),
    ("اپریل", &[Component::Month(4)]),
    ("اپرل", &[Component::Month(4)]),
    ("مئی", &[Component::Month(5)]),
    ("مئ", &[Component::Month(5)]),
    ("جون", &[Component::Month(6)]),
    ("جولائی", &[Component::Month(7)]),
    ("جولائ", &[Component::Month(7)]),
    ("اگست", &[Component::Month(8)]),
    ("ستمبر", &[Component::Month(9)]),
    ("سپتمبر", &[Component::Month(9)]),
    ("اکتوبر", &[Component::Month(10)]),
    ("نومبر", &[Component::Month(11)]),
    ("دسمبر", &[Component::Month(12)]),
];

const KUL_BLOCK: &str = "\\s+(?:رقم|رقوم|تعداد|آبادی|قیمت|لاگت|مالیت|رقبہ|وزن|لمبائی|چوڑائی|اونچائی|پیداوار|فروخت|آمدنی|آمدن|خرچ|بجٹ|شرح|ملازمین|طلبہ|مجموعہ|نتیجہ|حجم|فہرست)";
const HAFTA_BLOCK: &str = "\\s*(?:وار|بھر)";
const DAY_ORD_GUARD2: &str = "\\s*(?:صدی|صدیوں|سال|سالوں|برس|بار|دفعہ|مرتبہ|منزل|نمبر|جماعت|کلاس|سطر|باب|صفحہ|حصہ|درجہ|فیصد|٪|%|منٹ|گھنٹے|گھنٹہ|سیکنڈ|دن|دنوں|ہفتے|ہفتہ|ہفتوں|مہینے|مہینہ|مہینوں|ماہ|بجے|روپے|ڈالر|کلو|لوگ|افراد)";
const MONTH_DAY_GUARD1: &str = "[:0-9./\\-a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]|\\s*(?:بجے|بج\\s*کر|بجکر|بجنے\\s+میں|منٹ|سیکنڈ|دنوں|دن|روز|ہفتہ|ہفتے|ہفتوں|ھفتہ|ھفتے|ھفتوں|مہینہ|مہینے|مہینوں|ماہ|سالوں|سال|برسوں|برس|فیصد|[aA]\\.?\\s*[mM]\\.?|[pP]\\.?\\s*[mM]\\.?|اے[.۔\\s]*ایم|پی[.۔\\s]*ایم)";
const MER_BARE_GUARD: &str = "[0-9a-zA-Z\u{0621}-\u{063A}\u{0640}-\u{065F}\u{0670}-\u{06D3}\u{06D5}\u{06DF}-\u{06E8}\u{06EA}-\u{06EF}\u{06FA}-\u{06FF}\u{200C}]|\\s*(?:جنور[یي]|فرور[یي]|فبرور[یي]|مارچ|اپر[یي]?ل|مئ[یي]?|جون|جولائ[یي]?|اگست|ستمبر|سپتمبر|ا[کك]توبر|ا[کك]ٹوبر|نومبر|دسمبر|صدی|صدیوں|سال|سالوں|برس|بار|دفعہ|مرتبہ|منزل|نمبر|جماعت|کلاس|سطر|باب|صفحہ|حصہ|درجہ|فیصد|٪|%|منٹ|گھنٹے|گھنٹہ|سیکنڈ|دن|دنوں|ہفتے|ہفتہ|ہفتوں|مہینے|مہینہ|مہینوں|ماہ|بجے|روپے|ڈالر|کلو|لوگ|افراد|:|/|-|[0-9]|[aA]\\.?\\s*[mM]\\.?|[pP]\\.?\\s*[mM]\\.?|اے[.۔\\s]*ایم|پی[.۔\\s]*ایم)";
const POD_DEFER_GUARD: &str = "\\s*(?:[کك][ےۓ]|[کك][یيى]|[کك]ا|[کك]و)?\\s*(?:[0-9]|ساڑھ[ےۓ]|سوا|پون[ےۓ]|پون|ڈیڑھ|ڈیرھ|ڈھائ[یيى]?|اڑھائ[یيى]?|صفر|ا[یيى][کك]|دو|ت[یيى]ن|چار|پانچ|چھ[ےۓ]?|سات|(?:آ|ا\\u{0653})ٹھ|نو|دس|گ[یيى]ار[ہه]|بار[ہه]|ت[یيى]ر[ہه]|چود[ہه]|پندر[ہه]|سول[ہه]|ستر[ہه]|اٹھار[ہه]|ان[یيى]س|ب[یيى]س|ا[کك][یيى]س|بائ[یيى]س|تئ[یيى]س|ت[یيى]ئ[یيى]س)";

/// Expands a compact Urdu word spec into a regex matching optional diacritics,
/// NFD Alef-Madda, and common Urdu/Arabic keyboard letter variants without `\p{...}`.
fn ur_w(spec: &str) -> String {
    let mut out = String::with_capacity(spec.len() * 6);
    let mut chars = spec.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                out.push('\\');
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            ' ' => out.push_str("\\s+"),
            '~' => out.push_str("[\\s\\u{200C}]+"),
            'آ' => {
                out.push_str("(?:آ|ا\\u{0653})");
                out.push_str(TASHKEEL);
            }
            'أ' | 'إ' | 'ا' => {
                out.push_str("[أإا]");
                out.push_str(TASHKEEL);
            }
            'ک' => {
                out.push_str("[کك]");
                out.push_str(TASHKEEL);
            }
            'ی' => {
                out.push_str("[یيى]");
                out.push_str(TASHKEEL);
            }
            'ہ' => {
                out.push_str("[ہهۃةۂ]");
                out.push_str(TASHKEEL);
            }
            'ے' => {
                out.push_str("[ےۓ]");
                out.push_str(TASHKEEL);
            }
            'ئ' => {
                out.push_str("[ئء]");
                out.push_str(TASHKEEL);
            }
            '\u{0621}'..='\u{063A}'
            | '\u{0641}'..='\u{064A}'
            | '\u{0671}'..='\u{06D3}'
            | '\u{06D5}' => {
                out.push(ch);
                out.push_str(TASHKEEL);
            }
            _ => out.push(ch),
        }
    }
    out
}

/// Builds a non-capturing alternation sorted longest-first so longer variants win.
fn ur_alt(items: &[&str]) -> String {
    let mut sorted: Vec<&str> = items.to_vec();
    sorted.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    let mut out = String::from("(?:");
    for (i, item) in sorted.iter().enumerate() {
        if i > 0 {
            out.push('|');
        }
        out.push_str(&ur_w(item));
    }
    out.push(')');
    out
}

fn normalize_ur(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = true;
    for ch in s.chars() {
        match ch {
            '\u{0640}' | '\u{064B}'..='\u{065F}' | '\u{0670}' => {}
            '\u{200C}' => {
                if !prev_space {
                    out.push(' ');
                    prev_space = true;
                }
            }
            'آ' | 'أ' | 'إ' | 'ٱ' => {
                out.push('ا');
                prev_space = false;
            }
            'ك' => {
                out.push('ک');
                prev_space = false;
            }
            'ي' | 'ى' => {
                out.push('ی');
                prev_space = false;
            }
            'ۓ' => {
                out.push('ے');
                prev_space = false;
            }
            'ه' | 'ۂ' | 'ۃ' | 'ة' => {
                out.push('ہ');
                prev_space = false;
            }
            c if c.is_whitespace() => {
                if !prev_space {
                    out.push(' ');
                    prev_space = true;
                }
            }
            _ => {
                out.push(ch);
                prev_space = false;
            }
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn ur_cardinal(w: &str) -> Option<i32> {
    Some(match w {
        "صفر" => 0,
        "ایک" | "یکم" | "یک" => 1,
        "دو" => 2,
        "تین" => 3,
        "چار" => 4,
        "پانچ" => 5,
        "چھ" | "چھے" => 6,
        "سات" => 7,
        "اٹھ" => 8,
        "نو" => 9,
        "دس" => 10,
        "گیارہ" | "گیار" => 11,
        "بارہ" | "بار" => 12,
        "تیرہ" | "تیر" => 13,
        "چودہ" | "چود" => 14,
        "پندرہ" | "پندر" => 15,
        "سولہ" | "سول" => 16,
        "سترہ" | "ستر" => 17,
        "اٹھارہ" | "اٹھار" => 18,
        "انیس" => 19,
        "بیس" => 20,
        "اکیس" | "ایکی" | "اکیسو" => 21,
        "بائیس" | "بائس" => 22,
        "تئیس" | "تیئیس" => 23,
        "چوبیس" => 24,
        "پچیس" => 25,
        "چھبیس" => 26,
        "ستائیس" | "ستائس" => 27,
        "اٹھائیس" | "اٹھائس" => 28,
        "انتیس" | "اونتیس" => 29,
        "تیس" => 30,
        "اکتیس" | "ایکتیس" => 31,
        "بتیس" => 32,
        "تینتیس" => 33,
        "چونتیس" => 34,
        "پینتیس" => 35,
        "چھتیس" => 36,
        "سینتیس" => 37,
        "اڑتیس" => 38,
        "انتالیس" => 39,
        "چالیس" => 40,
        "اکتالیس" => 41,
        "بیالیس" => 42,
        "تینتالیس" => 43,
        "چوالیس" => 44,
        "پینتالیس" => 45,
        "چھیالیس" => 46,
        "سینتالیس" => 47,
        "اڑتالیس" => 48,
        "انچاس" => 49,
        "پچاس" => 50,
        "اکیاون" => 51,
        "باون" => 52,
        "ترپن" => 53,
        "چون" => 54,
        "پچپن" => 55,
        "چھپن" => 56,
        "ستاون" => 57,
        "اٹھاون" => 58,
        "انسٹھ" => 59,
        "ساٹھ" => 60,
        "اسی" => 80,
        "نوے" => 90,
        "سو" => 100,
        _ => return None,
    })
}

fn parse_ur_num(s: &str) -> Option<i32> {
    let trimmed = s.trim();
    if let Some(n) = crate::number(trimmed) {
        return Some(n);
    }
    if trimmed.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        for suffix in [
            "واں", "ویں", "لا", "لی", "لے", "را", "ری", "رے", "تھا", "تھی", "تھے", "ٹھا", "ٹھی",
            "ٹھے",
        ] {
            if let Some(stem) = trimmed.strip_suffix(suffix) {
                return crate::number(stem);
            }
        }
        return None;
    }
    let norm = normalize_ur(trimmed);
    match norm.as_str() {
        "یکم" | "پہلا" | "پہلی" | "پہلے" | "اول" => return Some(1),
        "دوسرا" | "دوسری" | "دوسرے" | "دوم" => return Some(2),
        "تیسرا" | "تیسری" | "تیسرے" | "سوم" => return Some(3),
        "چوتھا" | "چوتھی" | "چوتھے" | "چہارم" => return Some(4),
        "پنجم" => return Some(5),
        "چھٹا" | "چھٹی" | "چھٹے" | "چھٹواں" | "چھٹویں" => return Some(6),
        "نواں" | "نویں" => return Some(9),
        "ستر" => return Some(70),
        _ => {}
    }
    let stem = ["واں", "ویں"]
        .iter()
        .find_map(|sfx| norm.strip_suffix(sfx))
        .unwrap_or(&norm);
    ur_cardinal(stem)
}

fn lookup_month(s: &str) -> Option<i32> {
    let norm = normalize_ur(s);
    let clean = norm.trim_end_matches(['.', '۔']);
    Some(match clean {
        "جنوری" | "جنو" => 1,
        "فروری" | "فبروری" | "فرو" => 2,
        "مارچ" => 3,
        "اپریل" | "اپرل" | "اپر" => 4,
        "مئی" | "مئ" | "میی" => 5,
        "جون" => 6,
        "جولائی" | "جولائ" | "جول" => 7,
        "اگست" | "اگس" => 8,
        "ستمبر" | "سپتمبر" | "ستم" => 9,
        "اکتوبر" | "اکٹوبر" | "اکتو" | "اکت" => 10,
        "نومبر" | "نوم" => 11,
        "دسمبر" | "دسم" => 12,
        _ => return None,
    })
}

fn lookup_weekday(s: &str) -> Option<i32> {
    let norm = normalize_ur(s);
    Some(match norm.as_str() {
        "پیر" | "سوموار" | "سوم وار" | "دوشنبہ" => 1,
        "منگل" | "منگلوار" | "منگل وار" => 2,
        "بدھ" | "بدہ" | "بدھوار" | "بدھ وار" | "چہارشنبہ" => 3,
        "جمعرات" | "جمعہ رات" => 4,
        "جمعہ" | "جمعے" | "جمعہ المبارک" => 5,
        "ہفتہ" | "ہفتے" | "ھفتہ" | "ھفتے" | "سنیچر" | "شنیچر" => 6,
        "اتوار" | "یکشنبہ" => 7,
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

#[derive(Clone, Copy)]
enum UrMeridiem {
    Am,
    Pm,
    Night,
}

fn classify_meridiem(s: &str) -> Option<UrMeridiem> {
    let norm = normalize_ur(s);
    let clean = norm.trim_end_matches(['.', '۔']);
    Some(match clean {
        "صبح" | "سویرے" | "فجر" | "تڑکے" | "قبل از دوپہر" | "ق.ظ" | "ق۔ظ" => {
            UrMeridiem::Am
        }
        "دوپہر" | "سہ پہر" | "عصر" | "شام" | "مغرب" | "بعد از دوپہر" | "ب.ظ" | "ب۔ظ" => {
            UrMeridiem::Pm
        }
        "رات" | "شب" | "عشاء" => UrMeridiem::Night,
        _ => return None,
    })
}

fn resolve_meridiem_pm(kind: UrMeridiem, h: i32, has_unit_or_colon: bool) -> Option<bool> {
    match kind {
        UrMeridiem::Am => (0..=12).contains(&h).then_some(false),
        UrMeridiem::Pm => {
            if h == 0 {
                has_unit_or_colon.then_some(true)
            } else {
                (1..=23).contains(&h).then_some(true)
            }
        }
        UrMeridiem::Night => {
            if (5..=11).contains(&h) {
                Some(true)
            } else if h == 12 || (1..=4).contains(&h) || (h == 0 && has_unit_or_colon) {
                Some(false)
            } else if has_unit_or_colon && (13..=23).contains(&h) {
                Some(true)
            } else {
                None
            }
        }
    }
}

fn parse_frac_core(c: &crate::Captures<'_>, kind_name: &str, h_name: &str) -> Option<(i32, i32)> {
    let kind = normalize_ur(c.name(kind_name)?.as_str());
    match kind.as_str() {
        "ڈیڑھ" | "ڈیرھ" => Some((1, 30)),
        "ڈھائی" | "ڈھائ" | "اڑھائی" | "اڑھائ" => Some((2, 30)),
        "ساڑھے" => {
            let h = parse_ur_num(c.name(h_name)?.as_str())?;
            (0..24).contains(&h).then_some((h, 30))
        }
        "سوا" => {
            let h = match c.name(h_name) {
                Some(hm) => parse_ur_num(hm.as_str())?,
                None => 1,
            };
            (0..24).contains(&h).then_some((h, 15))
        }
        "پونے" | "پون" => {
            let h = match c.name(h_name) {
                Some(hm) => parse_ur_num(hm.as_str())?,
                None => 1,
            };
            (0..24).contains(&h).then_some(((h - 1).rem_euclid(24), 45))
        }
        _ => None,
    }
}

fn parse_offset_unit(unit: &str, val: i32) -> Option<Component> {
    let norm = normalize_ur(unit);
    Some(match norm.as_str() {
        "دن" | "دنوں" | "روز" => Component::RelativeDay(val),
        "ہفتہ" | "ہفتے" | "ہفتوں" | "ھفتہ" | "ھفتے" | "ھفتوں" => {
            Component::Week(val, false)
        }
        "مہینہ" | "مہینے" | "مہینوں" | "ماہ" => Component::MonthOffset(val),
        "سال" | "سالوں" | "برس" | "برسوں" => Component::YearOffset(val),
        _ => return None,
    })
}

fn parse_anchor_mod(s: &str) -> Option<i32> {
    let norm = normalize_ur(s);
    if matches!(
        norm.as_str(),
        "اس" | "اسی" | "موجودہ" | "جاری" | "رواں" | "حال" | "حالیہ"
    ) {
        Some(0)
    } else if matches!(
        norm.as_str(),
        "اگلے"
            | "اگلا"
            | "اگلی"
            | "انے والے"
            | "انے والا"
            | "انے والی"
            | "ائندہ"
            | "مقبل"
    ) {
        Some(1)
    } else {
        Some(-1)
    }
}

pub fn language() -> Language {
    let month_alt = ur_alt(&[
        "جنوری",
        "فروری",
        "فبروری",
        "مارچ",
        "اپریل",
        "اپرل",
        "مئی",
        "مئ",
        "جون",
        "جولائی",
        "جولائ",
        "اگست",
        "ستمبر",
        "سپتمبر",
        "اکتوبر",
        "اکٹوبر",
        "نومبر",
        "دسمبر",
        "جنو\\.",
        "فرو\\.",
        "اپر\\.",
        "جول\\.",
        "اگس\\.",
        "ستم\\.",
        "اکتو\\.",
        "اکت\\.",
        "نوم\\.",
        "دسم\\.",
    ]);

    let wd_all_alt = ur_alt(&[
        "جمعہ المبارک",
        "سوموار",
        "سوم وار",
        "دوشنبہ",
        "منگلوار",
        "منگل وار",
        "بدھوار",
        "بدھ وار",
        "چہارشنبہ",
        "جمعرات",
        "جمعہ رات",
        "جمعہ",
        "جمعے",
        "منگل",
        "بدھ",
        "بدہ",
        "پیر",
        "ہفتہ",
        "ہفتے",
        "ھفتہ",
        "ھفتے",
        "سنیچر",
        "شنیچر",
        "اتوار",
        "یکشنبہ",
    ]);

    let wd_non_hafta_alt = ur_alt(&[
        "جمعہ المبارک",
        "سوموار",
        "سوم وار",
        "دوشنبہ",
        "منگلوار",
        "منگل وار",
        "بدھوار",
        "بدھ وار",
        "چہارشنبہ",
        "جمعرات",
        "جمعہ رات",
        "جمعہ",
        "جمعے",
        "منگل",
        "بدھ",
        "بدہ",
        "پیر",
        "سنیچر",
        "شنیچر",
        "اتوار",
        "یکشنبہ",
    ]);

    let ord_1_5_last = ur_alt(&[
        "پہلا",
        "پہلی",
        "پہلے",
        "اول",
        "دوسرا",
        "دوسری",
        "دوسرے",
        "دوم",
        "تیسرا",
        "تیسری",
        "تیسرے",
        "سوم",
        "چوتھا",
        "چوتھی",
        "چوتھے",
        "چہارم",
        "پانچواں",
        "پانچویں",
        "پنجم",
        "آخری",
        "اخیر",
    ]);

    let day_words_alt = ur_alt(&[
        "یکم",
        "پہلا",
        "پہلی",
        "پہلے",
        "دوسرا",
        "دوسری",
        "دوسرے",
        "تیسرا",
        "تیسری",
        "تیسرے",
        "چوتھا",
        "چوتھی",
        "چوتھے",
        "پانچواں",
        "پانچویں",
        "چھٹا",
        "چھٹی",
        "چھٹے",
        "چھٹواں",
        "چھٹویں",
        "ساتواں",
        "ساتویں",
        "آٹھواں",
        "آٹھویں",
        "نواں",
        "نویں",
        "دسواں",
        "دسویں",
        "گیارہواں",
        "گیارہویں",
        "گیارواں",
        "گیارویں",
        "بارہواں",
        "بارہویں",
        "بارواں",
        "بارویں",
        "تیرہواں",
        "تیرہویں",
        "چودہواں",
        "چودہویں",
        "پندرہواں",
        "پندرہویں",
        "سولہواں",
        "سولہویں",
        "سترہواں",
        "سترہویں",
        "اٹھارہواں",
        "اٹھارہویں",
        "انیسواں",
        "انیسویں",
        "بیسواں",
        "بیسویں",
        "اکیسواں",
        "اکیسویں",
        "بائیسواں",
        "بائیسویں",
        "تئیسواں",
        "تئیسویں",
        "تیئیسواں",
        "تیئیسویں",
        "چوبیسواں",
        "چوبیسویں",
        "پچیسواں",
        "پچیسویں",
        "چھبیسواں",
        "چھبیسویں",
        "ستائیسواں",
        "ستائیسویں",
        "اٹھائیسواں",
        "اٹھائیسویں",
        "انتیسواں",
        "انتیسویں",
        "تیسواں",
        "تیسویں",
        "اکتیسواں",
        "اکتیسویں",
        "ایک",
        "دو",
        "تین",
        "چار",
        "پانچ",
        "چھ",
        "چھے",
        "سات",
        "آٹھ",
        "نو",
        "دس",
        "گیارہ",
        "بارہ",
        "تیرہ",
        "چودہ",
        "پندرہ",
        "سولہ",
        "سترہ",
        "اٹھارہ",
        "انیس",
        "بیس",
        "اکیس",
        "بائیس",
        "بائس",
        "تئیس",
        "تیئیس",
        "چوبیس",
        "پچیس",
        "چھبیس",
        "ستائیس",
        "ستائس",
        "اٹھائیس",
        "اٹھائس",
        "انتیس",
        "اونتیس",
        "تیس",
        "اکتیس",
        "ایکتیس",
    ]);

    let num_any_alt = ur_alt(&[
        "صفر",
        "ایک",
        "دو",
        "تین",
        "چار",
        "پانچ",
        "چھ",
        "چھے",
        "سات",
        "آٹھ",
        "نو",
        "دس",
        "گیارہ",
        "بارہ",
        "تیرہ",
        "چودہ",
        "پندرہ",
        "سولہ",
        "سترہ",
        "اٹھارہ",
        "انیس",
        "بیس",
        "اکیس",
        "بائیس",
        "بائس",
        "تئیس",
        "تیئیس",
        "چوبیس",
        "پچیس",
        "چھبیس",
        "ستائیس",
        "ستائس",
        "اٹھائیس",
        "اٹھائس",
        "انتیس",
        "اونتیس",
        "تیس",
        "اکتیس",
        "ایکتیس",
        "بتیس",
        "تینتیس",
        "چونتیس",
        "پینتیس",
        "چھتیس",
        "سینتیس",
        "اڑتیس",
        "انتالیس",
        "چالیس",
        "اکتالیس",
        "بیالیس",
        "تینتالیس",
        "چوالیس",
        "پینتالیس",
        "چھیالیس",
        "سینتالیس",
        "اڑتالیس",
        "انچاس",
        "پچاس",
        "اکیاون",
        "باون",
        "ترپن",
        "چون",
        "پچپن",
        "چھپن",
        "ستاون",
        "اٹھاون",
        "انسٹھ",
        "ساٹھ",
        "ستر",
        "اسی",
        "نوے",
        "سو",
    ]);

    let hour_words_alt = ur_alt(&[
        "صفر",
        "ایک",
        "دو",
        "تین",
        "چار",
        "پانچ",
        "چھ",
        "چھے",
        "سات",
        "آٹھ",
        "نو",
        "دس",
        "گیارہ",
        "بارہ",
        "تیرہ",
        "چودہ",
        "پندرہ",
        "سولہ",
        "سترہ",
        "اٹھارہ",
        "انیس",
        "بیس",
        "اکیس",
        "بائیس",
        "تئیس",
        "تیئیس",
    ]);

    let min_words_alt = ur_alt(&[
        "ایک",
        "دو",
        "تین",
        "چار",
        "پانچ",
        "چھ",
        "چھے",
        "سات",
        "آٹھ",
        "نو",
        "دس",
        "گیارہ",
        "بارہ",
        "تیرہ",
        "چودہ",
        "پندرہ",
        "سولہ",
        "سترہ",
        "اٹھارہ",
        "انیس",
        "بیس",
        "اکیس",
        "بائیس",
        "تئیس",
        "تیئیس",
        "چوبیس",
        "پچیس",
        "چھبیس",
        "ستائیس",
        "اٹھائیس",
        "انتیس",
        "تیس",
        "اکتیس",
        "بتیس",
        "تینتیس",
        "چونتیس",
        "پینتیس",
        "چھتیس",
        "سینتیس",
        "اڑتیس",
        "انتالیس",
        "چالیس",
        "اکتالیس",
        "بیالیس",
        "تینتالیس",
        "چوالیس",
        "پینتالیس",
        "چھیالیس",
        "سینتالیس",
        "اڑتالیس",
        "انچاس",
        "پچاس",
        "اکیاون",
        "باون",
        "ترپن",
        "چون",
        "پچپن",
        "چھپن",
        "ستاون",
        "اٹھاون",
        "انسٹھ",
    ]);

    let ord_sfx = "(?:واں|ویں|لا|لی|لے|را|ری|رے|تھا|تھی|تھے|ٹھا|ٹھی|ٹھے)";
    let day_part = format!("(?:[0-9]{{1,2}}(?:{ord_sfx})?|{day_words_alt})");

    let mod_next = ur_alt(&[
        "اگلے",
        "اگلا",
        "اگلی",
        "آنے~والے",
        "آنے~والا",
        "آنے~والی",
        "آئندہ",
    ]);
    let mod_last = ur_alt(&[
        "پچھلے",
        "پچھلا",
        "پچھلی",
        "گزشتہ",
        "گذشتہ",
        "سابقہ",
        "بیتے ہوئے",
        "بیتا ہوا",
        "بیتی ہوئی",
        "گزرے ہوئے",
        "گزرا ہوا",
        "گزری ہوئی",
        "گذرے ہوئے",
        "گذرا ہوا",
        "گذری ہوئی",
        "گئے ہوئے",
        "گیا ہوا",
        "گئی ہوئی",
        "بیتے",
        "بیتا",
        "بیتی",
        "گزرے",
        "گزرا",
        "گزری",
        "گذرے",
        "گذرا",
        "گذری",
        "گئے",
        "گیا",
        "گئی",
    ]);
    let mod_this = ur_alt(&["اس", "اسی", "موجودہ", "جاری", "رواں"]);

    let mer_all_alt = ur_alt(&[
        "قبل از دوپہر",
        "بعد از دوپہر",
        "سہ~پہر",
        "صبح",
        "سویرے",
        "فجر",
        "تڑکے",
        "دوپہر",
        "عصر",
        "شام",
        "مغرب",
        "رات",
        "شب",
        "عشاء",
        "ق\\.ظ\\.?",
        "ق۔ظ۔?",
        "ب\\.ظ\\.?",
        "ب۔ظ۔?",
    ]);

    let hour_expr = format!("(?:[0-9]{{1,2}}|{hour_words_alt})");
    let min_expr = format!("(?:[0-9]{{1,2}}|{min_words_alt})");
    let frac_expr = format!(
        "(?:(?P<fk1>{})|(?P<fk2>{})\\s*(?P<fh2>{hour_expr})|(?P<fk3>{})(?:\\s+(?P<fh3>{hour_expr}))?)",
        ur_alt(&["ڈیڑھ", "ڈیرھ", "ڈھائی", "ڈھائ", "اڑھائی", "اڑھائ"]),
        ur_w("ساڑھے"),
        ur_alt(&["سوا", "پونے", "پون"]),
    );

    let baje_w = ur_w("بجے");
    let bajkar_w = format!("(?:{}|{}|{})", ur_w("بج کر"), ur_w("بجکر"), baje_w);
    let bajne_mein_w = ur_w("بجنے میں");
    let min_w = ur_w("منٹ");
    let theek_opt = format!("(?:{}\\s+)?", ur_w("ٹھیک"));
    let ke_opt = format!("(?:{}\\s+)?", ur_alt(&["کے", "کی", "کا", "کو"]));
    let am_pm_re = format!(
        "(?:[aA]\\.?\\s*[mM]\\.?|[pP]\\.?\\s*[mM]\\.?|{}[.۔\\s]*{}[.۔]?|{}[.۔\\s]*{}[.۔]?)",
        ur_w("اے"),
        ur_w("ایم"),
        ur_w("پی"),
        ur_w("ایم"),
    );

    let glue_words = ur_alt(&[
        "کو",
        "کے",
        "کی",
        "کا",
        "میں",
        "پر",
        "بوقت",
        "بروز",
        "بتاریخ",
        "تاریخ",
        "روز",
        "دن",
        "وقت",
        "ٹھیک",
    ]);
    let glue =
        format!("[\\s,\u{060C}]+(?:{glue_words}(?:[\\s,\u{060C}]+{glue_words})*[\\s,\u{060C}]+)?");

    let era_opt = format!("(?:\\s*(?:ء|{}))?", ur_w("عیسوی"));
    let year_intro = format!("(?:{}\\s+)?", ur_alt(&["سنہ", "سن", "سال"]));

    Language::new(
        "ur",
        &glue,
        vec![
            Pattern::with_builder(
                "ur_numericDate",
                "(?P<guard0>)(?:(?P<iy>[0-9]{4})[-/.\u{060D}](?P<im>[0-9]{1,2})[-/.\u{060D}](?P<id>[0-9]{1,2})|(?P<sd>[0-9]{1,2})/(?P<sm>[0-9]{1,2})/(?P<sy>[0-9]{2,4})|(?P<dd>[0-9]{1,2})-(?P<dm>[0-9]{1,2})-(?P<dy>[0-9]{2,4})|(?P<pd>[0-9]{1,2})\\.(?P<pm>[0-9]{1,2})\\.(?P<py>[0-9]{2,4})|(?P<ad>[0-9]{1,2})\u{060D}(?P<am>[0-9]{1,2})\u{060D}(?P<ay>[0-9]{2,4})|(?P<yd>[0-9]{1,2})/(?P<ym>0[1-9]|1[0-2])|(?P<ad2>[0-9]{1,2})\u{060D}(?P<am2>[0-9]{1,2}))(?:\\s*ء)?(?P<guard1>)",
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
                    if let Some(yd) = c.name("yd") {
                        return Some(vec![
                            Component::Month(crate::number(c.name("ym")?.as_str())?),
                            Component::Day(crate::number(yd.as_str())?),
                        ]);
                    }
                    if let Some(ad2) = c.name("ad2") {
                        return Some(vec![
                            Component::Month(crate::number(c.name("am2")?.as_str())?),
                            Component::Day(crate::number(ad2.as_str())?),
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
                "ur_nthWeekday",
                &format!(
                    "(?P<guard0>)(?:(?:{}\\s+)?(?P<mo1>{month_alt})(?:\\s+{})?\\s*{}\\s*(?P<ord1>(?:[1-5](?:{ord_sfx})|{ord_1_5_last}))\\s+(?P<wd1>{wd_all_alt})|(?P<ord2>(?:[1-5](?:{ord_sfx})|{ord_1_5_last}))\\s+(?P<wd2>{wd_all_alt})\\s+(?:{}\\s+)?(?P<mo2>{month_alt})(?:\\s+{})?)(?P<guard1>)",
                    ur_w("ماہ"),
                    ur_alt(&["کے مہینے", "کا مہینہ", "مہینے", "ماہ"]),
                    ur_alt(&["کا", "کے", "کی", "میں"]),
                    ur_w("ماہ"),
                    ur_alt(&["کا", "کے", "کی"]),
                ),
                NUM_UR_GUARDS,
                |c, _| {
                    let (ord_s, wd_s, mo_s) = if let Some(mo1) = c.name("mo1") {
                        (
                            c.name("ord1")?.as_str(),
                            c.name("wd1")?.as_str(),
                            mo1.as_str(),
                        )
                    } else {
                        (
                            c.name("ord2")?.as_str(),
                            c.name("wd2")?.as_str(),
                            c.name("mo2")?.as_str(),
                        )
                    };
                    let norm_ord = normalize_ur(ord_s);
                    let ord = if matches!(norm_ord.as_str(), "اخری" | "اخیر") {
                        -1
                    } else {
                        parse_ur_num(ord_s)?
                    };
                    let wd = lookup_weekday(wd_s)?;
                    let mo = lookup_month(mo_s)?;
                    Some(vec![Component::Nth(ord, wd, mo)])
                },
            ),
            Pattern::with_builder(
                "ur_dayMonth",
                &format!(
                    "(?P<guard0>)(?:{}\\s+)?(?P<d>{day_part})(?:\\s+(?:{}\\s+)?|[-/])(?P<m>{month_alt})(?P<guard1>)(?:(?:[،,\\s]+{year_intro}|[-/])(?P<y>(?:1[0-9]|2[01])[0-9]{{2}}){era_opt}(?P<guard2>))?",
                    ur_alt(&["بتاریخ", "تاریخ"]),
                    ur_w("ماہ"),
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, YEAR_GUARD1),
                ],
                |c, _| {
                    let d = parse_ur_num(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return None;
                    }
                    let m = lookup_month(c.name("m")?.as_str())?;
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y") {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "ur_monthDay",
                &format!(
                    "(?P<guard0>)(?:{}\\s+)?(?P<m>{month_alt})(?:\\s+{})?\\s+(?P<d>(?:[0-9]{{1,2}}(?:{ord_sfx})?|{day_words_alt}))(?:\\s*{})?(?P<guard1>)(?:[،,\\s]+{year_intro}(?P<y>(?:1[0-9]|2[01])[0-9]{{2}}){era_opt}(?P<guard2>))?",
                    ur_w("ماہ"),
                    ur_alt(&["کے مہینے کی", "مہینے کی", "کی"]),
                    ur_w("تاریخ"),
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, MONTH_DAY_GUARD1),
                    ("guard2", false, YEAR_GUARD1),
                ],
                |c, _| {
                    let m = lookup_month(c.name("m")?.as_str())?;
                    let d = parse_ur_num(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return None;
                    }
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y") {
                        out.push(Component::Year(crate::number(ym.as_str())?));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "ur_monthYear",
                &format!(
                    "(?P<guard0>)(?:(?:{}\\s+)?(?P<m1>{month_alt})[،,\\s]+{year_intro}(?P<y1>(?:1[0-9]|2[01])[0-9]{{2}}){era_opt}|(?P<y2>(?:1[0-9]|2[01])[0-9]{{2}}){era_opt}\\s+{}\\s+(?:{}\\s+)?(?P<m2>{month_alt}))(?P<guard1>)",
                    ur_w("ماہ"),
                    ur_alt(&["کا", "کے"]),
                    ur_w("ماہ"),
                ),
                &[("guard0", true, WORD_CHAR), ("guard1", false, YEAR_GUARD1)],
                |c, _| {
                    let (ms, ys) = if let Some(m1) = c.name("m1") {
                        (m1.as_str(), c.name("y1")?.as_str())
                    } else {
                        (c.name("m2")?.as_str(), c.name("y2")?.as_str())
                    };
                    Some(vec![
                        Component::Month(lookup_month(ms)?),
                        Component::Year(crate::number(ys)?),
                    ])
                },
            ),
            Pattern::with_builder(
                "ur_namedYear",
                &format!(
                    "(?P<guard0>)(?:{}\\s+(?P<y1>[0-9]{{4}}){era_opt}|(?P<y2>(?:1[0-9]|2[01])[0-9]{{2}})\\s*(?:ء|{}))(?P<guard1>)",
                    ur_alt(&["سال", "سنہ", "سن", "برس"]),
                    ur_w("عیسوی"),
                ),
                &[("guard0", true, WORD_CHAR), ("guard1", false, YEAR_GUARD1)],
                |c, _| {
                    let ys = c.name("y1").or_else(|| c.name("y2"))?.as_str();
                    Some(vec![Component::Year(crate::number(ys)?)])
                },
            ),
            Pattern::with_builder(
                "ur_within",
                &format!(
                    "(?P<guard0>)(?:(?P<next>{})\\s+(?P<n1>[0-9]+|{num_any_alt})\\s*(?P<u1>{})(?:\\s+(?:{}))?|(?P<n2>[0-9]+|{num_any_alt})\\s*(?P<u2>{})\\s+(?:{}))(?P<guard1>)",
                    ur_alt(&["اگلے", "آنے~والے", "آئندہ"]),
                    ur_alt(&[
                        "دنوں",
                        "دن",
                        "روز",
                        "ہفتوں",
                        "ہفتے",
                        "ہفتہ",
                        "ھفتوں",
                        "ھفتے",
                        "ھفتہ"
                    ]),
                    ur_alt(&["کے اندر اندر", "کے اندر", "کے دوران", "اندر", "میں"]),
                    ur_alt(&[
                        "دنوں",
                        "دن",
                        "روز",
                        "ہفتوں",
                        "ہفتے",
                        "ہفتہ",
                        "ھفتوں",
                        "ھفتے",
                        "ھفتہ"
                    ]),
                    ur_alt(&["کے اندر اندر", "کے اندر", "کے دوران", "اندر"]),
                ),
                NUM_UR_GUARDS,
                |c, _| {
                    let (n_s, u_s) = if let Some(n1) = c.name("n1") {
                        (n1.as_str(), c.name("u1")?.as_str())
                    } else {
                        (c.name("n2")?.as_str(), c.name("u2")?.as_str())
                    };
                    let n = parse_ur_num(n_s)?;
                    let u_norm = normalize_ur(u_s);
                    let days = if matches!(u_norm.as_str(), "دن" | "دنوں" | "روز") {
                        n
                    } else {
                        n.checked_mul(7)?
                    };
                    Some(vec![Component::Within(days)])
                },
            ),
            Pattern::with_builder(
                "ur_offset",
                &format!(
                    "(?P<guard0>)(?:{}\\s+)?(?P<n>[0-9]+|{num_any_alt})\\s*(?P<u>{})\\s*(?:(?P<fut>{})|(?P<past>{}))(?P<guard1>)",
                    ur_alt(&["اب سے", "آج سے"]),
                    ur_alt(&[
                        "دنوں",
                        "دن",
                        "روز",
                        "ہفتوں",
                        "ہفتے",
                        "ہفتہ",
                        "ھفتوں",
                        "ھفتے",
                        "ھفتہ",
                        "مہینوں",
                        "مہینے",
                        "مہینہ",
                        "ماہ",
                        "سالوں",
                        "سال",
                        "برسوں",
                        "برس",
                    ]),
                    ur_alt(&["کے بعد", "بعد", "میں"]),
                    ur_alt(&["سے پہلے", "کے پہلے", "پہلے", "قبل", "پیشتر"]),
                ),
                NUM_UR_GUARDS,
                |c, _| {
                    let raw = parse_ur_num(c.name("n")?.as_str())?;
                    let val = if c.name("past").is_some() {
                        raw.checked_neg()?
                    } else {
                        raw
                    };
                    Some(vec![parse_offset_unit(c.name("u")?.as_str(), val)?])
                },
            ),
            Pattern::with_builder(
                "ur_doubleAnchor",
                &format!(
                    "(?P<guard0>)(?:(?P<next>{})|(?P<prev>{}))\\s+(?P<u>{})(?P<guard1>)",
                    ur_alt(&["اس سے اگلے", "اس سے اگلا", "اس سے اگلی", "اگلے سے اگلے"]),
                    ur_alt(&["اس سے پچھلے", "اس سے پچھلا", "اس سے پچھلی", "پچھلے سے پچھلے"]),
                    ur_alt(&[
                        "ہفتے",
                        "ہفتہ",
                        "ھفتے",
                        "ھفتہ",
                        "مہینے",
                        "مہینہ",
                        "ماہ",
                        "سال",
                        "برس"
                    ]),
                ),
                LETTER_GUARDS,
                |c, _| {
                    let off = if c.name("prev").is_some() { -2 } else { 2 };
                    let u = normalize_ur(c.name("u")?.as_str());
                    Some(vec![match u.as_str() {
                        "ہفتہ" | "ہفتے" | "ھفتہ" | "ھفتے" => {
                            Component::Week(off, true)
                        }
                        "مہینہ" | "مہینے" | "ماہ" => Component::MonthOffset(off),
                        _ => Component::YearOffset(off),
                    }])
                },
            ),
            Pattern::with_builder(
                "ur_weekend",
                &format!(
                    "(?P<guard0>)(?:(?:(?P<past>{mod_last})|(?P<next>{mod_next}|{mod_this}))\\s+)?(?:{}|{})(?P<guard1>)",
                    ur_alt(&[
                        "ہفتے کے آخر",
                        "ہفتہ کے آخر",
                        "ہفتے کا اختتام",
                        "ہفتہ کا اختتام",
                        "اختتام ہفتہ",
                    ]),
                    ur_alt(&["ویک اینڈ", "ویک انڈ", "ویکینڈ"]),
                ),
                LETTER_GUARDS,
                |c, _| {
                    if c.name("past").is_some() {
                        Some(vec![Component::Week(-1, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "ur_anchor",
                &format!(
                    "(?P<guard0>)(?:(?P<m1>{mod_next}|{mod_last}|{mod_this})\\s+(?P<u1>{})|(?P<u2>{})\\s+(?P<m2>{}))(?P<guard1>)",
                    ur_alt(&[
                        "ہفتے",
                        "ہفتہ",
                        "ھفتے",
                        "ھفتہ",
                        "مہینے",
                        "مہینہ",
                        "ماہ",
                        "سال",
                        "برس"
                    ]),
                    ur_alt(&["ماہ", "مہینہ", "ہفتہ", "سال"]),
                    ur_alt(&[
                        "رواں",
                        "حال",
                        "حالیہ",
                        "موجودہ",
                        "جاری",
                        "آئندہ",
                        "مقبل",
                        "گزشتہ",
                        "گذشتہ",
                        "سابقہ"
                    ]),
                ),
                LETTER_GUARDS,
                |c, _| {
                    let (u_s, m_s) = if let Some(u1) = c.name("u1") {
                        (u1.as_str(), c.name("m1")?.as_str())
                    } else {
                        (c.name("u2")?.as_str(), c.name("m2")?.as_str())
                    };
                    let off = parse_anchor_mod(m_s)?;
                    let u = normalize_ur(u_s);
                    Some(vec![match u.as_str() {
                        "ہفتہ" | "ہفتے" | "ھفتہ" | "ھفتے" => {
                            Component::Week(off, true)
                        }
                        "مہینہ" | "مہینے" | "ماہ" => Component::MonthOffset(off),
                        _ => Component::YearOffset(off),
                    }])
                },
            ),
            Pattern::with_builder(
                "ur_nextLastWeekday",
                &format!(
                    "(?P<guard0>)(?P<m>{mod_next}|{mod_last}|{mod_this})\\s+(?P<wd>{wd_non_hafta_alt})(?P<guard1>)",
                ),
                LETTER_GUARDS,
                |c, _| {
                    let wd = lookup_weekday(c.name("wd")?.as_str())?;
                    let off = parse_anchor_mod(c.name("m")?.as_str())?;
                    if off == 0 {
                        Some(vec![Component::Weekday(wd)])
                    } else {
                        Some(vec![Component::Week(off, false), Component::Weekday(wd)])
                    }
                },
            ),
            Pattern::with_builder(
                "ur_partOfDay",
                &format!(
                    "(?P<guard0>)(?:(?P<fixed>{})|(?P<defer>{})(?P<guard2>))(?P<guard1>)",
                    ur_alt(&[
                        "گزشتہ رات",
                        "گذشتہ رات",
                        "پچھلی رات",
                        "گزری رات",
                        "گذری رات",
                        "بیتی رات",
                        "گزشتہ شب",
                        "گذشتہ شب",
                        "پچھلی شب",
                        "گزشتہ شام",
                        "گذشتہ شام",
                        "پچھلی شام",
                        "گزشتہ صبح",
                        "گذشتہ صبح",
                        "پچھلی صبح",
                        "گزشتہ دوپہر",
                        "گذشتہ دوپہر",
                        "پچھلی دوپہر",
                        "آنے~والی صبح",
                        "آنے~والی شام",
                        "آنے~والی رات",
                        "آج کی رات",
                        "آج کی شام",
                        "آج کی صبح",
                        "آج کی دوپہر",
                        "کل کی صبح",
                        "کل کی شام",
                        "کل کی رات",
                        "کل کی دوپہر",
                    ]),
                    ur_alt(&[
                        "آج صبح",
                        "آج سویرے",
                        "آج تڑکے",
                        "آج فجر",
                        "آج دوپہر",
                        "آج سہ~پہر",
                        "آج شام",
                        "آج رات",
                        "آج شب",
                        "کل صبح",
                        "کل سویرے",
                        "کل دوپہر",
                        "کل سہ~پہر",
                        "کل شام",
                        "کل رات",
                        "کل شب",
                        "پرسوں صبح",
                        "پرسوں دوپہر",
                        "پرسوں شام",
                        "پرسوں رات",
                        "ترسوں صبح",
                        "ترسوں شام",
                        "ترسوں رات",
                    ]),
                ),
                &[
                    ("guard0", true, UR_LETTER),
                    ("guard1", false, UR_LETTER),
                    ("guard2", false, POD_DEFER_GUARD),
                ],
                |c, _| {
                    let clean = normalize_ur(c.name("fixed").or_else(|| c.name("defer"))?.as_str());
                    let day = if clean.starts_with("گزشتہ")
                        || clean.starts_with("گذشتہ")
                        || clean.starts_with("پچھلی")
                        || clean.starts_with("گزری")
                        || clean.starts_with("گذری")
                        || clean.starts_with("بیتی")
                    {
                        -1
                    } else if clean.starts_with("ترسوں") {
                        3
                    } else if clean.starts_with("پرسوں") {
                        2
                    } else if clean.starts_with("کل") || clean.starts_with("انے") {
                        1
                    } else {
                        0
                    };
                    let pm = !(clean.contains("صبح")
                        || clean.contains("سویرے")
                        || clean.contains("تڑکے")
                        || clean.contains("فجر"));
                    Some(vec![Component::RelativeDay(day), Component::Meridiem(pm)])
                },
            ),
            Pattern::with_builder(
                "ur_relativeDayPhrase",
                &format!(
                    "(?P<guard0>)(?:(?P<past>{})\\s+(?P<pd>{})|(?P<fut>{})\\s+(?P<fd>{})|(?P<fixed>{}))(?P<guard1>)",
                    ur_alt(&[
                        "گزرا ہوا",
                        "گزرے ہوئے",
                        "گزرے",
                        "گزرا",
                        "گذرا ہوا",
                        "گذرے ہوئے",
                        "گذرے",
                        "گذرا",
                        "گزشتہ",
                        "گذشتہ",
                        "پچھلا",
                        "پچھلے",
                        "بیتا ہوا",
                        "بیتے ہوئے",
                        "بیتا",
                        "بیتے",
                        "گیا ہوا",
                        "گئے ہوئے",
                        "گیا",
                        "گئے",
                    ]),
                    ur_alt(&["کل", "پرسوں", "پرسون", "ترسوں", "ترسون", "نرسوں", "نرسون"]),
                    ur_alt(&["آنے~والا", "آنے~والے", "اگلا", "اگلے", "آئندہ"]),
                    ur_alt(&["کل", "پرسوں", "پرسون", "ترسوں", "ترسون", "نرسوں", "نرسون"]),
                    ur_alt(&[
                        "آج کا دن",
                        "آج کے دن",
                        "آج کے روز",
                        "گزشتہ روز",
                        "گذشتہ روز"
                    ]),
                ),
                LETTER_GUARDS,
                |c, _| {
                    if let Some(fixed) = c.name("fixed") {
                        let norm = normalize_ur(fixed.as_str());
                        let off = if norm.starts_with("گز") || norm.starts_with("گذ") {
                            -1
                        } else {
                            0
                        };
                        return Some(vec![Component::RelativeDay(off)]);
                    }
                    let (sign, day_s) = if let Some(pd) = c.name("pd") {
                        (-1, pd.as_str())
                    } else {
                        (1, c.name("fd")?.as_str())
                    };
                    let base = match normalize_ur(day_s).as_str() {
                        "کل" => 1,
                        "پرسوں" | "پرسون" => 2,
                        "ترسوں" | "ترسون" => 3,
                        "نرسوں" | "نرسون" => 4,
                        _ => return None,
                    };
                    Some(vec![Component::RelativeDay(sign * base)])
                },
            ),
            Pattern::new(
                "ur_relativeDay",
                "(?P<guard0>)(?:پرسوں|ترسوں|نرسوں|امروز|دیروز|فردا|آج|کل(?P<guard2>))(?P<guard1>)",
                &[
                    ("guard0", true, UR_LETTER),
                    ("guard1", false, UR_LETTER),
                    ("guard2", false, KUL_BLOCK),
                ],
                &[
                    ("آج", &[Component::RelativeDay(0)]),
                    ("امروز", &[Component::RelativeDay(0)]),
                    ("کل", &[Component::RelativeDay(1)]),
                    ("فردا", &[Component::RelativeDay(1)]),
                    ("دیروز", &[Component::RelativeDay(-1)]),
                    ("پرسوں", &[Component::RelativeDay(2)]),
                    ("ترسوں", &[Component::RelativeDay(3)]),
                    ("نرسوں", &[Component::RelativeDay(4)]),
                ],
            ),
            Pattern::with_builder(
                "ur_relativeDayVar",
                &format!(
                    "(?P<guard0>)(?:(?P<w>{})|(?P<kul>{})(?P<guard2>))(?P<guard1>)",
                    ur_alt(&[
                        "پرسوں",
                        "پرسون",
                        "ترسوں",
                        "ترسون",
                        "نرسوں",
                        "نرسون",
                        "امروز",
                        "دیروز",
                        "فردا",
                        "آج"
                    ]),
                    ur_w("کل"),
                ),
                &[
                    ("guard0", true, UR_LETTER),
                    ("guard1", false, UR_LETTER),
                    ("guard2", false, KUL_BLOCK),
                ],
                |c, _| {
                    let raw = c.name("w").or_else(|| c.name("kul"))?.as_str();
                    let norm = normalize_ur(raw);
                    if norm == "کل" && raw.contains('\u{064F}') {
                        return None;
                    }
                    let off = match norm.as_str() {
                        "اج" | "امروز" => 0,
                        "کل" | "فردا" => 1,
                        "دیروز" => -1,
                        "پرسوں" | "پرسون" => 2,
                        "ترسوں" | "ترسون" => 3,
                        "نرسوں" | "نرسون" => 4,
                        _ => return None,
                    };
                    Some(vec![Component::RelativeDay(off)])
                },
            ),
            Pattern::new(
                "ur_weekday",
                "(?P<guard0>)(?:جمعہ المبارک|جمعۃ المبارک|جمعرات|جمعہ رات|جمعه رات|سوموار|سوم وار|دوشنبہ|منگلوار|منگل وار|بدھوار|بدھ وار|جمعہ|جمعے|جمعه|(?:ہفتہ|ہفتے|ہفته|ھفتہ|ھفتے)(?P<guard2>)|سنیچر|شنیچر|منگل|اتوار|یکشنبہ|پیر|بدھ|بدہ)(?P<guard1>)",
                &[
                    ("guard0", true, UR_LETTER),
                    ("guard1", false, UR_LETTER),
                    ("guard2", false, HAFTA_BLOCK),
                ],
                WEEKDAYS,
            ),
            Pattern::with_builder(
                "ur_weekdayVar",
                &format!(
                    "(?P<guard0>)(?:(?P<wd>{})|(?P<hafta>{})(?P<guard2>))(?P<guard1>)",
                    wd_non_hafta_alt,
                    ur_alt(&["ہفتہ", "ہفتے", "ھفتہ", "ھفتے"]),
                ),
                &[
                    ("guard0", true, UR_LETTER),
                    ("guard1", false, UR_LETTER),
                    ("guard2", false, HAFTA_BLOCK),
                ],
                |c, _| {
                    let raw = c.name("wd").or_else(|| c.name("hafta"))?.as_str();
                    Some(vec![Component::Weekday(lookup_weekday(raw)?)])
                },
            ),
            Pattern::new(
                "ur_month",
                "(?P<guard0>)(?:جنوری|فروری|فبروری|مارچ|اپریل|اپرل|مئی|مئ|جون|جولائی|جولائ|اگست|ستمبر|سپتمبر|اکتوبر|نومبر|دسمبر)(?P<guard1>)",
                LETTER_GUARDS,
                MONTHS,
            ),
            Pattern::with_builder(
                "ur_monthVar",
                &format!("(?P<guard0>)(?P<m>{month_alt})(?P<guard1>)"),
                LETTER_GUARDS,
                |c, _| Some(vec![Component::Month(lookup_month(c.name("m")?.as_str())?)]),
            ),
            Pattern::with_builder(
                "ur_day",
                &format!(
                    "(?P<guard0>)(?:{}\\s+(?P<d1>{day_part})|(?P<d2>[0-9]{{1,2}}{ord_sfx}|{day_words_alt})\\s*{tariq}|(?P<d3>[0-9]{{1,2}})\\s*{tariq}|(?P<d4>[0-9]{{1,2}}{ord_sfx})(?P<guard2>)|(?P<yakum>{}))(?P<guard1>)",
                    ur_alt(&["بتاریخ", "تاریخ"]),
                    ur_w("یکم"),
                    tariq = ur_w("تاریخ"),
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, DAY_ORD_GUARD2),
                ],
                |c, _| {
                    if c.name("yakum").is_some() {
                        return Some(vec![Component::Day(1)]);
                    }
                    let raw = c
                        .name("d1")
                        .or_else(|| c.name("d2"))
                        .or_else(|| c.name("d3"))
                        .or_else(|| c.name("d4"))?
                        .as_str();
                    let d = parse_ur_num(raw)?;
                    (1..=31).contains(&d).then_some(vec![Component::Day(d)])
                },
            ),
            Pattern::with_builder(
                "ur_meridiemTime",
                &format!(
                    "(?P<guard0>)(?P<mer>{mer_all_alt})\\s*{ke_opt}{theek_opt}(?:(?P<frac>{frac_expr})(?:\\s*{baje_w})?(?P<guard2>)|(?P<hm>{hour_expr})\\s*(?P<op>{bajkar_w}|{bajne_mein_w})\\s*(?P<mm>{min_expr})\\s*{min_w}|(?P<hc>[0-9]{{1,2}}):(?P<mc>[0-9]{{2}})(?::(?P<sc>[0-9]{{2}}))?(?:\\s*{baje_w})?|(?P<hb>{hour_expr})\\s*{baje_w}|(?P<hbare>{hour_expr})(?P<guard3>))(?:\\s*(?P<ap_opt>{am_pm_re}))?(?P<guard1>)",
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    ("guard1", false, TIME_GUARD1),
                    ("guard2", false, MER_BARE_GUARD),
                    ("guard3", false, MER_BARE_GUARD),
                ],
                |c, _| {
                    let kind = classify_meridiem(c.name("mer")?.as_str())?;
                    let (h, m, has_unit_or_colon) = if c.name("frac").is_some() {
                        let (fh, fm) = parse_frac_core(c, "fk1", "fh2")
                            .or_else(|| parse_frac_core(c, "fk2", "fh2"))
                            .or_else(|| parse_frac_core(c, "fk3", "fh3"))?;
                        (fh, Some(fm), true)
                    } else if let Some(hm) = c.name("hm") {
                        let bh = parse_ur_num(hm.as_str())?;
                        let bm = parse_ur_num(c.name("mm")?.as_str())?;
                        if !(0..24).contains(&bh) || !(1..60).contains(&bm) {
                            return None;
                        }
                        let op = normalize_ur(c.name("op")?.as_str());
                        if op.starts_with("بجنے") {
                            let total = (bh * 60 - bm).rem_euclid(24 * 60);
                            (total / 60, Some(total % 60), true)
                        } else {
                            (bh, Some(bm), true)
                        }
                    } else if let Some(hc) = c.name("hc") {
                        let ch = crate::number(hc.as_str())?;
                        let cm = crate::number(c.name("mc")?.as_str())?;
                        if let Some(sc) = c.name("sc")
                            && !(0..60).contains(&crate::number(sc.as_str())?)
                        {
                            return None;
                        }
                        (ch, Some(cm), true)
                    } else if let Some(hb) = c.name("hb") {
                        (parse_ur_num(hb.as_str())?, None, true)
                    } else {
                        let h = parse_ur_num(c.name("hbare")?.as_str())?;
                        if !(1..=12).contains(&h) {
                            return None;
                        }
                        (h, None, false)
                    };
                    let mut pm = resolve_meridiem_pm(kind, h, has_unit_or_colon)?;
                    if let Some(ap_m) = c.name("ap_opt") {
                        if !(1..=12).contains(&h) {
                            return None;
                        }
                        let ap_s = ap_m.as_str();
                        let explicit_pm = ap_s.starts_with(['p', 'P']) || ap_s.contains('پ');
                        if explicit_pm != pm && !matches!(kind, UrMeridiem::Night) {
                            return None;
                        }
                        pm = explicit_pm;
                    }
                    Some(vec![Component::Time(h, m, Some(pm))])
                },
            ),
            Pattern::with_builder(
                "ur_timeMeridiem",
                &format!(
                    "(?P<guard0>){theek_opt}(?:(?P<frac>{frac_expr})\\s*{baje_w}|(?P<hm>{hour_expr})\\s*(?P<op>{bajkar_w}|{bajne_mein_w})\\s*(?P<mm>{min_expr})\\s*{min_w}|(?P<hc>[0-9]{{1,2}}):(?P<mc>[0-9]{{2}})(?::(?P<sc>[0-9]{{2}}))?(?:\\s*{baje_w})?|(?P<hb>{hour_expr})\\s*{baje_w})\\s*{ke_opt}(?P<mer>{mer_all_alt})(?P<guard1>)",
                ),
                TIME_GUARDS,
                |c, _| {
                    let kind = classify_meridiem(c.name("mer")?.as_str())?;
                    let (h, m) = if c.name("frac").is_some() {
                        let (fh, fm) = parse_frac_core(c, "fk1", "fh2")
                            .or_else(|| parse_frac_core(c, "fk2", "fh2"))
                            .or_else(|| parse_frac_core(c, "fk3", "fh3"))?;
                        (fh, Some(fm))
                    } else if let Some(hm) = c.name("hm") {
                        let bh = parse_ur_num(hm.as_str())?;
                        let bm = parse_ur_num(c.name("mm")?.as_str())?;
                        if !(0..24).contains(&bh) || !(1..60).contains(&bm) {
                            return None;
                        }
                        let op = normalize_ur(c.name("op")?.as_str());
                        if op.starts_with("بجنے") {
                            let total = (bh * 60 - bm).rem_euclid(24 * 60);
                            (total / 60, Some(total % 60))
                        } else {
                            (bh, Some(bm))
                        }
                    } else if let Some(hc) = c.name("hc") {
                        let ch = crate::number(hc.as_str())?;
                        let cm = crate::number(c.name("mc")?.as_str())?;
                        if let Some(sc) = c.name("sc")
                            && !(0..60).contains(&crate::number(sc.as_str())?)
                        {
                            return None;
                        }
                        (ch, Some(cm))
                    } else {
                        (parse_ur_num(c.name("hb")?.as_str())?, None)
                    };
                    let pm = resolve_meridiem_pm(kind, h, true)?;
                    Some(vec![Component::Time(h, m, Some(pm))])
                },
            ),
            Pattern::with_builder(
                "ur_timeAmPm",
                &format!(
                    "(?P<guard0>)(?P<h>[0-9]{{1,2}})(?::(?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?)?\\s*(?:(?P<am>[aA]\\.?\\s*[mM]\\.?|{}[.۔\\s]*{}[.۔]?)|(?P<pm>[pP]\\.?\\s*[mM]\\.?|{}[.۔\\s]*{}[.۔]?))(?P<guard1>)",
                    ur_w("اے"),
                    ur_w("ایم"),
                    ur_w("پی"),
                    ur_w("ایم"),
                ),
                &[("guard0", true, TIME_GUARD0), ("guard1", false, WORD_CHAR)],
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
                "ur_fracTime",
                &format!("(?P<guard0>){theek_opt}{frac_expr}\\s*{baje_w}(?P<guard1>)"),
                LETTER_GUARDS,
                |c, _| {
                    let (h, m) = parse_frac_core(c, "fk1", "fh2")
                        .or_else(|| parse_frac_core(c, "fk2", "fh2"))
                        .or_else(|| parse_frac_core(c, "fk3", "fh3"))?;
                    Some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::with_builder(
                "ur_bajkarOrToHourTime",
                &format!(
                    "(?P<guard0>){theek_opt}(?P<h>{hour_expr})\\s*(?P<op>{bajkar_w}|{bajne_mein_w})\\s*(?P<m>{min_expr})\\s*{min_w}(?P<guard1>)",
                ),
                TIME_GUARDS,
                |c, _| {
                    let h = parse_ur_num(c.name("h")?.as_str())?;
                    let m = parse_ur_num(c.name("m")?.as_str())?;
                    if !(0..24).contains(&h) || !(1..60).contains(&m) {
                        return None;
                    }
                    let op = normalize_ur(c.name("op")?.as_str());
                    if op.starts_with("بجنے") {
                        let total = (h * 60 - m).rem_euclid(24 * 60);
                        Some(vec![Component::Time(total / 60, Some(total % 60), None)])
                    } else {
                        Some(vec![Component::Time(h, Some(m), None)])
                    }
                },
            ),
            Pattern::with_builder(
                "ur_colonBaje",
                &format!(
                    "(?P<guard0>){theek_opt}(?P<h>[0-9]{{1,2}}):(?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?\\s*{baje_w}(?P<guard1>)",
                ),
                TIME_GUARDS,
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = crate::number(c.name("m")?.as_str())?;
                    if let Some(sm) = c.name("s")
                        && !(0..60).contains(&crate::number(sm.as_str())?)
                    {
                        return None;
                    }
                    Some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::with_builder(
                "ur_hmsTime",
                "(?P<guard0>)(?P<h>[0-9]{1,2}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})(?P<guard1>)",
                TIME_GUARDS,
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
            Pattern::with_builder(
                "ur_wordBaje",
                &format!("(?P<guard0>){theek_opt}(?P<h>{hour_words_alt})\\s*{baje_w}(?P<guard1>)"),
                LETTER_GUARDS,
                |c, _| {
                    Some(vec![Component::Time(
                        parse_ur_num(c.name("h")?.as_str())?,
                        None,
                        None,
                    )])
                },
            ),
            Pattern::with_builder(
                "ur_baje",
                &format!("(?P<guard0>){theek_opt}(?P<h>[0-9]{{1,2}})\\s*{baje_w}(?P<guard1>)"),
                &[("guard0", true, TIME_GUARD0), ("guard1", false, UR_LETTER)],
                |c, _| {
                    Some(vec![Component::Time(
                        crate::number(c.name("h")?.as_str())?,
                        None,
                        None,
                    )])
                },
            ),
            Pattern::with_builder(
                "ur_fixedTime",
                &format!(
                    "(?P<guard0>)(?:(?P<midnight>{})|(?P<noon>{}))(?P<guard1>)",
                    ur_alt(&["ٹھیک آدھی رات", "آدھی رات", "نصف شب", "نصف رات"]),
                    ur_alt(&["ٹھیک دوپہر", "نصف النہار", "نصف نہار", "دوپہر"]),
                ),
                LETTER_GUARDS,
                |c, _| {
                    let h = if c.name("midnight").is_some() { 0 } else { 12 };
                    Some(vec![Component::Time(h, Some(0), None)])
                },
            ),
            Pattern::new("ur_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
            Pattern::new(
                "ur_meridiem",
                "(?P<guard0>)(?:قبل از دوپہر|بعد از دوپہر|سہ پہر|صبح|سویرے|فجر|تڑکے|عصر|شام|مغرب|رات|شب|عشاء)(?P<guard1>)",
                LETTER_GUARDS,
                &[
                    ("صبح", &[Component::Meridiem(false)]),
                    ("سویرے", &[Component::Meridiem(false)]),
                    ("فجر", &[Component::Meridiem(false)]),
                    ("تڑکے", &[Component::Meridiem(false)]),
                    ("قبل از دوپہر", &[Component::Meridiem(false)]),
                    ("سہ پہر", &[Component::Meridiem(true)]),
                    ("عصر", &[Component::Meridiem(true)]),
                    ("شام", &[Component::Meridiem(true)]),
                    ("مغرب", &[Component::Meridiem(true)]),
                    ("بعد از دوپہر", &[Component::Meridiem(true)]),
                    ("رات", &[Component::Meridiem(true)]),
                    ("شب", &[Component::Meridiem(true)]),
                    ("عشاء", &[Component::Meridiem(true)]),
                ],
            ),
            Pattern::with_builder(
                "ur_meridiemVar",
                &format!(
                    "(?P<guard0>)(?P<mer>{})(?P<guard1>)",
                    ur_alt(&[
                        "قبل از دوپہر",
                        "بعد از دوپہر",
                        "سہ~پہر",
                        "صبح",
                        "سویرے",
                        "فجر",
                        "تڑکے",
                        "عصر",
                        "شام",
                        "مغرب",
                        "رات",
                        "شب",
                        "عشاء",
                    ]),
                ),
                LETTER_GUARDS,
                |c, _| {
                    let kind = classify_meridiem(c.name("mer")?.as_str())?;
                    Some(vec![Component::Meridiem(!matches!(kind, UrMeridiem::Am))])
                },
            ),
        ],
    )
}
