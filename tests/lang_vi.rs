use sunphase::{Error, Match, NaiveDate, NaiveDateTime, Options, Parser};

fn ref_dt() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2025, 2, 8)
        .unwrap()
        .and_hms_opt(11, 5, 0)
        .unwrap()
}

fn opts() -> Options<'static> {
    let mut o = Options::new(ref_dt());
    o.languages = &["vi"];
    o
}

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn assert_dt(p: &Parser, o: &Options<'_>, text: &str, expected: &str) -> Match {
    let res = p.parse(text, o).unwrap();
    assert_eq!(res.len(), 1, "expected 1 match for `{text}`, got {res:?}");
    let m = res.into_iter().next().unwrap();
    assert!(
        text.is_char_boundary(m.start) && text.is_char_boundary(m.end),
        "non-char boundary span for `{text}`: {}..{}",
        m.start,
        m.end
    );
    assert_eq!(m.date.to_string(), expected, "for `{text}`");
    m
}

fn assert_full_dt(p: &Parser, o: &Options<'_>, text: &str, expected: &str) -> Match {
    let m = assert_dt(p, o, text, expected);
    assert_eq!(
        &text[m.start..m.end],
        text,
        "expected full span for `{text}`"
    );
    m
}

fn assert_empty(p: &Parser, o: &Options<'_>, text: &str) {
    let res = p.parse(text, o).unwrap();
    assert!(
        res.is_empty(),
        "expected no match for `{text}`, got {res:?}"
    );
}

#[test]
fn relative_days_accented_and_unaccented() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        ("hôm nay", "2025-02-08 00:00:00"),
        ("ngày hôm nay", "2025-02-08 00:00:00"),
        ("hom nay", "2025-02-08 00:00:00"),
        ("ngay hom nay", "2025-02-08 00:00:00"),
        ("ngày mai", "2025-02-09 00:00:00"),
        ("mai", "2025-02-09 00:00:00"),
        ("ngay mai", "2025-02-09 00:00:00"),
        ("ngày kia", "2025-02-10 00:00:00"),
        ("ngày mốt", "2025-02-10 00:00:00"),
        ("mốt", "2025-02-10 00:00:00"),
        ("ngay kia", "2025-02-10 00:00:00"),
        ("ngay mot", "2025-02-10 00:00:00"),
        ("hôm qua", "2025-02-07 00:00:00"),
        ("ngày hôm qua", "2025-02-07 00:00:00"),
        ("hom qua", "2025-02-07 00:00:00"),
        ("ngay hom qua", "2025-02-07 00:00:00"),
        ("hôm kia", "2025-02-06 00:00:00"),
        ("ngày hôm kia", "2025-02-06 00:00:00"),
        ("hom kia", "2025-02-06 00:00:00"),
        ("ngay hom kia", "2025-02-06 00:00:00"),
        ("bữa nay", "2025-02-08 00:00:00"),
        ("bữa qua", "2025-02-07 00:00:00"),
        ("bữa hôm qua", "2025-02-07 00:00:00"),
        ("bữa kia", "2025-02-06 00:00:00"),
        ("bữa hôm kia", "2025-02-06 00:00:00"),
        ("ngày kìa", "2025-02-11 00:00:00"),
        ("hôm kìa", "2025-02-05 00:00:00"),
    ] {
        assert_full_dt(&p, &o, text, expected);
    }

    for (text, expected_date) in [
        ("tối nay", ymd(2025, 2, 8)),
        ("đêm nay", ymd(2025, 2, 8)),
        ("khuya nay", ymd(2025, 2, 8)),
        ("toi nay", ymd(2025, 2, 8)),
        ("dem nay", ymd(2025, 2, 8)),
        ("sáng nay", ymd(2025, 2, 8)),
        ("trưa nay", ymd(2025, 2, 8)),
        ("chiều nay", ymd(2025, 2, 8)),
        ("sáng qua", ymd(2025, 2, 7)),
        ("chiều qua", ymd(2025, 2, 7)),
        ("đêm qua", ymd(2025, 2, 7)),
        ("sáng mai", ymd(2025, 2, 9)),
        ("rạng sáng mai", ymd(2025, 2, 9)),
        ("trưa mai", ymd(2025, 2, 9)),
        ("chiều mai", ymd(2025, 2, 9)),
        ("tối mai", ymd(2025, 2, 9)),
        ("đêm mai", ymd(2025, 2, 9)),
        ("sáng ngày kìa", ymd(2025, 2, 11)),
        ("tối hôm kìa", ymd(2025, 2, 5)),
    ] {
        let res = p.parse(text, &o).unwrap();
        assert_eq!(res.len(), 1, "expected 1 match for `{text}`, got {res:?}");
        assert_eq!(
            &text[res[0].start..res[0].end],
            text,
            "full span for `{text}`"
        );
        assert_eq!(res[0].date.date(), expected_date, "date for `{text}`");
    }
}

