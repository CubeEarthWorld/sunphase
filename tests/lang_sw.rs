use sunphase::{Error, Match, NaiveDate, NaiveDateTime, Options, Parser};

fn ref_dt() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2025, 2, 8)
        .unwrap()
        .and_hms_opt(11, 5, 0)
        .unwrap()
}

fn sw_opts() -> Options<'static> {
    let mut o = Options::new(ref_dt());
    o.languages = &["sw"];
    o
}

fn parse_one(parser: &Parser, text: &str, opts: &Options<'_>) -> Match {
    let results = parser.parse(text, opts).unwrap();
    assert_eq!(
        results.len(),
        1,
        "expected 1 match for {text:?}, got {results:?}"
    );
    results.into_iter().next().unwrap()
}

fn assert_dates(parser: &Parser, opts: &Options<'_>, cases: &[(&str, &str)]) {
    for &(input, expected) in cases {
        let m = parse_one(parser, input, opts);
        assert_eq!(m.date.to_string(), expected, "input: {input:?}");
    }
}

fn assert_empty(parser: &Parser, opts: &Options<'_>, inputs: &[&str]) {
    for &input in inputs {
        let results = parser.parse(input, opts).unwrap();
        assert!(
            results.is_empty(),
            "expected no matches for {input:?}, got {results:?}"
        );
    }
}

#[test]
fn sw_relative_days_and_tonight() {
    let p = Parser::default();
    let o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            ("leo", "2025-02-08 00:00:00"),
            ("Leo", "2025-02-08 00:00:00"),
            ("LEO", "2025-02-08 00:00:00"),
            ("siku ya leo", "2025-02-08 00:00:00"),
            ("kesho", "2025-02-09 00:00:00"),
            ("Kesho", "2025-02-09 00:00:00"),
            ("kesho kutwa", "2025-02-10 00:00:00"),
            ("keshokutwa", "2025-02-10 00:00:00"),
            ("mtondo", "2025-02-11 00:00:00"),
            ("mtondogoo", "2025-02-12 00:00:00"),
            ("jana", "2025-02-07 00:00:00"),
            ("juzi", "2025-02-06 00:00:00"),
        ],
    );

    let today = NaiveDate::from_ymd_opt(2025, 2, 8).unwrap();
    for phrase in ["usiku huu", "leo usiku"] {
        let m = parse_one(&p, phrase, &o);
        assert_eq!(m.date.date(), today, "{phrase}");
        assert_eq!(&phrase[m.start..m.end], phrase);
    }

    let sentence = "Tukutane leo usiku nyumbani.";
    let m = parse_one(&p, sentence, &o);
    assert_eq!(m.date.date(), today);
    assert_eq!(&sentence[m.start..m.end], "leo usiku");
}

#[test]
fn sw_part_of_day() {
    let p = Parser::default();
    let o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            ("asubuhi hii", "2025-02-08 00:00:00"),
            ("leo asubuhi", "2025-02-08 00:00:00"),
            ("leo alfajiri", "2025-02-08 00:00:00"),
            ("alfajir ya kesho", "2025-02-09 00:00:00"),
            ("kesho kutwa asubuhi", "2025-02-10 00:00:00"),
            ("leo mchana", "2025-02-08 12:00:00"),
            ("jioni hii", "2025-02-08 12:00:00"),
            ("kesho jioni", "2025-02-09 12:00:00"),
            ("jana alasiri", "2025-02-07 12:00:00"),
            ("juzi jioni", "2025-02-06 12:00:00"),
            ("usiku wa kesho", "2025-02-09 12:00:00"),
            ("jioni ya leo", "2025-02-08 12:00:00"),
            // Part-of-day combined with HH:MM
            ("leo asubuhi saa 08:30", "2025-02-08 08:30:00"),
            ("kesho jioni saa 07:30", "2025-02-09 19:30:00"),
        ],
    );
}

#[test]
fn sw_weekdays_and_modifiers() {
    let p = Parser::default();
    let o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            ("Jumapili", "2025-02-09 00:00:00"),
            ("Jumatatu", "2025-02-10 00:00:00"),
            ("Jumanne", "2025-02-11 00:00:00"),
            ("Jumatano", "2025-02-12 00:00:00"),
            ("Alhamisi", "2025-02-13 00:00:00"),
            ("Alkhamisi", "2025-02-13 00:00:00"),
            ("Alhamis", "2025-02-13 00:00:00"),
            ("Ijumaa", "2025-02-14 00:00:00"),
            ("Ijuma", "2025-02-14 00:00:00"),
            ("Jumamosi", "2025-02-15 00:00:00"),
            // Abbreviations (with and without trailing period)
            ("Jtatu", "2025-02-10 00:00:00"),
            ("Jtatu.", "2025-02-10 00:00:00"),
            ("Jtt", "2025-02-10 00:00:00"),
            ("Jnne", "2025-02-11 00:00:00"),
            ("Jnne.", "2025-02-11 00:00:00"),
            ("Jnn", "2025-02-11 00:00:00"),
            ("Jtano", "2025-02-12 00:00:00"),
            ("Jtano.", "2025-02-12 00:00:00"),
            ("Jtn", "2025-02-12 00:00:00"),
            ("Alh", "2025-02-13 00:00:00"),
            ("Alh.", "2025-02-13 00:00:00"),
            ("Iju", "2025-02-14 00:00:00"),
            ("Ijm.", "2025-02-14 00:00:00"),
            ("Jmosi", "2025-02-15 00:00:00"),
            ("Jmosi.", "2025-02-15 00:00:00"),
            ("Jms", "2025-02-15 00:00:00"),
            ("Jpili", "2025-02-09 00:00:00"),
            ("Jpili.", "2025-02-09 00:00:00"),
            ("Jpl.", "2025-02-09 00:00:00"),
            // `siku ya <weekday>` and case-insensitivity
            ("jumatatu", "2025-02-10 00:00:00"),
            ("ijumaa", "2025-02-14 00:00:00"),
            ("jumapili", "2025-02-09 00:00:00"),
            ("siku ya Jumatatu", "2025-02-10 00:00:00"),
            ("siku ya Ijumaa", "2025-02-14 00:00:00"),
            // Next <weekday>
            ("Jumapili ijayo", "2025-02-09 00:00:00"),
            ("Jumatatu ijayo", "2025-02-10 00:00:00"),
            ("Jumatatu ya ijayo", "2025-02-10 00:00:00"),
            ("Jumanne inayokuja", "2025-02-11 00:00:00"),
            ("Jumatano inayofuata", "2025-02-12 00:00:00"),
            ("Jumamosi ijayo", "2025-02-15 00:00:00"),
            // Last <weekday>
            ("Jumatatu iliyopita", "2025-02-03 00:00:00"),
            ("Alhamisi ilopita", "2025-02-06 00:00:00"),
            ("Ijumaa iliyopita", "2025-02-07 00:00:00"),
            ("Ijumaa iliopita", "2025-02-07 00:00:00"),
            ("Jumamosi iliyopita", "2025-02-01 00:00:00"),
            ("Jumamosi iliyotangulia", "2025-02-01 00:00:00"),
            ("Jumapili iliyopita", "2025-02-02 00:00:00"),
            ("siku ya Jumatatu iliyopita", "2025-02-03 00:00:00"),
            // This <weekday> (upcoming)
            ("Jumapili hii", "2025-02-09 00:00:00"),
            ("Jumatatu hii", "2025-02-10 00:00:00"),
            ("Alhamisi hii", "2025-02-13 00:00:00"),
            ("siku ya Ijumaa hii", "2025-02-14 00:00:00"),
        ],
    );
}

