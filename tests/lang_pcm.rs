use sunphase::{Error, Match, NaiveDate, NaiveDateTime, Options, Parser};

fn ref_dt() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2025, 2, 8)
        .unwrap()
        .and_hms_opt(11, 5, 0)
        .unwrap()
}

fn opts() -> Options<'static> {
    let mut o = Options::new(ref_dt());
    o.languages = &["pcm"];
    o
}

fn parse_one(p: &Parser, input: &str, o: &Options<'_>) -> Match {
    let results = p.parse(input, o).unwrap();
    assert_eq!(
        results.len(),
        1,
        "expected 1 match for {input:?}, got {results:?}"
    );
    let m = results.into_iter().next().unwrap();
    assert!(
        input.is_char_boundary(m.start) && input.is_char_boundary(m.end),
        "non-boundary span for {input:?}: {}..{}",
        m.start,
        m.end
    );
    m
}

fn assert_dt(p: &Parser, o: &Options<'_>, input: &str, expected: &str) {
    let m = parse_one(p, input, o);
    assert_eq!(m.date.to_string(), expected, "input: {input:?}");
}

fn assert_span_dt(
    p: &Parser,
    o: &Options<'_>,
    input: &str,
    expected_span: &str,
    expected_dt: &str,
) {
    let m = parse_one(p, input, o);
    assert_eq!(&input[m.start..m.end], expected_span, "span for {input:?}");
    assert_eq!(m.date.to_string(), expected_dt, "date for {input:?}");
}

#[test]
fn relative_days_and_pidgin_variants() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        ("today", "2025-02-08 00:00:00"),
        ("todey", "2025-02-08 00:00:00"),
        ("Today", "2025-02-08 00:00:00"),
        ("TODEY", "2025-02-08 00:00:00"),
        ("tomorrow", "2025-02-09 00:00:00"),
        ("tomoro", "2025-02-09 00:00:00"),
        ("tumo", "2025-02-09 00:00:00"),
        ("Tomoro", "2025-02-09 00:00:00"),
        ("yesterday", "2025-02-07 00:00:00"),
        ("yestaday", "2025-02-07 00:00:00"),
        ("Yestaday", "2025-02-07 00:00:00"),
        ("next tomorrow", "2025-02-10 00:00:00"),
        ("next tomoro", "2025-02-10 00:00:00"),
        ("next tumo", "2025-02-10 00:00:00"),
        ("day after tomorrow", "2025-02-10 00:00:00"),
        ("day before yesterday", "2025-02-06 00:00:00"),
        ("day before yestaday", "2025-02-06 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }

    for (input, span, expected) in [
        ("I go come todey", "todey", "2025-02-08 00:00:00"),
        ("Bring am tomoro", "tomoro", "2025-02-09 00:00:00"),
        ("We go travel tumo", "tumo", "2025-02-09 00:00:00"),
        (
            "Make we see next tomorrow",
            "next tomorrow",
            "2025-02-10 00:00:00",
        ),
        ("Na yestaday e happen", "yestaday", "2025-02-07 00:00:00"),
        (
            "We talk am day before yesterday",
            "day before yesterday",
            "2025-02-06 00:00:00",
        ),
    ] {
        assert_span_dt(&p, &o, input, span, expected);
    }

    let feb8 = NaiveDate::from_ymd_opt(2025, 2, 8).unwrap();
    for (input, span) in [
        ("dis night", "dis night"),
        ("this night", "this night"),
        ("tonight", "tonight"),
        ("Make we link up dis night", "dis night"),
        ("We dey go party tonight", "tonight"),
    ] {
        let m = parse_one(&p, input, &o);
        assert_eq!(&input[m.start..m.end], span, "span for {input:?}");
        assert_eq!(m.date.date(), feb8, "date for {input:?}");
    }
}

#[test]
fn weekdays_and_abbreviations() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        ("Monday", "2025-02-10 00:00:00"),
        ("Tuesday", "2025-02-11 00:00:00"),
        ("Wednesday", "2025-02-12 00:00:00"),
        ("Thursday", "2025-02-13 00:00:00"),
        ("Friday", "2025-02-14 00:00:00"),
        ("Saturday", "2025-02-15 00:00:00"),
        ("Sunday", "2025-02-09 00:00:00"),
        ("Mon", "2025-02-10 00:00:00"),
        ("Tue", "2025-02-11 00:00:00"),
        ("Tues", "2025-02-11 00:00:00"),
        ("Wed", "2025-02-12 00:00:00"),
        ("Thu", "2025-02-13 00:00:00"),
        ("Thur", "2025-02-13 00:00:00"),
        ("Thurs", "2025-02-13 00:00:00"),
        ("Fri", "2025-02-14 00:00:00"),
        ("Sat", "2025-02-15 00:00:00"),
        ("Sun", "2025-02-09 00:00:00"),
        ("monday", "2025-02-10 00:00:00"),
        ("FRIDAY", "2025-02-14 00:00:00"),
        ("wed", "2025-02-12 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }
}