#[test]
fn weekdays_all_forms_and_anchors() {
    let p = Parser::default();
    let o = opts();

    let weekday_cases = [
        ("thứ hai", "2025-02-10 00:00:00"),
        ("thứ ba", "2025-02-11 00:00:00"),
        ("thứ tư", "2025-02-12 00:00:00"),
        ("thứ năm", "2025-02-13 00:00:00"),
        ("thứ sáu", "2025-02-14 00:00:00"),
        ("thứ bảy", "2025-02-15 00:00:00"),
        ("chủ nhật", "2025-02-09 00:00:00"),
        ("thứ 2", "2025-02-10 00:00:00"),
        ("thứ 3", "2025-02-11 00:00:00"),
        ("thứ 4", "2025-02-12 00:00:00"),
        ("thứ 5", "2025-02-13 00:00:00"),
        ("thứ 6", "2025-02-14 00:00:00"),
        ("thứ 7", "2025-02-15 00:00:00"),
        ("thu hai", "2025-02-10 00:00:00"),
        ("thu ba", "2025-02-11 00:00:00"),
        ("thu tu", "2025-02-12 00:00:00"),
        ("thu nam", "2025-02-13 00:00:00"),
        ("thu sau", "2025-02-14 00:00:00"),
        ("thu bay", "2025-02-15 00:00:00"),
        ("chu nhat", "2025-02-09 00:00:00"),
        ("thu 2", "2025-02-10 00:00:00"),
        ("thu 7", "2025-02-15 00:00:00"),
        ("T2", "2025-02-10 00:00:00"),
        ("T3", "2025-02-11 00:00:00"),
        ("T4", "2025-02-12 00:00:00"),
        ("T5", "2025-02-13 00:00:00"),
        ("T6", "2025-02-14 00:00:00"),
        ("T7", "2025-02-15 00:00:00"),
        ("CN", "2025-02-09 00:00:00"),
        ("t2", "2025-02-10 00:00:00"),
        ("cn", "2025-02-09 00:00:00"),
        ("chúa nhật", "2025-02-09 00:00:00"),
        ("thứ bốn", "2025-02-12 00:00:00"),
        ("th. 2", "2025-02-10 00:00:00"),
        ("th.2", "2025-02-10 00:00:00"),
        ("th. 7", "2025-02-15 00:00:00"),
    ];
    for (text, expected) in weekday_cases {
        assert_full_dt(&p, &o, text, expected);
    }

    for (text, expected) in [
        ("thứ hai tới", "2025-02-10 00:00:00"),
        ("thứ hai sau", "2025-02-10 00:00:00"),
        ("thứ hai này", "2025-02-10 00:00:00"),
        ("thứ hai sắp tới", "2025-02-10 00:00:00"),
        ("thứ ba kế tiếp", "2025-02-11 00:00:00"),
        ("thứ tư tiếp theo", "2025-02-12 00:00:00"),
        ("chủ nhật tới", "2025-02-09 00:00:00"),
        ("chủ nhật sau", "2025-02-09 00:00:00"),
        ("thứ bảy tới", "2025-02-15 00:00:00"),
        ("thứ sáu trước", "2025-02-07 00:00:00"),
        ("thứ sáu vừa rồi", "2025-02-07 00:00:00"),
        ("thứ sáu vừa qua", "2025-02-07 00:00:00"),
        ("thứ sáu rồi", "2025-02-07 00:00:00"),
        ("thứ sáu qua", "2025-02-07 00:00:00"),
        ("hôm thứ hai", "2025-02-03 00:00:00"),
        ("hôm thứ sáu", "2025-02-07 00:00:00"),
        ("hôm thứ hai tuần này", "2025-02-03 00:00:00"),
        ("hôm thứ hai tuần trước", "2025-01-27 00:00:00"),
        ("hôm thứ hai tuần trước nữa", "2025-01-20 00:00:00"),
        ("thứ hai trước", "2025-02-03 00:00:00"),
        ("chủ nhật trước", "2025-02-02 00:00:00"),
        ("thứ bảy trước", "2025-02-01 00:00:00"),
        ("thu hai toi", "2025-02-10 00:00:00"),
        ("thu sau truoc", "2025-02-07 00:00:00"),
        ("thứ hai tuần này", "2025-02-03 00:00:00"),
        ("thứ hai tuần sau", "2025-02-10 00:00:00"),
        ("thứ hai tuần tới", "2025-02-10 00:00:00"),
        ("thứ hai tuần trước", "2025-01-27 00:00:00"),
        ("thu hai tuan truoc", "2025-01-27 00:00:00"),
        ("thứ sáu tuần sau", "2025-02-14 00:00:00"),
        ("thứ sáu tuần trước", "2025-01-31 00:00:00"),
    ] {
        assert_full_dt(&p, &o, text, expected);
    }

    // On Monday Feb 10, "thứ tư này" resolves to Wednesday Feb 12 under both Weekday and Week(0, true).
    let mut mon_o = opts();
    mon_o.reference = "2025-02-10T09:00:00".parse().unwrap();
    assert_full_dt(&p, &mon_o, "thứ tư này", "2025-02-12 00:00:00");
}

#[test]
fn calendar_anchors_and_weekend() {
    let p = Parser::default();
    let o = opts();

    for (text, expected, expected_range_type) in [
        ("tuần này", "2025-02-02 00:00:00", Some("week")),
        ("tuần lễ này", "2025-02-02 00:00:00", Some("week")),
        ("tuần hiện tại", "2025-02-02 00:00:00", Some("week")),
        ("tuan nay", "2025-02-02 00:00:00", Some("week")),
        ("tuần sau", "2025-02-09 00:00:00", Some("week")),
        ("tuần lễ sau", "2025-02-09 00:00:00", Some("week")),
        ("sang tuần", "2025-02-09 00:00:00", Some("week")),
        ("tuần tới", "2025-02-09 00:00:00", Some("week")),
        ("tuần sắp tới", "2025-02-09 00:00:00", Some("week")),
        ("tuần kế tiếp", "2025-02-09 00:00:00", Some("week")),
        ("tuần tiếp theo", "2025-02-09 00:00:00", Some("week")),
        ("tuần sau nữa", "2025-02-16 00:00:00", Some("week")),
        ("tuần tới nữa", "2025-02-16 00:00:00", Some("week")),
        ("tuan sau", "2025-02-09 00:00:00", Some("week")),
        ("tuan toi", "2025-02-09 00:00:00", Some("week")),
        ("tuần trước", "2025-01-26 00:00:00", Some("week")),
        ("tuần lễ trước", "2025-01-26 00:00:00", Some("week")),
        ("tuần vừa rồi", "2025-01-26 00:00:00", Some("week")),
        ("tuần rồi", "2025-01-26 00:00:00", Some("week")),
        ("tuần qua", "2025-01-26 00:00:00", Some("week")),
        ("tuần vừa qua", "2025-01-26 00:00:00", Some("week")),
        ("tuần trước nữa", "2025-01-19 00:00:00", Some("week")),
        ("tuan truoc", "2025-01-26 00:00:00", Some("week")),
        ("tháng này", "2025-02-01 00:00:00", Some("month")),
        ("tháng hiện tại", "2025-02-01 00:00:00", Some("month")),
        ("thang nay", "2025-02-01 00:00:00", Some("month")),
        ("tháng sau", "2025-03-01 00:00:00", Some("month")),
        ("sang tháng", "2025-03-01 00:00:00", Some("month")),
        ("tháng tới", "2025-03-01 00:00:00", Some("month")),
        ("tháng sắp tới", "2025-03-01 00:00:00", Some("month")),
        ("tháng kế tiếp", "2025-03-01 00:00:00", Some("month")),
        ("tháng tiếp theo", "2025-03-01 00:00:00", Some("month")),
        ("tháng sau nữa", "2025-04-01 00:00:00", Some("month")),
        ("tháng tới nữa", "2025-04-01 00:00:00", Some("month")),
        ("thang toi", "2025-03-01 00:00:00", Some("month")),
        ("tháng trước", "2025-01-01 00:00:00", Some("month")),
        ("tháng vừa rồi", "2025-01-01 00:00:00", Some("month")),
        ("tháng rồi", "2025-01-01 00:00:00", Some("month")),
        ("tháng qua", "2025-01-01 00:00:00", Some("month")),
        ("tháng trước nữa", "2024-12-01 00:00:00", Some("month")),
        ("thang truoc", "2025-01-01 00:00:00", Some("month")),
        ("năm nay", "2025-02-01 00:00:00", None),
        ("năm hiện tại", "2025-02-01 00:00:00", None),
        ("nam nay", "2025-02-01 00:00:00", None),
        ("năm sau", "2026-02-01 00:00:00", None),
        ("sang năm", "2026-02-01 00:00:00", None),
        ("năm tới", "2026-02-01 00:00:00", None),
        ("năm sắp tới", "2026-02-01 00:00:00", None),
        ("năm kế tiếp", "2026-02-01 00:00:00", None),
        ("năm tiếp theo", "2026-02-01 00:00:00", None),
        ("năm sau nữa", "2027-02-01 00:00:00", None),
        ("năm tới nữa", "2027-02-01 00:00:00", None),
        ("nam sau", "2026-02-01 00:00:00", None),
        ("nam toi", "2026-02-01 00:00:00", None),
        ("năm trước", "2024-02-01 00:00:00", None),
        ("năm ngoái", "2024-02-01 00:00:00", None),
        ("năm vừa rồi", "2024-02-01 00:00:00", None),
        ("năm rồi", "2024-02-01 00:00:00", None),
        ("năm qua", "2024-02-01 00:00:00", None),
        ("năm trước nữa", "2023-02-01 00:00:00", None),
        ("năm kia", "2023-02-01 00:00:00", None),
        ("năm kìa", "2022-02-01 00:00:00", None),
        ("nam truoc", "2024-02-01 00:00:00", None),
        ("nam ngoai", "2024-02-01 00:00:00", None),
        ("cuối tuần", "2025-02-09 00:00:00", None),
        ("dịp cuối tuần", "2025-02-09 00:00:00", None),
        ("cuối tuần này", "2025-02-09 00:00:00", None),
        ("cuối tuần tới", "2025-02-09 00:00:00", None),
        ("cuối tuần sắp tới", "2025-02-09 00:00:00", None),
        ("cuối tuần sau nữa", "2025-02-16 00:00:00", None),
        ("cuối tuần tới nữa", "2025-02-16 00:00:00", None),
        ("cuối tuần trước", "2025-02-02 00:00:00", None),
        ("cuối tuần vừa rồi", "2025-02-02 00:00:00", None),
        ("cuối tuần rồi", "2025-02-02 00:00:00", None),
        ("cuối tuần qua", "2025-02-02 00:00:00", None),
        ("cuối tuần vừa qua", "2025-02-02 00:00:00", None),
        ("cuoi tuan", "2025-02-09 00:00:00", None),
    ] {
        let m = assert_full_dt(&p, &o, text, expected);
        assert_eq!(m.range_type, expected_range_type, "range_type for `{text}`");
    }
}