#[test]
fn sw_nth_weekday_of_month() {
    let p = Parser::default();
    let o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            ("Jumatatu ya tatu ya Machi", "2025-03-17 00:00:00"),
            ("Jumatatu ya mwisho ya Februari", "2025-02-24 00:00:00"),
            ("Ijumaa ya kwanza ya Aprili", "2025-04-04 00:00:00"),
            (
                "siku ya Jumapili ya pili ya mwezi wa tatu",
                "2025-03-09 00:00:00",
            ),
            ("Jumatatu ya 1 ya Januari", "2026-01-05 00:00:00"),
            ("Jumatatu ya tatu ya Machi saa 15:00", "2025-03-17 15:00:00"),
        ],
    );

    assert_empty(&p, &o, &["Jumatatu ya tano ya Februari"]);
}

#[test]
fn sw_calendar_anchors_and_weekend() {
    let p = Parser::default();
    let o = sw_opts();

    for (input, expected, rtype) in [
        ("wiki hii", "2025-02-02 00:00:00", Some("week")),
        ("juma hili", "2025-02-02 00:00:00", Some("week")),
        ("wiki ijayo", "2025-02-09 00:00:00", Some("week")),
        ("juma lijalo", "2025-02-09 00:00:00", Some("week")),
        ("wiki inayokuja", "2025-02-09 00:00:00", Some("week")),
        ("wiki iliyopita", "2025-01-26 00:00:00", Some("week")),
        ("wiki ilopita", "2025-01-26 00:00:00", Some("week")),
        ("wiki iliyotangulia", "2025-01-26 00:00:00", Some("week")),
        ("juma lililopita", "2025-01-26 00:00:00", Some("week")),
        ("mwezi huu", "2025-02-01 00:00:00", Some("month")),
        ("mwezi ujao", "2025-03-01 00:00:00", Some("month")),
        ("mwezi unaokuja", "2025-03-01 00:00:00", Some("month")),
        ("mwezi unaofuata", "2025-03-01 00:00:00", Some("month")),
        ("mwezi uliopita", "2025-01-01 00:00:00", Some("month")),
        ("mwezi ulopita", "2025-01-01 00:00:00", Some("month")),
        ("mwezi uliotangulia", "2025-01-01 00:00:00", Some("month")),
        ("mwaka huu", "2025-02-01 00:00:00", None),
        ("mwaka ujao", "2026-02-01 00:00:00", None),
        ("mwakani", "2026-02-01 00:00:00", None),
        ("mwaka kesho", "2026-02-01 00:00:00", None),
        ("mwaka unaokuja", "2026-02-01 00:00:00", None),
        ("mwaka uliopita", "2024-02-01 00:00:00", None),
        ("mwaka jana", "2024-02-01 00:00:00", None),
        ("mwaka wa jana", "2024-02-01 00:00:00", None),
        ("mwaka juzi", "2023-02-01 00:00:00", None),
        ("mwaka wa juzi", "2023-02-01 00:00:00", None),
        ("wikendi", "2025-02-09 00:00:00", None),
        ("wikiendi", "2025-02-09 00:00:00", None),
        ("wikendi hii", "2025-02-09 00:00:00", None),
        ("wikendi ijayo", "2025-02-09 00:00:00", None),
        ("wikendi inayokuja", "2025-02-09 00:00:00", None),
        ("mwisho wa wiki", "2025-02-09 00:00:00", None),
        ("mwishoni mwa wiki", "2025-02-09 00:00:00", None),
        ("mwisho wa juma", "2025-02-09 00:00:00", None),
        ("mwishoni mwa juma", "2025-02-09 00:00:00", None),
        ("mwisho wa wiki huu", "2025-02-09 00:00:00", None),
        ("mwisho wa wiki ujao", "2025-02-09 00:00:00", None),
        ("wikendi iliyopita", "2025-02-02 00:00:00", None),
        ("mwisho wa wiki uliopita", "2025-02-02 00:00:00", None),
        ("mwisho wa juma lililopita", "2025-02-02 00:00:00", None),
    ] {
        let m = parse_one(&p, input, &o);
        assert_eq!(&input[m.start..m.end], input, "{input}");
        assert_eq!(m.date.to_string(), expected, "{input}");
        assert_eq!(m.range_type, rtype, "{input}");
    }
}