#[test]
fn anchored_weekdays() {
    let p = Parser::default();
    let mut o = opts();

    for (input, expected) in [
        ("next Monday", "2025-02-10 00:00:00"),
        ("next Tuesday", "2025-02-11 00:00:00"),
        ("next Wednesday", "2025-02-12 00:00:00"),
        ("next Thursday", "2025-02-13 00:00:00"),
        ("next Friday", "2025-02-14 00:00:00"),
        ("next Saturday", "2025-02-15 00:00:00"),
        ("next Sunday", "2025-02-09 00:00:00"),
        ("last Friday", "2025-02-07 00:00:00"),
        ("last Thursday", "2025-02-06 00:00:00"),
        ("last Wednesday", "2025-02-05 00:00:00"),
        ("last Tuesday", "2025-02-04 00:00:00"),
        ("last Monday", "2025-02-03 00:00:00"),
        ("last Sunday", "2025-02-02 00:00:00"),
        ("last Saturday", "2025-02-01 00:00:00"),
        ("dis Monday", "2025-02-10 00:00:00"),
        ("dis Friday", "2025-02-14 00:00:00"),
        ("dis Sunday", "2025-02-09 00:00:00"),
        ("this Monday", "2025-02-10 00:00:00"),
        ("this Wed", "2025-02-12 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }

    o.reference = "2025-02-12T11:05:00".parse().unwrap();
    assert_dt(&p, &o, "last Monday", "2025-02-10 00:00:00");
    assert_dt(&p, &o, "next Monday", "2025-02-17 00:00:00");
}

#[test]
fn calendar_anchors_and_weekend() {
    let p = Parser::default();
    let o = opts();

    for (input, expected, expected_range) in [
        ("dis week", "2025-02-02 00:00:00", Some("week")),
        ("this week", "2025-02-02 00:00:00", Some("week")),
        ("next week", "2025-02-09 00:00:00", Some("week")),
        ("last week", "2025-01-26 00:00:00", Some("week")),
        ("dis month", "2025-02-01 00:00:00", Some("month")),
        ("this month", "2025-02-01 00:00:00", Some("month")),
        ("next month", "2025-03-01 00:00:00", Some("month")),
        ("last month", "2025-01-01 00:00:00", Some("month")),
        ("dis year", "2025-02-01 00:00:00", None),
        ("this year", "2025-02-01 00:00:00", None),
        ("next year", "2026-02-01 00:00:00", None),
        ("last year", "2024-02-01 00:00:00", None),
        ("weekend", "2025-02-09 00:00:00", None),
        ("dis weekend", "2025-02-09 00:00:00", None),
        ("this weekend", "2025-02-09 00:00:00", None),
    ] {
        let m = parse_one(&p, input, &o);
        assert_eq!(m.date.to_string(), expected, "input: {input:?}");
        assert_eq!(m.range_type, expected_range, "range_type: {input:?}");
    }
}

#[test]
fn all_months_and_abbreviations() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        ("January", "2026-01-01 00:00:00"),
        ("February", "2025-02-01 00:00:00"),
        ("March", "2025-03-01 00:00:00"),
        ("April", "2025-04-01 00:00:00"),
        ("May", "2025-05-01 00:00:00"),
        ("June", "2025-06-01 00:00:00"),
        ("July", "2025-07-01 00:00:00"),
        ("August", "2025-08-01 00:00:00"),
        ("September", "2025-09-01 00:00:00"),
        ("October", "2025-10-01 00:00:00"),
        ("November", "2025-11-01 00:00:00"),
        ("December", "2025-12-01 00:00:00"),
        ("Jan", "2026-01-01 00:00:00"),
        ("Feb", "2025-02-01 00:00:00"),
        ("Mar", "2025-03-01 00:00:00"),
        ("Apr", "2025-04-01 00:00:00"),
        ("Jun", "2025-06-01 00:00:00"),
        ("Jul", "2025-07-01 00:00:00"),
        ("Aug", "2025-08-01 00:00:00"),
        ("Sep", "2025-09-01 00:00:00"),
        ("Sept", "2025-09-01 00:00:00"),
        ("Oct", "2025-10-01 00:00:00"),
        ("Nov", "2025-11-01 00:00:00"),
        ("Dec", "2025-12-01 00:00:00"),
    ] {
        let m = parse_one(&p, input, &o);
        assert_eq!(m.date.to_string(), expected, "input: {input:?}");
        assert_eq!(m.range_type, Some("month"), "range_type: {input:?}");
    }
}