#[test]
fn months_all_twelve_and_variants() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        ("tháng 1", "2026-01-01 00:00:00"),
        ("tháng 01", "2026-01-01 00:00:00"),
        ("tháng 2", "2025-02-01 00:00:00"),
        ("tháng 3", "2025-03-01 00:00:00"),
        ("tháng 4", "2025-04-01 00:00:00"),
        ("tháng 5", "2025-05-01 00:00:00"),
        ("tháng 6", "2025-06-01 00:00:00"),
        ("tháng 7", "2025-07-01 00:00:00"),
        ("tháng 8", "2025-08-01 00:00:00"),
        ("tháng 9", "2025-09-01 00:00:00"),
        ("tháng 09", "2025-09-01 00:00:00"),
        ("tháng 10", "2025-10-01 00:00:00"),
        ("tháng 11", "2025-11-01 00:00:00"),
        ("tháng 12", "2025-12-01 00:00:00"),
        ("thang 1", "2026-01-01 00:00:00"),
        ("thang 6", "2025-06-01 00:00:00"),
        ("thang 12", "2025-12-01 00:00:00"),
        ("tháng một", "2026-01-01 00:00:00"),
        ("tháng giêng", "2026-01-01 00:00:00"),
        ("tháng hai", "2025-02-01 00:00:00"),
        ("tháng ba", "2025-03-01 00:00:00"),
        ("tháng tư", "2025-04-01 00:00:00"),
        ("tháng bốn", "2025-04-01 00:00:00"),
        ("thg 3", "2025-03-01 00:00:00"),
        ("thg. 12", "2025-12-01 00:00:00"),
        ("tháng năm", "2025-05-01 00:00:00"),
        ("tháng sáu", "2025-06-01 00:00:00"),
        ("tháng bảy", "2025-07-01 00:00:00"),
        ("tháng tám", "2025-08-01 00:00:00"),
        ("tháng chín", "2025-09-01 00:00:00"),
        ("tháng mười", "2025-10-01 00:00:00"),
        ("tháng mười một", "2025-11-01 00:00:00"),
        ("tháng mười hai", "2025-12-01 00:00:00"),
        ("tháng chạp", "2025-12-01 00:00:00"),
        ("thang mot", "2026-01-01 00:00:00"),
        ("thang gieng", "2026-01-01 00:00:00"),
        ("thang hai", "2025-02-01 00:00:00"),
        ("thang ba", "2025-03-01 00:00:00"),
        ("thang tu", "2025-04-01 00:00:00"),
        ("thang nam", "2025-05-01 00:00:00"),
        ("thang bay", "2025-07-01 00:00:00"),
        ("thang tam", "2025-08-01 00:00:00"),
        ("thang chin", "2025-09-01 00:00:00"),
        ("thang muoi", "2025-10-01 00:00:00"),
        ("thang muoi mot", "2025-11-01 00:00:00"),
        ("thang muoi hai", "2025-12-01 00:00:00"),
        ("thang chap", "2025-12-01 00:00:00"),
    ] {
        let m = assert_full_dt(&p, &o, text, expected);
        assert_eq!(m.range_type, Some("month"), "range_type for `{text}`");
    }

    for (text, expected) in [
        ("tháng 3 năm 2026", "2026-03-01 00:00:00"),
        ("tháng 3, năm 2026", "2026-03-01 00:00:00"),
        ("tháng 3 2026", "2026-03-01 00:00:00"),
        ("tháng 3/2026", "2026-03-01 00:00:00"),
        ("tháng 3-2026", "2026-03-01 00:00:00"),
        ("tháng ba/2026", "2026-03-01 00:00:00"),
        ("thg 3/2026", "2026-03-01 00:00:00"),
        ("T3/2026", "2026-03-01 00:00:00"),
        ("t12-2026", "2026-12-01 00:00:00"),
        ("T05/2026", "2026-05-01 00:00:00"),
    ] {
        let m = assert_full_dt(&p, &o, text, expected);
        assert_eq!(m.range_type, None, "monthYear range_type for `{text}`");
    }
}