#[test]
fn sw_months_loanwords_and_ordinals() {
    let p = Parser::default();
    let o = sw_opts();

    for (input, expected) in [
        ("Januari", "2026-01-01 00:00:00"),
        ("Februari", "2025-02-01 00:00:00"),
        ("Machi", "2025-03-01 00:00:00"),
        ("Aprili", "2025-04-01 00:00:00"),
        ("Mei", "2025-05-01 00:00:00"),
        ("Juni", "2025-06-01 00:00:00"),
        ("Julai", "2025-07-01 00:00:00"),
        ("Agosti", "2025-08-01 00:00:00"),
        ("Septemba", "2025-09-01 00:00:00"),
        ("Oktoba", "2025-10-01 00:00:00"),
        ("Octoba", "2025-10-01 00:00:00"),
        ("Novemba", "2025-11-01 00:00:00"),
        ("Desemba", "2025-12-01 00:00:00"),
        ("Disemba", "2025-12-01 00:00:00"),
        // Abbreviations
        ("Jan", "2026-01-01 00:00:00"),
        ("Jan.", "2026-01-01 00:00:00"),
        ("Feb", "2025-02-01 00:00:00"),
        ("Feb.", "2025-02-01 00:00:00"),
        ("Mac.", "2025-03-01 00:00:00"),
        ("Apr", "2025-04-01 00:00:00"),
        ("Apr.", "2025-04-01 00:00:00"),
        ("Jun", "2025-06-01 00:00:00"),
        ("Jul", "2025-07-01 00:00:00"),
        ("Ago.", "2025-08-01 00:00:00"),
        ("Sep", "2025-09-01 00:00:00"),
        ("Sept", "2025-09-01 00:00:00"),
        ("Okt", "2025-10-01 00:00:00"),
        ("Oct.", "2025-10-01 00:00:00"),
        ("Nov", "2025-11-01 00:00:00"),
        ("Des", "2025-12-01 00:00:00"),
        ("Dis.", "2025-12-01 00:00:00"),
        // `mwezi wa ...` ordinals, digits, and named forms
        ("mwezi wa kwanza", "2026-01-01 00:00:00"),
        ("mwezi wa mosi", "2026-01-01 00:00:00"),
        ("mwezi wa 1", "2026-01-01 00:00:00"),
        ("mwezi wa pili", "2025-02-01 00:00:00"),
        ("mwezi wa tatu", "2025-03-01 00:00:00"),
        ("mwezi wa 03", "2025-03-01 00:00:00"),
        ("mwezi Machi", "2025-03-01 00:00:00"),
        ("mwezi wa Machi", "2025-03-01 00:00:00"),
        ("mwezi wa nne", "2025-04-01 00:00:00"),
        ("mwezi wa tano", "2025-05-01 00:00:00"),
        ("mwezi wa sita", "2025-06-01 00:00:00"),
        ("mwezi wa saba", "2025-07-01 00:00:00"),
        ("mwezi wa nane", "2025-08-01 00:00:00"),
        ("mwezi wa tisa", "2025-09-01 00:00:00"),
        ("mwezi wa kumi", "2025-10-01 00:00:00"),
        ("mwezi wa kumi na moja", "2025-11-01 00:00:00"),
        ("mwezi wa kumi na mbili", "2025-12-01 00:00:00"),
        ("mwezi wa 12", "2025-12-01 00:00:00"),
    ] {
        let m = parse_one(&p, input, &o);
        assert_eq!(m.date.to_string(), expected, "{input}");
        assert_eq!(m.range_type, Some("month"), "{input}");
    }

    assert_dates(
        &p,
        &o,
        &[
            ("Januari 2025", "2025-01-01 00:00:00"),
            ("Machi 2026", "2026-03-01 00:00:00"),
            ("Machi, 2026", "2026-03-01 00:00:00"),
            ("Machi mwaka 2026", "2026-03-01 00:00:00"),
            ("Machi mwaka wa 2026", "2026-03-01 00:00:00"),
            ("mwezi wa tano 2026", "2026-05-01 00:00:00"),
            ("mwezi wa 3 mwaka 2026", "2026-03-01 00:00:00"),
            ("mwaka 2026", "2026-02-01 00:00:00"),
            ("mwaka wa 2026", "2026-02-01 00:00:00"),
        ],
    );
}

