use super::invalid_date_sentinel;
use crate::{Capture, Captures, Component, Language, Pattern};

const VI_CHAR: &str = r"[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]";
const DATE_GUARD0: &str = r"[0-9./\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]";
const DATE_GUARD1: &str = r"(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|\.[0-9]|-[0-9])";
const TIME_GUARD0: &str = r"[0-9.:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]";
const TIME_GUARD1: &str = r"(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%]|\.[0-9])";
const CLOCK_GUARD1: &str = r"(?i)(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%]|\.[0-9]|\s+(?:[đd][oồ]ng\s+h[oồ]|k[eé]m)(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))";

const VI_GUARDS: &[(&str, bool, &str)] = &[("guard0", true, VI_CHAR), ("guard1", false, VI_CHAR)];
const DATE_GUARDS: &[(&str, bool, &str)] = &[
    ("guard0", true, DATE_GUARD0),
    ("guard1", false, DATE_GUARD1),
];

const WD_ALL: &str = r"th[uứ]\s*(?:hai|b[aảẩ]y|ba|t[uư]|b[oố]n|n[aă]m|s[aá]u|[2-7])|ch[uủú]a?\s+nh[aậ]t|th\.\s*[2-7]|t[2-7]|cn";

// Require accented "sáu" in month names so "tháng sau" ("next month") is not misread as June.
const MONTH_ALL: &str = r"(?:th[aá]ng\s+|thg\.?\s*)(?:1[0-2]|0?[1-9]|m[uư][oờ]i\s+hai|m[uư][oờ]i\s+m[oộ]t|m[uư][oờ]i|m[oộ]t|gi[eê]ng|hai|b[aảẩ]y|ba|t[uư]|b[oố]n|n[aă]m|sáu|t[aá]m|ch[ií]n|ch[aạ]p)";

macro_rules! num_units {
    () => {
        r"m[oộ]t|hai|b[aảẩ]y|ba|b[oố]n|t[uư]|n[aă]m|s[aá]u|t[aá]m|ch[ií]n"
    };
}
macro_rules! num_teen_tail {
    () => {
        r"m[oộ]t|hai|b[aảẩ]y|ba|b[oố]n|t[uư]|l[aă]m|n[aă]m|s[aá]u|t[aá]m|ch[ií]n"
    };
}
macro_rules! num_tens_tail {
    () => {
        r"m[oốộ]t|hai|b[aảẩ]y|ba|t[uư]|b[oố]n|l[aă]m|n[aă]m|s[aá]u|t[aá]m|ch[ií]n"
    };
}
// Omit bare "một"/"năm" and unaccented "sau" when "mươi" is omitted so "hai năm" ("2 years") and "năm sau" ("next year") never parse as 25 or 56.
macro_rules! num_short_tail {
    () => {
        r"m[oố]t|hai|b[aảẩ]y|ba|t[uư]|b[oố]n|l[aă]m|sáu|t[aá]m|ch[ií]n"
    };
}
macro_rules! tens_head {
    () => {
        r"hai|b[aảẩ]y|ba|b[oố]n|n[aă]m|s[aá]u|t[aá]m|ch[ií]n"
    };
}
macro_rules! tens_1_59 {
    () => {
        r"hai|ba|b[oố]n|n[aă]m"
    };
}

macro_rules! num_any {
    () => {
        concat!(
            r"(?:[0-9]+|(?:m[oộ]t\s+)?tr[aă]m|",
            "(?:",
            tens_head!(),
            r")\s+m[uư][oơ]i(?:\s+(?:",
            num_tens_tail!(),
            "))?|",
            "(?:",
            tens_head!(),
            r")\s+(?:",
            num_short_tail!(),
            ")|",
            r"m[uư][oờ]i(?:\s+(?:",
            num_teen_tail!(),
            "))?|",
            num_units!(),
            ")"
        )
    };
}

macro_rules! num_1_59 {
    () => {
        concat!(
            "(?:[0-9]+|",
            "(?:",
            tens_1_59!(),
            r")\s+m[uư][oơ]i(?:\s+(?:",
            num_tens_tail!(),
            "))?|",
            "(?:",
            tens_1_59!(),
            r")\s+(?:",
            num_short_tail!(),
            ")|",
            r"m[uư][oờ]i(?:\s+(?:",
            num_teen_tail!(),
            "))?|",
            r"(?:linh|l[eẻ])\s+(?:[1-9]|",
            num_units!(),
            ")|",
            num_units!(),
            ")"
        )
    };
}

// Minutes without explicit "phút": require digits, "linh/lẻ X", or >=10 compound words so "9 giờ năm sau" never reads "năm" as :05.
macro_rules! min_bare {
    () => {
        concat!(
            "(?:[0-5]?[0-9]|",
            "(?:",
            tens_1_59!(),
            r")\s+m[uư][oơ]i(?:\s+(?:",
            num_tens_tail!(),
            "))?|",
            "(?:",
            tens_1_59!(),
            r")\s+(?:",
            num_short_tail!(),
            ")|",
            r"m[uư][oờ]i(?:\s+(?:",
            num_teen_tail!(),
            "))?|",
            r"(?:linh|l[eẻ])\s+(?:[1-9]|",
            num_units!(),
            "))"
        )
    };
}

macro_rules! hour_0_23 {
    () => {
        concat!(
            "(?:[0-9]{1,2}|",
            r"hai\s+m[uư][oơ]i(?:\s+(?:m[oốộ]t|hai|ba))?|",
            r"hai\s+(?:m[oố]t|hai|ba)|",
            r"m[uư][oờ]i(?:\s+(?:",
            num_teen_tail!(),
            "))?|",
            "kh[oô]ng|",
            num_units!(),
            ")"
        )
    };
}

macro_rules! hour_1_12 {
    () => {
        concat!(
            "(?:1[0-2]|0?[1-9]|",
            r"m[uư][oờ]i(?:\s+(?:m[oộ]t|hai))?|",
            num_units!(),
            ")"
        )
    };
}

macro_rules! day_part {
    () => {
        concat!(
            "(?:[0-9]{1,2}|",
            r"ba\s+m[uư][oơ]i\s+m[oốộ]t|ba\s+m[uư][oơ]i|ba\s+m[oố]t|",
            r"hai\s+m[uư][oơ]i(?:\s+(?:",
            num_tens_tail!(),
            "))?|",
            r"hai\s+(?:",
            num_short_tail!(),
            ")|",
            r"m[uư][oờ]i(?:\s+(?:",
            num_teen_tail!(),
            "))?|",
            num_units!(),
            ")"
        )
    };
}

const BARE_PERIOD: &str = r"(?:bu[oổ]i\s+)?(?:s[aá]ng(?:\s+s[oớ]m)?|tr[uư]a|chi[eề]u|t[oố]i)|r[aạ]ng\s+s[aá]ng|gi[uữ]a\s+tr[uư]a|ch[ií]nh\s+tr[uư]a|(?:[dđ]êm|dem)\s+khuya|(?:ban\s+)?(?:[dđ]êm|dem)|khuya";
macro_rules! rel_tail {
    () => {
        r"h[oô]m\s+nay|h[oô]m\s+qua|h[oô]m\s+kia|h[oô]m\s+k(?:ì|i\u{0300})a|ng[aà]y\s+mai|ng[aà]y\s+kia|ng[aà]y\s+k(?:ì|i\u{0300})a|ng[aà]y\s+m[oố]t|nay|mai|qua|m[oố]t"
    };
}
const REL_TAIL: &str = rel_tail!();
const REL_DAY_PERIOD: &str = concat!(
    r"(?:(?:bu[oổ]i\s+|r[aạ]ng\s+)?(?:s[aá]ng|tr[uư]a|chi[eề]u|t[oố]i|(?:[dđ]êm|dem)|khuya)\s+(?:",
    rel_tail!(),
    "))"
);