#[test]
fn calendar_dates_and_locale_numeric() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        ("ngày 15 tháng 3", "2025-03-15 00:00:00"),
        ("15 tháng 3", "2025-03-15 00:00:00"),
        ("ngày 8 tháng 2", "2025-02-08 00:00:00"),
        ("ngày 7 tháng 2", "2026-02-07 00:00:00"),
        ("ngày 5 tháng 1", "2026-01-05 00:00:00"),
        ("ngày 29 tháng 2", "2028-02-29 00:00:00"),
        ("ngày 29 tháng 2 năm 2024", "2024-02-29 00:00:00"),
        ("ngày 15 tháng 3 năm 2026", "2026-03-15 00:00:00"),
        ("15 tháng 3 năm 2026", "2026-03-15 00:00:00"),
        ("ngày 1 tháng giêng", "2026-01-01 00:00:00"),
        ("ngày 30 tháng chạp", "2025-12-30 00:00:00"),
        ("ngày 20 tháng mười một", "2025-11-20 00:00:00"),
        ("ngày 2 tháng chín năm 2025", "2025-09-02 00:00:00"),
        ("ngày 15 tháng năm năm 2026", "2026-05-15 00:00:00"),
        ("ngay 15 thang 3 nam 2026", "2026-03-15 00:00:00"),
        ("15 thang 3", "2025-03-15 00:00:00"),
        ("hôm 15 tháng 3", "2025-03-15 00:00:00"),
        ("mùng 1 tháng 5", "2025-05-01 00:00:00"),
        ("mồng 2 tháng 9", "2025-09-02 00:00:00"),
        ("ngày mùng 5 tháng 3", "2025-03-05 00:00:00"),
        ("15 thg 3", "2025-03-15 00:00:00"),
        ("15 thg. 3", "2025-03-15 00:00:00"),
        ("ngày 15 thg 3 năm 2026", "2026-03-15 00:00:00"),
        ("15 tháng 3, 2026", "2026-03-15 00:00:00"),
        ("ngày 15 tháng 3 2026", "2026-03-15 00:00:00"),
        ("ngày mười lăm tháng ba", "2025-03-15 00:00:00"),
        ("ngày hai mươi mốt tháng năm", "2025-05-21 00:00:00"),
        ("ngày ba mươi mốt tháng giêng", "2026-01-31 00:00:00"),
        ("ngày hai mốt tháng ba", "2025-03-21 00:00:00"),
        ("ngày hai tư tháng tư", "2025-04-24 00:00:00"),
        ("ngày hai lăm tháng mười hai", "2025-12-25 00:00:00"),
        // Month-first (vi_monthDay)
        ("tháng 3 ngày 15", "2025-03-15 00:00:00"),
        ("tháng 3, ngày 15", "2025-03-15 00:00:00"),
        ("tháng 5 mùng 1", "2025-05-01 00:00:00"),
        ("tháng 3 ngày 15 năm 2026", "2026-03-15 00:00:00"),
        ("tháng ba ngày hai mươi, 2026", "2026-03-20 00:00:00"),
        // Day/Month slash forms (vi_daySlashMonth)
        ("ngày 5/3", "2025-03-05 00:00:00"),
        ("hôm 5/1", "2026-01-05 00:00:00"),
        ("mùng 1/5", "2025-05-01 00:00:00"),
        ("mồng 2/9", "2025-09-02 00:00:00"),
        ("ngày 15/10", "2025-10-15 00:00:00"),
        // Standalone day
        ("ngày 10", "2025-02-10 00:00:00"),
        ("ngay 10", "2025-02-10 00:00:00"),
        ("ngày 8", "2025-03-08 00:00:00"),
        ("ngày 5", "2025-03-05 00:00:00"),
        ("ngày 31", "2025-03-31 00:00:00"),
        ("mùng 1", "2025-03-01 00:00:00"),
        ("mồng 15", "2025-02-15 00:00:00"),
        ("ngày mùng 5", "2025-03-05 00:00:00"),
        ("hôm mùng 1", "2025-03-01 00:00:00"),
        ("hôm 15", "2025-02-15 00:00:00"),
        ("ngày hai mươi", "2025-02-20 00:00:00"),
        // Standalone year
        ("năm 2026", "2026-02-01 00:00:00"),
        ("nam 2026", "2026-02-01 00:00:00"),
        // Locale numeric dates (DD/MM/YYYY, DD-MM-YYYY, DD.MM.YYYY, 2-digit years, DD/MM, YYYY[./-]MM[./-]DD)
        ("15/03/2025", "2025-03-15 00:00:00"),
        ("05/03/2025", "2025-03-05 00:00:00"),
        ("5/3/2025", "2025-03-05 00:00:00"),
        ("15/03/25", "2025-03-15 00:00:00"),
        ("15/03/99", "1999-03-15 00:00:00"),
        ("01/01/70", "1970-01-01 00:00:00"),
        ("01/01/69", "2069-01-01 00:00:00"),
        ("15-03-2025", "2025-03-15 00:00:00"),
        ("05-03-2025", "2025-03-05 00:00:00"),
        ("15-03-25", "2025-03-15 00:00:00"),
        ("15.03.2025", "2025-03-15 00:00:00"),
        ("05.03.2025", "2025-03-05 00:00:00"),
        ("15.03.25", "2025-03-15 00:00:00"),
        ("15/03", "2025-03-15 00:00:00"),
        ("05/01", "2026-01-05 00:00:00"),
        ("20/10", "2025-10-20 00:00:00"),
        ("15/3", "2025-03-15 00:00:00"),
        ("25/1", "2026-01-25 00:00:00"),
        ("31/3", "2025-03-31 00:00:00"),
        ("29/02/2024", "2024-02-29 00:00:00"),
        ("2025-03-15", "2025-03-15 00:00:00"),
        ("2025/03/15", "2025-03-15 00:00:00"),
        ("2025.03.15", "2025-03-15 00:00:00"),
        // Nth weekday of month (vi_nthWeekday)
        ("thứ hai đầu tiên của tháng 3", "2025-03-03 00:00:00"),
        ("thứ hai tuần đầu của tháng 3", "2025-03-03 00:00:00"),
        ("thứ hai thứ ba của tháng 3", "2025-03-17 00:00:00"),
        ("ngày thứ 2 thứ 3 trong tháng ba", "2025-03-17 00:00:00"),
        ("chủ nhật thứ hai tháng 5", "2025-05-11 00:00:00"),
        ("thứ hai cuối cùng của tháng 2", "2025-02-24 00:00:00"),
        ("thứ sáu cuối tháng 2", "2025-02-28 00:00:00"),
        ("thứ hai đầu tiên của tháng 1", "2026-01-05 00:00:00"),
        ("thứ hai đầu tiên của tháng 2", "2026-02-02 00:00:00"),
    ] {
        assert_full_dt(&p, &o, text, expected);
    }

    // Standalone day 31 from a 30-day month advances past the 30-day month to May 31.
    let mut apr_o = opts();
    apr_o.reference = "2025-04-30T00:00:00".parse().unwrap();
    assert_full_dt(&p, &apr_o, "ngày 31", "2025-05-31 00:00:00");
}