#[test]
fn sw_calendar_dates_and_numeric_formats() {
    let p = Parser::default();
    let mut o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            ("tarehe 8 Februari", "2025-02-08 00:00:00"),
            ("tarehe 7 Februari", "2026-02-07 00:00:00"),
            ("tarehe 9 Februari", "2025-02-09 00:00:00"),
            ("tarehe 31 Januari", "2026-01-31 00:00:00"),
            ("tarehe 15 Machi", "2025-03-15 00:00:00"),
            ("tarehe 15 Machi 2026", "2026-03-15 00:00:00"),
            ("tarehe 29 Februari", "2028-02-29 00:00:00"),
            ("tarehe 29 Februari 2024", "2024-02-29 00:00:00"),
            ("tarehe 15 mwezi wa tatu", "2025-03-15 00:00:00"),
            ("tarehe 5 mwezi wa pili", "2026-02-05 00:00:00"),
            (
                "tarehe 20 mwezi wa kumi na mbili 2025",
                "2025-12-20 00:00:00",
            ),
            ("tarehe ya kwanza Machi", "2025-03-01 00:00:00"),
            ("tarehe mosi Machi", "2025-03-01 00:00:00"),
            ("tarehe kumi na tano Machi", "2025-03-15 00:00:00"),
            ("siku ya tarehe 15 Machi", "2025-03-15 00:00:00"),
            // Without `tarehe` prefix & compound month abbreviations/separators
            ("15 Machi", "2025-03-15 00:00:00"),
            ("15 ya Machi", "2025-03-15 00:00:00"),
            ("15 mwezi wa Machi", "2025-03-15 00:00:00"),
            ("15-Mac-2025", "2025-03-15 00:00:00"),
            ("15/Ago/2025", "2025-08-15 00:00:00"),
            ("15 Machi, 2026", "2026-03-15 00:00:00"),
            ("15 Machi mwaka wa 2026", "2026-03-15 00:00:00"),
            ("25 Desemba 2025", "2025-12-25 00:00:00"),
            ("ishirini na tano Desemba 2025", "2025-12-25 00:00:00"),
            ("thelathini na moja Machi", "2025-03-31 00:00:00"),
            ("5 Januari", "2026-01-05 00:00:00"),
            ("29 Februari", "2028-02-29 00:00:00"),
            // Month-first (`sw_monthDay`)
            ("Machi 15", "2025-03-15 00:00:00"),
            ("Machi 15, 2026", "2026-03-15 00:00:00"),
            ("Machi tarehe 15", "2025-03-15 00:00:00"),
            ("Machi tarehe 15 mwaka 2026", "2026-03-15 00:00:00"),
            ("mwezi wa tatu tarehe kumi na tano", "2025-03-15 00:00:00"),
            // Standalone day-of-month
            ("tarehe 10", "2025-02-10 00:00:00"),
            ("tarehe kumi", "2025-02-10 00:00:00"),
            ("siku ya tarehe 12", "2025-02-12 00:00:00"),
            ("siku ya 12", "2025-02-12 00:00:00"),
            ("tarehe 8", "2025-03-08 00:00:00"),
            ("tarehe 5", "2025-03-05 00:00:00"),
            ("tarehe mosi", "2025-03-01 00:00:00"),
            ("tarehe ya kwanza", "2025-03-01 00:00:00"),
            ("siku ya mosi", "2025-03-01 00:00:00"),
            ("tarehe 31", "2025-03-31 00:00:00"),
            // Numeric DMY, dot, dash, 2-digit year, day/month, and YMD
            ("15/03/2025", "2025-03-15 00:00:00"),
            ("05/03/2025", "2025-03-05 00:00:00"),
            ("15-03-2025", "2025-03-15 00:00:00"),
            ("15.03.2025", "2025-03-15 00:00:00"),
            ("15/03/25", "2025-03-15 00:00:00"),
            ("15/03/99", "1999-03-15 00:00:00"),
            ("25/12/2026", "2026-12-25 00:00:00"),
            ("tarehe 15/03/2025", "2025-03-15 00:00:00"),
            ("tarehe 15-03-2025", "2025-03-15 00:00:00"),
            ("tarehe 15.03.2025", "2025-03-15 00:00:00"),
            ("tarehe 2025-03-15", "2025-03-15 00:00:00"),
            ("tarehe 15/3", "2025-03-15 00:00:00"),
            ("15/03", "2025-03-15 00:00:00"),
            ("05/03", "2025-03-05 00:00:00"),
            ("2025-03-15", "2025-03-15 00:00:00"),
            ("2025/03/15", "2025-03-15 00:00:00"),
            ("2025.03.15", "2025-03-15 00:00:00"),
        ],
    );

    o.reference = NaiveDate::from_ymd_opt(2025, 4, 30)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    assert_eq!(
        parse_one(&p, "tarehe 31", &o).date.to_string(),
        "2025-05-31 00:00:00"
    );
}