const AP_PAT: &str = r"a\.?\s*m\.?|p\.?\s*m\.?";

const HALF_MEASURE_GUARD: &str = r"(?i)(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%]|\.[0-9]|\s+(?:tri[eệ]u|t[yỷ]|ng[aà]n|ngh[iì]n|tr[aă]m|ch[uụ]c|kg|km|cm|mm|m|l[ií]t|ml|ph[aầ]n\s+tr[aă]m|gi[oờ]|ph[uú]t|gi[aâ]y|tu[aầ]n|th[aá]ng|n[aă]m|c[aá]i|chi[eế]c|ng[uư][oờ]i|l[aầ]n|qu[aả]|tr[aá]i)(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))";

const MIN_TAIL_GUARD2: &str = r"(?i)(?:[0-9:/\-a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%]|\.[0-9]|\s+(?:ng[aà]y(?:\s+(?:n[uữ]a|sau|tr[uư][oớ]c|t[oớ]i|qua|v[uừ]a|r[oồ]i|[đd][oó])|\s*$)|n[aă]m(?:\s+(?:n[uữ]a|sau|tr[uư][oớ]c|t[oớ]i|ngo[aá]i|nay|kia|[0-9]{4})|\s*$)|(?:tu[aầ]n|th[aá]ng|gi[oờ]|l[aầ]n|ng[uư][oờ]i|tu[oổ]i|c[aá]i|chi[eế]c|km|kg)(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$)))";

const DAY_ONLY_GUARD1: &str = r"(?i)(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%€$]|[-/.][0-9]|\s+(?:(?:th[aá]ng|thg\.?)\s+[0-9]|(?:gi[oờ]|ph[uú]t|gi[aâ]y|ng[aà]y|tu[aầ]n|l[aầ]n|ng[uư][oờ]i|tu[oổ]i|c[aá]i|chi[eế]c|km|kg)(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$)))";

const MONTH_DAY_GUARD1: &str = r"(?i)(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%€$]|[-/.][0-9]|\s+(?:gi[oờ]|ph[uú]t|gi[aâ]y|tu[aầ]n|th[aá]ng|l[aầ]n|ng[uư][oờ]i|tu[oổ]i|c[aá]i|chi[eế]c|km|kg)(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))";

const BARE_HOUR_GUARD2: &str = r"(?i)(?:[0-9:/a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}%]|[-.][0-9]|\s*(?:gi[oờ]|h|g)(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$)|\s+(?:ng[aà]y|tu[aầ]n|th[aá]ng|n[aă]m|ph[uú]t|gi[aâ]y|l[aầ]n|ng[uư][oờ]i|tu[oổ]i|c[aá]i|chi[eế]c|km|kg)(?:[^0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|$))";

