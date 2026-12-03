pub mod ar;
pub mod arz;
pub mod bn;
pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod ha;
pub mod hi;
pub mod id;
pub mod ja;
pub mod ko;
pub mod mr;
pub mod pcm;
pub mod pt;
pub mod ru;
pub mod sw;
pub mod te;
pub mod universal;
pub mod ur;
pub mod vi;
pub mod zh;

use crate::{Capture, Component};

pub(crate) fn parse_2_or_4_year(s: &str) -> Option<i32> {
    if (s.len() != 2 && s.len() != 4) || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let y: i32 = s.parse().ok()?;
    Some(if s.len() == 2 {
        if y >= 70 { 1900 + y } else { 2000 + y }
    } else {
        y
    })
}

pub(crate) fn parse_ap(m: Option<Capture<'_>>) -> Option<bool> {
    m.and_then(|v| {
        v.as_str()
            .as_bytes()
            .first()
            .map(|b| b.eq_ignore_ascii_case(&b'p'))
    })
}

pub(crate) fn valid_h_ap(h: i32, ap: Option<bool>) -> bool {
    match ap {
        Some(true) => (1..=23).contains(&h),
        Some(false) => (0..=12).contains(&h),
        None => (0..24).contains(&h),
    }
}

pub(crate) fn cap_triple<'t>(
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

pub(crate) fn invalid_date_sentinel() -> Vec<Component> {
    vec![
        Component::Year(2025),
        Component::Month(2),
        Component::Day(30),
    ]
}
