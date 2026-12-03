use sunphase::{Component, DateTime, NaiveDate, Options, Parser, Pattern};
#[test]
fn calendar_roundtrips_and_offsets() {
    for year in [-400, -1, 0, 1, 1900, 2000, 2025, 2100, 2400, 262142] {
        for month in 1..=12 {
            for day in 1..=31 {
                if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                    let dt = date.and_hms_opt(23, 59, 59).unwrap();
                    assert_eq!((dt.year(), dt.month(), dt.day()), (year, month, day));
                    assert_eq!(DateTime::parse(&dt.to_iso8601()).unwrap(), dt);
                    assert_eq!(
                        DateTime::from_timestamp_micros(dt.timestamp_micros()),
                        Some(dt)
                    );
                }
            }
        }
    }
    for (text, expected) in [
        ("1970-01-01T00:00:00.000001Z", 1),
        ("1969-12-31T23:59:59.999999Z", -1),
        ("1970-01-01T09:00:00+0900", 0),
        ("1969-12-31T19:00:00-05:00", 0),
    ] {
        assert_eq!(DateTime::parse(text).unwrap().timestamp_micros(), expected);
    }
    for text in [
        "1900-02-29T00:00:00",
        "2025-01-01T24:00:00",
        "2025-01-01T12:00:60",
        "2025-01-01T12:00:00+24:00",
        "2025-01-01T12:00:00.",
        "2025-01-01T12:00:00junk",
        "2025-01-01T12:00:00+09:",
        "2025-01-01T12:00:00+09::30",
        "2025-01-01T12:00:00+09 30",
        "2025-01-01T12:00:00+09",
        "2025-1-1T12:00:00",
    ] {
        assert!(DateTime::parse(text).is_err(), "{text}");
    }
    assert_eq!(
        DateTime::from_system_time(std::time::UNIX_EPOCH)
            .unwrap()
            .timestamp_micros(),
        0
    );
    assert_eq!(
        DateTime::from_system_time(std::time::UNIX_EPOCH - std::time::Duration::from_nanos(100))
            .unwrap()
            .timestamp_micros(),
        -1
    );
    assert_eq!(
        DateTime::parse("1970-01-01T00:00:00.123456789Z")
            .unwrap()
            .timestamp_micros(),
        123456
    );
    assert!(DateTime::parse("2016-12-31T23:59:60Z").is_err());
    for year in [-262142, 262142] {
        let date = NaiveDate::from_ymd_opt(year, 12, 31)
            .unwrap()
            .and_hms_opt(23, 59, 59)
            .unwrap();
        assert_eq!(DateTime::parse(&date.to_iso8601()).unwrap(), date);
    }
}
#[test]
fn generic_patterns_and_bounded_compilation() {
    assert!(Pattern::custom("a{1001}", |_, _| None).is_ok());
    assert!(Pattern::custom(r"(?i:a)(?-i:b)", |_, _| None).is_ok());
    #[cfg(feature = "unicode-properties")]
    assert!(Pattern::custom(r"\p{Greek}+", |_, _| None).is_ok());
    assert!(Pattern::custom(&"a".repeat(65537), |_, _| None).is_err());
    assert!(
        Pattern::custom(&format!("{}a{}", "(".repeat(65), ")".repeat(65)), |_, _| {
            None
        })
        .is_err()
    );
    for bad in ["(", "[z-a]", "(a{1000}){1000}", "(a)\\1"] {
        assert!(Pattern::custom(bad, |_, _| None).is_err(), "{bad}");
    }
    let pattern = Pattern::custom(
        r"(?i)(?:in|after)\s+(?P<days>[0-9]+)\s+d(?:ay|ays)",
        |c, _| {
            Some(vec![Component::RelativeDay(
                c.name("days")?.as_str().parse().ok()?,
            )])
        },
    )
    .unwrap();
    let parser = Parser {
        languages: vec![sunphase::Language::new("demo", r"^\s*$", vec![pattern])],
    };
    let mut options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
    options.languages = &["demo"];
    assert_eq!(
        parser.parse("After 12 days", &options).unwrap()[0]
            .date
            .to_string(),
        "2025-02-20 00:00:00"
    );
    options.languages = &["universal"];
    assert_eq!(
        parser
            .parse(
                "Fri Mar 07 2025 10:10:00 GMT+0900 (Japan Standard Time)",
                &options
            )
            .unwrap()[0]
            .date
            .to_string(),
        "2025-03-07 01:10:00"
    );
}

#[test]
fn convenient_and_deterministic_entry_points() {
    let options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
    assert_eq!(
        sunphase::parse_with("tomorrow", &options).unwrap(),
        Parser::default().parse("tomorrow", &options).unwrap()
    );
    assert!(
        sunphase::parse("tomorrow").unwrap()[0]
            .date
            .timestamp_micros()
            > 0
    );
}