#[test]
fn calendar_dates_ordinals_and_slash_dates() {
    let p = Parser::default();
    let mut o = opts();

    for (input, expected) in [
        // DD Month [YYYY]
        ("15 March", "2025-03-15 00:00:00"),
        ("15th March", "2025-03-15 00:00:00"),
        ("15 March 2026", "2026-03-15 00:00:00"),
        ("1st May 2026", "2026-05-01 00:00:00"),
        ("2nd January", "2026-01-02 00:00:00"),
        ("3rd February", "2026-02-03 00:00:00"),
        ("8 February", "2025-02-08 00:00:00"),
        ("29 February", "2028-02-29 00:00:00"),
        ("29 Feb 2024", "2024-02-29 00:00:00"),
        ("22nd Dec 2025", "2025-12-22 00:00:00"),
        ("25 December", "2025-12-25 00:00:00"),
        // Month DD [YYYY]
        ("March 15", "2025-03-15 00:00:00"),
        ("March 15 2026", "2026-03-15 00:00:00"),
        ("Jan 20", "2026-01-20 00:00:00"),
        ("Feb 3rd", "2026-02-03 00:00:00"),
        ("May 1st", "2025-05-01 00:00:00"),
        ("February 29", "2028-02-29 00:00:00"),
        ("Dec 25 2025", "2025-12-25 00:00:00"),
        // Standalone ordinal days
        ("1st", "2025-03-01 00:00:00"),
        ("2nd", "2025-03-02 00:00:00"),
        ("3rd", "2025-03-03 00:00:00"),
        ("5th", "2025-03-05 00:00:00"),
        ("8th", "2025-03-08 00:00:00"),
        ("10th", "2025-02-10 00:00:00"),
        ("21st", "2025-02-21 00:00:00"),
        ("22nd", "2025-02-22 00:00:00"),
        ("23rd", "2025-02-23 00:00:00"),
        ("30th", "2025-03-30 00:00:00"),
        ("31st", "2025-03-31 00:00:00"),
        // DD/MM/YYYY numeric dates (Nigerian convention)
        ("15/03/2025", "2025-03-15 00:00:00"),
        ("25/12/2025", "2025-12-25 00:00:00"),
        ("05/03/2025", "2025-03-05 00:00:00"),
        ("29/02/2024", "2024-02-29 00:00:00"),
        ("1/5/2026", "2026-05-01 00:00:00"),
        ("08/02/2025", "2025-02-08 00:00:00"),
        // Universal ISO date
        ("2025-03-15", "2025-03-15 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }

    assert_span_dt(
        &p,
        &o,
        "Rent go due on 31st for sure",
        "31st",
        "2025-03-31 00:00:00",
    );

    o.reference = "2025-04-30T00:00:00".parse().unwrap();
    assert_dt(&p, &o, "31st", "2025-05-31 00:00:00");
}

#[test]
fn relative_offsets_ahead_ago_from_now_and_time() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        // in N units
        ("in 1 day", "2025-02-09 00:00:00"),
        ("in 3 days", "2025-02-11 00:00:00"),
        ("in 1 week", "2025-02-15 00:00:00"),
        ("in 2 weeks", "2025-02-22 00:00:00"),
        ("in 1 month", "2025-03-01 00:00:00"),
        ("in 3 months", "2025-05-01 00:00:00"),
        ("in 1 year", "2026-02-01 00:00:00"),
        ("in 2 years", "2027-02-01 00:00:00"),
        // N units ago
        ("1 day ago", "2025-02-07 00:00:00"),
        ("3 days ago", "2025-02-05 00:00:00"),
        ("1 week ago", "2025-02-01 00:00:00"),
        ("2 weeks ago", "2025-01-25 00:00:00"),
        ("1 month ago", "2025-01-01 00:00:00"),
        ("3 months ago", "2024-11-01 00:00:00"),
        ("1 year ago", "2024-02-01 00:00:00"),
        ("2 years ago", "2023-02-01 00:00:00"),
        // N units from now
        ("1 day from now", "2025-02-09 00:00:00"),
        ("3 days from now", "2025-02-11 00:00:00"),
        ("2 weeks from now", "2025-02-22 00:00:00"),
        ("1 month from now", "2025-03-01 00:00:00"),
        ("2 years from now", "2027-02-01 00:00:00"),
        // N units time (Nigerian Pidgin / Nigerian English)
        ("1 day time", "2025-02-09 00:00:00"),
        ("3 days time", "2025-02-11 00:00:00"),
        ("1 week time", "2025-02-15 00:00:00"),
        ("2 weeks time", "2025-02-22 00:00:00"),
        ("1 month time", "2025-03-01 00:00:00"),
        ("3 months time", "2025-05-01 00:00:00"),
        ("1 year time", "2026-02-01 00:00:00"),
        ("2 years time", "2027-02-01 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }

    assert_span_dt(
        &p,
        &o,
        "I go pay you 2 weeks time no worry",
        "2 weeks time",
        "2025-02-22 00:00:00",
    );
    assert_dt(&p, &o, "in 2 weeks time", "2025-02-22 00:00:00");
}

#[test]
fn time_expressions_and_pidgin_meridiems() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        // 24h colon time (rollover relative to 11:05)
        ("14:30", "2025-02-08 14:30:00"),
        ("09:15", "2025-02-09 09:15:00"),
        ("11:05", "2025-02-09 11:05:00"),
        ("11:06", "2025-02-08 11:06:00"),
        ("00:00", "2025-02-09 00:00:00"),
        ("23:59", "2025-02-08 23:59:00"),
        // am / pm
        ("3pm", "2025-02-08 15:00:00"),
        ("3 pm", "2025-02-08 15:00:00"),
        ("3:45pm", "2025-02-08 15:45:00"),
        ("3:45 pm", "2025-02-08 15:45:00"),
        ("9am", "2025-02-09 09:00:00"),
        ("9 am", "2025-02-09 09:00:00"),
        ("10:30am", "2025-02-09 10:30:00"),
        ("11:30am", "2025-02-08 11:30:00"),
        ("12pm", "2025-02-08 12:00:00"),
        ("12:00pm", "2025-02-08 12:00:00"),
        ("12am", "2025-02-09 00:00:00"),
        ("12:00am", "2025-02-09 00:00:00"),
        ("12:30pm", "2025-02-08 12:30:00"),
        ("12:30am", "2025-02-09 00:30:00"),
        // o'clock
        ("3 o'clock", "2025-02-09 03:00:00"),
        ("12 o'clock", "2025-02-08 12:00:00"),
        ("3 oclock", "2025-02-09 03:00:00"),
        ("10 o'clock", "2025-02-09 10:00:00"),
        // for morning / afternoon / evening / night
        ("8 for morning", "2025-02-09 08:00:00"),
        ("8:30 for morning", "2025-02-09 08:30:00"),
        ("8 o'clock for morning", "2025-02-09 08:00:00"),
        ("2 for afternoon", "2025-02-08 14:00:00"),
        ("2:15 for afternoon", "2025-02-08 14:15:00"),
        ("2 o'clock for afternoon", "2025-02-08 14:00:00"),
        ("6 for evening", "2025-02-08 18:00:00"),
        ("6:45 for evening", "2025-02-08 18:45:00"),
        ("7 o'clock for evening", "2025-02-08 19:00:00"),
        ("9 for night", "2025-02-08 21:00:00"),
        ("9:30 for night", "2025-02-08 21:30:00"),
        ("10 o'clock for night", "2025-02-08 22:00:00"),
        // noon & midnight
        ("noon", "2025-02-08 12:00:00"),
        ("midnight", "2025-02-09 00:00:00"),
        // half past / quarter past / quarter to
        ("half past 3", "2025-02-09 03:30:00"),
        ("half past 11", "2025-02-08 11:30:00"),
        ("half past 3 for afternoon", "2025-02-08 15:30:00"),
        ("half past 8 for morning", "2025-02-09 08:30:00"),
        ("quarter past 4", "2025-02-09 04:15:00"),
        ("quarter past 11", "2025-02-08 11:15:00"),
        ("quarter past 2 for afternoon", "2025-02-08 14:15:00"),
        ("quarter past 6 for evening", "2025-02-08 18:15:00"),
        ("quarter to 5", "2025-02-09 04:45:00"),
        ("quarter to 12", "2025-02-08 11:45:00"),
        ("quarter to 3 for afternoon", "2025-02-08 14:45:00"),
        ("quarter to 7 for evening", "2025-02-08 18:45:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }
}

#[test]
fn composition_across_dates_weekdays_anchors_and_times() {
    let p = Parser::default();
    let mut o = opts();

    for (input, expected) in [
        // Relative day + time
        ("todey 14:30", "2025-02-08 14:30:00"),
        ("todey 9pm", "2025-02-08 21:00:00"),
        ("tomoro 3pm", "2025-02-09 15:00:00"),
        ("tomoro 9am", "2025-02-09 09:00:00"),
        ("tomoro 8 for morning", "2025-02-09 08:00:00"),
        ("tomoro 2:30 for afternoon", "2025-02-09 14:30:00"),
        ("next tomorrow 7 for evening", "2025-02-10 19:00:00"),
        ("yestaday 10am", "2025-02-07 10:00:00"),
        ("tomoro noon", "2025-02-09 12:00:00"),
        ("tomoro midnight", "2025-02-09 00:00:00"),
        ("tomoro half past 4", "2025-02-09 04:30:00"),
        ("tomoro at 3pm", "2025-02-09 15:00:00"),
        ("tomoro by 3pm", "2025-02-09 15:00:00"),
        ("tomoro for 3pm", "2025-02-09 15:00:00"),
        // Weekday + time
        ("Monday 10am", "2025-02-10 10:00:00"),
        ("Friday 2:30 for afternoon", "2025-02-14 14:30:00"),
        ("Monday by 9 o'clock", "2025-02-10 09:00:00"),
        ("Monday noon", "2025-02-10 12:00:00"),
        ("Sunday at 6 for evening", "2025-02-09 18:00:00"),
        // Anchor + weekday / date / time
        ("next month Monday", "2025-03-03 00:00:00"),
        ("next year January", "2026-01-01 00:00:00"),
        ("next year 15 March", "2026-03-15 00:00:00"),
        ("next week Monday 9 for morning", "2025-02-10 09:00:00"),
        // Calendar date + time & weekday + date + time
        ("15 March 14:30", "2025-03-15 14:30:00"),
        ("15 March 2025 at 3pm", "2025-03-15 15:00:00"),
        ("15/03/2025 14:30", "2025-03-15 14:30:00"),
        ("Monday 10 February 3pm", "2025-02-10 15:00:00"),
        ("Monday 10 February 2025 at 3pm", "2025-02-10 15:00:00"),
        ("1 January 2025", "2025-01-01 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }

    assert_span_dt(
        &p,
        &o,
        "Make we jam tomoro by 3pm sharp",
        "tomoro by 3pm",
        "2025-02-09 15:00:00",
    );

    o.reference = "2025-02-12T11:05:00".parse().unwrap();
    assert_dt(&p, &o, "last week Monday 14:00", "2025-02-03 14:00:00");
}

#[test]
fn range_mode_week_start_and_timezone_offset() {
    let p = Parser::default();
    let mut o = opts();

    // Non-range mode picks longest/highest-scoring match
    assert_span_dt(
        &p,
        &o,
        "We get meeting tomoro 3pm or next week",
        "tomoro 3pm",
        "2025-02-09 15:00:00",
    );

    // Multi-match range mode (sort by m.start for document order)
    o.range = true;
    let sentence = "From tomoro 9am until next week Monday or 15 March";
    let mut matches = p.parse(sentence, &o).unwrap();
    matches.sort_by_key(|m| m.start);
    let extracted: Vec<(&str, String)> = matches
        .iter()
        .map(|m| (&sentence[m.start..m.end], m.date.to_string()))
        .collect();
    assert_eq!(
        extracted,
        [
            ("tomoro 9am", "2025-02-09 09:00:00".to_string()),
            ("next week Monday", "2025-02-10 00:00:00".to_string()),
            ("15 March", "2025-03-15 00:00:00".to_string()),
        ]
    );

    // Compact & expanded ranges for week_start = 7 vs 1
    for (ws, dis_start, next_start, last_start) in [
        (
            7u8,
            "2025-02-02 00:00:00",
            "2025-02-09 00:00:00",
            "2025-01-26 00:00:00",
        ),
        (
            1u8,
            "2025-02-03 00:00:00",
            "2025-02-10 00:00:00",
            "2025-01-27 00:00:00",
        ),
    ] {
        o.week_start = ws;
        for (input, start_dt) in [
            ("dis week", dis_start),
            ("next week", next_start),
            ("last week", last_start),
        ] {
            let expanded = p.parse(input, &o).unwrap();
            assert_eq!(expanded.len(), 7, "{input}, week_start={ws}");
            assert_eq!(
                expanded[0].date.to_string(),
                start_dt,
                "{input}, week_start={ws}"
            );

            let compact = p.parse_ranges(input, &o).unwrap();
            assert_eq!(compact.len(), 1);
            assert_eq!(compact[0].date.to_string(), start_dt);
            assert_eq!(compact[0].range_days, Some(7));
        }
    }

    // Month range lengths (non-leap and leap February)
    o.week_start = 7;
    for (input, days, start_dt) in [
        ("dis month", 28usize, "2025-02-01 00:00:00"),
        ("February", 28usize, "2025-02-01 00:00:00"),
        ("next month", 31usize, "2025-03-01 00:00:00"),
        ("April", 30usize, "2025-04-01 00:00:00"),
    ] {
        let expanded = p.parse(input, &o).unwrap();
        assert_eq!(expanded.len(), days, "{input}");
        assert_eq!(expanded[0].date.to_string(), start_dt, "{input}");

        let compact = p.parse_ranges(input, &o).unwrap();
        assert_eq!(compact.len(), 1, "{input}");
        assert_eq!(compact[0].range_days, Some(days as i32), "{input}");
    }

    o.reference = "2024-01-15T11:05:00".parse().unwrap();
    let leap_feb = p.parse("next month", &o).unwrap();
    assert_eq!(leap_feb.len(), 29);
    assert_eq!(leap_feb[0].date.to_string(), "2024-02-01 00:00:00");
    let leap_compact = p.parse_ranges("next month", &o).unwrap();
    assert_eq!(leap_compact[0].range_days, Some(29));

    // last week Monday / Sunday sensitivity to week_start on Wed Feb 12
    o.reference = "2025-02-12T11:05:00".parse().unwrap();
    for (ws, expected_sun) in [(1u8, "2025-02-09 00:00:00"), (7u8, "2025-02-02 00:00:00")] {
        o.week_start = ws;
        assert_dt(&p, &o, "last week Monday", "2025-02-03 00:00:00");
        assert_dt(&p, &o, "last week Sunday", expected_sun);
    }

    // West Africa Time (UTC+1 = +60 minutes)
    let mut wat = opts();
    wat.offset_minutes = 60;
    assert_dt(&p, &wat, "tomoro 3pm", "2025-02-09 16:00:00");
}

#[test]
fn utf8_byte_spans_and_normalized_digits() {
    let p = Parser::default();
    let mut o = opts();
    o.range = true;

    let input = "₦5000 ṣẹ́ẹ̀ 😀 tomoro 3pm and next week ẹ ṣe";
    let mut compact = p.parse_ranges(input, &o).unwrap();
    compact.sort_by_key(|m| m.start);
    assert_eq!(compact.len(), 2);
    assert_eq!(&input[compact[0].start..compact[0].end], "tomoro 3pm");
    assert_eq!(compact[0].date.to_string(), "2025-02-09 15:00:00");
    assert_eq!(&input[compact[1].start..compact[1].end], "next week");
    assert_eq!(compact[1].date.to_string(), "2025-02-09 00:00:00");
    assert_eq!(compact[1].range_days, Some(7));

    let mut results = p.parse(input, &o).unwrap();
    results.sort_by_key(|m| m.start);
    assert_eq!(results.len(), 8);
    for m in &results {
        assert!(input.is_char_boundary(m.start) && input.is_char_boundary(m.end));
    }

    // Non-ASCII digits normalized by engine must map spans back to exact UTF-8 byte offsets
    let fullwidth = "９😀 ３ days time; 😀 １２ days ago; end";
    let mut spans = p.parse(fullwidth, &o).unwrap();
    spans.sort_by_key(|m| m.start);
    assert_eq!(spans.len(), 2);
    for m in &spans {
        assert!(fullwidth.is_char_boundary(m.start) && fullwidth.is_char_boundary(m.end));
    }
    assert_eq!(&fullwidth[spans[0].start..spans[0].end], "３ days time");
    assert_eq!(spans[0].date.to_string(), "2025-02-11 00:00:00");
    assert_eq!(&fullwidth[spans[1].start..spans[1].end], "１２ days ago");
    assert_eq!(spans[1].date.to_string(), "2025-01-27 00:00:00");

    let slash = "Pay ₦100 before １５/０３/２０２５ 😀";
    let slash_opts = opts();
    assert_span_dt(
        &p,
        &slash_opts,
        slash,
        "１５/０３/２０２５",
        "2025-03-15 00:00:00",
    );
}

#[test]
fn negative_and_boundary_cases() {
    let p = Parser::default();
    let mut o = opts();

    // Non-date Pidgin sentences, bare numbers, and Pidgin object pronoun "am"
    for input in [
        "",
        "How body? I dey fine, no wahala at all.",
        "Abeg bring 500 naira come market.",
        "Give me 2 or 15.",
        "I don see am",
        "am",
        "pm",
        "morning",
        "afternoon",
        "evening",
        "night",
        "for morning",
        "for night",
    ] {
        assert!(p.parse(input, &o).unwrap().is_empty(), "{input:?}");
    }

    // "am" as Nigerian Pidgin object pronoun must not hijack real date/time matches
    assert_span_dt(&p, &o, "Bring am tomoro", "tomoro", "2025-02-09 00:00:00");
    assert_span_dt(&p, &o, "Tell am say 3pm", "3pm", "2025-02-08 15:00:00");

    // Attached letters rejected by guards
    for input in [
        "3pmPST",
        "10amEST",
        "1stDay",
        "2ndPlace",
        "todayy",
        "tomorrows",
        "yestadayy",
        "Mondayy",
        "fridayNight",
        "sunny",
        "satchel",
        "monk",
        "marcher",
        "mayonnaise",
        "3 daysX",
        "15MarchA",
    ] {
        assert!(p.parse(input, &o).unwrap().is_empty(), "{input:?}");
    }

    // Invalid calendar dates, invalid times, and mismatched weekday-date pairs
    for input in [
        "30 February",
        "31 February",
        "29 February 2025",
        "31 April",
        "31 June",
        "31 September",
        "31 November",
        "29/02/2025",
        "31/04/2025",
        "15/13/2025",
        "00/03/2025",
        "15/00/2025",
        "2025-02-30",
        "2025-04-31",
        "25:00",
        "12:60",
        "Monday 11 February",
        "999999999999999999999 days time",
    ] {
        assert!(p.parse(input, &o).unwrap().is_empty(), "{input:?}");
    }

    // Non-date Pidgin words must not be swallowed by glue
    o.range = true;
    for (input, expected_spans) in [
        ("tomoro wahala 3pm", vec!["tomoro", "3pm"]),
        ("Monday abeg 10am", vec!["Monday", "10am"]),
        ("todey no be tomoro", vec!["todey", "tomoro"]),
    ] {
        let mut results = p.parse(input, &o).unwrap();
        results.sort_by_key(|m| m.start);
        let spans: Vec<&str> = results.iter().map(|m| &input[m.start..m.end]).collect();
        assert_eq!(spans, expected_spans, "{input:?}");
    }

    // Invalid week_start returns InvalidWeekStart
    o.week_start = 2;
    assert_eq!(p.parse("todey", &o), Err(Error::InvalidWeekStart));
}

#[test]
fn nth_weekday_of_month_expressions() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        ("first Monday of March", "2025-03-03 00:00:00"),
        ("di 1st Monday for March", "2025-03-03 00:00:00"),
        ("the third Monday of March at 3pm", "2025-03-17 15:00:00"),
        ("last Monday of February", "2025-02-24 00:00:00"),
        ("las Friday inside di month of May", "2025-05-30 00:00:00"),
        ("second Tuesday in April", "2025-04-08 00:00:00"),
        ("first Sunday of January", "2026-01-04 00:00:00"),
        ("fẹst Monday fọ March", "2025-03-03 00:00:00"),
        ("fourth Thursday of November", "2025-11-27 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }

    for input in ["fifth Monday of February", "5th Mon in Feb"] {
        assert!(p.parse(input, &o).unwrap().is_empty(), "{input:?}");
    }
}

#[test]
fn within_ranges_and_word_counts() {
    let p = Parser::default();
    let mut o = opts();

    // Non-range mode resolves Within(n) to midnight of reference date
    for input in [
        "within 3 days",
        "within di next 5 days",
        "within a week",
        "within 2 weeks",
        "in di next 4 days",
        "for next 2 weeks",
        "inside di next 3 days",
        "insaid next wan wik",
        "within three days",
    ] {
        assert_dt(&p, &o, input, "2025-02-08 00:00:00");
    }

    o.range = true;
    for (input, expected_days) in [
        ("within 3 days", 4),
        ("within di next 5 days", 6),
        ("within a week", 8),
        ("within 2 weeks", 15),
        ("in di next 4 days", 5),
        ("for next 2 weeks", 15),
        ("insaid next wan wik", 8),
    ] {
        let expanded = p.parse(input, &o).unwrap();
        assert_eq!(expanded.len(), expected_days as usize, "{input:?}");
        assert_eq!(expanded[0].date.to_string(), "2025-02-08 00:00:00");

        let compact = p.parse_ranges(input, &o).unwrap();
        assert_eq!(compact.len(), 1, "{input:?}");
        assert_eq!(compact[0].range_days, Some(expected_days), "{input:?}");
    }
}

#[test]
fn part_of_day_and_weekday_modifier_combinations() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        // Standalone part-of-day
        ("tonight", "2025-02-08 12:00:00"),
        ("tonait", "2025-02-08 12:00:00"),
        ("tonite", "2025-02-08 12:00:00"),
        ("tọnáìt", "2025-02-08 12:00:00"),
        ("last night", "2025-02-07 12:00:00"),
        ("las nait", "2025-02-07 12:00:00"),
        ("last nite", "2025-02-07 12:00:00"),
        ("dis morning", "2025-02-08 00:00:00"),
        ("dis afternoon", "2025-02-08 12:00:00"),
        ("dis evening", "2025-02-08 12:00:00"),
        ("tomoro morning", "2025-02-09 00:00:00"),
        ("tomoro for afternoon", "2025-02-09 12:00:00"),
        ("yestaday evening", "2025-02-07 12:00:00"),
        ("next tomorrow night", "2025-02-10 12:00:00"),
        ("todey in di morning", "2025-02-08 00:00:00"),
        // Part-of-day + time
        ("tonight 8pm", "2025-02-08 20:00:00"),
        ("tonight at 9", "2025-02-08 21:00:00"),
        ("last night 10pm", "2025-02-07 22:00:00"),
        ("last night 12:30", "2025-02-07 00:30:00"),
        ("las nait by 2", "2025-02-07 02:00:00"),
        ("dis morning 8:30", "2025-02-08 08:30:00"),
        ("tomoro morning 9 o'clock", "2025-02-09 09:00:00"),
        ("tomoro morning by 8", "2025-02-09 08:00:00"),
        ("tomoro for afternoon at 2:15", "2025-02-09 14:15:00"),
        ("next tomorrow evening 7:00", "2025-02-10 19:00:00"),
        ("tomoro night 2:30am", "2025-02-09 02:30:00"),
        ("tomoro night 9pm", "2025-02-09 21:00:00"),
        // Pidgin weekday modifiers & post-modifiers
        ("dis past Monday", "2025-02-03 00:00:00"),
        ("las Friday", "2025-02-07 00:00:00"),
        ("dis next Monday", "2025-02-10 00:00:00"),
        ("nekst Friday", "2025-02-14 00:00:00"),
        ("coming Sunday", "2025-02-09 00:00:00"),
        ("dis coming Monday", "2025-02-10 00:00:00"),
        ("Monday wey dey come", "2025-02-10 00:00:00"),
        ("Friday wey de come", "2025-02-14 00:00:00"),
        ("Monday wey don pass", "2025-02-03 00:00:00"),
        ("Friday wey pass", "2025-02-07 00:00:00"),
        ("next Monday morning", "2025-02-10 00:00:00"),
        ("next Friday for evening at 7pm", "2025-02-14 19:00:00"),
        ("Monday wey dey come morning 8am", "2025-02-10 08:00:00"),
        ("last Friday night 9:30pm", "2025-02-07 21:30:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }
}

#[test]
fn pidgin_orthography_and_extended_patterns() {
    let p = Parser::default();
    let o = opts();

    for (input, expected) in [
        // Pidgin relative days
        ("tọdẹy", "2025-02-08 00:00:00"),
        ("tọdẹ", "2025-02-08 00:00:00"),
        ("tidey", "2025-02-08 00:00:00"),
        ("tudey", "2025-02-08 00:00:00"),
        ("dis day", "2025-02-08 00:00:00"),
        ("tomorow", "2025-02-09 00:00:00"),
        ("tumoro", "2025-02-09 00:00:00"),
        ("tọmọrọ", "2025-02-09 00:00:00"),
        ("tomo", "2025-02-09 00:00:00"),
        ("yestiday", "2025-02-07 00:00:00"),
        ("yesterde", "2025-02-07 00:00:00"),
        ("yẹstadẹ", "2025-02-07 00:00:00"),
        ("next-tomorrow", "2025-02-10 00:00:00"),
        ("di day after tomoro", "2025-02-10 00:00:00"),
        ("di day before yestaday", "2025-02-06 00:00:00"),
        // Pidgin weekdays & dotted abbreviations
        ("monde", "2025-02-10 00:00:00"),
        ("mọndẹ", "2025-02-10 00:00:00"),
        ("mande", "2025-02-10 00:00:00"),
        ("tuzday", "2025-02-11 00:00:00"),
        ("tuzde", "2025-02-11 00:00:00"),
        ("wensday", "2025-02-12 00:00:00"),
        ("wẹnsdẹ", "2025-02-12 00:00:00"),
        ("tọsday", "2025-02-13 00:00:00"),
        ("tasde", "2025-02-13 00:00:00"),
        ("fraide", "2025-02-14 00:00:00"),
        ("frayde", "2025-02-14 00:00:00"),
        ("satode", "2025-02-15 00:00:00"),
        ("satdi", "2025-02-15 00:00:00"),
        ("sonde", "2025-02-09 00:00:00"),
        ("sọndẹ", "2025-02-09 00:00:00"),
        ("Mon.", "2025-02-10 00:00:00"),
        ("Wed.", "2025-02-12 00:00:00"),
        ("Fri.", "2025-02-14 00:00:00"),
        // Pidgin months & dotted abbreviations
        ("Januari", "2026-01-01 00:00:00"),
        ("Janwari", "2026-01-01 00:00:00"),
        ("Febuari", "2025-02-01 00:00:00"),
        ("Febwari", "2025-02-01 00:00:00"),
        ("Mach", "2025-03-01 00:00:00"),
        ("Epril", "2025-04-01 00:00:00"),
        ("Julai", "2025-07-01 00:00:00"),
        ("Ogost", "2025-08-01 00:00:00"),
        ("Ọgọst", "2025-08-01 00:00:00"),
        ("Septemba", "2025-09-01 00:00:00"),
        ("Oktoba", "2025-10-01 00:00:00"),
        ("Ọktọba", "2025-10-01 00:00:00"),
        ("Novemba", "2025-11-01 00:00:00"),
        ("Disemba", "2025-12-01 00:00:00"),
        ("Disẹmba", "2025-12-01 00:00:00"),
        ("Dísẹmba", "2025-12-01 00:00:00"),
        ("Jan.", "2026-01-01 00:00:00"),
        ("Sept.", "2025-09-01 00:00:00"),
        ("Dec.", "2025-12-01 00:00:00"),
        // Extended weekend & calendar anchors
        ("week-end", "2025-02-09 00:00:00"),
        ("week end", "2025-02-09 00:00:00"),
        ("wikend", "2025-02-09 00:00:00"),
        ("wikẹnd", "2025-02-09 00:00:00"),
        ("weekend wey dey come", "2025-02-09 00:00:00"),
        ("last weekend", "2025-02-02 00:00:00"),
        ("las wikend", "2025-02-02 00:00:00"),
        ("dis past weekend", "2025-02-02 00:00:00"),
        ("weekend wey don pass", "2025-02-02 00:00:00"),
        ("week after next", "2025-02-16 00:00:00"),
        ("di week after next", "2025-02-16 00:00:00"),
        ("upper week", "2025-02-16 00:00:00"),
        ("month after next", "2025-04-01 00:00:00"),
        ("upper month", "2025-04-01 00:00:00"),
        ("year after next", "2027-02-01 00:00:00"),
        ("upper year", "2027-02-01 00:00:00"),
        ("current week", "2025-02-02 00:00:00"),
        ("previous week", "2025-01-26 00:00:00"),
        ("dis past month", "2025-01-01 00:00:00"),
        ("las year", "2024-02-01 00:00:00"),
        ("dis wik", "2025-02-02 00:00:00"),
        ("next mọnt", "2025-03-01 00:00:00"),
        ("last yia", "2024-02-01 00:00:00"),
        ("week wey dey come", "2025-02-09 00:00:00"),
        ("month wey don pass", "2025-01-01 00:00:00"),
        ("year wey dey come", "2026-02-01 00:00:00"),
        // Extended offsets & word counts
        ("inside 3 days", "2025-02-11 00:00:00"),
        ("insaid 2 weeks", "2025-02-22 00:00:00"),
        ("after 4 days", "2025-02-12 00:00:00"),
        ("after one week", "2025-02-15 00:00:00"),
        ("3 days' time", "2025-02-11 00:00:00"),
        ("2 weeks’ time", "2025-02-22 00:00:00"),
        ("4 days later", "2025-02-12 00:00:00"),
        ("2 weeks wey dey come", "2025-02-22 00:00:00"),
        ("3 days back", "2025-02-05 00:00:00"),
        ("2 weeks before", "2025-01-25 00:00:00"),
        ("5 days don pass", "2025-02-03 00:00:00"),
        ("2 weeks wey don pass", "2025-01-25 00:00:00"),
        ("a day ago", "2025-02-07 00:00:00"),
        ("wan day ago", "2025-02-07 00:00:00"),
        ("two weeks time", "2025-02-22 00:00:00"),
        ("tiri days from now", "2025-02-11 00:00:00"),
        ("twenty-one days ago", "2025-01-18 00:00:00"),
        ("a hundred days from now", "2025-05-19 00:00:00"),
        ("2 wiks ago", "2025-01-25 00:00:00"),
        ("3 mọnts time", "2025-05-01 00:00:00"),
        ("1 yia from now", "2026-02-01 00:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }
}

#[test]
fn extended_dates_spoken_times_and_guards() {
    let p = Parser::default();
    let mut o = opts();

    for (input, expected) in [
        // Numeric date variants (ISO variants, 2-digit year, hyphen/dot, DD/MM)
        ("2025.03.15", "2025-03-15 00:00:00"),
        ("2025/03/15", "2025-03-15 00:00:00"),
        ("15/03/25", "2025-03-15 00:00:00"),
        ("15/03/99", "1999-03-15 00:00:00"),
        ("15-03-2025", "2025-03-15 00:00:00"),
        ("15.03.2025", "2025-03-15 00:00:00"),
        ("05.03.25", "2025-03-05 00:00:00"),
        ("15/03", "2025-03-15 00:00:00"),
        ("05/01", "2026-01-05 00:00:00"),
        ("29/02", "2028-02-29 00:00:00"),
        // Month-year & named-year
        ("January 2025", "2025-01-01 00:00:00"),
        ("February 2024", "2024-02-01 00:00:00"),
        ("March, 2026", "2026-03-01 00:00:00"),
        ("May for 2026", "2026-05-01 00:00:00"),
        ("year 2026", "2026-02-01 00:00:00"),
        ("for year 2026", "2026-02-01 00:00:00"),
        ("yia 2027", "2027-02-01 00:00:00"),
        // Day/Month connectors & word ordinals
        ("di 15th of March", "2025-03-15 00:00:00"),
        ("the first of May", "2025-05-01 00:00:00"),
        ("15-March-2026", "2026-03-15 00:00:00"),
        ("15 March, 2026", "2026-03-15 00:00:00"),
        ("twenty-first of March", "2025-03-21 00:00:00"),
        ("tati-fẹst Mach", "2025-03-31 00:00:00"),
        ("March the 15th", "2025-03-15 00:00:00"),
        ("May di first", "2025-05-01 00:00:00"),
        ("March 15, 2026", "2026-03-15 00:00:00"),
        ("on di 15", "2025-02-15 00:00:00"),
        ("for the 8", "2025-03-08 00:00:00"),
        // HMS, colon + part-of-day, dotted am/pm, spoken word times
        ("14:30:45", "2025-02-08 14:30:00"),
        ("09:15:00", "2025-02-09 09:15:00"),
        ("3:45:10 pm", "2025-02-08 15:45:00"),
        ("8:05:30 for morning", "2025-02-09 08:05:00"),
        ("8:30 monin", "2025-02-09 08:30:00"),
        ("2:15 afternoon", "2025-02-08 14:15:00"),
        ("7:00 ivnin", "2025-02-08 19:00:00"),
        ("12:30 noon", "2025-02-08 12:30:00"),
        ("12:15 midnight", "2025-02-09 00:15:00"),
        ("8:00 ọklọk", "2025-02-09 08:00:00"),
        ("3 a.m.", "2025-02-09 03:00:00"),
        ("3 p.m.", "2025-02-08 15:00:00"),
        ("three pm", "2025-02-08 15:00:00"),
        ("wan pm", "2025-02-08 13:00:00"),
        ("faiv am", "2025-02-09 05:00:00"),
        // Spoken minutes past/to, kwata, clock, bare hour+meridiem, fixed times, at/by hour
        ("haf past 3", "2025-02-09 03:30:00"),
        ("half past noon", "2025-02-08 12:30:00"),
        ("half past midnight", "2025-02-09 00:30:00"),
        ("a quarter past 4", "2025-02-09 04:15:00"),
        ("wan kwata past 4", "2025-02-09 04:15:00"),
        ("a quarter to 5", "2025-02-09 04:45:00"),
        ("quarter to 1", "2025-02-09 00:45:00"),
        ("quarter to 1pm", "2025-02-08 12:45:00"),
        ("quarter to noon", "2025-02-08 11:45:00"),
        ("quarter to midnight", "2025-02-08 23:45:00"),
        ("10 minutes past 3", "2025-02-09 03:10:00"),
        ("10 mins past 3", "2025-02-09 03:10:00"),
        ("10 past 3", "2025-02-09 03:10:00"),
        ("ten past three for afternoon", "2025-02-08 15:10:00"),
        ("10 minutes to 4", "2025-02-09 03:50:00"),
        ("10 to 4", "2025-02-09 03:50:00"),
        ("twenty to 6 for evening", "2025-02-08 17:40:00"),
        ("12 noon", "2025-02-08 12:00:00"),
        ("12 o'clock midnight", "2025-02-09 00:00:00"),
        ("twelve ọklọk", "2025-02-08 12:00:00"),
        ("clock 3", "2025-02-09 03:00:00"),
        ("don clock 5", "2025-02-09 05:00:00"),
        ("don clock 3 for afternoon", "2025-02-08 15:00:00"),
        ("8 monin", "2025-02-09 08:00:00"),
        ("2 aftanun", "2025-02-08 14:00:00"),
        ("7 ivnin", "2025-02-08 19:00:00"),
        ("12 for night", "2025-02-09 00:00:00"),
        ("2 for night", "2025-02-09 02:00:00"),
        ("5 for night", "2025-02-08 17:00:00"),
        ("midnait", "2025-02-09 00:00:00"),
        ("midday", "2025-02-08 12:00:00"),
        ("midde", "2025-02-08 12:00:00"),
        ("at 14", "2025-02-08 14:00:00"),
        ("by ten", "2025-02-09 10:00:00"),
        ("tomoro by 5", "2025-02-09 05:00:00"),
        ("tomoro at 14", "2025-02-09 14:00:00"),
    ] {
        assert_dt(&p, &o, input, expected);
    }

    // Pidgin false-positive guards
    assert_span_dt(
        &p,
        &o,
        "next week go sweet",
        "next week",
        "2025-02-09 00:00:00",
    );
    assert_span_dt(&p, &o, "March 3 days", "March", "2025-03-01 00:00:00");
    assert_span_dt(&p, &o, "March 500 naira", "March", "2025-03-01 00:00:00");
    assert_span_dt(
        &p,
        &o,
        "tomorrow morning 3 days",
        "tomorrow morning",
        "2025-02-09 00:00:00",
    );

    o.range = true;
    for input in [
        "3 days go sweet",
        "at 3 naira",
        "by 5 days",
        "1st place",
        "2nd floor",
        "3rd time",
        "5th birthday",
        "10th anniversary",
    ] {
        assert!(p.parse(input, &o).unwrap().is_empty(), "{input:?}");
    }
}