#[test]
fn sw_offsets_and_within_days() {
    let p = Parser::default();
    let o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            // baada ya ...
            ("baada ya siku 1", "2025-02-09 00:00:00"),
            ("baada ya siku 5", "2025-02-13 00:00:00"),
            ("baada ya siku tatu", "2025-02-11 00:00:00"),
            ("baada ya siku mia moja", "2025-05-19 00:00:00"),
            ("baada ya wiki 1", "2025-02-15 00:00:00"),
            ("baada ya juma 1", "2025-02-15 00:00:00"),
            ("baada ya wiki 2", "2025-02-22 00:00:00"),
            ("baada ya wiki mbili", "2025-02-22 00:00:00"),
            ("baada ya majuma 2", "2025-02-22 00:00:00"),
            ("baada ya mwezi 1", "2025-03-01 00:00:00"),
            ("baada ya miezi 3", "2025-05-01 00:00:00"),
            ("baada ya miezi kumi na moja", "2026-01-01 00:00:00"),
            ("baada ya mwaka 1", "2026-02-01 00:00:00"),
            ("baada ya miaka 2", "2027-02-01 00:00:00"),
            // ... iliyopita / zilizopita / uliopita / kabla / nyuma
            ("siku 1 iliyopita", "2025-02-07 00:00:00"),
            ("siku 3 iliyopita", "2025-02-05 00:00:00"),
            ("siku 3 zilizopita", "2025-02-05 00:00:00"),
            ("siku kumi na mbili zilizopita", "2025-01-27 00:00:00"),
            ("siku 3 kabla ya sasa", "2025-02-05 00:00:00"),
            ("wiki 1 iliyopita", "2025-02-01 00:00:00"),
            ("wiki 2 iliyopita", "2025-01-25 00:00:00"),
            ("wiki 2 zilizopita", "2025-01-25 00:00:00"),
            ("majuma 2 yaliyopita", "2025-01-25 00:00:00"),
            ("wiki 2 nyuma", "2025-01-25 00:00:00"),
            ("mwezi 1 uliopita", "2025-01-01 00:00:00"),
            ("miezi 3 iliyopita", "2024-11-01 00:00:00"),
            ("mwaka 1 uliopita", "2024-02-01 00:00:00"),
            ("miaka 2 iliyopita", "2023-02-01 00:00:00"),
            ("miaka 2 iliyotangulia", "2023-02-01 00:00:00"),
            // ... ijayo / zijazo / ujao / kuanzia sasa / baadaye
            ("siku 4 ijayo", "2025-02-12 00:00:00"),
            ("siku 4 zijazo", "2025-02-12 00:00:00"),
            ("siku ishirini na nne zijazo", "2025-03-04 00:00:00"),
            ("siku 3 kuanzia sasa", "2025-02-11 00:00:00"),
            ("siku 5 baadaye", "2025-02-13 00:00:00"),
            ("wiki 2 ijayo", "2025-02-22 00:00:00"),
            ("wiki 2 zijazo", "2025-02-22 00:00:00"),
            ("majuma 2 yajayo", "2025-02-22 00:00:00"),
            ("wiki 2 tangu sasa", "2025-02-22 00:00:00"),
            ("mwezi 1 ujao", "2025-03-01 00:00:00"),
            ("miezi 2 ijayo", "2025-04-01 00:00:00"),
            ("miezi 2 kutoka sasa", "2025-04-01 00:00:00"),
            ("mwaka 1 ujao", "2026-02-01 00:00:00"),
            ("miaka 2 ijayo", "2027-02-01 00:00:00"),
            ("miaka mitatu ijayo", "2028-02-01 00:00:00"),
            ("miaka 2 yanayokuja", "2027-02-01 00:00:00"),
        ],
    );

    for (input, expected_days) in [
        ("ndani ya siku 0", 1),
        ("ndani ya siku 1", 2),
        ("ndani ya siku moja", 2),
        ("ndani ya siku 5", 6),
        ("ndani ya siku tano", 6),
        ("ndani ya siku ishirini na moja", 22),
        ("ndani ya wiki 2", 15),
        ("ndani ya juma moja", 8),
        ("ndani ya majuma 3", 22),
        ("ndani ya muda wa siku 4", 5),
        ("katika muda wa siku 3", 4),
        ("kwa siku 2 zijazo", 3),
        ("ndani ya siku 3 zijazo", 4),
    ] {
        let m = parse_one(&p, input, &o);
        assert_eq!(m.date.to_string(), "2025-02-08 00:00:00", "{input}");
        assert_eq!(m.range_days, Some(expected_days), "{input}");
    }
}

