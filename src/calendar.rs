//! Checked microsecond wall clocks backed by Chrono's Gregorian calendar.
pub(crate) use chrono::Duration;
use chrono::{Datelike, Timelike};
use std::{fmt, str::FromStr};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NaiveDate(chrono::NaiveDate);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NaiveDateTime(chrono::NaiveDateTime);
pub type DateTime = NaiveDateTime;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateError;
impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid Gregorian date or time")
    }
}
impl std::error::Error for DateError {}

// Proved equivalent to chrono's Gregorian leap-year and month-day rules via Why3 (calendar_opt.mlw).
pub(crate) const fn is_leap(y: i32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}
pub(crate) const fn month_days(y: i32, m: u32) -> u32 {
    if m == 2 {
        28 + is_leap(y) as u32
    } else if m >= 1 && m <= 12 {
        30 + ((m + (m >> 3)) & 1)
    } else {
        0
    }
}
const _: () = {
    assert!(is_leap(2000) && !is_leap(1900) && is_leap(2024) && !is_leap(2025) && is_leap(0));
    assert!(month_days(2024, 2) == 29 && month_days(2025, 2) == 28);
    assert!(month_days(2025, 1) == 31 && month_days(2025, 4) == 30 && month_days(2025, 7) == 31);
    assert!(month_days(2025, 8) == 31 && month_days(2025, 12) == 31 && month_days(2025, 0) == 0);
    assert!(month_days(2025, 13) == 0);
};
impl NaiveDate {
    pub fn from_ymd_opt(y: i32, m: u32, d: u32) -> Option<Self> {
        if !(-262142..=262142).contains(&y) {
            return None;
        }
        chrono::NaiveDate::from_ymd_opt(y, m, d).map(Self)
    }
    pub fn year(self) -> i32 {
        self.0.year()
    }
    pub fn month(self) -> u32 {
        self.0.month()
    }
    pub fn day(self) -> u32 {
        self.0.day()
    }
    pub fn and_hms_opt(self, h: u32, m: u32, s: u32) -> Option<NaiveDateTime> {
        self.0.and_hms_opt(h, m, s).map(NaiveDateTime)
    }
}
impl NaiveDateTime {
    /// Native UTC clock. Wasm hosts supply an explicit reference through Options.
    pub fn now_utc() -> Option<Self> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::from_system_time(std::time::SystemTime::now())
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }
    pub fn from_system_time(time: std::time::SystemTime) -> Option<Self> {
        let nanos = match time.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => i128::try_from(d.as_nanos()).ok()?,
            Err(e) => -i128::try_from(e.duration().as_nanos()).ok()?,
        };
        Self::from_timestamp_micros(nanos.div_euclid(1000).try_into().ok()?)
    }
    fn checked(value: chrono::NaiveDateTime) -> Option<Self> {
        if !(-262142..=262142).contains(&value.year()) || value.nanosecond() >= 1_000_000_000 {
            return None;
        }
        value
            .with_nanosecond(value.nanosecond() / 1000 * 1000)
            .map(Self)
    }
    pub fn from_timestamp_micros(n: i64) -> Option<Self> {
        Self::checked(chrono::DateTime::from_timestamp_micros(n)?.naive_utc())
    }
    pub fn timestamp_micros(self) -> i64 {
        self.0.and_utc().timestamp_micros()
    }
    pub fn and_utc(self) -> Self {
        self
    }
    pub fn naive_utc(self) -> Self {
        self
    }
    pub fn date(self) -> NaiveDate {
        NaiveDate(self.0.date())
    }
    pub fn year(self) -> i32 {
        self.0.year()
    }
    pub fn month(self) -> u32 {
        self.0.month()
    }
    pub fn day(self) -> u32 {
        self.0.day()
    }
    pub fn weekday(self) -> chrono::Weekday {
        self.0.weekday()
    }
    pub(crate) fn checked_add_signed(self, d: Duration) -> Option<Self> {
        Self::checked(self.0.checked_add_signed(d)?)
    }
    pub fn parse(s: &str) -> Result<Self, DateError> {
        let b = s.as_bytes();
        let mut i = 0;
        let neg = match b.first() {
            Some(b'-') => {
                i = 1;
                true
            }
            Some(b'+') => {
                i = 1;
                false
            }
            _ => false,
        };
        let y_start = i;
        let mut y: i32 = 0;
        while i < b.len() && b[i].is_ascii_digit() && i - y_start < 6 {
            y = y * 10 + i32::from(b[i] - b'0');
            i += 1;
        }
        if !(4..=6).contains(&(i - y_start)) || i + 15 > b.len() {
            return Err(DateError);
        }
        if neg {
            y = -y;
        }
        let d2 = |p: usize| -> Result<u32, DateError> {
            let (a, c) = (b[p], b[p + 1]);
            if a.is_ascii_digit() && c.is_ascii_digit() {
                Ok(u32::from(a - b'0') * 10 + u32::from(c - b'0'))
            } else {
                Err(DateError)
            }
        };
        if b[i] != b'-'
            || b[i + 3] != b'-'
            || !matches!(b[i + 6], b'T' | b' ')
            || b[i + 9] != b':'
            || b[i + 12] != b':'
        {
            return Err(DateError);
        }
        let (m, d, h, min, sec) = (d2(i + 1)?, d2(i + 4)?, d2(i + 7)?, d2(i + 10)?, d2(i + 13)?);
        i += 15;
        let mut micros = 0u32;
        if i < b.len() && b[i] == b'.' {
            i += 1;
            let f_start = i;
            let mut scale = 100_000u32;
            while i < b.len() && b[i].is_ascii_digit() {
                if scale > 0 {
                    micros += u32::from(b[i] - b'0') * scale;
                    scale /= 10;
                }
                i += 1;
            }
            if i == f_start {
                return Err(DateError);
            }
        }
        let mut offset_secs = 0i64;
        if i < b.len() {
            match b[i] {
                b'Z' => i += 1,
                b'+' | b'-' => {
                    let sign = if b[i] == b'-' { -1i64 } else { 1i64 };
                    i += 1;
                    if i + 2 > b.len() {
                        return Err(DateError);
                    }
                    let oh = d2(i)?;
                    i += 2;
                    if i < b.len() && b[i] == b':' {
                        i += 1;
                    }
                    if i + 2 > b.len() {
                        return Err(DateError);
                    }
                    let om = d2(i)?;
                    i += 2;
                    if oh >= 24 || om >= 60 {
                        return Err(DateError);
                    }
                    offset_secs = sign * (i64::from(oh) * 3600 + i64::from(om) * 60);
                }
                _ => return Err(DateError),
            }
        }
        if i != b.len() {
            return Err(DateError);
        }
        let date = NaiveDate::from_ymd_opt(y, m, d).ok_or(DateError)?;
        let dt = date
            .0
            .and_hms_micro_opt(h, min, sec, micros)
            .ok_or(DateError)?;
        if offset_secs != 0 {
            Self::checked(
                dt.checked_add_signed(Duration::seconds(-offset_secs))
                    .ok_or(DateError)?,
            )
            .ok_or(DateError)
        } else {
            Ok(Self(dt))
        }
    }
    pub fn to_iso8601(self) -> String {
        use fmt::Write;
        let mut s = String::with_capacity(26);
        let _ = write!(s, "{}", self.0.format("%Y-%m-%dT%H:%M:%S"));
        let micros = self.0.nanosecond() / 1000;
        if micros != 0 {
            let _ = write!(s, ".{micros:06}");
        }
        s
    }
    /// Format as RFC 3339 with a `+00:00` offset (valid RFC 3339 for years `0000..=9999`).
    pub fn to_rfc3339(self) -> String {
        self.0.and_utc().to_rfc3339()
    }
}
impl FromStr for NaiveDateTime {
    type Err = DateError;
    fn from_str(s: &str) -> Result<Self, DateError> {
        Self::parse(s)
    }
}
impl fmt::Display for NaiveDateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.format("%Y-%m-%d %H:%M:%S"))?;
        let micros = self.0.nanosecond() / 1000;
        if micros != 0 {
            write!(f, ".{micros:06}")?;
        }
        Ok(())
    }
}