#[test]
fn offsets_and_within_days() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        ("1 ngày nữa", "2025-02-09 00:00:00"),
        ("3 ngày nữa", "2025-02-11 00:00:00"),
        ("3 ngày sau", "2025-02-11 00:00:00"),
        ("3 ngày tới", "2025-02-11 00:00:00"),
        ("3 ngày sắp tới", "2025-02-11 00:00:00"),
        ("3 ngày kế tiếp", "2025-02-11 00:00:00"),
        ("3 ngày tiếp theo", "2025-02-11 00:00:00"),
        ("3 ngày kể từ hôm nay", "2025-02-11 00:00:00"),
        ("3 ngày kể từ bây giờ", "2025-02-11 00:00:00"),
        ("3 ngày từ bây giờ", "2025-02-11 00:00:00"),
        ("3 ngày từ nay", "2025-02-11 00:00:00"),
        ("3 ngày từ giờ", "2025-02-11 00:00:00"),
        ("trong 3 ngày nữa", "2025-02-11 00:00:00"),
        ("sau 3 ngày", "2025-02-11 00:00:00"),
        ("sau 3 ngày nữa", "2025-02-11 00:00:00"),
        ("3 hôm nữa", "2025-02-11 00:00:00"),
        ("3 bữa nữa", "2025-02-11 00:00:00"),
        ("hai ngày nữa", "2025-02-10 00:00:00"),
        ("mười lăm ngày nữa", "2025-02-23 00:00:00"),
        ("hai mươi ngày nữa", "2025-02-28 00:00:00"),
        ("một trăm ngày nữa", "2025-05-19 00:00:00"),
        ("3 ngay nua", "2025-02-11 00:00:00"),
        ("3 ngay sau", "2025-02-11 00:00:00"),
        ("sau 3 ngay", "2025-02-11 00:00:00"),
        ("30 ngày nữa", "2025-03-10 00:00:00"),
        ("1 tuần nữa", "2025-02-15 00:00:00"),
        ("2 tuần nữa", "2025-02-22 00:00:00"),
        ("2 tuần lễ nữa", "2025-02-22 00:00:00"),
        ("2 tuần sắp tới", "2025-02-22 00:00:00"),
        ("2 tuần sau", "2025-02-22 00:00:00"),
        ("sau 2 tuần", "2025-02-22 00:00:00"),
        ("sau 2 tuần lễ", "2025-02-22 00:00:00"),
        ("2 tuan nua", "2025-02-22 00:00:00"),
        ("1 tháng nữa", "2025-03-01 00:00:00"),
        ("2 tháng nữa", "2025-04-01 00:00:00"),
        ("2 tháng sau", "2025-04-01 00:00:00"),
        ("2 tháng tới", "2025-04-01 00:00:00"),
        ("sau 2 tháng", "2025-04-01 00:00:00"),
        ("2 thang nua", "2025-04-01 00:00:00"),
        ("11 tháng nữa", "2026-01-01 00:00:00"),
        ("1 năm nữa", "2026-02-01 00:00:00"),
        ("2 năm nữa", "2027-02-01 00:00:00"),
        ("hai năm nữa", "2027-02-01 00:00:00"),
        ("2 năm sau", "2027-02-01 00:00:00"),
        ("2 năm tới", "2027-02-01 00:00:00"),
        ("sau 2 năm", "2027-02-01 00:00:00"),
        ("2 nam nua", "2027-02-01 00:00:00"),
        // Past offsets
        ("1 ngày trước", "2025-02-07 00:00:00"),
        ("3 ngày trước", "2025-02-05 00:00:00"),
        ("3 ngày trước đây", "2025-02-05 00:00:00"),
        ("3 hôm trước", "2025-02-05 00:00:00"),
        ("2 bữa trước", "2025-02-06 00:00:00"),
        ("trăm ngày trước", "2024-10-31 00:00:00"),
        ("cách đây 3 ngày", "2025-02-05 00:00:00"),
        ("3 ngay truoc", "2025-02-05 00:00:00"),
        ("cach day 3 ngay", "2025-02-05 00:00:00"),
        ("10 ngày trước", "2025-01-29 00:00:00"),
        ("1 tuần trước", "2025-02-01 00:00:00"),
        ("2 tuần trước", "2025-01-25 00:00:00"),
        ("2 tuần về trước", "2025-01-25 00:00:00"),
        ("cách đây 2 tuần", "2025-01-25 00:00:00"),
        ("cách đây 2 tuần lễ", "2025-01-25 00:00:00"),
        ("2 tuan truoc", "2025-01-25 00:00:00"),
        ("1 tháng trước", "2025-01-01 00:00:00"),
        ("3 tháng trước", "2024-11-01 00:00:00"),
        ("cách đây 3 tháng", "2024-11-01 00:00:00"),
        ("3 thang truoc", "2024-11-01 00:00:00"),
        ("2 năm trước", "2023-02-01 00:00:00"),
        ("cách đây 2 năm", "2023-02-01 00:00:00"),
        ("cách đây hai năm", "2023-02-01 00:00:00"),
        ("2 nam truoc", "2023-02-01 00:00:00"),
    ] {
        assert_full_dt(&p, &o, text, expected);
    }

    for (text, expected_days) in [
        ("trong vòng 3 ngày", 4),
        ("trong vong 5 ngay", 6),
        ("trong vòng 2 tuần", 15),
        ("trong vòng 1 tuần lễ tới", 8),
        ("trong vòng 3 hôm", 4),
        ("trong vòng 3 ngày tới", 4),
        ("trong vòng 3 ngày sắp tới", 4),
        ("trong vòng 3 ngày này", 4),
        ("trong 3 ngày tới", 4),
        ("trong khoảng 5 ngày sắp tới", 6),
        ("trong 2 tuần tiếp theo", 15),
        ("trong 4 ngày kế tiếp", 5),
        ("trong 3 ngày", 4),
        ("trong 2 tuần", 15),
    ] {
        let m = assert_full_dt(&p, &o, text, "2025-02-08 00:00:00");
        assert_eq!(m.range_days, Some(expected_days), "range_days for `{text}`");
    }
}