#[test]
fn sw_time_expressions() {
    let p = Parser::default();
    let mut o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            // Standard HH:MM[:SS] (with and without `saa`, kamili, and explicit 24h/standard meridiems)
            ("14:30", "2025-02-08 14:30:00"),
            ("14:30:45", "2025-02-08 14:30:00"),
            ("saa 14:30", "2025-02-08 14:30:00"),
            ("saa 14:30:45", "2025-02-08 14:30:00"),
            ("saa 14:30 kamili", "2025-02-08 14:30:00"),
            ("saa 14:30 alasiri", "2025-02-08 14:30:00"),
            ("saa 20:15 za usiku", "2025-02-08 20:15:00"),
            ("saa 09:30 ya asubuhi", "2025-02-09 09:30:00"),
            ("14:30 mchana", "2025-02-08 14:30:00"),
            ("21:45 usiku", "2025-02-08 21:45:00"),
            ("08:30 asubuhi", "2025-02-09 08:30:00"),
            ("05:30 alfajiri", "2025-02-09 05:30:00"),
            ("09:15", "2025-02-09 09:15:00"),
            ("09:15:30", "2025-02-09 09:15:00"),
            ("saa 09:15", "2025-02-09 09:15:00"),
            ("23:59", "2025-02-08 23:59:00"),
            ("00:00", "2025-02-09 00:00:00"),
            // English-style AM/PM forms
            ("3 p.m.", "2025-02-08 15:00:00"),
            ("10:30 a.m.", "2025-02-09 10:30:00"),
            ("12pm", "2025-02-08 12:00:00"),
            ("12am", "2025-02-09 00:00:00"),
            ("3:15:45 pm", "2025-02-08 15:15:00"),
            // 24h / unambiguous `saa` spoken times
            ("saa 14", "2025-02-08 14:00:00"),
            ("saa 14 kamili", "2025-02-08 14:00:00"),
            ("saa 14 na nusu", "2025-02-08 14:30:00"),
            ("saa 14 na robo", "2025-02-08 14:15:00"),
            ("saa 15 kasorobo", "2025-02-08 14:45:00"),
            ("saa 15 kasoro robo", "2025-02-08 14:45:00"),
            ("saa 14 na dakika 20", "2025-02-08 14:20:00"),
            ("saa 14 dakika 20", "2025-02-08 14:20:00"),
            ("saa 15 kasoro dakika 10", "2025-02-08 14:50:00"),
            ("saa 15 kasoro 10", "2025-02-08 14:50:00"),
            ("dakika 10 kabla ya saa 15", "2025-02-08 14:50:00"),
            ("dakika 20 baada ya saa 14", "2025-02-08 14:20:00"),
            ("saa kumi na nne na nusu", "2025-02-08 14:30:00"),
            ("saa ishirini na tatu", "2025-02-08 23:00:00"),
            ("saa sufuri na dakika kumi", "2025-02-09 00:10:00"),
            // Noon and midnight
            ("adhuhuri", "2025-02-08 12:00:00"),
            ("dhuhuri", "2025-02-08 12:00:00"),
            ("mchana", "2025-02-08 12:00:00"),
            ("usiku wa manane", "2025-02-09 00:00:00"),
            ("manane", "2025-02-09 00:00:00"),
            // Swahili 6-hour-offset `saa N <meridiem>` and spoken fractions
            ("saa 12 asubuhi", "2025-02-09 06:00:00"),
            ("saa 11 alfajiri", "2025-02-09 05:00:00"),
            ("saa 1 asubuhi", "2025-02-09 07:00:00"),
            ("saa 3 asubuhi", "2025-02-09 09:00:00"),
            ("saa 3 za asubuhi", "2025-02-09 09:00:00"),
            ("saa tatu asubuhi", "2025-02-09 09:00:00"),
            ("saa tatu kamili asubuhi", "2025-02-09 09:00:00"),
            ("saa tatu na nusu asubuhi", "2025-02-09 09:30:00"),
            ("saa tatu na robo asubuhi", "2025-02-09 09:15:00"),
            ("saa nne kasorobo asubuhi", "2025-02-09 09:45:00"),
            ("saa 5 asubuhi", "2025-02-09 11:00:00"),
            ("saa 6 mchana", "2025-02-08 12:00:00"),
            ("saa 6 adhuhuri", "2025-02-08 12:00:00"),
            ("saa 6 dhuhuri", "2025-02-08 12:00:00"),
            ("saa 6 kasoro dakika 10 mchana", "2025-02-08 11:50:00"),
            ("saa 6 mchana kasoro dakika 10", "2025-02-08 11:50:00"),
            ("dakika 10 kabla ya saa 6 mchana", "2025-02-08 11:50:00"),
            ("saa 7 mchana", "2025-02-08 13:00:00"),
            ("saa 7 kasorobo mchana", "2025-02-08 12:45:00"),
            ("saa 7 mchana kasorobo", "2025-02-08 12:45:00"),
            ("saa 8 mchana", "2025-02-08 14:00:00"),
            ("saa nane na dakika kumi mchana", "2025-02-08 14:10:00"),
            (
                "dakika ishirini baada ya saa nane mchana",
                "2025-02-08 14:20:00",
            ),
            (
                "dakika kumi kabla ya saa tisa mchana",
                "2025-02-08 14:50:00",
            ),
            ("saa 9 mchana", "2025-02-08 15:00:00"),
            ("saa 9 alasiri", "2025-02-08 15:00:00"),
            ("saa 10 jioni", "2025-02-08 16:00:00"),
            ("saa 11 jioni", "2025-02-08 17:00:00"),
            ("saa 12 jioni", "2025-02-08 18:00:00"),
            ("saa 1 usiku", "2025-02-08 19:00:00"),
            ("saa 2 usiku", "2025-02-08 20:00:00"),
            ("saa 2 ya usiku", "2025-02-08 20:00:00"),
            ("saa 4 usiku", "2025-02-08 22:00:00"),
            ("saa 6 usiku", "2025-02-09 00:00:00"),
            ("saa 6 kasoro dakika 10 usiku", "2025-02-08 23:50:00"),
            ("saa 6 usiku kasoro dakika 10", "2025-02-08 23:50:00"),
            ("saa 8 usiku", "2025-02-09 02:00:00"),
        ],
    );

    // After noon, standalone `adhuhuri` advances to tomorrow.
    o.reference = NaiveDate::from_ymd_opt(2025, 2, 8)
        .unwrap()
        .and_hms_opt(14, 0, 0)
        .unwrap();
    assert_eq!(
        parse_one(&p, "adhuhuri", &o).date.to_string(),
        "2025-02-09 12:00:00"
    );
}