fn fold_vi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ('\u{0300}'..='\u{036F}').contains(&ch) {
            continue;
        }
        let mapped = match ch {
            'a' | 'A' | 'á' | 'Á' | 'à' | 'À' | 'ả' | 'Ả' | 'ã' | 'Ã' | 'ạ' | 'Ạ' | 'ă' | 'Ă'
            | 'ắ' | 'Ắ' | 'ằ' | 'Ằ' | 'ẳ' | 'Ẳ' | 'ẵ' | 'Ẵ' | 'ặ' | 'Ặ' | 'â' | 'Â' | 'ấ' | 'Ấ'
            | 'ầ' | 'Ầ' | 'ẩ' | 'Ẩ' | 'ẫ' | 'Ẫ' | 'ậ' | 'Ậ' => 'a',
            'e' | 'E' | 'é' | 'É' | 'è' | 'È' | 'ẻ' | 'Ẻ' | 'ẽ' | 'Ẽ' | 'ẹ' | 'Ẹ' | 'ê' | 'Ê'
            | 'ế' | 'Ế' | 'ề' | 'Ề' | 'ể' | 'Ể' | 'ễ' | 'Ễ' | 'ệ' | 'Ệ' => 'e',
            'i' | 'I' | 'í' | 'Í' | 'ì' | 'Ì' | 'ỉ' | 'Ỉ' | 'ĩ' | 'Ĩ' | 'ị' | 'Ị' => {
                'i'
            }
            'o' | 'O' | 'ó' | 'Ó' | 'ò' | 'Ò' | 'ỏ' | 'Ỏ' | 'õ' | 'Õ' | 'ọ' | 'Ọ' | 'ô' | 'Ô'
            | 'ố' | 'Ố' | 'ồ' | 'Ồ' | 'ổ' | 'Ổ' | 'ỗ' | 'Ỗ' | 'ộ' | 'Ộ' | 'ơ' | 'Ơ' | 'ớ' | 'Ớ'
            | 'ờ' | 'Ờ' | 'ở' | 'Ở' | 'ỡ' | 'Ỡ' | 'ợ' | 'Ợ' => 'o',
            'u' | 'U' | 'ú' | 'Ú' | 'ù' | 'Ù' | 'ủ' | 'Ủ' | 'ũ' | 'Ũ' | 'ụ' | 'Ụ' | 'ư' | 'Ư'
            | 'ứ' | 'Ứ' | 'ừ' | 'Ừ' | 'ử' | 'Ử' | 'ữ' | 'Ữ' | 'ự' | 'Ự' => 'u',
            'y' | 'Y' | 'ý' | 'Ý' | 'ỳ' | 'Ỳ' | 'ỷ' | 'Ỷ' | 'ỹ' | 'Ỹ' | 'ỵ' | 'Ỵ' => {
                'y'
            }
            'd' | 'D' | 'đ' | 'Đ' => 'd',
            _ => ch.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

fn vi_atom(w: &str) -> Option<i32> {
    Some(match w {
        "khong" => 0,
        "mot" | "nhat" => 1,
        "hai" | "nhi" => 2,
        "ba" => 3,
        "bon" | "tu" => 4,
        "nam" | "lam" => 5,
        "sau" => 6,
        "bay" => 7,
        "tam" => 8,
        "chin" => 9,
        "muoi" => 10,
        "tram" => 100,
        _ => return None,
    })
}

fn parse_vi_num(s: &str) -> Option<i32> {
    if let Some(n) = crate::number(s) {
        return Some(n);
    }
    let folded = fold_vi(s);
    let mut it = folded.split_whitespace();
    let w1 = it.next()?;
    let Some(w2) = it.next() else {
        return vi_atom(w1);
    };
    let Some(w3) = it.next() else {
        if w1 == "linh" || w1 == "le" {
            let v = crate::number(w2).or_else(|| vi_atom(w2))?;
            return (1..=9).contains(&v).then_some(v);
        }
        if w1 == "muoi" {
            let v = vi_atom(w2)?;
            return (1..=9).contains(&v).then_some(10 + v);
        }
        if w2 == "muoi" {
            let t = vi_atom(w1)?;
            return (2..=9).contains(&t).then_some(t * 10);
        }
        if w1 == "mot" && w2 == "tram" {
            return Some(100);
        }
        if w2 == "nam" {
            return None;
        }
        let t = vi_atom(w1)?;
        let u = vi_atom(w2)?;
        return ((2..=9).contains(&t) && (1..=9).contains(&u)).then_some(t * 10 + u);
    };
    if it.next().is_some() || w2 != "muoi" {
        return None;
    }
    let t = vi_atom(w1)?;
    let u = vi_atom(w3)?;
    ((2..=9).contains(&t) && (1..=9).contains(&u)).then_some(t * 10 + u)
}

fn parse_vi_weekday(s: &str) -> Option<i32> {
    let folded = fold_vi(s);
    let trimmed = folded.trim();
    if trimmed == "cn" || trimmed == "chu nhat" || trimmed == "chua nhat" {
        return Some(7);
    }
    let rest = trimmed
        .strip_prefix("thu")
        .or_else(|| trimmed.strip_prefix("th."))
        .or_else(|| trimmed.strip_prefix('t'))?
        .trim();
    let n = parse_vi_num(rest)?;
    (2..=7).contains(&n).then_some(n - 1)
}

fn parse_vi_month(s: &str) -> Option<i32> {
    let folded = fold_vi(s);
    let trimmed = folded.trim();
    let rest = trimmed
        .strip_prefix("thang")
        .or_else(|| trimmed.strip_prefix("thg"))
        .or_else(|| trimmed.strip_prefix('t'))?
        .trim_start_matches('.')
        .trim();
    if rest == "gieng" {
        return Some(1);
    }
    if rest == "chap" {
        return Some(12);
    }
    let m = parse_vi_num(rest)?;
    (1..=12).contains(&m).then_some(m)
}

fn parse_vi_ord(s: &str) -> Option<i32> {
    let folded = fold_vi(s);
    let norm: String = folded.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(match norm.as_str() {
        "dau tien" | "dau" | "thu nhat" | "thu mot" | "thu 1" => 1,
        "thu hai" | "thu nhi" | "thu 2" => 2,
        "thu ba" | "thu 3" => 3,
        "thu tu" | "thu bon" | "thu 4" => 4,
        "thu nam" | "thu 5" => 5,
        "cuoi cung" | "cuoi" => -1,
        _ => return None,
    })
}

fn parse_2_or_4_year(s: &str) -> Option<i32> {
    if s.len() != 2 && s.len() != 4 {
        return None;
    }
    let y = crate::number(s)?;
    if s.len() == 2 {
        Some(if y >= 70 { 1900 + y } else { 2000 + y })
    } else {
        (y >= 1).then_some(y)
    }
}

fn opt_num(m: Option<Capture<'_>>) -> Option<Option<i32>> {
    Some(match m {
        Some(v) => Some(crate::number(v.as_str())?),
        None => None,
    })
}

fn triple_group<'t>(
    c: &Captures<'t>,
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

fn parse_ap(s: &str) -> Option<bool> {
    let b = s.as_bytes().first()?.to_ascii_lowercase();
    match b {
        b'a' | b's' => Some(false),
        b'p' | b'c' => Some(true),
        _ => None,
    }
}

fn has_kia_grave(s: &str) -> bool {
    s.contains("kìa") || s.contains("ki\u{0300}a")
}

fn parse_vi_rel_tail(s: &str) -> Option<i32> {
    let lower = s.to_lowercase();
    let folded = fold_vi(&lower);
    let tokens: Vec<&str> = folded.split_whitespace().collect();
    Some(match tokens.as_slice() {
        ["nay"] | ["hom", "nay"] | ["bua", "nay"] => 0,
        ["mai"] | ["ngay", "mai"] => 1,
        ["mot"] | ["ngay", "mot"] => 2,
        ["qua"] | ["hom", "qua"] | ["bua", "qua"] | ["bua", "hom", "qua"] => -1,
        ["ngay", "hom", "nay"] => 0,
        ["ngay", "hom", "qua"] => -1,
        ["ngay", "hom", "kia"] => -2,
        ["ngay", "kia"] => {
            if has_kia_grave(&lower) {
                3
            } else {
                2
            }
        }
        ["hom", "kia"] | ["bua", "kia"] | ["bua", "hom", "kia"] => {
            if has_kia_grave(&lower) {
                -3
            } else {
                -2
            }
        }
        _ => return None,
    })
}

fn parse_vi_rel_period(s: &str) -> Option<(Option<i32>, &'static str)> {
    let lower = s.to_lowercase();
    let folded = fold_vi(&lower);
    let tod = if folded.contains("sang") {
        "sang"
    } else if folded.contains("trua") {
        "trua"
    } else if folded.contains("chieu") {
        "chieu"
    } else if folded.contains("toi") {
        "toi"
    } else if folded.contains("dem") {
        "dem"
    } else if folded.contains("khuya") {
        "khuya"
    } else {
        return None;
    };
    let tokens: Vec<&str> = folded.split_whitespace().collect();
    let orig_tokens: Vec<&str> = lower.split_whitespace().collect();
    let pos = tokens
        .iter()
        .position(|&t| matches!(t, "sang" | "trua" | "chieu" | "toi" | "dem" | "khuya"))?;
    let tail = &tokens[pos + 1..];
    let rel = if tail.is_empty() {
        None
    } else {
        let joined = tail.join(" ");
        // Preserve "kìa" distinction from the tail's original token for +3 / -3.
        let tail_has_grave = orig_tokens
            .get(pos + 1..)
            .and_then(|t| t.last())
            .is_some_and(|w| has_kia_grave(w));
        let rel_src = if tail_has_grave && tail.last() == Some(&"kia") {
            if tail.first() == Some(&"hom") {
                "hôm kìa"
            } else {
                "ngày kìa"
            }
        } else {
            joined.as_str()
        };
        Some(parse_vi_rel_tail(rel_src)?)
    };
    Some((rel, tod))
}

fn apply_vi_meridiem(h: i32, tod: &str) -> Option<(i32, Option<bool>)> {
    match tod {
        "sang" => (0..=12).contains(&h).then_some((h, Some(false))),
        "trua" => match h {
            10 | 11 => Some((h, Some(false))),
            1..=4 | 12..=16 => Some((h, Some(true))),
            _ => None,
        },
        "chieu" => match h {
            1..=7 | 12..=19 => Some((h, Some(true))),
            _ => None,
        },
        "toi" => match h {
            0 | 12 | 1..=4 => Some((h, Some(false))),
            5..=11 | 17..=23 => Some((h, Some(true))),
            _ => None,
        },
        "dem" | "khuya" => match h {
            0 | 12 | 1..=4 => Some((h, Some(false))),
            7..=11 | 19..=23 => Some((h, Some(true))),
            _ => None,
        },
        _ => None,
    }
}

fn to_24h(h: i32, pm: Option<bool>) -> i32 {
    match pm {
        Some(true) if h < 12 => h + 12,
        Some(false) if h == 12 => 0,
        _ => h,
    }
}

fn vi_offset_component(val: i32, unit: &str) -> Option<Component> {
    let folded = fold_vi(unit);
    let head = folded.split_whitespace().next()?;
    Some(match head {
        "ngay" | "hom" | "bua" => Component::RelativeDay(val),
        "tuan" => Component::Week(val, false),
        "thang" => Component::MonthOffset(val),
        "nam" => Component::YearOffset(val),
        _ => return None,
    })
}

fn wrap_rel(rel: Option<i32>, time: Component) -> Vec<Component> {
    match rel {
        Some(d) => vec![Component::RelativeDay(d), time],
        None => vec![time],
    }
}

pub fn language() -> Language {
    let glue = r"(?i)(?:[\s,@]+|\b(?:v[aà]o|l[uú]c|h[oồ]i|kho[aả]ng|t[aầ]m|c[uủ]a|t[aạ]i|ng[aà]y|trong|[đd][uú]ng|[oở])\b)+";

    Language::new(
        "vi",
        glue,
        vec![
            Pattern::with_builder(
                "vi_numericDate",
                r"(?P<guard0>)(?:(?P<iy>[0-9]{4})[-/.](?P<im>[0-9]{1,2})[-/.](?P<id>[0-9]{1,2})|(?P<sd>[0-9]{1,2})/(?P<sm>[0-9]{1,2})/(?P<sy>[0-9]{4}|[0-9]{2})|(?P<dd>[0-9]{1,2})-(?P<dm>[0-9]{1,2})-(?P<dy>[0-9]{4}|[0-9]{2})|(?P<pd>[0-9]{1,2})\.(?P<pm>[0-9]{1,2})\.(?P<py>[0-9]{4}|[0-9]{2})|(?P<yd>[0-9]{1,2})/(?P<ym>0[1-9]|1[0-2])|(?P<yd2>1[3-9]|2[0-9]|3[01])/(?P<ym2>[1-9]))(?P<guard1>)",
                DATE_GUARDS,
                |c, _| {
                    if let Some((ys, ms, ds)) = triple_group(c, "iy", "im", "id") {
                        let y = crate::number(ys)?;
                        return (y >= 1).then_some(vec![
                            Component::Year(y),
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
                    if let Some(yd2) = c.name("yd2") {
                        return Some(vec![
                            Component::Month(crate::number(c.name("ym2")?.as_str())?),
                            Component::Day(crate::number(yd2.as_str())?),
                        ]);
                    }
                    let (ds, ms, ys) = triple_group(c, "sd", "sm", "sy")
                        .or_else(|| triple_group(c, "dd", "dm", "dy"))
                        .or_else(|| triple_group(c, "pd", "pm", "py"))?;
                    Some(vec![
                        Component::Year(parse_2_or_4_year(ys)?),
                        Component::Month(crate::number(ms)?),
                        Component::Day(crate::number(ds)?),
                    ])
                },
            ),
            Pattern::with_builder(
                "vi_daySlashMonth",
                r"(?i)(?P<guard0>)(?:ng[aà]y|h[oô]m|m(?:[uù]ng|[oồ]ng))\s+(?P<d>[0-9]{1,2})/(?P<m>1[0-2]|0?[1-9])(?P<guard1>)",
                &[("guard0", true, VI_CHAR), ("guard1", false, DATE_GUARD1)],
                |c, _| {
                    Some(vec![
                        Component::Month(crate::number(c.name("m")?.as_str())?),
                        Component::Day(crate::number(c.name("d")?.as_str())?),
                    ])
                },
            ),
            Pattern::with_builder(
                "vi_nthWeekday",
                &format!(
                    r"(?i)(?P<guard0>)(?:ng[aà]y\s+)?(?P<wd>{WD_ALL})\s+(?:tu[aầ]n\s+)?(?P<ord>[đd][aầ]u\s+ti[eê]n|[đd][aầ]u|cu[oố]i\s+c[uù]ng|cu[oố]i|th[uứ]\s+(?:nh[aấ]t|m[oộ]t|nh[iì]|hai|ba|t[uư]|b[oố]n|n[aă]m|[1-5]))\s+(?:(?:c[uủ]a|trong)\s+)?(?P<mo>{MONTH_ALL})(?P<guard1>)"
                ),
                VI_GUARDS,
                |c, _| {
                    let wd = parse_vi_weekday(c.name("wd")?.as_str())?;
                    let ord = parse_vi_ord(c.name("ord")?.as_str())?;
                    let mo = parse_vi_month(c.name("mo")?.as_str())?;
                    Some(vec![Component::Nth(ord, wd, mo)])
                },
            ),
            Pattern::with_builder(
                "vi_dayMonth",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:ng[aà]y|h[oô]m)\s+)?(?:m(?:[uù]ng|[oồ]ng)\s+)?(?P<d>{})\s+(?P<m>{MONTH_ALL})(?P<guard1>)(?:(?:\s*,\s*|\s+)(?:n[aă]m\s+(?P<y1>[0-9]{{4}})|(?P<y2>(?:19|20|21)[0-9]{{2}}))(?P<guard2>))?",
                    day_part!()
                ),
                &[
                    ("guard0", true, VI_CHAR),
                    ("guard1", false, VI_CHAR),
                    ("guard2", false, VI_CHAR),
                ],
                |c, _| {
                    let d = parse_vi_num(c.name("d")?.as_str())?;
                    let m = parse_vi_month(c.name("m")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return Some(invalid_date_sentinel());
                    }
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y1").or_else(|| c.name("y2")) {
                        let y = crate::number(ym.as_str())?;
                        if y < 1 {
                            return None;
                        }
                        out.push(Component::Year(y));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "vi_monthDay",
                &format!(
                    r"(?i)(?P<guard0>)(?P<m>{MONTH_ALL})\s*,?\s*(?:ng[aà]y|m(?:[uù]ng|[oồ]ng))\s+(?P<d>{})(?P<guard1>)(?:(?:\s*,\s*|\s+)(?:n[aă]m\s+(?P<y1>[0-9]{{4}})|(?P<y2>(?:19|20|21)[0-9]{{2}}))(?P<guard2>))?",
                    day_part!()
                ),
                &[
                    ("guard0", true, VI_CHAR),
                    ("guard1", false, MONTH_DAY_GUARD1),
                    ("guard2", false, VI_CHAR),
                ],
                |c, _| {
                    let m = parse_vi_month(c.name("m")?.as_str())?;
                    let d = parse_vi_num(c.name("d")?.as_str())?;
                    if !(1..=31).contains(&d) {
                        return Some(invalid_date_sentinel());
                    }
                    let mut out = vec![Component::Month(m), Component::Day(d)];
                    if let Some(ym) = c.name("y1").or_else(|| c.name("y2")) {
                        let y = crate::number(ym.as_str())?;
                        if y < 1 {
                            return None;
                        }
                        out.push(Component::Year(y));
                    }
                    Some(out)
                },
            ),
            Pattern::with_builder(
                "vi_monthYear",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<m>{MONTH_ALL})(?:(?:\s*,\s*|\s+)n[aă]m\s+(?P<y1>[0-9]{{4}})|(?:\s*,\s*|\s+|[/\-])(?P<y2>(?:19|20|21)[0-9]{{2}}))|(?P<tm>t(?:1[0-2]|0?[1-9]))[/\-](?P<y3>(?:19|20|21)[0-9]{{2}}))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, VI_CHAR),
                    (
                        "guard1",
                        false,
                        r"(?:[0-9a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]|[/\-][0-9])",
                    ),
                ],
                |c, _| {
                    let m_str = c.name("m").or_else(|| c.name("tm"))?.as_str();
                    let y_str = c
                        .name("y1")
                        .or_else(|| c.name("y2"))
                        .or_else(|| c.name("y3"))?
                        .as_str();
                    let m = parse_vi_month(m_str)?;
                    let y = crate::number(y_str)?;
                    (y >= 1).then_some(vec![Component::Month(m), Component::Year(y)])
                },
            ),
            Pattern::with_builder(
                "vi_namedYear",
                r"(?i)(?P<guard0>)n[aă]m\s+(?P<y>[0-9]{4})(?P<guard1>)",
                VI_GUARDS,
                |c, _| {
                    let y = crate::number(c.name("y")?.as_str())?;
                    (y >= 1).then_some(vec![Component::Year(y)])
                },
            ),
            Pattern::with_builder(
                "vi_within",
                &format!(
                    r"(?i)(?P<guard0>)(?:trong\s+v[oò]ng\s+(?P<n1>{})\s+(?P<u1>ng[aà]y|h[oô]m|tu[aầ]n(?:\s+l[eễ])?)(?:\s+(?:t[oớ]i|s[aắ]p\s+t[oớ]i|n[aà]y))?|trong\s+(?:kho[aả]ng\s+)?(?P<n2>{})\s+(?P<u2>ng[aà]y|h[oô]m|tu[aầ]n(?:\s+l[eễ])?)\s+(?:t[oớ]i|s[aắ]p\s+t[oớ]i|k[eế]\s+ti[eế]p|ti[eế]p\s+theo)|trong\s+(?P<n3>{})\s+(?P<u3>ng[aà]y|h[oô]m|tu[aầ]n(?:\s+l[eễ])?)(?P<guard2>))(?P<guard1>)",
                    num_any!(),
                    num_any!(),
                    num_any!()
                ),
                &[
                    ("guard0", true, VI_CHAR),
                    ("guard1", false, VI_CHAR),
                    (
                        "guard2",
                        false,
                        r"(?i)\s+(?:n[uữ]a|sau|tr[uư][oớ]c|v[uừ]a\s+qua|qua|r[oồ]i)\b",
                    ),
                ],
                |c, _| {
                    let (ns, us) = if let Some(n1) = c.name("n1") {
                        (n1.as_str(), c.name("u1")?.as_str())
                    } else if let Some(n2) = c.name("n2") {
                        (n2.as_str(), c.name("u2")?.as_str())
                    } else {
                        (c.name("n3")?.as_str(), c.name("u3")?.as_str())
                    };
                    let n = parse_vi_num(ns)?;
                    let days = if fold_vi(us).starts_with("tuan") {
                        n.checked_mul(7)?
                    } else {
                        n
                    };
                    Some(vec![Component::Within(days)])
                },
            ),
            Pattern::with_builder(
                "vi_offset",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:trong\s+)?(?P<fn1>{})\s+(?P<fu1>tu[aầ]n\s+l[eễ]|tu[aầ]n|ng[aà]y|h[oô]m|b[uữ]a|th[aá]ng|n[aă]m)\s+(?:n[uữ]a|sau|t[oớ]i|s[aắ]p\s+t[oớ]i|k[eế]\s+ti[eế]p|ti[eế]p\s+theo|k[eể]\s+t[uừ]\s+(?:b[aâ]y\s+gi[oờ]|nay|h[oô]m\s+nay)|t[uừ]\s+(?:b[aâ]y\s+gi[oờ]|nay|gi[oờ]))|sau\s+(?P<fn2>{})\s+(?P<fu2>tu[aầ]n\s+l[eễ]|tu[aầ]n|ng[aà]y|h[oô]m|b[uữ]a|th[aá]ng|n[aă]m)(?:\s+n[uữ]a)?|(?P<pn1>{})\s+(?P<pu1>tu[aầ]n\s+l[eễ]|tu[aầ]n|ng[aà]y|h[oô]m|b[uữ]a|th[aá]ng|n[aă]m)\s+(?:tr[uư][oớ]c(?:\s+[đd][aâ]y)?|v[eề]\s+tr[uư][oớ]c)|c[aá]ch\s+[đd][aâ]y\s+(?P<pn2>{})\s+(?P<pu2>tu[aầ]n\s+l[eễ]|tu[aầ]n|ng[aà]y|h[oô]m|b[uữ]a|th[aá]ng|n[aă]m))(?P<guard1>)",
                    num_any!(),
                    num_any!(),
                    num_any!(),
                    num_any!()
                ),
                VI_GUARDS,
                |c, _| {
                    let (neg, ns, us) = if let Some(n) = c.name("fn1") {
                        (false, n.as_str(), c.name("fu1")?.as_str())
                    } else if let Some(n) = c.name("fn2") {
                        (false, n.as_str(), c.name("fu2")?.as_str())
                    } else if let Some(n) = c.name("pn1") {
                        (true, n.as_str(), c.name("pu1")?.as_str())
                    } else {
                        (true, c.name("pn2")?.as_str(), c.name("pu2")?.as_str())
                    };
                    let n = parse_vi_num(ns)?;
                    let val = if neg { n.checked_neg()? } else { n };
                    Some(vec![vi_offset_component(val, us)?])
                },
            ),
            Pattern::with_builder(
                "vi_periodHourMin",
                &format!(
                    r"(?i)(?P<guard0>)(?P<per>{REL_DAY_PERIOD}|{BARE_PERIOD})\s+(?:(?:v[aà]o\s+)?(?:l[uú]c|h[oồ]i|kho[aả]ng|t[aầ]m)\s+|v[aà]o\s+)?(?P<h>{})\s*gi[oờ]\s+(?P<mb>{})(?P<guard2>)(?:\s*(?P<ap>{AP_PAT}))?(?P<guard1>)",
                    hour_0_23!(),
                    min_bare!()
                ),
                &[
                    ("guard0", true, VI_CHAR),
                    ("guard1", false, CLOCK_GUARD1),
                    ("guard2", false, MIN_TAIL_GUARD2),
                ],
                |c, _| {
                    let (rel, tod) = parse_vi_rel_period(c.name("per")?.as_str())?;
                    let h = parse_vi_num(c.name("h")?.as_str())?;
                    let m = parse_vi_num(c.name("mb")?.as_str())?;
                    let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                    if c.name("ap")
                        .and_then(|v| parse_ap(v.as_str()))
                        .is_some_and(|e| Some(e) != pm)
                    {
                        return None;
                    }
                    Some(wrap_rel(rel, Component::Time(adj_h, Some(m), pm)))
                },
            ),
            Pattern::with_builder(
                "vi_periodTime",
                &format!(
                    r"(?i)(?P<guard0>)(?P<per>{REL_DAY_PERIOD}|{BARE_PERIOD})\s+(?:(?:v[aà]o\s+)?(?:l[uú]c|h[oồ]i|kho[aả]ng|t[aầ]m)\s+|v[aà]o\s+)?(?:(?P<mid>n[uử]a\s+(?:[dđ]êm|dem|khuya))|(?P<kh>{})\s*(?:gi[oờ]|h)\s*k[eé]m\s+(?P<km>{})(?:\s*ph[uú]t)?|(?P<rh>{})\s*(?:gi[oờ]|h)\s*r[uư][oỡở]i|(?P<ch>[0-9]{{1,2}}):(?P<cm>[0-9]{{2}})(?::(?P<cs>[0-9]{{2}}))?|(?P<hh>[0-9]{{1,2}})h(?:(?P<hm>[0-9]{{2}})(?:\s*p(?:h[uú]t)?)?)?|(?P<gh>[0-9]{{1,2}})g(?P<gm>[0-9]{{2}})(?:\s*p(?:h[uú]t)?)?|(?P<h>{})\s*gi[oờ](?:\s+(?P<m>{})\s*ph[uú]t(?:\s+(?P<s>{})\s*gi[aâ]y)?|\s*(?P<exact>[đd][uú]ng|tr[oò]n))?)(?:\s*(?P<ap>{AP_PAT}))?(?P<guard1>)",
                    hour_0_23!(),
                    num_1_59!(),
                    hour_0_23!(),
                    hour_0_23!(),
                    num_1_59!(),
                    num_1_59!()
                ),
                &[("guard0", true, VI_CHAR), ("guard1", false, CLOCK_GUARD1)],
                |c, _| {
                    let (rel, tod) = parse_vi_rel_period(c.name("per")?.as_str())?;
                    if c.name("mid").is_some() {
                        if tod != "dem" && tod != "khuya" && tod != "toi" {
                            return None;
                        }
                        return Some(wrap_rel(rel, Component::Time(0, Some(0), Some(false))));
                    }
                    let exp_ap = c.name("ap").and_then(|m| parse_ap(m.as_str()));
                    if let Some(kh) = c.name("kh") {
                        let h = parse_vi_num(kh.as_str())?;
                        let m = parse_vi_num(c.name("km")?.as_str())?;
                        if !(0..24).contains(&h) || !(1..=59).contains(&m) {
                            return None;
                        }
                        let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                        if exp_ap.is_some_and(|e| Some(e) != pm) {
                            return None;
                        }
                        let base = to_24h(adj_h, pm);
                        let total = (base * 60 - m).rem_euclid(24 * 60);
                        let fh = total / 60;
                        return Some(wrap_rel(
                            rel,
                            Component::Time(fh, Some(total % 60), Some(fh >= 12)),
                        ));
                    }
                    if let Some(rh) = c.name("rh") {
                        let h = parse_vi_num(rh.as_str())?;
                        let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                        if exp_ap.is_some_and(|e| Some(e) != pm) {
                            return None;
                        }
                        return Some(wrap_rel(rel, Component::Time(adj_h, Some(30), pm)));
                    }
                    if let Some(ch) = c.name("ch") {
                        let h = crate::number(ch.as_str())?;
                        let m = crate::number(c.name("cm")?.as_str())?;
                        let s = opt_num(c.name("cs"))?;
                        if !s.is_none_or(|v| (0..60).contains(&v)) {
                            return None;
                        }
                        let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                        if exp_ap.is_some_and(|e| Some(e) != pm) {
                            return None;
                        }
                        return Some(wrap_rel(rel, Component::Time(adj_h, Some(m), pm)));
                    }
                    if let Some(hh) = c.name("hh").or_else(|| c.name("gh")) {
                        let h = crate::number(hh.as_str())?;
                        let m = opt_num(c.name("hm").or_else(|| c.name("gm")))?;
                        let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                        if exp_ap.is_some_and(|e| Some(e) != pm) {
                            return None;
                        }
                        return Some(wrap_rel(rel, Component::Time(adj_h, m, pm)));
                    }
                    let h = parse_vi_num(c.name("h")?.as_str())?;
                    let min = if let Some(m) = c.name("m") {
                        Some(parse_vi_num(m.as_str())?)
                    } else if c.name("exact").is_some() {
                        Some(0)
                    } else {
                        None
                    };
                    if let Some(sm) = c.name("s")
                        && !(0..60).contains(&parse_vi_num(sm.as_str())?)
                    {
                        return None;
                    }
                    let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                    if exp_ap.is_some_and(|e| Some(e) != pm) {
                        return None;
                    }
                    Some(wrap_rel(rel, Component::Time(adj_h, min, pm)))
                },
            ),
            Pattern::with_builder(
                "vi_periodBareHour",
                &format!(
                    r"(?i)(?P<guard0>)(?P<per>{REL_DAY_PERIOD}|{BARE_PERIOD})\s+(?:v[aà]o\s+)?(?:l[uú]c|h[oồ]i|kho[aả]ng|t[aầ]m)\s+(?P<lh>{})(?P<guard1>)",
                    hour_1_12!()
                ),
                &[
                    ("guard0", true, VI_CHAR),
                    ("guard1", false, BARE_HOUR_GUARD2),
                ],
                |c, _| {
                    let (rel, tod) = parse_vi_rel_period(c.name("per")?.as_str())?;
                    let h = parse_vi_num(c.name("lh")?.as_str())?;
                    let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                    Some(wrap_rel(rel, Component::Time(adj_h, None, pm)))
                },
            ),
            Pattern::with_builder(
                "vi_spokenTime",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<kh>{})\s*(?:gi[oờ]|h)\s*k[eé]m\s+(?P<km>{})(?:\s*ph[uú]t)?|(?P<rh1>{})\s*(?:gi[oờ]|h)\s*r[uư][oỡở]i|(?P<rh2>{})\s+r[uư][oỡở]i(?P<guard2>))(?:\s*(?:(?P<per>{REL_DAY_PERIOD}|{BARE_PERIOD})|(?P<ap>{AP_PAT})))?(?P<guard1>)",
                    hour_0_23!(),
                    num_1_59!(),
                    hour_0_23!(),
                    hour_1_12!()
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    ("guard1", false, TIME_GUARD1),
                    ("guard2", false, HALF_MEASURE_GUARD),
                ],
                |c, _| {
                    let rel_tod = match c.name("per") {
                        Some(p) => Some(parse_vi_rel_period(p.as_str())?),
                        None => None,
                    };
                    let exp_ap = c.name("ap").and_then(|m| parse_ap(m.as_str()));
                    if let Some(kh) = c.name("kh") {
                        let h = parse_vi_num(kh.as_str())?;
                        let m = parse_vi_num(c.name("km")?.as_str())?;
                        if !(0..24).contains(&h) || !(1..=59).contains(&m) {
                            return None;
                        }
                        return if let Some((rel, tod)) = rel_tod {
                            let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                            let base = to_24h(adj_h, pm);
                            let total = (base * 60 - m).rem_euclid(24 * 60);
                            let fh = total / 60;
                            Some(wrap_rel(
                                rel,
                                Component::Time(fh, Some(total % 60), Some(fh >= 12)),
                            ))
                        } else if let Some(ap) = exp_ap {
                            let valid = if ap {
                                (1..=12).contains(&h)
                            } else {
                                (0..=12).contains(&h)
                            };
                            if !valid {
                                return None;
                            }
                            let pm = if h == 12 { !ap } else { ap };
                            Some(vec![Component::Time(
                                (h - 1).rem_euclid(24),
                                Some(60 - m),
                                Some(pm),
                            )])
                        } else {
                            let total = (h * 60 - m).rem_euclid(24 * 60);
                            Some(vec![Component::Time(total / 60, Some(total % 60), None)])
                        };
                    }
                    let h_str = c.name("rh1").or_else(|| c.name("rh2"))?.as_str();
                    let h = parse_vi_num(h_str)?;
                    if !(0..24).contains(&h) {
                        return None;
                    }
                    if let Some((rel, tod)) = rel_tod {
                        let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                        return Some(wrap_rel(rel, Component::Time(adj_h, Some(30), pm)));
                    }
                    if let Some(ap) = exp_ap {
                        let valid = if ap {
                            (1..=12).contains(&h)
                        } else {
                            (0..=12).contains(&h)
                        };
                        return valid.then_some(vec![Component::Time(h, Some(30), Some(ap))]);
                    }
                    Some(vec![Component::Time(h, Some(30), None)])
                },
            ),
            Pattern::with_builder(
                "vi_timeAmPm",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<h1>[0-9]{{1,2}})(?::(?P<m1>[0-9]{{2}})(?::(?P<s1>[0-9]{{2}}))?)?\s*(?:gi[oờ]\s*)?(?P<ap>{AP_PAT})|(?P<h2>[0-9]{{1,2}}):(?P<m2>[0-9]{{2}})(?::(?P<s2>[0-9]{{2}}))?\s*(?P<vnap>sa|ch))(?P<guard1>)"
                ),
                &[("guard0", true, TIME_GUARD0), ("guard1", false, VI_CHAR)],
                |c, _| {
                    let (hs, ms, ss, ap_str) = if let Some(h1) = c.name("h1") {
                        (
                            h1.as_str(),
                            c.name("m1"),
                            c.name("s1"),
                            c.name("ap")?.as_str(),
                        )
                    } else {
                        (
                            c.name("h2")?.as_str(),
                            c.name("m2"),
                            c.name("s2"),
                            c.name("vnap")?.as_str(),
                        )
                    };
                    let h = crate::number(hs)?;
                    let m = opt_num(ms)?;
                    let s = opt_num(ss)?;
                    if !s.is_none_or(|v| (0..60).contains(&v)) {
                        return None;
                    }
                    let pm = parse_ap(ap_str)?;
                    let valid = if pm {
                        (1..=12).contains(&h)
                    } else {
                        (0..=12).contains(&h)
                    };
                    valid.then_some(vec![Component::Time(h, m, Some(pm))])
                },
            ),
            Pattern::with_builder(
                "vi_clockHourMin",
                &format!(
                    r"(?i)(?P<guard0>)(?P<h4>{})\s*gi[oờ]\s+(?P<mb4>{})(?P<guard2>)(?:\s*(?P<per4>{REL_DAY_PERIOD}|{BARE_PERIOD}))?(?P<guard1>)",
                    hour_0_23!(),
                    min_bare!()
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    ("guard1", false, CLOCK_GUARD1),
                    ("guard2", false, MIN_TAIL_GUARD2),
                ],
                |c, _| {
                    let h = parse_vi_num(c.name("h4")?.as_str())?;
                    let min = parse_vi_num(c.name("mb4")?.as_str())?;
                    if let Some(p) = c.name("per4") {
                        let (rel, tod) = parse_vi_rel_period(p.as_str())?;
                        let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                        Some(wrap_rel(rel, Component::Time(adj_h, Some(min), pm)))
                    } else {
                        Some(vec![Component::Time(h, Some(min), None)])
                    }
                },
            ),
            Pattern::with_builder(
                "vi_clockTime",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<h1>[0-9]{{1,2}}):(?P<m1>[0-9]{{2}})(?::(?P<s1>[0-9]{{2}}))?\s*(?P<per1>{REL_DAY_PERIOD}|{BARE_PERIOD})|(?P<h2>[0-9]{{1,2}})h(?:(?P<m2>[0-9]{{2}})(?:\s*p(?:h[uú]t)?)?)?(?:\s*(?P<per2>{REL_DAY_PERIOD}|{BARE_PERIOD}))?|(?P<h3>[0-9]{{1,2}})g(?:(?P<m3>[0-9]{{2}})(?:\s*p(?:h[uú]t)?)?(?:\s*(?P<per3a>{REL_DAY_PERIOD}|{BARE_PERIOD}))?|\s*(?P<per3b>{REL_DAY_PERIOD}|{BARE_PERIOD}))|(?P<h4>{})\s*gi[oờ](?:\s+(?P<m4>{})\s*ph[uú]t(?:\s+(?P<s4>{})\s*gi[aâ]y)?|\s*(?P<exact4>[đd][uú]ng|tr[oò]n))?(?:\s*(?P<per4>{REL_DAY_PERIOD}|{BARE_PERIOD}))?)(?P<guard1>)",
                    hour_0_23!(),
                    num_1_59!(),
                    num_1_59!()
                ),
                &[
                    ("guard0", true, TIME_GUARD0),
                    ("guard1", false, CLOCK_GUARD1),
                ],
                |c, _| {
                    let (h, min, sec, per) = if let Some(h1) = c.name("h1") {
                        (
                            crate::number(h1.as_str())?,
                            Some(crate::number(c.name("m1")?.as_str())?),
                            opt_num(c.name("s1"))?,
                            c.name("per1"),
                        )
                    } else if let Some(h2) = c.name("h2") {
                        (
                            crate::number(h2.as_str())?,
                            opt_num(c.name("m2"))?,
                            None,
                            c.name("per2"),
                        )
                    } else if let Some(h3) = c.name("h3") {
                        (
                            crate::number(h3.as_str())?,
                            opt_num(c.name("m3"))?,
                            None,
                            c.name("per3a").or_else(|| c.name("per3b")),
                        )
                    } else {
                        let h4 = parse_vi_num(c.name("h4")?.as_str())?;
                        let min = if let Some(m4) = c.name("m4") {
                            Some(parse_vi_num(m4.as_str())?)
                        } else if c.name("exact4").is_some() {
                            Some(0)
                        } else {
                            None
                        };
                        let sec = match c.name("s4") {
                            Some(s) => Some(parse_vi_num(s.as_str())?),
                            None => None,
                        };
                        (h4, min, sec, c.name("per4"))
                    };
                    if !sec.is_none_or(|v| (0..60).contains(&v)) {
                        return None;
                    }
                    if let Some(p) = per {
                        let (rel, tod) = parse_vi_rel_period(p.as_str())?;
                        let (adj_h, pm) = apply_vi_meridiem(h, tod)?;
                        Some(wrap_rel(rel, Component::Time(adj_h, min, pm)))
                    } else {
                        Some(vec![Component::Time(h, min, None)])
                    }
                },
            ),
            Pattern::with_builder(
                "vi_hmsTime",
                r"(?P<guard0>)(?P<h>[0-9]{1,2}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})(?P<guard1>)",
                &[
                    ("guard0", true, TIME_GUARD0),
                    (
                        "guard1",
                        false,
                        r"[0-9:a-zA-Z\u{00C0}-\u{00D6}\u{00D8}-\u{00F6}\u{00F8}-\u{024F}\u{0300}-\u{036F}\u{1E00}-\u{1EFF}]",
                    ),
                ],
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = crate::number(c.name("m")?.as_str())?;
                    let s = crate::number(c.name("s")?.as_str())?;
                    (0..60)
                        .contains(&s)
                        .then_some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::with_builder(
                "vi_fixedTimeRel",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?P<mid>n[uử]a\s+(?:[dđ]êm|dem|khuya))|(?P<noon>(?:bu[oổ]i\s+|gi[uữ]a\s+|ch[ií]nh\s+)?tr[uư]a))\s+(?P<rel>{REL_TAIL})(?P<guard1>)"
                ),
                VI_GUARDS,
                |c, _| {
                    let rel = parse_vi_rel_tail(c.name("rel")?.as_str())?;
                    let time = if c.name("mid").is_some() {
                        Component::Time(0, Some(0), Some(false))
                    } else {
                        Component::Time(12, Some(0), None)
                    };
                    Some(vec![Component::RelativeDay(rel), time])
                },
            ),
            Pattern::with_builder(
                "vi_fixedTimePhrase",
                r"(?i)(?P<guard0>)(?:(?P<mid>n[uử]a\s+(?:[dđ]êm|dem|khuya))|(?:bu[oổ]i|gi[uữ]a|ch[ií]nh)\s+tr[uư]a)(?P<guard1>)",
                VI_GUARDS,
                |c, _| {
                    Some(vec![if c.name("mid").is_some() {
                        Component::Time(0, Some(0), Some(false))
                    } else {
                        Component::Time(12, Some(0), None)
                    }])
                },
            ),
            Pattern::new(
                "vi_fixedTime",
                r"(?i)(?P<guard0>)(nửa đêm|nua dem|nửa khuya|nua khuya|trưa|trua)(?P<guard1>)",
                VI_GUARDS,
                &[
                    ("trưa", &[Component::Time(12, Some(0), None)]),
                    ("trua", &[Component::Time(12, Some(0), None)]),
                    ("nửa đêm", &[Component::Time(0, Some(0), Some(false))]),
                    ("nua dem", &[Component::Time(0, Some(0), Some(false))]),
                    ("nửa khuya", &[Component::Time(0, Some(0), Some(false))]),
                    ("nua khuya", &[Component::Time(0, Some(0), Some(false))]),
                ],
            ),
            Pattern::with_builder(
                "vi_partOfDayRel",
                &format!(r"(?i)(?P<guard0>)(?P<pod>{REL_DAY_PERIOD})(?P<guard1>)"),
                VI_GUARDS,
                |c, _| {
                    let (rel, tod) = parse_vi_rel_period(c.name("pod")?.as_str())?;
                    let pm = tod != "sang";
                    Some(vec![Component::RelativeDay(rel?), Component::Meridiem(pm)])
                },
            ),
            Pattern::with_builder(
                "vi_relativeDayPhrase",
                r"(?i)(?P<guard0>)(?:ng[aà]y\s+h[oô]m\s+(?:nay|qua|kia)|b[uữ]a\s+h[oô]m\s+(?:qua|kia)|ng[aà]y\s+(?:mai|kia|kìa|m[oố]t)|h[oô]m\s+(?:nay|qua|kia|kìa)|b[uữ]a\s+(?:nay|qua|kia))(?P<guard1>)",
                VI_GUARDS,
                |c, _| {
                    Some(vec![Component::RelativeDay(parse_vi_rel_tail(
                        c.get(0)?.as_str(),
                    )?)])
                },
            ),
            Pattern::new(
                "vi_relativeDay",
                r"(?i)(?P<guard0>)(mai|mốt)(?P<guard1>)",
                VI_GUARDS,
                &[
                    ("mai", &[Component::RelativeDay(1)]),
                    ("mốt", &[Component::RelativeDay(2)]),
                ],
            ),
            Pattern::with_builder(
                "vi_weekend",
                r"(?i)(?P<guard0>)(?:d[iị]p\s+)?cu[oố]i\s+tu[aầ]n(?:\s+(?P<mod>sau\s+n[uữ]a|t[oớ]i\s+n[uữ]a|s[aắ]p\s+t[oớ]i|v[uừ]a\s+r[oồ]i|v[uừ]a\s+qua|n[aà]y|t[oớ]i|sau|tr[uư][oớ]c|r[oồ]i|qua))?(?P<guard1>)",
                VI_GUARDS,
                |c, _| {
                    let Some(m) = c.name("mod") else {
                        return Some(vec![Component::Weekend]);
                    };
                    let folded = fold_vi(m.as_str());
                    if folded == "sau nua" || folded == "toi nua" {
                        Some(vec![Component::Week(2, false), Component::Weekday(7)])
                    } else if matches!(
                        folded.as_str(),
                        "truoc" | "vua roi" | "roi" | "qua" | "vua qua"
                    ) {
                        Some(vec![Component::Week(-1, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "vi_anchor",
                r"(?i)(?P<guard0>)(?:sang\s+(?P<su>tu[aầ]n(?:\s+l[eễ])?|th[aá]ng|n[aă]m)|(?P<u>tu[aầ]n(?:\s+l[eễ])?|th[aá]ng|n[aă]m)\s+(?P<mod>sau\s+n[uữ]a|t[oớ]i\s+n[uữ]a|tr[uư][oớ]c\s+n[uữ]a|s[aắ]p\s+t[oớ]i|k[eế]\s+ti[eế]p|ti[eế]p\s+theo|v[uừ]a\s+r[oồ]i|v[uừ]a\s+qua|hi[eệ]n\s+t[aạ]i|n[aà]y|nay|sau|t[oớ]i|tr[uư][oớ]c|r[oồ]i|qua|ngo[aá]i|kia|kìa))(?P<guard1>)",
                VI_GUARDS,
                |c, _| {
                    if let Some(su) = c.name("su") {
                        let u = fold_vi(su.as_str());
                        return Some(vec![if u.starts_with("tuan") {
                            Component::Week(1, true)
                        } else if u == "thang" {
                            Component::MonthOffset(1)
                        } else {
                            Component::YearOffset(1)
                        }]);
                    }
                    let u = fold_vi(c.name("u")?.as_str());
                    let mod_raw = c.name("mod")?.as_str();
                    let mod_lower = mod_raw.to_lowercase();
                    let mod_folded = fold_vi(mod_raw);
                    let off = match mod_folded.as_str() {
                        "nay" | "hien tai" => 0,
                        "sau" | "toi" | "sap toi" | "ke tiep" | "tiep theo" => 1,
                        "sau nua" | "toi nua" => 2,
                        "truoc" | "vua roi" | "roi" | "qua" | "vua qua" => -1,
                        "ngoai" => {
                            if u == "thang" {
                                return None;
                            }
                            -1
                        }
                        "kia" => {
                            if u != "nam" {
                                return None;
                            }
                            if mod_lower.contains("kìa") { -3 } else { -2 }
                        }
                        "truoc nua" => -2,
                        _ => return None,
                    };
                    Some(vec![if u.starts_with("tuan") {
                        Component::Week(off, true)
                    } else if u == "thang" {
                        Component::MonthOffset(off)
                    } else {
                        Component::YearOffset(off)
                    }])
                },
            ),
            Pattern::with_builder(
                "vi_nextLastWeekday",
                &format!(
                    r"(?i)(?P<guard0>)(?:h[oô]m\s+(?P<hwd>{WD_ALL})(?:\s+(?P<wmod>tu[aầ]n\s+(?:tr[uư][oớ]c\s+n[uữ]a|tr[uư][oớ]c|v[uừ]a\s+r[oồ]i|v[uừ]a\s+qua|r[oồ]i|qua|n[aà]y)))?|(?P<wd>{WD_ALL})\s+(?P<mod>s[aắ]p\s+t[oớ]i|k[eế]\s+ti[eế]p|ti[eế]p\s+theo|v[uừ]a\s+r[oồ]i|v[uừ]a\s+qua|t[oớ]i|sau|tr[uư][oớ]c|r[oồ]i|qua|n[aà]y))(?P<guard1>)"
                ),
                VI_GUARDS,
                |c, _| {
                    if let Some(hwd) = c.name("hwd") {
                        let wd = parse_vi_weekday(hwd.as_str())?;
                        return Some(if let Some(wm) = c.name("wmod") {
                            let f = fold_vi(wm.as_str());
                            let off = if f.contains("nay") {
                                0
                            } else if f.contains("truoc nua") {
                                -2
                            } else {
                                -1
                            };
                            vec![Component::Week(off, true), Component::Weekday(wd)]
                        } else {
                            vec![Component::Week(-1, false), Component::Weekday(wd)]
                        });
                    }
                    let wd = parse_vi_weekday(c.name("wd")?.as_str())?;
                    let mod_f = fold_vi(c.name("mod")?.as_str());
                    if mod_f == "nay" {
                        return Some(vec![Component::Weekday(wd)]);
                    }
                    let off = if matches!(
                        mod_f.as_str(),
                        "truoc" | "vua roi" | "roi" | "qua" | "vua qua"
                    ) {
                        -1
                    } else {
                        1
                    };
                    Some(vec![Component::Week(off, false), Component::Weekday(wd)])
                },
            ),
            Pattern::with_builder(
                "vi_weekday",
                &format!(r"(?i)(?P<guard0>)(?P<wd>{WD_ALL})(?P<guard1>)"),
                VI_GUARDS,
                |c, _| {
                    Some(vec![Component::Weekday(parse_vi_weekday(
                        c.name("wd")?.as_str(),
                    )?)])
                },
            ),
            Pattern::with_builder(
                "vi_month",
                &format!(r"(?i)(?P<guard0>)(?P<mo>{MONTH_ALL})(?P<guard1>)"),
                VI_GUARDS,
                |c, _| {
                    Some(vec![Component::Month(parse_vi_month(
                        c.name("mo")?.as_str(),
                    )?)])
                },
            ),
            Pattern::with_builder(
                "vi_dayOnly",
                &format!(
                    r"(?i)(?P<guard0>)(?:(?:ng[aà]y\s+(?:m(?:[uù]ng|[oồ]ng)\s+)?|m(?:[uù]ng|[oồ]ng)\s+)(?P<d1>{})|h[oô]m\s+(?:m(?:[uù]ng|[oồ]ng)\s+(?P<d2>{})|(?P<d3>[0-9]{{1,2}})))(?P<guard1>)",
                    day_part!(),
                    day_part!()
                ),
                &[
                    ("guard0", true, VI_CHAR),
                    ("guard1", false, DAY_ONLY_GUARD1),
                ],
                |c, _| {
                    let raw = c
                        .name("d1")
                        .or_else(|| c.name("d2"))
                        .or_else(|| c.name("d3"))?
                        .as_str();
                    Some(vec![Component::Day(parse_vi_num(raw)?)])
                },
            ),
            Pattern::with_builder(
                "vi_meridiemPhrase",
                r"(?i)(?P<guard0>)(?:(?P<am>bu[oổ]i\s+s[aá]ng(?:\s+s[oớ]m)?|s[aá]ng\s+s[oớ]m|r[aạ]ng\s+s[aá]ng)|bu[oổ]i\s+(?:chi[eề]u|t[oố]i)|ban\s+(?:[dđ]êm|dem)|(?:[dđ]êm|dem)\s+khuya)(?P<guard1>)",
                VI_GUARDS,
                |c, _| Some(vec![Component::Meridiem(c.name("am").is_none())]),
            ),
            Pattern::new(
                "vi_meridiem",
                r"(?i)(?P<guard0>)(s[aá]ng|chi[eề]u|t[oố]i|đêm|dem|khuya)(?P<guard1>)",
                VI_GUARDS,
                &[
                    ("sáng", &[Component::Meridiem(false)]),
                    ("sang", &[Component::Meridiem(false)]),
                    ("chiều", &[Component::Meridiem(true)]),
                    ("chieu", &[Component::Meridiem(true)]),
                    ("tối", &[Component::Meridiem(true)]),
                    ("toi", &[Component::Meridiem(true)]),
                    ("đêm", &[Component::Meridiem(true)]),
                    ("dem", &[Component::Meridiem(true)]),
                    ("khuya", &[Component::Meridiem(true)]),
                ],
            ),
            Pattern::new("vi_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
        ],
    )
}