#[test]
fn time_expressions_and_meridiems() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        // Colon time & threshold around 11:05
        ("14:30", "2025-02-08 14:30:00"),
        ("14:30:45", "2025-02-08 14:30:00"),
        ("11:06", "2025-02-08 11:06:00"),
        ("11:05", "2025-02-09 11:05:00"),
        ("08:15", "2025-02-09 08:15:00"),
        ("8:30 sáng", "2025-02-09 08:30:00"),
        ("12:30 trưa", "2025-02-08 12:30:00"),
        ("3:15 chiều", "2025-02-08 15:15:00"),
        ("3:15:30 chiều", "2025-02-08 15:15:00"),
        ("8:30 tối", "2025-02-08 20:30:00"),
        ("11:30 đêm", "2025-02-08 23:30:00"),
        // am / pm / a.m. / p.m. / sa / ch
        ("3pm", "2025-02-08 15:00:00"),
        ("3 pm", "2025-02-08 15:00:00"),
        ("3:30pm", "2025-02-08 15:30:00"),
        ("3:30 p.m.", "2025-02-08 15:30:00"),
        ("8am", "2025-02-09 08:00:00"),
        ("8:15 a.m.", "2025-02-09 08:15:00"),
        ("12pm", "2025-02-08 12:00:00"),
        ("12am", "2025-02-09 00:00:00"),
        ("8 giờ am", "2025-02-09 08:00:00"),
        ("3 giờ p.m.", "2025-02-08 15:00:00"),
        ("8:30 sa", "2025-02-09 08:30:00"),
        ("3:15 ch", "2025-02-08 15:15:00"),
        // h / g compact formats
        ("15h", "2025-02-08 15:00:00"),
        ("14h30", "2025-02-08 14:30:00"),
        ("14h30p", "2025-02-08 14:30:00"),
        ("14h30 phút", "2025-02-08 14:30:00"),
        ("3h30 chiều", "2025-02-08 15:30:00"),
        ("14g30", "2025-02-08 14:30:00"),
        ("8g30p sáng", "2025-02-09 08:30:00"),
        ("3g chiều", "2025-02-08 15:00:00"),
        // N giờ [MM [phút]] + written numbers / đúng / tròn / giây
        ("15 giờ", "2025-02-08 15:00:00"),
        ("15 giờ đúng", "2025-02-08 15:00:00"),
        ("9 giờ tròn sáng", "2025-02-09 09:00:00"),
        ("15 gio", "2025-02-08 15:00:00"),
        ("9 giờ", "2025-02-09 09:00:00"),
        ("9 gio", "2025-02-09 09:00:00"),
        ("0 giờ", "2025-02-09 00:00:00"),
        ("không giờ", "2025-02-09 00:00:00"),
        ("không giờ ba mươi phút", "2025-02-09 00:30:00"),
        ("mười bốn giờ ba mươi phút", "2025-02-08 14:30:00"),
        ("hai mươi hai giờ hai mươi lăm", "2025-02-08 22:25:00"),
        ("chín giờ lẻ năm phút", "2025-02-09 09:05:00"),
        ("chín giờ linh 5", "2025-02-09 09:05:00"),
        ("14 giờ 30 phút", "2025-02-08 14:30:00"),
        ("14 giờ 30 phút 45 giây", "2025-02-08 14:30:00"),
        ("14 giờ 30", "2025-02-08 14:30:00"),
        ("14 gio 30 phut", "2025-02-08 14:30:00"),
        ("14 gio 30", "2025-02-08 14:30:00"),
        ("8 giờ 5 phút", "2025-02-09 08:05:00"),
        ("0 giờ 30 phút", "2025-02-09 00:30:00"),
        ("23 giờ 59 phút", "2025-02-08 23:59:00"),
        // With meridiems
        ("8 giờ sáng", "2025-02-09 08:00:00"),
        ("8 gio sang", "2025-02-09 08:00:00"),
        ("8 giờ 15 phút sáng", "2025-02-09 08:15:00"),
        ("11 giờ trưa", "2025-02-09 11:00:00"),
        ("12 giờ trưa", "2025-02-08 12:00:00"),
        ("1 giờ trưa", "2025-02-08 13:00:00"),
        ("12 gio trua", "2025-02-08 12:00:00"),
        ("12 giờ 30 phút trưa", "2025-02-08 12:30:00"),
        ("2 giờ 30 chiều", "2025-02-08 14:30:00"),
        ("2 giờ 30 phút chiều", "2025-02-08 14:30:00"),
        ("3 giờ chiều", "2025-02-08 15:00:00"),
        ("3 gio chieu", "2025-02-08 15:00:00"),
        ("4 giờ 20 phút chiều", "2025-02-08 16:20:00"),
        ("5 giờ tối", "2025-02-08 17:00:00"),
        ("7 giờ tối", "2025-02-08 19:00:00"),
        ("7 gio toi", "2025-02-08 19:00:00"),
        ("9 giờ 45 phút tối", "2025-02-08 21:45:00"),
        ("11 giờ tối", "2025-02-08 23:00:00"),
        ("10 giờ đêm", "2025-02-08 22:00:00"),
        ("12 giờ đêm", "2025-02-09 00:00:00"),
        ("1 giờ đêm", "2025-02-09 01:00:00"),
        ("10 gio dem", "2025-02-08 22:00:00"),
        // Half past (rưỡi) including bare N rưỡi and Nh rưỡi
        ("14 giờ rưỡi", "2025-02-08 14:30:00"),
        ("mười bốn giờ rưỡi", "2025-02-08 14:30:00"),
        ("14h rưỡi", "2025-02-08 14:30:00"),
        ("3h rưỡi chiều", "2025-02-08 15:30:00"),
        ("ba rưỡi", "2025-02-09 03:30:00"),
        ("3 rưỡi chiều", "2025-02-08 15:30:00"),
        ("12 rưỡi trưa", "2025-02-08 12:30:00"),
        ("14 gio ruoi", "2025-02-08 14:30:00"),
        ("8 giờ rưỡi sáng", "2025-02-09 08:30:00"),
        ("12 giờ rưỡi trưa", "2025-02-08 12:30:00"),
        ("3 giờ rưỡi chiều", "2025-02-08 15:30:00"),
        ("3 gio ruoi chieu", "2025-02-08 15:30:00"),
        ("9 giờ rưỡi tối", "2025-02-08 21:30:00"),
        // Less / to the hour (kém)
        ("15 giờ kém 15", "2025-02-08 14:45:00"),
        ("mười lăm giờ kém mười lăm", "2025-02-08 14:45:00"),
        ("15h kém 15", "2025-02-08 14:45:00"),
        ("4h kém 10 chiều", "2025-02-08 15:50:00"),
        ("15 giờ kém 15 phút", "2025-02-08 14:45:00"),
        ("12 giờ kém 10", "2025-02-08 11:50:00"),
        ("10 giờ kém 20", "2025-02-09 09:40:00"),
        ("1 giờ kém 10", "2025-02-09 00:50:00"),
        ("9 giờ kém 15 sáng", "2025-02-09 08:45:00"),
        ("4 giờ kém 15 chiều", "2025-02-08 15:45:00"),
        ("8 giờ kém 5 tối", "2025-02-08 19:55:00"),
        ("14 gio kem 10", "2025-02-08 13:50:00"),
        // Period-first forms (vi_periodTime, vi_periodHourMin, vi_periodBareHour)
        ("sáng lúc 8 giờ", "2025-02-09 08:00:00"),
        ("buổi sáng lúc 8 giờ 30 phút", "2025-02-09 08:30:00"),
        ("buổi sáng sớm 6 giờ", "2025-02-09 06:00:00"),
        ("rạng sáng mai 2 giờ", "2025-02-09 02:00:00"),
        ("chiều nay hồi 3 giờ đúng", "2025-02-08 15:00:00"),
        ("tối mai khoảng 8 giờ 15", "2025-02-09 20:15:00"),
        ("đêm khuya tầm 11 giờ tròn", "2025-02-08 23:00:00"),
        ("ban đêm 10 giờ", "2025-02-08 22:00:00"),
        ("sáng mai lúc 8", "2025-02-09 08:00:00"),
        ("chiều nay tầm 3", "2025-02-08 15:00:00"),
        ("tối mai khoảng 9", "2025-02-09 21:00:00"),
        ("chiều mai 3 giờ rưỡi", "2025-02-09 15:30:00"),
        ("tối nay 8 giờ kém 15", "2025-02-08 19:45:00"),
        ("chiều nay lúc 4h rưỡi", "2025-02-08 16:30:00"),
        ("sáng mai 8:30", "2025-02-09 08:30:00"),
        ("chiều nay 3h30", "2025-02-08 15:30:00"),
        ("tối mai 8h", "2025-02-09 20:00:00"),
        ("chiều mai 3g15p", "2025-02-09 15:15:00"),
        ("tối nay nửa đêm", "2025-02-08 00:00:00"),
        ("sáng 8 giờ am", "2025-02-09 08:00:00"),
        ("chiều 3 giờ p.m.", "2025-02-08 15:00:00"),
        // Noon & midnight
        ("trưa", "2025-02-08 12:00:00"),
        ("trua", "2025-02-08 12:00:00"),
        ("giữa trưa", "2025-02-08 12:00:00"),
        ("chính trưa", "2025-02-08 12:00:00"),
        ("buổi trưa", "2025-02-08 12:00:00"),
        ("nửa đêm", "2025-02-09 00:00:00"),
        ("nua dem", "2025-02-09 00:00:00"),
        ("nửa khuya", "2025-02-09 00:00:00"),
        ("nua khuya", "2025-02-09 00:00:00"),
        ("nửa đêm nay", "2025-02-08 00:00:00"),
    ] {
        assert_full_dt(&p, &o, text, expected);
    }
}