#[test]
fn sw_compositions() {
    let p = Parser::default();
    let o = sw_opts();
    assert_dates(
        &p,
        &o,
        &[
            // Relative day + time
            ("leo saa 09:15", "2025-02-08 09:15:00"),
            ("leo saa 3 asubuhi", "2025-02-08 09:00:00"),
            ("leo usiku wa manane", "2025-02-08 00:00:00"),
            ("leo manane", "2025-02-08 00:00:00"),
            ("kesho saa 14:30", "2025-02-09 14:30:00"),
            ("kesho mnamo saa 14:30", "2025-02-09 14:30:00"),
            ("kesho kwenye saa 14:30", "2025-02-09 14:30:00"),
            ("kesho wakati wa adhuhuri", "2025-02-09 12:00:00"),
            ("kesho saa 8 mchana", "2025-02-09 14:00:00"),
            ("kesho adhuhuri", "2025-02-09 12:00:00"),
            ("kesho usiku wa manane", "2025-02-09 00:00:00"),
            ("kesho kutwa saa 2 usiku", "2025-02-10 20:00:00"),
            ("jana saa 10 jioni", "2025-02-07 16:00:00"),
            ("juzi saa 19:45", "2025-02-06 19:45:00"),
            // Offset + time
            ("baada ya siku 3 saa 15:00", "2025-02-11 15:00:00"),
            ("siku 2 iliyopita saa 09:00", "2025-02-06 09:00:00"),
            // Date + time (including glue words)
            ("tarehe 15 Machi saa 14:30", "2025-03-15 14:30:00"),
            ("tarehe 15 Machi majira ya saa 14:30", "2025-03-15 14:30:00"),
            ("tarehe 15 Machi 2026 saa 09:00", "2026-03-15 09:00:00"),
            ("15 Machi saa 8 mchana", "2025-03-15 14:00:00"),
            ("15/03/2025 saa 16:00", "2025-03-15 16:00:00"),
            (
                "tarehe 20 mwezi wa kumi na mbili saa 2 usiku",
                "2025-12-20 20:00:00",
            ),
            // Weekday / weekend / anchor + time
            ("Jumatatu saa 14:00", "2025-02-10 14:00:00"),
            ("Jumatatu ifikapo saa 09:00", "2025-02-10 09:00:00"),
            ("Ijumaa ijayo saa 3 asubuhi", "2025-02-14 09:00:00"),
            ("Jumapili iliyopita saa 18:30", "2025-02-02 18:30:00"),
            ("wikendi saa 14:00", "2025-02-09 14:00:00"),
            ("mwisho wa wiki saa 10 jioni", "2025-02-09 16:00:00"),
            ("wiki ijayo Jumatatu saa 09:00", "2025-02-10 09:00:00"),
            ("wiki iliyopita Ijumaa saa 17:00", "2025-01-31 17:00:00"),
            // Calendar anchor + weekday / month / day
            ("mwezi ujao Jumatatu", "2025-03-03 00:00:00"),
            ("Februari Jumatatu", "2025-02-03 00:00:00"),
            ("Jumatatu katika mwezi wa tatu", "2025-03-03 00:00:00"),
            ("mwaka ujao Machi", "2026-03-01 00:00:00"),
            ("mwaka ujao tarehe 15 Machi", "2026-03-15 00:00:00"),
            // Weekday + calendar date + time
            (
                "Jumatatu tarehe 10 Februari saa 15:00",
                "2025-02-10 15:00:00",
            ),
        ],
    );

    // Feb 11, 2025 is Tuesday, not Monday (Jumatatu).
    let mut range_opts = o;
    range_opts.range = true;
    assert!(
        p.parse("Jumatatu tarehe 11 Februari", &range_opts)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn sw_unicode_digits_and_utf8_spans() {
    let p = Parser::default();
    let mut o = sw_opts();
    o.range = true;

    let sentence = "📅 Tukutane tarehe 15 Machi saa 14:30 — sawa?";
    let m = parse_one(&p, sentence, &o);
    assert!(sentence.is_char_boundary(m.start) && sentence.is_char_boundary(m.end));
    assert_eq!(&sentence[m.start..m.end], "tarehe 15 Machi saa 14:30");
    assert_eq!(m.date.to_string(), "2025-03-15 14:30:00");

    // Non-ASCII digits normalized before regex matching, remapped back to original UTF-8 bytes.
    let multi = "😀 tarehe ١٥ Machi na siku ٣ iliyopita";
    let mut matches = p.parse(multi, &o).unwrap();
    matches.sort_by_key(|m| m.start);
    assert_eq!(matches.len(), 2);
    for m in &matches {
        assert!(multi.is_char_boundary(m.start) && multi.is_char_boundary(m.end));
    }
    assert_eq!(&multi[matches[0].start..matches[0].end], "tarehe ١٥ Machi");
    assert_eq!(matches[0].date.to_string(), "2025-03-15 00:00:00");
    assert_eq!(&multi[matches[1].start..matches[1].end], "siku ٣ iliyopita");
    assert_eq!(matches[1].date.to_string(), "2025-02-05 00:00:00");

    let fullwidth = "９😀 tarehe １５ Machi；😀 siku ３ iliyopita";
    let mut spans: Vec<_> = p
        .parse(fullwidth, &o)
        .unwrap()
        .into_iter()
        .map(|m| {
            assert!(fullwidth.is_char_boundary(m.start) && fullwidth.is_char_boundary(m.end));
            &fullwidth[m.start..m.end]
        })
        .collect();
    spans.sort_unstable();
    assert_eq!(spans, ["siku ３ iliyopita", "tarehe １５ Machi"]);

    let expected = p.parse(fullwidth, &o).unwrap();
    o.languages = &["sw", "sw", "universal"];
    assert_eq!(p.parse(fullwidth, &o).unwrap(), expected);
}

#[test]
fn sw_ranges_week_start_and_offsets() {
    let p = Parser::default();
    let mut o = sw_opts();
    o.range = true;

    // Week expansion and compact range
    let week_matches = p.parse("wiki ijayo", &o).unwrap();
    assert_eq!(week_matches.len(), 7);
    assert_eq!(week_matches[0].date.to_string(), "2025-02-09 00:00:00");
    assert_eq!(week_matches[6].date.to_string(), "2025-02-15 00:00:00");
    let compact_week = p.parse_ranges("wiki ijayo", &o).unwrap();
    assert_eq!(compact_week.len(), 1);
    assert_eq!(compact_week[0].range_days, Some(7));
    assert_eq!(compact_week[0].range_type, Some("week"));

    o.week_start = 1;
    let mon_week = p.parse("wiki ijayo", &o).unwrap();
    assert_eq!(mon_week.len(), 7);
    assert_eq!(mon_week[0].date.to_string(), "2025-02-10 00:00:00");
    assert_eq!(mon_week[6].date.to_string(), "2025-02-16 00:00:00");

    // Month expansion (Feb 2025 = 28 days, Mar 2025 = 31 days, Feb 2024 = 29 days)
    o.week_start = 7;
    assert_eq!(p.parse("mwezi huu", &o).unwrap().len(), 28);
    assert_eq!(p.parse("mwezi ujao", &o).unwrap().len(), 31);
    assert_eq!(
        p.parse_ranges("mwezi ujao", &o).unwrap()[0].range_days,
        Some(31)
    );
    let leap_feb = p.parse_ranges("mwaka uliopita Februari", &o).unwrap();
    assert_eq!(leap_feb[0].date.to_string(), "2024-02-01 00:00:00");
    assert_eq!(leap_feb[0].range_days, Some(29));

    // Within N days expansion (N + 1 days)
    let within = p.parse("ndani ya siku 3", &o).unwrap();
    assert_eq!(within.len(), 4);
    assert_eq!(within[0].date.to_string(), "2025-02-08 00:00:00");
    assert_eq!(within[3].date.to_string(), "2025-02-11 00:00:00");
    assert_eq!(
        p.parse_ranges("ndani ya siku 3", &o).unwrap()[0].range_days,
        Some(4)
    );

    // Multi-match document order check (sorted by m.start)
    let text = "Tutaonana kesho saa 10 jioni au Jumatatu tarehe 10 Februari saa 09:00.";
    let mut multi = p.parse(text, &o).unwrap();
    multi.sort_by_key(|m| m.start);
    assert_eq!(multi.len(), 2);
    assert_eq!(multi[0].date.to_string(), "2025-02-09 16:00:00");
    assert_eq!(&text[multi[0].start..multi[0].end], "kesho saa 10 jioni");
    assert_eq!(multi[1].date.to_string(), "2025-02-10 09:00:00");
    assert_eq!(
        &text[multi[1].start..multi[1].end],
        "Jumatatu tarehe 10 Februari saa 09:00"
    );

    // Previous calendar week respects week_start (reference = Wed Feb 12, 2025)
    let mut wed_opts = o.clone();
    wed_opts.reference = "2025-02-12T11:05:00".parse().unwrap();
    for week_start in [1, 7] {
        wed_opts.week_start = week_start;
        assert_eq!(
            parse_one(&p, "wiki iliyopita Jumatatu", &wed_opts)
                .date
                .to_string(),
            "2025-02-03 00:00:00",
            "week_start={week_start}"
        );
    }
    wed_opts.week_start = 1;
    assert_eq!(
        parse_one(&p, "wiki iliyopita Jumapili", &wed_opts)
            .date
            .to_string(),
        "2025-02-09 00:00:00"
    );
    wed_opts.week_start = 7;
    assert_eq!(
        parse_one(&p, "wiki iliyopita Jumapili", &wed_opts)
            .date
            .to_string(),
        "2025-02-02 00:00:00"
    );

    // East Africa Time (UTC+3 = +180 minutes)
    o.offset_minutes = 180;
    o.range = false;
    assert_eq!(
        parse_one(&p, "kesho saa 10:00", &o).date.to_string(),
        "2025-02-09 13:00:00"
    );

    // Error cases
    o.offset_minutes = 0;
    o.range = true;
    assert_eq!(
        p.parse("ndani ya siku 999999", &o),
        Err(Error::RangeTooLarge)
    );
    o.week_start = 2;
    assert_eq!(p.parse("leo", &o), Err(Error::InvalidWeekStart));
}

#[test]
fn sw_negative_and_boundary_cases() {
    let p = Parser::default();
    let mut o = sw_opts();

    assert_empty(
        &p,
        &o,
        &[
            // Attached letters / Swahili words containing date substrings
            "maendeleo",
            "kijana",
            "mjuzi",
            "keshoX",
            "wikiX",
            "msaa",
            "ameishia",
            "tarehe 15Machi",
            "15 MachiA",
            "JumatatuA",
            "FebruariA",
            "tarehe 10A",
            "mwisho wa wikiA",
            // Standalone meridiems or plain sentences without clock times
            "Habari za asubuhi rafiki yangu",
            "Jioni njema",
            "Usiku mwema",
            "Ninapenda kusoma vitabu",
            // Invalid calendar dates & times
            "tarehe 30 Februari",
            "30 Februari 2025",
            "tarehe 29 Februari 2025",
            "tarehe 31 Aprili",
            "31 Juni",
            "tarehe 0",
            "tarehe 32",
            "0/03/2025",
            "32/01/2025",
            "30/02/2025",
            "31/04/2025",
            "29/02/2025",
            "2025-02-30",
            "2025-04-31",
            "25:00",
            "12:60",
            "saa 25:00",
            "saa 12:60",
            "saa 13 asubuhi",
            "saa 20 za asubuhi",
            "saa 0 mchana",
            "saa 0 p.m.",
            "saa 13 a.m.",
            "saa 99 usiku",
            // Guarded duration/count words following `saa N`
            "saa 3 siku",
            "saa 5 dakika",
            "saa 2 zilizopita",
            // Integer / minute overflow
            "siku 999999999999999999999 iliyopita",
            "saa 3:999999999999999999999",
        ],
    );

    // Invalid day in `tarehe <bad> <month>` / `<month> tarehe <bad>` must never match as a day:
    // either the whole phrase yields no matches, or only the standalone month matches.
    for (text, month_span, month_date) in [
        ("tarehe 0 Machi", "Machi", "2025-03-01 00:00:00"),
        ("tarehe 32 Januari", "Januari", "2026-01-01 00:00:00"),
        ("Machi tarehe 0", "Machi", "2025-03-01 00:00:00"),
    ] {
        let results = p.parse(text, &o).unwrap();
        if !results.is_empty() {
            assert_eq!(results.len(), 1, "{text}");
            let m = &results[0];
            assert_eq!(&text[m.start..m.end], month_span, "{text}");
            assert_eq!(m.date.to_string(), month_date, "{text}");
            assert_eq!(m.range_type, Some("month"), "{text}");
        }
    }

    // Unit guard on `sw_monthDay` rejects `"Mei 10 kg"` as May 10; only `"Mei"` matches.
    let unit_text = "Mei 10 kg";
    let m = parse_one(&p, unit_text, &o);
    assert_eq!(&unit_text[m.start..m.end], "Mei");
    assert_eq!(m.date.to_string(), "2025-05-01 00:00:00");
    assert_eq!(m.range_type, Some("month"));

    // Non-date words must not be swallowed by glue.
    o.range = true;
    for (text, expected_count, forbidden) in [
        ("leo maneno mengi saa 14:30", 2, "maneno"),
        ("kesho habari njema tarehe 15 Machi", 2, "habari"),
    ] {
        let mut results = p.parse(text, &o).unwrap();
        results.sort_by_key(|m| m.start);
        assert_eq!(results.len(), expected_count, "{text}");
        assert!(
            results
                .iter()
                .all(|m| !text[m.start..m.end].contains(forbidden)),
            "{text}"
        );
    }
}