#[test]
fn nested_repetitions_remain_linear_and_prioritized() {
    let pattern = Pattern::custom(r"(a+)+b", |_, _| Some(vec![Component::RelativeDay(1)])).unwrap();
    let parser = Parser {
        languages: vec![sunphase::Language::new("demo", r"^\s*$", vec![pattern])],
    };
    let mut options = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
    options.languages = &["demo"];
    assert!(
        parser
            .parse(&"a".repeat(10000), &options)
            .unwrap()
            .is_empty()
    );
    assert_eq!(parser.parse("aaaaab", &options).unwrap()[0].date.day(), 9);
}

#[test]
fn overlapping_tokens_keep_priority_and_retry_after_rejection() {
    let parser = Parser {
        languages: vec![sunphase::Language::new(
            "demo",
            r"^$",
            vec![
                Pattern::custom("", |_, _| Some(vec![Component::RelativeDay(99)])).unwrap(),
                Pattern::custom("abc", |_, _| Some(vec![Component::RelativeDay(1)])).unwrap(),
                Pattern::custom("cdef|ef", |_, _| {
                    Some(vec![Component::Time(15, None, None)])
                })
                .unwrap(),
                Pattern::custom("a+", |c, _| {
                    (c.get(0)?.len() <= 3).then_some(vec![Component::RelativeDay(2)])
                })
                .unwrap(),
            ],
        )],
    };
    let mut o = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
    o.languages = &["demo"];
    o.range = true;
    let text = "abcdef";
    let results = parser.parse_ranges(text, &o).unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(&text[results[0].start..results[0].end], "abc");
    assert_eq!(&text[results[1].start..results[1].end], "ef");
    let results = parser.parse_ranges("aaaaa", &o).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!((results[0].start, results[0].end), (2, 5));
    assert_eq!(results[0].date.day(), 10);
}

#[test]
fn long_accepted_matches_and_many_disjoint_matches() {
    let parser = Parser {
        languages: vec![sunphase::Language::new(
            "demo",
            r"^$",
            vec![Pattern::custom("a+", |_, _| Some(vec![Component::RelativeDay(1)])).unwrap()],
        )],
    };
    let mut o = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
    o.languages = &["demo"];
    o.range = true;
    let text = "a".repeat(20_000);
    let results = parser.parse_ranges(&text, &o).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!((results[0].start, results[0].end), (0, text.len()));

    o.languages = &["en"];
    let text = "tomorrow;".repeat(5_000);
    let results = Parser::default().parse_ranges(&text, &o).unwrap();
    assert_eq!(results.len(), 5_000);
    for (i, result) in results.iter().enumerate() {
        assert_eq!((result.start, result.end), (i * 9, i * 9 + 8));
        assert_eq!(result.date.day(), 9);
    }
    o.languages = &["ja"];
    let text = format!("{}日後", "9".repeat(20_000));
    assert!(
        Parser::default()
            .parse_ranges(&text, &o)
            .unwrap()
            .is_empty()
    );
    let cjk_text = format!("{}月", "九".repeat(20_000));
    assert!(
        Parser::default()
            .parse_ranges(&cjk_text, &o)
            .unwrap()
            .is_empty()
    );
    for invalid_kanji in ["九九月", "百五日", "五十時"] {
        assert!(
            Parser::default()
                .parse(invalid_kanji, &o)
                .unwrap()
                .is_empty(),
            "{invalid_kanji}"
        );
    }
}

#[test]
fn universal_rfc_non_greedy_and_unsigned_5digit_iso_year() {
    assert_eq!(
        DateTime::parse("10000-01-01T00:00:00").unwrap().year(),
        10000
    );
    let mut o = Options::new(DateTime::parse("2025-02-08T11:05:00").unwrap());
    o.languages = &["en"];
    o.range = true;
    let text = "Fri Mar 07 2025 10:10:00 GMT+0900 (JST) meeting tomorrow (room 2)";
    let results = Parser::default().parse_ranges(text, &o).unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(
        &text[results[0].start..results[0].end],
        "Fri Mar 07 2025 10:10:00 GMT+0900 (JST)"
    );
    assert_eq!(&text[results[1].start..results[1].end], "tomorrow");

    o.languages = &["universal"];
    let bad_rfc = "999 Mar 07 2025 10:10:00 GMT+0900";
    let res = Parser::default().parse(bad_rfc, &o).unwrap();
    // Should not match as an RFC timestamp (only `10:10` colonTime remains).
    assert_eq!(res.len(), 1);
    assert_eq!(&bad_rfc[res[0].start..res[0].end], "10:10");
}