#[test]
fn native_digits_and_utf8_spans() {
    let p = Parser::default();
    let mut o = opts();

    let sentence = "😀 Hẹn gặp ngày mai lúc 10 giờ 30 phút nhé!";
    let m = assert_dt(&p, &o, sentence, "2025-02-09 10:30:00");
    assert_eq!(&sentence[m.start..m.end], "ngày mai lúc 10 giờ 30 phút");

    // Non-ASCII digits normalized transparently with original UTF-8 byte offsets preserved.
    assert_full_dt(&p, &o, "ngày ١٥ tháng ٣", "2025-03-15 00:00:00");
    assert_full_dt(&p, &o, "۱۴:۳۰", "2025-02-08 14:30:00");
    assert_full_dt(&p, &o, "३ ngày nữa", "2025-02-11 00:00:00");

    o.range = true;
    let multi = "９😀 ３ ngày nữa; 😀 １２ ngày nữa; kết thúc";
    let mut results = p.parse(multi, &o).unwrap();
    results.sort_by_key(|r| r.start);
    let spans: Vec<_> = results
        .iter()
        .map(|r| {
            assert!(multi.is_char_boundary(r.start) && multi.is_char_boundary(r.end));
            &multi[r.start..r.end]
        })
        .collect();
    assert_eq!(spans, ["３ ngày nữa", "１２ ngày nữa"]);
    assert_eq!(results[0].date.to_string(), "2025-02-11 00:00:00");
    assert_eq!(results[1].date.to_string(), "2025-02-20 00:00:00");

    // Duplicate language codes must not duplicate matches.
    let baseline = p.parse(multi, &o).unwrap();
    o.languages = &["vi", "vi", "universal", "universal"];
    assert_eq!(p.parse(multi, &o).unwrap(), baseline);
}

#[test]
fn composition_date_weekday_anchor_time() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        // Relative day + time
        ("ngày mai lúc 14 giờ 30 phút", "2025-02-09 14:30:00"),
        ("ngày mai 14:30", "2025-02-09 14:30:00"),
        ("14 giờ 30 phút ngày mai", "2025-02-09 14:30:00"),
        ("mai lúc 9 giờ", "2025-02-09 09:00:00"),
        ("hôm nay lúc 9 giờ tối", "2025-02-08 21:00:00"),
        ("9 giờ tối hôm nay", "2025-02-08 21:00:00"),
        ("8 giờ sáng mai", "2025-02-09 08:00:00"),
        ("3 giờ chiều mai", "2025-02-09 15:00:00"),
        ("9 giờ tối hôm qua", "2025-02-07 21:00:00"),
        ("ngày kia lúc 16 giờ rưỡi", "2025-02-10 16:30:00"),
        ("trưa ngày mai", "2025-02-09 12:00:00"),
        ("giữa trưa ngày mai", "2025-02-09 12:00:00"),
        ("chính trưa mai", "2025-02-09 12:00:00"),
        ("nửa đêm ngày mai", "2025-02-09 00:00:00"),
        ("nửa đêm mai", "2025-02-09 00:00:00"),
        // Glue variants (hồi, tầm, khoảng, @, comma, đúng)
        ("ngày mai hồi 9 giờ", "2025-02-09 09:00:00"),
        ("thứ hai tầm 10 giờ", "2025-02-10 10:00:00"),
        ("ngày mai khoảng 14 giờ", "2025-02-09 14:00:00"),
        ("ngày mai @ 14:30", "2025-02-09 14:30:00"),
        ("15/03/2025, 14:30", "2025-03-15 14:30:00"),
        ("ngày mai đúng 8 giờ sáng", "2025-02-09 08:00:00"),
        // Bare "năm" after hour must not become :05 when followed by "năm sau"
        ("chín giờ năm sau", "2026-02-01 09:00:00"),
        // Calendar date + time
        ("ngày 15 tháng 3 lúc 10 giờ 30 phút", "2025-03-15 10:30:00"),
        (
            "ngày 15 tháng 3 năm 2026 vào lúc 8 giờ sáng",
            "2026-03-15 08:00:00",
        ),
        ("15/03/2025 14:30", "2025-03-15 14:30:00"),
        ("15/03/2025 lúc 9 giờ tối", "2025-03-15 21:00:00"),
        (
            "thứ hai thứ ba của tháng 3 lúc 15 giờ",
            "2025-03-17 15:00:00",
        ),
        // Anchor + weekday / month / year + time
        ("thứ hai tuần sau lúc 9 giờ", "2025-02-10 09:00:00"),
        ("thứ sáu tuần trước lúc 16 giờ 30", "2025-01-31 16:30:00"),
        ("thứ tư tuần này lúc 10 giờ", "2025-02-05 10:00:00"),
        ("cuối tuần lúc 10 giờ", "2025-02-09 10:00:00"),
        ("tháng 5 năm sau", "2026-05-01 00:00:00"),
        ("tháng 12 năm ngoái", "2024-12-01 00:00:00"),
        ("ngày 15 tháng sáu", "2025-06-15 00:00:00"),
        ("ngày 15 tháng sau", "2025-03-15 00:00:00"),
        ("ngày 15 tháng tới", "2025-03-15 00:00:00"),
        ("ngày 15 tháng trước", "2025-01-15 00:00:00"),
        ("ngày 15 tháng 3 năm sau", "2026-03-15 00:00:00"),
        ("thứ hai tháng 2 lúc 9 giờ", "2025-02-03 09:00:00"),
        ("thứ hai của tháng 2 lúc 9 giờ", "2025-02-03 09:00:00"),
        ("thứ hai tháng sau lúc 14 giờ", "2025-03-03 14:00:00"),
        // Weekday + date + time
        ("thứ hai ngày 10 tháng 2 lúc 15 giờ", "2025-02-10 15:00:00"),
        (
            "thứ ba ngày 11 tháng 2 năm 2025 lúc 8 giờ 30 sáng",
            "2025-02-11 08:30:00",
        ),
    ] {
        assert_full_dt(&p, &o, text, expected);
    }
}

#[test]
fn range_mode_and_week_start() {
    let p = Parser::default();
    let mut o = opts();
    o.range = true;

    // Week anchors with week_start = 7 vs week_start = 1
    for (ws, this_span, next_span, prev_span) in [
        (
            7u8,
            (ymd(2025, 2, 2), ymd(2025, 2, 8)),
            (ymd(2025, 2, 9), ymd(2025, 2, 15)),
            (ymd(2025, 1, 26), ymd(2025, 2, 1)),
        ),
        (
            1u8,
            (ymd(2025, 2, 3), ymd(2025, 2, 9)),
            (ymd(2025, 2, 10), ymd(2025, 2, 16)),
            (ymd(2025, 1, 27), ymd(2025, 2, 2)),
        ),
    ] {
        o.week_start = ws;
        for (phrase, (start_d, end_d)) in [
            ("tuần này", this_span),
            ("tuần sau", next_span),
            ("tuần trước", prev_span),
        ] {
            let expanded = p.parse(phrase, &o).unwrap();
            assert_eq!(expanded.len(), 7, "{phrase} ws={ws}");
            assert_eq!(expanded[0].date.date(), start_d, "{phrase} ws={ws}");
            assert_eq!(expanded[6].date.date(), end_d, "{phrase} ws={ws}");
            let compact = p.parse_ranges(phrase, &o).unwrap();
            assert_eq!(compact.len(), 1);
            assert_eq!(compact[0].date.date(), start_d);
            assert_eq!(compact[0].range_days, Some(7));
        }
    }

    // Month ranges
    o.week_start = 7;
    for (phrase, expected_start, expected_days) in [
        ("tháng này", "2025-02-01 00:00:00", 28),
        ("tháng sau", "2025-03-01 00:00:00", 31),
        ("tháng 4", "2025-04-01 00:00:00", 30),
    ] {
        let expanded = p.parse(phrase, &o).unwrap();
        assert_eq!(expanded.len(), expected_days as usize, "{phrase}");
        assert_eq!(expanded[0].date.to_string(), expected_start, "{phrase}");
        let compact = p.parse_ranges(phrase, &o).unwrap();
        assert_eq!(compact[0].range_days, Some(expected_days));
    }

    // Leap-year February length
    let mut leap_o = o.clone();
    leap_o.reference = "2024-02-08T11:05:00".parse().unwrap();
    assert_eq!(p.parse("tháng này", &leap_o).unwrap().len(), 29);
    assert_eq!(
        p.parse_ranges("tháng này", &leap_o).unwrap()[0].range_days,
        Some(29)
    );

    // Within N days
    assert_eq!(p.parse("trong vòng 0 ngày", &o).unwrap().len(), 1);
    let within_3 = p.parse("trong vòng 3 ngày", &o).unwrap();
    assert_eq!(within_3.len(), 4);
    assert_eq!(within_3[0].date.date(), ymd(2025, 2, 8));
    assert_eq!(within_3[3].date.date(), ymd(2025, 2, 11));
    assert_eq!(
        p.parse_ranges("trong vòng 3 ngày", &o).unwrap()[0].range_days,
        Some(4)
    );

    // Compact ranges respect offset_minutes
    for offset in [-90, 1440] {
        o.offset_minutes = offset;
        assert_eq!(
            p.parse_ranges("tuần sau", &o).unwrap()[0].date,
            p.parse("tuần sau", &o).unwrap()[0].date
        );
    }
    o.offset_minutes = 0;

    // Multi-match document order (sort by start!)
    let doc = "Họp ngày mai lúc 9 giờ sáng và báo cáo vào thứ sáu tuần sau lúc 15:30.";
    let mut multi = p.parse(doc, &o).unwrap();
    multi.sort_by_key(|m| m.start);
    assert_eq!(multi.len(), 2);
    assert_eq!(
        &doc[multi[0].start..multi[0].end],
        "ngày mai lúc 9 giờ sáng"
    );
    assert_eq!(multi[0].date.to_string(), "2025-02-09 09:00:00");
    assert_eq!(
        &doc[multi[1].start..multi[1].end],
        "thứ sáu tuần sau lúc 15:30"
    );
    assert_eq!(multi[1].date.to_string(), "2025-02-14 15:30:00");

    // Previous/current calendar week weekday sensitivity to week_start (ref = Wed Feb 12)
    o.reference = "2025-02-12T11:05:00".parse().unwrap();
    for (ws, prev_sun, this_sun) in [
        (1u8, "2025-02-09 00:00:00", "2025-02-16 00:00:00"),
        (7u8, "2025-02-02 00:00:00", "2025-02-09 00:00:00"),
    ] {
        o.week_start = ws;
        assert_eq!(
            p.parse("thứ hai tuần trước", &o).unwrap()[0]
                .date
                .to_string(),
            "2025-02-03 00:00:00"
        );
        assert_eq!(
            p.parse("chủ nhật tuần trước", &o).unwrap()[0]
                .date
                .to_string(),
            prev_sun
        );
        assert_eq!(
            p.parse("chủ nhật tuần này", &o).unwrap()[0]
                .date
                .to_string(),
            this_sun
        );
    }

    o.week_start = 2;
    assert_eq!(p.parse("", &o), Err(Error::InvalidWeekStart));
}

#[test]
fn negative_boundaries_and_guards() {
    let p = Parser::default();
    let mut o = opts();

    for text in [
        "",
        "Xin chào thế giới",
        "Cuộc họp bị hoãn lại",
        "chiều cao 180cm",
        "buổi sáng đẹp trời",
        "thứ tự ưu tiên",
        "ngày càng phát triển",
        // Standalone meridiems without Time resolve to None
        "sáng",
        "chiều",
        "tối",
        "đêm",
        // Attached letter guards
        "hôm nayabc",
        "abchôm nay",
        "ngày maiabc",
        "email",
        "maika",
        "thứ haiabc",
        "tháng 3abc",
        "T2abc",
        "abcT2",
        "CNabc",
        "abcCN",
        "15/03/2025abc",
        "abc15/03/2025",
        "10 giờabc",
        "abc10 giờ",
        // Invalid calendar dates & unsupported modifiers
        "tháng ngoái",
        "5/3",
        "30/02/2025",
        "31/04/2025",
        "29/02/2025",
        "ngày 30 tháng 2",
        "ngày 31 tháng 4",
        "ngày 29 tháng 2 năm 2025",
        "ngày 32 tháng 3",
        "ngày 0 tháng 3",
        "ngày 15 tháng 13",
        "ngày 15 tháng 0",
        "năm 0000",
        // Invalid times, duration/measurement guards, & impossible Nth weekday
        "25:00",
        "12:60",
        "25 giờ",
        "24 giờ",
        "14 giờ 60 phút",
        "14 giờ 999999999999999999999 phút",
        "15 giờ sáng",
        "9 giờ chiều",
        "3 giờ đồng hồ",
        "3 rưỡi triệu",
        "2 rưỡi kg",
        "5 rưỡi m",
        "thứ hai thứ năm của tháng 2",
        // Weekday-date mismatch
        "thứ ba ngày 10 tháng 2 năm 2025",
        "chủ nhật ngày 10 tháng 2 năm 2025",
        // Overflow offset
        "999999999999999999999 ngày nữa",
    ] {
        assert_empty(&p, &o, text);
    }

    // Punctuation boundaries should still match cleanly
    for (text, span, expected) in [
        ("(ngày mai)", "ngày mai", "2025-02-09 00:00:00"),
        ("[15/03/2025]", "15/03/2025", "2025-03-15 00:00:00"),
        ("Họp lúc 10 giờ!", "10 giờ", "2025-02-09 10:00:00"),
    ] {
        let m = assert_dt(&p, &o, text, expected);
        assert_eq!(&text[m.start..m.end], span, "for `{text}`");
    }

    o.range = true;

    // Non-date words must not be swallowed by glue
    for (text, expected_spans) in [
        ("ngày mai không chắc 15 giờ", ["ngày mai", "15 giờ"]),
        ("thứ hai có lẽ 9 giờ sáng", ["thứ hai", "9 giờ sáng"]),
    ] {
        let mut res = p.parse(text, &o).unwrap();
        res.sort_by_key(|m| m.start);
        assert_eq!(res.len(), 2, "for `{text}`");
        assert_eq!(&text[res[0].start..res[0].end], expected_spans[0]);
        assert_eq!(&text[res[1].start..res[1].end], expected_spans[1]);
    }

    assert_eq!(
        p.parse("trong vòng 999999 ngày", &o),
        Err(Error::RangeTooLarge)
    );
}
