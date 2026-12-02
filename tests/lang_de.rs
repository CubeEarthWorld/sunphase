use sunphase::{Error, Match, NaiveDate, NaiveDateTime, Options, Parser};

fn ref_dt() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2025, 2, 8)
        .unwrap()
        .and_hms_opt(11, 5, 0)
        .unwrap()
}

fn opts() -> Options<'static> {
    let mut o = Options::new(ref_dt());
    o.languages = &["de"];
    o
}

fn dt(y: i32, m: u32, d: u32, h: u32, min: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, min, 0)
        .unwrap()
}

fn parse_one(p: &Parser, text: &str, o: &Options<'_>) -> Match {
    let results = p.parse(text, o).unwrap();
    assert_eq!(
        results.len(),
        1,
        "expected 1 match for {text:?}, got {results:?}"
    );
    results.into_iter().next().unwrap()
}

fn assert_date(p: &Parser, text: &str, expected: &str, o: &Options<'_>) {
    let m = parse_one(p, text, o);
    assert_eq!(m.date.to_string(), expected, "input: {text:?}");
}

fn assert_empty(p: &Parser, text: &str, o: &Options<'_>) {
    let results = p.parse(text, o).unwrap();
    assert!(
        results.is_empty(),
        "expected empty for {text:?}, got {results:?}"
    );
}

#[test]
fn relative_days_and_day_parts() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        ("heute", "2025-02-08 00:00:00"),
        ("Heute", "2025-02-08 00:00:00"),
        ("HEUTE", "2025-02-08 00:00:00"),
        ("morgen", "2025-02-09 00:00:00"),
        ("Morgen", "2025-02-09 00:00:00"),
        ("übermorgen", "2025-02-10 00:00:00"),
        ("Übermorgen", "2025-02-10 00:00:00"),
        ("uebermorgen", "2025-02-10 00:00:00"),
        ("Uebermorgen", "2025-02-10 00:00:00"),
        ("überübermorgen", "2025-02-11 00:00:00"),
        ("ueberuebermorgen", "2025-02-11 00:00:00"),
        ("gestern", "2025-02-07 00:00:00"),
        ("Gestern", "2025-02-07 00:00:00"),
        ("vorgestern", "2025-02-06 00:00:00"),
        ("Vorgestern", "2025-02-06 00:00:00"),
        ("vorvorgestern", "2025-02-05 00:00:00"),
        ("Mittag", "2025-02-08 12:00:00"),
        ("mittag", "2025-02-08 12:00:00"),
        ("am Mittag", "2025-02-08 12:00:00"),
        ("zu Mittag", "2025-02-08 12:00:00"),
        ("Mitternacht", "2025-02-09 00:00:00"),
        ("mitternacht", "2025-02-09 00:00:00"),
        ("mitternachts", "2025-02-09 00:00:00"),
        ("heute Mittag", "2025-02-08 12:00:00"),
        ("heute mittags", "2025-02-08 12:00:00"),
        ("morgen Mittag", "2025-02-09 12:00:00"),
        ("gestern Mittag", "2025-02-07 12:00:00"),
        ("heute Mitternacht", "2025-02-08 00:00:00"),
        ("heute mitternachts", "2025-02-08 00:00:00"),
        ("morgen Mitternacht", "2025-02-09 00:00:00"),
        ("heute früh", "2025-02-08 00:00:00"),
        ("heute früh um 8 Uhr", "2025-02-08 08:00:00"),
        ("morgen früh", "2025-02-09 00:00:00"),
        ("morgen früh um 7:30", "2025-02-09 07:30:00"),
        ("gestern morgens", "2025-02-07 00:00:00"),
        ("übermorgen vormittags", "2025-02-10 00:00:00"),
        ("übermorgen vormittags um 10 Uhr", "2025-02-10 10:00:00"),
        ("heute Abend um 8 Uhr", "2025-02-08 20:00:00"),
        ("morgen Abend um 7:30", "2025-02-09 19:30:00"),
        ("gestern Nacht um 11 Uhr", "2025-02-07 23:00:00"),
        ("heutiger Morgen", "2025-02-08 00:00:00"),
        ("morgiger Vormittag", "2025-02-09 00:00:00"),
        ("morgiger Abend um 8 Uhr", "2025-02-09 20:00:00"),
        ("gestriger Nachmittag", "2025-02-07 12:00:00"),
        ("vergangene Nacht", "2025-02-07 12:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    for text in ["heute Abend", "heute abend", "heute Nacht", "heute nacht"] {
        let m = parse_one(&p, text, &o);
        assert_eq!(&text[m.start..m.end], text, "{text}");
        assert_eq!(
            m.date.date(),
            NaiveDate::from_ymd_opt(2025, 2, 8).unwrap(),
            "{text}"
        );
        assert!(
            m.date >= dt(2025, 2, 8, 12, 0) && m.date < dt(2025, 2, 9, 0, 0),
            "expected evening/night PM hour on 2025-02-08 for {text:?}, got {}",
            m.date
        );
    }
}

#[test]
fn weekdays_full_abbrevs_and_relative_modifiers() {
    let p = Parser::default();
    let mut o = opts();

    // Standalone full weekdays, abbreviations, and "am <weekday>" from Sat 2025-02-08
    for (text, expected) in [
        ("Montag", "2025-02-10 00:00:00"),
        ("montag", "2025-02-10 00:00:00"),
        ("montags", "2025-02-10 00:00:00"),
        ("am Montag", "2025-02-10 00:00:00"),
        ("Mo", "2025-02-10 00:00:00"),
        ("Mo.", "2025-02-10 00:00:00"),
        ("Mon.", "2025-02-10 00:00:00"),
        ("Dienstag", "2025-02-11 00:00:00"),
        ("dienstags", "2025-02-11 00:00:00"),
        ("am Dienstag", "2025-02-11 00:00:00"),
        ("Di", "2025-02-11 00:00:00"),
        ("Di.", "2025-02-11 00:00:00"),
        ("Die.", "2025-02-11 00:00:00"),
        ("Mittwoch", "2025-02-12 00:00:00"),
        ("mittwochs", "2025-02-12 00:00:00"),
        ("am Mittwoch", "2025-02-12 00:00:00"),
        ("Mi", "2025-02-12 00:00:00"),
        ("Mi.", "2025-02-12 00:00:00"),
        ("Mit.", "2025-02-12 00:00:00"),
        ("Donnerstag", "2025-02-13 00:00:00"),
        ("donnerstags", "2025-02-13 00:00:00"),
        ("am Donnerstag", "2025-02-13 00:00:00"),
        ("Do", "2025-02-13 00:00:00"),
        ("Do.", "2025-02-13 00:00:00"),
        ("Don.", "2025-02-13 00:00:00"),
        ("Freitag", "2025-02-14 00:00:00"),
        ("freitags", "2025-02-14 00:00:00"),
        ("am Freitag", "2025-02-14 00:00:00"),
        ("Fr", "2025-02-14 00:00:00"),
        ("Fr.", "2025-02-14 00:00:00"),
        ("Fre.", "2025-02-14 00:00:00"),
        ("Samstag", "2025-02-15 00:00:00"),
        ("samstags", "2025-02-15 00:00:00"),
        ("Sonnabend", "2025-02-15 00:00:00"),
        ("sonnabends", "2025-02-15 00:00:00"),
        ("am Samstag", "2025-02-15 00:00:00"),
        ("Sa", "2025-02-15 00:00:00"),
        ("Sa.", "2025-02-15 00:00:00"),
        ("Sam.", "2025-02-15 00:00:00"),
        ("Sonntag", "2025-02-09 00:00:00"),
        ("sonntags", "2025-02-09 00:00:00"),
        ("am Sonntag", "2025-02-09 00:00:00"),
        ("So", "2025-02-09 00:00:00"),
        ("SO", "2025-02-09 00:00:00"),
        ("So.", "2025-02-09 00:00:00"),
        ("Son.", "2025-02-09 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    // Next / last / this <weekday> (with German case inflections, 2-week offsets, and calendar-week syntax)
    for (text, expected) in [
        ("nächsten Montag", "2025-02-10 00:00:00"),
        ("nächster Montag", "2025-02-10 00:00:00"),
        ("naechsten Montag", "2025-02-10 00:00:00"),
        ("kommenden Mittwoch", "2025-02-12 00:00:00"),
        ("folgenden Donnerstag", "2025-02-13 00:00:00"),
        ("am nächsten Montag", "2025-02-10 00:00:00"),
        ("nächsten Samstag", "2025-02-15 00:00:00"),
        ("nächsten Sonnabend", "2025-02-15 00:00:00"),
        ("nächsten Sa", "2025-02-15 00:00:00"),
        ("nächsten Sonntag", "2025-02-09 00:00:00"),
        ("nächster Sonntag", "2025-02-09 00:00:00"),
        ("nächsten so", "2025-02-09 00:00:00"),
        ("übernächsten Montag", "2025-02-17 00:00:00"),
        ("uebernächsten Montag", "2025-02-17 00:00:00"),
        ("letzten Montag", "2025-02-03 00:00:00"),
        ("letzter Montag", "2025-02-03 00:00:00"),
        ("vergangenen Dienstag", "2025-02-04 00:00:00"),
        ("vorigen Montag", "2025-02-03 00:00:00"),
        ("vorherigen Freitag", "2025-02-07 00:00:00"),
        ("am letzten Montag", "2025-02-03 00:00:00"),
        ("letzten Freitag", "2025-02-07 00:00:00"),
        ("letzten Fr", "2025-02-07 00:00:00"),
        ("letzten Samstag", "2025-02-01 00:00:00"),
        ("letzten Sonntag", "2025-02-02 00:00:00"),
        ("vorletzten Freitag", "2025-01-31 00:00:00"),
        ("diesen Montag", "2025-02-10 00:00:00"),
        ("dieser Montag", "2025-02-10 00:00:00"),
        ("aktuellen Sonntag", "2025-02-09 00:00:00"),
        ("laufenden Samstag", "2025-02-15 00:00:00"),
        ("gegenwärtigen Montag", "2025-02-10 00:00:00"),
        ("jetzigen Sonntag", "2025-02-09 00:00:00"),
        ("Montag in der nächsten Woche", "2025-02-10 00:00:00"),
        ("Mittwoch dieser Woche", "2025-02-05 00:00:00"),
        (
            "Donnerstag in der übernächsten Woche",
            "2025-02-20 00:00:00",
        ),
        ("Dienstag in der vorletzten Woche", "2025-01-21 00:00:00"),
        // Weekday + part of day compounds and phrases
        ("Montagmorgen", "2025-02-10 00:00:00"),
        ("Montag-Abend", "2025-02-10 12:00:00"),
        ("Freitagmittag", "2025-02-14 12:00:00"),
        ("Sonntagmitternacht", "2025-02-09 00:00:00"),
        ("nächsten Freitagabend um 8 Uhr", "2025-02-14 20:00:00"),
        ("letzten Montagmorgen um 9 Uhr", "2025-02-03 09:00:00"),
        ("übernächsten Freitagabend um 7 Uhr", "2025-02-21 19:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    o.week_start = 1;
    assert_date(&p, "diesen Sonntag", "2025-02-09 00:00:00", &o);

    // Mid-week reference (Wednesday 2025-02-12)
    o.reference = "2025-02-12T11:05:00".parse().unwrap();
    assert_date(&p, "letzten Montag", "2025-02-10 00:00:00", &o);
    assert_date(&p, "diesen Freitag", "2025-02-14 00:00:00", &o);
    assert_date(&p, "nächsten Mittwoch", "2025-02-19 00:00:00", &o);
}

#[test]
fn calendar_anchors_and_weekend() {
    let p = Parser::default();
    let mut o = opts();

    for (text, expected) in [
        ("Wochenende", "2025-02-09 00:00:00"),
        ("Wochenendes", "2025-02-09 00:00:00"),
        ("am Wochenende", "2025-02-09 00:00:00"),
        ("dieses Wochenende", "2025-02-09 00:00:00"),
        ("kommendes Wochenende", "2025-02-09 00:00:00"),
        ("aktuelles Wochenende", "2025-02-09 00:00:00"),
        ("übernächstes Wochenende", "2025-02-16 00:00:00"),
        ("letztes Wochenende", "2025-02-02 00:00:00"),
        ("vergangenes Wochenende", "2025-02-02 00:00:00"),
        ("vorletztes Wochenende", "2025-01-26 00:00:00"),
        ("diese Woche", "2025-02-02 00:00:00"),
        ("aktuelle Woche", "2025-02-02 00:00:00"),
        ("nächste Woche", "2025-02-09 00:00:00"),
        ("naechste Woche", "2025-02-09 00:00:00"),
        ("kommende Woche", "2025-02-09 00:00:00"),
        ("übernächste Woche", "2025-02-16 00:00:00"),
        ("letzte Woche", "2025-01-26 00:00:00"),
        ("vorige Woche", "2025-01-26 00:00:00"),
        ("vorletzte Woche", "2025-01-19 00:00:00"),
        ("dieser Monat", "2025-02-01 00:00:00"),
        ("diesen Monat", "2025-02-01 00:00:00"),
        ("laufenden Monat", "2025-02-01 00:00:00"),
        ("nächster Monat", "2025-03-01 00:00:00"),
        ("nächsten Monat", "2025-03-01 00:00:00"),
        ("naechster Monat", "2025-03-01 00:00:00"),
        ("übernächster Monat", "2025-04-01 00:00:00"),
        ("letzter Monat", "2025-01-01 00:00:00"),
        ("letzten Monat", "2025-01-01 00:00:00"),
        ("vorletzter Monat", "2024-12-01 00:00:00"),
        ("dieses Jahr", "2025-02-01 00:00:00"),
        ("gegenwärtiges Jahr", "2025-02-01 00:00:00"),
        ("jetziges Jahr", "2025-02-01 00:00:00"),
        ("heuer", "2025-02-01 00:00:00"),
        ("nächstes Jahr", "2026-02-01 00:00:00"),
        ("naechstes Jahr", "2026-02-01 00:00:00"),
        ("übernächstes Jahr", "2027-02-01 00:00:00"),
        ("letztes Jahr", "2024-02-01 00:00:00"),
        ("Vorjahr", "2024-02-01 00:00:00"),
        ("Vorjahres", "2024-02-01 00:00:00"),
        ("vorletztes Jahr", "2023-02-01 00:00:00"),
        ("nächstes Jahr März", "2026-03-01 00:00:00"),
        ("letztes Jahr Dezember", "2024-12-01 00:00:00"),
        // Next/last/this <month>
        ("nächsten März", "2025-03-01 00:00:00"),
        ("nächsten Februar", "2026-02-01 00:00:00"),
        ("nächsten Januar", "2026-01-01 00:00:00"),
        ("letzten Januar", "2025-01-01 00:00:00"),
        ("letzten Februar", "2024-02-01 00:00:00"),
        ("letzten Dezember", "2024-12-01 00:00:00"),
        ("diesen Mai", "2025-05-01 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    o.week_start = 1;
    assert_date(&p, "diese Woche", "2025-02-03 00:00:00", &o);
    assert_date(&p, "nächste Woche", "2025-02-10 00:00:00", &o);
    assert_date(&p, "letzte Woche", "2025-01-27 00:00:00", &o);
}

#[test]
fn all_twelve_months_and_variants() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        ("Januar", "2026-01-01 00:00:00"),
        ("Januars", "2026-01-01 00:00:00"),
        ("Jänner", "2026-01-01 00:00:00"),
        ("Jänners", "2026-01-01 00:00:00"),
        ("Jaenner", "2026-01-01 00:00:00"),
        ("Jan", "2026-01-01 00:00:00"),
        ("Jän", "2026-01-01 00:00:00"),
        ("Jaen", "2026-01-01 00:00:00"),
        ("im Januar", "2026-01-01 00:00:00"),
        ("Februar", "2025-02-01 00:00:00"),
        ("Februars", "2025-02-01 00:00:00"),
        ("Feber", "2025-02-01 00:00:00"),
        ("Feb", "2025-02-01 00:00:00"),
        ("März", "2025-03-01 00:00:00"),
        ("Maerz", "2025-03-01 00:00:00"),
        ("Mär", "2025-03-01 00:00:00"),
        ("Maer", "2025-03-01 00:00:00"),
        ("Mrz", "2025-03-01 00:00:00"),
        ("im März", "2025-03-01 00:00:00"),
        ("April", "2025-04-01 00:00:00"),
        ("Aprils", "2025-04-01 00:00:00"),
        ("Apr", "2025-04-01 00:00:00"),
        ("Mai", "2025-05-01 00:00:00"),
        ("Juni", "2025-06-01 00:00:00"),
        ("Jun", "2025-06-01 00:00:00"),
        ("Juli", "2025-07-01 00:00:00"),
        ("Jul", "2025-07-01 00:00:00"),
        ("August", "2025-08-01 00:00:00"),
        ("Augusts", "2025-08-01 00:00:00"),
        ("Aug", "2025-08-01 00:00:00"),
        ("September", "2025-09-01 00:00:00"),
        ("Septembers", "2025-09-01 00:00:00"),
        ("Sep", "2025-09-01 00:00:00"),
        ("Sept", "2025-09-01 00:00:00"),
        ("Oktober", "2025-10-01 00:00:00"),
        ("Oktobers", "2025-10-01 00:00:00"),
        ("Okt", "2025-10-01 00:00:00"),
        ("November", "2025-11-01 00:00:00"),
        ("Novembers", "2025-11-01 00:00:00"),
        ("Nov", "2025-11-01 00:00:00"),
        ("Dezember", "2025-12-01 00:00:00"),
        ("Dezembers", "2025-12-01 00:00:00"),
        ("Dez", "2025-12-01 00:00:00"),
        ("März 2026", "2026-03-01 00:00:00"),
        ("März, 2026", "2026-03-01 00:00:00"),
        ("März des Jahres 2026", "2026-03-01 00:00:00"),
        ("März im Jahr 2026", "2026-03-01 00:00:00"),
        ("Dezember 2024", "2024-12-01 00:00:00"),
        ("im Jahr 2026", "2026-02-01 00:00:00"),
        ("im Jahre 2024", "2024-02-01 00:00:00"),
        ("Jahr 2026", "2026-02-01 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }
}

#[test]
fn calendar_dates_numeric_standalone_and_nth() {
    let p = Parser::default();
    let mut o = opts();

    // DD. <month> [YYYY] (digits, ordinals, word ordinals, separators, variants)
    for (text, expected) in [
        ("8. Februar", "2025-02-08 00:00:00"),
        ("10. Februar", "2025-02-10 00:00:00"),
        ("10. Feber", "2025-02-10 00:00:00"),
        ("5. Februar", "2026-02-05 00:00:00"),
        ("15. Januar", "2026-01-15 00:00:00"),
        ("15. Januars", "2026-01-15 00:00:00"),
        ("15. Jänner 2026", "2026-01-15 00:00:00"),
        ("15. März 2025", "2025-03-15 00:00:00"),
        ("15. Maerz 2025", "2025-03-15 00:00:00"),
        ("15ten März", "2025-03-15 00:00:00"),
        ("15. des Monats März", "2025-03-15 00:00:00"),
        ("15-März", "2025-03-15 00:00:00"),
        ("15/März", "2025-03-15 00:00:00"),
        ("15. März im Jahr 2026", "2026-03-15 00:00:00"),
        ("15. März des Jahres 2026", "2026-03-15 00:00:00"),
        ("15. März-2026", "2026-03-15 00:00:00"),
        ("am 15. März", "2025-03-15 00:00:00"),
        ("3. Oktober 2026", "2026-10-03 00:00:00"),
        ("3ter Oktober 2026", "2026-10-03 00:00:00"),
        ("am 3. Okt. 2026", "2026-10-03 00:00:00"),
        ("15. Okt 2026", "2026-10-15 00:00:00"),
        ("erster Mai", "2025-05-01 00:00:00"),
        ("am zehnten Februar", "2025-02-10 00:00:00"),
        ("fünfzehnten März 2025", "2025-03-15 00:00:00"),
        ("einundzwanzigsten Juli", "2025-07-21 00:00:00"),
        ("einunddreißigster Dezember", "2025-12-31 00:00:00"),
        ("einunddreissigster Dezember", "2025-12-31 00:00:00"),
        ("29. Februar", "2028-02-29 00:00:00"),
        ("29. Februar 2024", "2024-02-29 00:00:00"),
        // Month Day [Year]
        ("März 15", "2025-03-15 00:00:00"),
        ("März 15, 2026", "2026-03-15 00:00:00"),
        ("Oktober 3. 2026", "2026-10-03 00:00:00"),
        ("Mai 1te 2026", "2026-05-01 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    // Locale numeric DD.MM.YYYY, DD.MM.YY, DD/MM/YYYY, DD-MM-YYYY, DD.MM., DD/MM, and ISO YYYY-MM-DD
    for (text, expected) in [
        ("08.02.2025", "2025-02-08 00:00:00"),
        ("15.03.2025", "2025-03-15 00:00:00"),
        ("1.5.2025", "2025-05-01 00:00:00"),
        ("31.12.2026", "2026-12-31 00:00:00"),
        ("29.02.2024", "2024-02-29 00:00:00"),
        ("15.03.25", "2025-03-15 00:00:00"),
        ("31.12.99", "1999-12-31 00:00:00"),
        ("01.01.69", "2069-01-01 00:00:00"),
        ("01.01.70", "1970-01-01 00:00:00"),
        ("15/03/2025", "2025-03-15 00:00:00"),
        ("15/03/25", "2025-03-15 00:00:00"),
        ("15-03-2025", "2025-03-15 00:00:00"),
        ("15-03-25", "2025-03-15 00:00:00"),
        ("15.03.", "2025-03-15 00:00:00"),
        ("05.02.", "2026-02-05 00:00:00"),
        ("29.02.", "2028-02-29 00:00:00"),
        ("15/03", "2025-03-15 00:00:00"),
        ("05/02", "2026-02-05 00:00:00"),
        ("2025-03-15", "2025-03-15 00:00:00"),
        ("2025/03/15", "2025-03-15 00:00:00"),
        ("2025.03.15", "2025-03-15 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    // Standalone day-of-month
    for (text, expected) in [
        ("am 10.", "2025-02-10 00:00:00"),
        ("am 5.", "2025-03-05 00:00:00"),
        ("am 31.", "2025-03-31 00:00:00"),
        ("15. des Monats", "2025-02-15 00:00:00"),
        ("am 15ten", "2025-02-15 00:00:00"),
        ("10ten", "2025-02-10 00:00:00"),
        ("am zehnten", "2025-02-10 00:00:00"),
        ("am einundzwanzigsten", "2025-02-21 00:00:00"),
        ("bis zum 20.", "2025-02-20 00:00:00"),
        ("ab dem 12.", "2025-02-12 00:00:00"),
        ("vom 14.", "2025-02-14 00:00:00"),
        ("zum 28.", "2025-02-28 00:00:00"),
        ("jeden 15.", "2025-02-15 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    // Nth weekday of month: erster..fünfter/letzter <weekday> im <month>
    for (text, expected) in [
        ("erster Montag im März", "2025-03-03 00:00:00"),
        ("1. Montag im März", "2025-03-03 00:00:00"),
        ("der erste Montag im März", "2025-03-03 00:00:00"),
        ("am ersten Montag im März", "2025-03-03 00:00:00"),
        ("erster Montag im Monat März", "2025-03-03 00:00:00"),
        ("erster Montag in März", "2025-03-03 00:00:00"),
        ("zweiter Sonntag im Mai", "2025-05-11 00:00:00"),
        ("den zweiten Sonntag im Mai", "2025-05-11 00:00:00"),
        ("zweiter Sonntag von Mai", "2025-05-11 00:00:00"),
        ("am zweiten Sonntag im Mai", "2025-05-11 00:00:00"),
        ("dritter Montag im März", "2025-03-17 00:00:00"),
        ("3ten Montag im März", "2025-03-17 00:00:00"),
        ("dritter Montag des Monats März", "2025-03-17 00:00:00"),
        ("der dritte Montag im März", "2025-03-17 00:00:00"),
        ("am dritten Montag im März", "2025-03-17 00:00:00"),
        ("vierter Donnerstag im November", "2025-11-27 00:00:00"),
        ("vierter Donnerstag vom November", "2025-11-27 00:00:00"),
        ("der vierte Donnerstag im November", "2025-11-27 00:00:00"),
        ("fünfter Samstag im März", "2025-03-29 00:00:00"),
        ("fuenfter Samstag im März", "2025-03-29 00:00:00"),
        ("am fünften Samstag im März", "2025-03-29 00:00:00"),
        ("letzter Montag im Februar", "2025-02-24 00:00:00"),
        ("der letzte Montag im Februar", "2025-02-24 00:00:00"),
        ("am letzten Montag im Februar", "2025-02-24 00:00:00"),
        ("erster Montag im Februar", "2026-02-02 00:00:00"),
        ("letzter Freitag im Januar", "2026-01-30 00:00:00"),
        ("letzter Freitag des Januars", "2026-01-30 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    // Day 31 skips months with 30 days
    o.reference = dt(2025, 4, 30, 0, 0);
    assert_date(&p, "am 31.", "2025-05-31 00:00:00", &o);
}

#[test]
fn offsets_in_vor_spaeter_and_within() {
    let p = Parser::default();
    let mut o = opts();

    for (text, expected) in [
        ("in 1 Tag", "2025-02-09 00:00:00"),
        ("in einem Tag", "2025-02-09 00:00:00"),
        ("in zwei Tagen", "2025-02-10 00:00:00"),
        ("in 3 Tagen", "2025-02-11 00:00:00"),
        ("nach 3 Tagen", "2025-02-11 00:00:00"),
        ("in hundert Tagen", "2025-05-19 00:00:00"),
        ("in 1 Woche", "2025-02-15 00:00:00"),
        ("in einer Woche", "2025-02-15 00:00:00"),
        ("in zwo Wochen", "2025-02-22 00:00:00"),
        ("in 2 Wochen", "2025-02-22 00:00:00"),
        ("in 1 Monat", "2025-03-01 00:00:00"),
        ("in einem Monat", "2025-03-01 00:00:00"),
        ("in 3 Monaten", "2025-05-01 00:00:00"),
        ("in 1 Jahr", "2026-02-01 00:00:00"),
        ("in einem Jahr", "2026-02-01 00:00:00"),
        ("in 2 Jahren", "2027-02-01 00:00:00"),
        ("vor 1 Tag", "2025-02-07 00:00:00"),
        ("vor einem Tag", "2025-02-07 00:00:00"),
        ("vor 5 Tagen", "2025-02-03 00:00:00"),
        ("vor einundzwanzig Tagen", "2025-01-18 00:00:00"),
        ("vor dreißig Tagen", "2025-01-09 00:00:00"),
        ("vor 1 Woche", "2025-02-01 00:00:00"),
        ("vor 2 Wochen", "2025-01-25 00:00:00"),
        ("vor 1 Monat", "2025-01-01 00:00:00"),
        ("vor 2 Monaten", "2024-12-01 00:00:00"),
        ("vor 1 Jahr", "2024-02-01 00:00:00"),
        ("vor 3 Jahren", "2022-02-01 00:00:00"),
        ("3 Tage später", "2025-02-11 00:00:00"),
        ("3 Tage spaeter", "2025-02-11 00:00:00"),
        ("5 Tage ab heute", "2025-02-13 00:00:00"),
        ("2 Wochen ab jetzt", "2025-02-22 00:00:00"),
        ("3 Monate von heute an", "2025-05-01 00:00:00"),
        ("4 Tage von jetzt an", "2025-02-12 00:00:00"),
        ("2 Wochen später", "2025-02-22 00:00:00"),
        ("2 Monate später", "2025-04-01 00:00:00"),
        ("2 Jahre später", "2027-02-01 00:00:00"),
        ("3 Tage vorher", "2025-02-05 00:00:00"),
        ("2 Wochen zuvor", "2025-01-25 00:00:00"),
        ("5 Tage früher", "2025-02-03 00:00:00"),
        ("1 Monat her", "2025-01-01 00:00:00"),
        ("zwei Jahre zurück", "2023-02-01 00:00:00"),
        ("innerhalb von 5 Tagen", "2025-02-08 00:00:00"),
        ("binnen 3 Tagen", "2025-02-08 00:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }

    o.range = true;
    for (text, expected_days) in [
        ("innerhalb von 0 Tagen", 1),
        ("innerhalb von 1 Tag", 2),
        ("innerhalb eines Tages", 2),
        ("innerhalb von 5 Tagen", 6),
        ("innerhalb von einundzwanzig Tagen", 22),
        ("binnen 3 Tagen", 4),
        ("binnen zwei Wochen", 15),
        ("in den nächsten 5 Tagen", 6),
        ("innerhalb der nächsten 3 Tage", 4),
        ("während der nächsten 2 Wochen", 15),
        ("im Laufe der nächsten 4 Tage", 5),
        ("in den kommenden 2 Tagen", 3),
    ] {
        let ranges = p.parse_ranges(text, &o).unwrap();
        assert_eq!(ranges.len(), 1, "{text}");
        assert_eq!(ranges[0].date.to_string(), "2025-02-08 00:00:00", "{text}");
        assert_eq!(ranges[0].range_days, Some(expected_days), "{text}");
        assert_eq!(
            p.parse(text, &o).unwrap().len(),
            expected_days as usize,
            "{text}"
        );
    }
}

#[test]
fn time_expressions_and_meridiems() {
    let p = Parser::default();
    let o = opts();

    for (text, expected) in [
        // 24h / 12h colon & dot times relative to 2025-02-08T11:05:00
        ("14:30", "2025-02-08 14:30:00"),
        ("14:30 Uhr", "2025-02-08 14:30:00"),
        ("14:30:45", "2025-02-08 14:30:00"),
        ("14.30 Uhr", "2025-02-08 14:30:00"),
        ("8.15 Uhr morgens", "2025-02-09 08:15:00"),
        ("3.45 Uhr nachmittags", "2025-02-08 15:45:00"),
        ("09:15", "2025-02-09 09:15:00"),
        ("11:05", "2025-02-09 11:05:00"),
        ("11:06", "2025-02-08 11:06:00"),
        ("00:00", "2025-02-09 00:00:00"),
        ("23:59", "2025-02-08 23:59:00"),
        // N Uhr [MM] (numeric & word numbers)
        ("15 Uhr", "2025-02-08 15:00:00"),
        ("15 Uhr punkt", "2025-02-08 15:00:00"),
        ("15 Uhr 30", "2025-02-08 15:30:00"),
        ("fünfzehn Uhr dreißig", "2025-02-08 15:30:00"),
        ("zwanzig Uhr fünfundvierzig", "2025-02-08 20:45:00"),
        ("null Uhr fünf", "2025-02-09 00:05:00"),
        ("um 14 Uhr 45", "2025-02-08 14:45:00"),
        ("8 Uhr", "2025-02-09 08:00:00"),
        ("8 Uhr 05", "2025-02-09 08:05:00"),
        ("12 Uhr", "2025-02-08 12:00:00"),
        ("0 Uhr", "2025-02-09 00:00:00"),
        // am/pm & "um <hour>"
        ("3 pm", "2025-02-08 15:00:00"),
        ("3:30 p.m.", "2025-02-08 15:30:00"),
        ("3:30:45 p.m.", "2025-02-08 15:30:00"),
        ("9 a.m.", "2025-02-09 09:00:00"),
        ("8 am", "2025-02-09 08:00:00"),
        ("12 am", "2025-02-09 00:00:00"),
        ("12 pm", "2025-02-08 12:00:00"),
        ("8 am Montag", "2025-02-10 00:00:00"),
        ("um 8 am Montag", "2025-02-10 08:00:00"),
        ("um 15", "2025-02-08 15:00:00"),
        ("um zwanzig", "2025-02-08 20:00:00"),
        ("um 8 abends", "2025-02-08 20:00:00"),
        ("morgen um 15", "2025-02-09 15:00:00"),
        // Meridiems paired with time
        ("8 Uhr morgens", "2025-02-09 08:00:00"),
        ("8 Uhr am frühen Morgen", "2025-02-09 08:00:00"),
        ("8 Uhr in der Früh", "2025-02-09 08:00:00"),
        ("10 Uhr vormittags", "2025-02-09 10:00:00"),
        ("12 Uhr mittags", "2025-02-08 12:00:00"),
        ("3 Uhr nachmittags", "2025-02-08 15:00:00"),
        ("8 Uhr abends", "2025-02-08 20:00:00"),
        ("8 Uhr am späten Abend", "2025-02-08 20:00:00"),
        ("11 Uhr nachts", "2025-02-08 23:00:00"),
        ("10 Uhr in der Nacht", "2025-02-08 22:00:00"),
        ("zwei Uhr nachts", "2025-02-09 02:00:00"),
        ("abends um 7 Uhr", "2025-02-08 19:00:00"),
        ("nachmittags um 4:15", "2025-02-08 16:15:00"),
        // Leading night time
        ("nachts um 2", "2025-02-09 02:00:00"),
        ("nachts 2:30", "2025-02-09 02:30:00"),
        ("in der Nacht um 11", "2025-02-08 23:00:00"),
        ("in der Nacht um 23:15", "2025-02-08 23:15:00"),
        ("in der Nacht um 12", "2025-02-09 00:00:00"),
        // halb N (half-before N) & relative to halb N
        ("halb 3", "2025-02-09 02:30:00"),
        ("halb drei", "2025-02-09 02:30:00"),
        ("halb 10", "2025-02-09 09:30:00"),
        ("halb 12", "2025-02-08 11:30:00"),
        ("halb 3 nachmittags", "2025-02-08 14:30:00"),
        ("halb 8 abends", "2025-02-08 19:30:00"),
        ("um halb acht Uhr abends", "2025-02-08 19:30:00"),
        ("halb 1 nachmittags", "2025-02-08 12:30:00"),
        ("5 vor halb 3", "2025-02-09 02:25:00"),
        ("10 Minuten vor halb 12", "2025-02-08 11:20:00"),
        ("fünf nach halb acht abends", "2025-02-08 19:35:00"),
        ("um 5 vor halb 4 nachmittags", "2025-02-08 15:25:00"),
        // Viertel nach / Viertel vor / viertel / dreiviertel
        ("Viertel nach 11", "2025-02-08 11:15:00"),
        ("viertel nach 11", "2025-02-08 11:15:00"),
        ("Viertel nach 3", "2025-02-09 03:15:00"),
        ("Viertel nach 4 nachmittags", "2025-02-08 16:15:00"),
        ("viertel nach Mittag", "2025-02-08 12:15:00"),
        ("viertel nach Mitternacht", "2025-02-09 00:15:00"),
        ("Viertel vor 12", "2025-02-08 11:45:00"),
        ("viertel vor 12", "2025-02-08 11:45:00"),
        ("Viertel vor 3", "2025-02-09 02:45:00"),
        ("Viertel vor 8 abends", "2025-02-08 19:45:00"),
        ("viertel vor Mittag", "2025-02-08 11:45:00"),
        ("viertel vor Mitternacht", "2025-02-08 23:45:00"),
        ("viertel 3", "2025-02-09 02:15:00"),
        ("viertel 12", "2025-02-08 11:15:00"),
        ("viertel acht abends", "2025-02-08 19:15:00"),
        ("viertel Mittag", "2025-02-08 11:15:00"),
        ("viertel Mitternacht", "2025-02-08 23:15:00"),
        ("dreiviertel 3", "2025-02-09 02:45:00"),
        ("dreiviertel 12", "2025-02-08 11:45:00"),
        ("dreiviertel acht abends", "2025-02-08 19:45:00"),
        ("dreiviertel Mittag", "2025-02-08 11:45:00"),
        ("dreiviertel Mitternacht", "2025-02-08 23:45:00"),
        // Minutes vor/nach & punkt/genau
        ("10 vor 12", "2025-02-08 11:50:00"),
        ("20 Minuten nach 3 nachmittags", "2025-02-08 15:20:00"),
        ("10 vor Mitternacht", "2025-02-08 23:50:00"),
        ("5 nach Mitternacht", "2025-02-09 00:05:00"),
        ("10 vor Mittag", "2025-02-08 11:50:00"),
        ("15 nach Mittag", "2025-02-08 12:15:00"),
        ("punkt 12", "2025-02-08 12:00:00"),
        ("punkt 15 Uhr", "2025-02-08 15:00:00"),
        ("genau 8 Uhr abends", "2025-02-08 20:00:00"),
        ("genau zwanzig Uhr", "2025-02-08 20:00:00"),
    ] {
        assert_date(&p, text, expected, &o);
    }
}

#[test]
fn utf8_byte_spans_and_normalized_digits() {
    let p = Parser::default();
    let mut o = opts();
    o.range = true;

    let input = "😀 übermorgen １４:３０ und nächste Woche 🎉";
    let results = p.parse_ranges(input, &o).unwrap();
    let mut spans: Vec<_> = results
        .iter()
        .map(|m| {
            assert!(input.is_char_boundary(m.start) && input.is_char_boundary(m.end));
            (m.start, &input[m.start..m.end], m.date.to_string())
        })
        .collect();
    spans.sort_by_key(|&(start, ..)| start);
    assert_eq!(
        spans
            .iter()
            .map(|&(_, s, ref d)| (s, d.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("übermorgen １４:３０", "2025-02-10 14:30:00"),
            ("nächste Woche", "2025-02-09 00:00:00"),
        ]
    );

    // Non-ASCII digits (fullwidth + Arabic-Indic) + German umlauts + emojis must remap offsets accurately
    let input2 = "９😀 in ３ Tagen；🗓️ nächster Monat；fünfter Samstag im März；Schluss";
    let mut spans2: Vec<_> = p
        .parse_ranges(input2, &o)
        .unwrap()
        .into_iter()
        .map(|m| {
            assert!(input2.is_char_boundary(m.start) && input2.is_char_boundary(m.end));
            (m.start, &input2[m.start..m.end], m.date.to_string())
        })
        .collect();
    spans2.sort_by_key(|&(start, ..)| start);
    assert_eq!(
        spans2
            .iter()
            .map(|&(_, s, ref d)| (s, d.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("in ３ Tagen", "2025-02-11 00:00:00"),
            ("nächster Monat", "2025-03-01 00:00:00"),
            ("fünfter Samstag im März", "2025-03-29 00:00:00"),
        ]
    );

    let input3 = "Straße: １٥. März ２０２５ um ٨ Uhr ٣٠!";
    o.range = false;
    let m3 = parse_one(&p, input3, &o);
    assert!(input3.is_char_boundary(m3.start) && input3.is_char_boundary(m3.end));
    assert_eq!(&input3[m3.start..m3.end], "１٥. März ２０２５ um ٨ Uhr ٣٠");
    assert_eq!(m3.date.to_string(), "2025-03-15 08:30:00");

    // Duplicate language entries must not produce duplicate or shifted matches
    o.range = true;
    let expected = p.parse_ranges(input2, &o).unwrap();
    o.languages = &["de", "de", "universal"];
    assert_eq!(p.parse_ranges(input2, &o).unwrap(), expected);
}

#[test]
fn compositions() {
    let p = Parser::default();
    let mut o = opts();

    for (text, expected) in [
        // Date + time
        ("15. März 2025 um 14:30", "2025-03-15 14:30:00"),
        ("15. März 2025 circa 14:30", "2025-03-15 14:30:00"),
        ("15.03.2025 09:45", "2025-03-15 09:45:00"),
        ("15. März halb 3 nachmittags", "2025-03-15 14:30:00"),
        (
            "3. Oktober 2026 um Viertel vor 8 abends",
            "2026-10-03 19:45:00",
        ),
        // Relative day / offset + time
        ("morgen um 9:30", "2025-02-09 09:30:00"),
        ("morgen gegen 15 Uhr", "2025-02-09 15:00:00"),
        ("übermorgen um 15 Uhr", "2025-02-10 15:00:00"),
        ("gestern 18:45", "2025-02-07 18:45:00"),
        ("vorgestern um 8 Uhr morgens", "2025-02-06 08:00:00"),
        ("in 3 Tagen um 10 Uhr", "2025-02-11 10:00:00"),
        ("vor 2 Tagen um 16 Uhr 30", "2025-02-06 16:30:00"),
        // Anchor / weekday / nth + time
        ("nächste Woche Montag um 10:00", "2025-02-10 10:00:00"),
        ("letzte Woche Freitag um 16 Uhr", "2025-01-31 16:00:00"),
        ("nächsten Monat Montag 9 Uhr", "2025-03-03 09:00:00"),
        ("nächsten Mittwoch um 14 Uhr 30", "2025-02-12 14:30:00"),
        ("Freitag ca. 10 Uhr", "2025-02-14 10:00:00"),
        ("am Wochenende um 11 Uhr", "2025-02-09 11:00:00"),
        ("erster Montag im März um 10:00", "2025-03-03 10:00:00"),
        // Weekday + date + time
        ("Montag 10. Februar um 15 Uhr", "2025-02-10 15:00:00"),
        ("Montag, 10. Februar um 15 Uhr", "2025-02-10 15:00:00"),
        (
            "Montag, den 10. Februar 2025 um 14:30",
            "2025-02-10 14:30:00",
        ),
    ] {
        assert_date(&p, text, expected, &o);
    }

    // Verify weekday + date + time truly fuses into one match in range mode
    o.range = true;
    let fused = p.parse("Montag 10. Februar um 15 Uhr", &o).unwrap();
    assert_eq!(fused.len(), 1);
    assert_eq!(fused[0].date.to_string(), "2025-02-10 15:00:00");
}

#[test]
fn range_mode_and_week_start() {
    let p = Parser::default();
    let mut o = opts();
    o.range = true;

    // Multiple non-overlapping matches in a German sentence (sort by m.start for doc order)
    let sentence = "Wir treffen uns morgen um 10:00 und übermorgen um 14 Uhr.";
    let mut matches = p.parse(sentence, &o).unwrap();
    matches.sort_by_key(|m| m.start);
    assert_eq!(matches.len(), 2);
    assert_eq!(
        &sentence[matches[0].start..matches[0].end],
        "morgen um 10:00"
    );
    assert_eq!(matches[0].date.to_string(), "2025-02-09 10:00:00");
    assert_eq!(
        &sentence[matches[1].start..matches[1].end],
        "übermorgen um 14 Uhr"
    );
    assert_eq!(matches[1].date.to_string(), "2025-02-10 14:00:00");

    // Week range expansion & compact range lengths for week_start 7 vs 1
    for (week_start, this_start, next_start, last_start) in [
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
        o.week_start = week_start;
        for (phrase, start_str) in [
            ("diese Woche", this_start),
            ("nächste Woche", next_start),
            ("letzte Woche", last_start),
        ] {
            let expanded = p.parse(phrase, &o).unwrap();
            assert_eq!(expanded.len(), 7, "{phrase} ws={week_start}");
            assert_eq!(
                expanded[0].date.to_string(),
                start_str,
                "{phrase} ws={week_start}"
            );

            let compact = p.parse_ranges(phrase, &o).unwrap();
            assert_eq!(compact.len(), 1, "{phrase} ws={week_start}");
            assert_eq!(
                compact[0].range_type,
                Some("week"),
                "{phrase} ws={week_start}"
            );
            assert_eq!(compact[0].range_days, Some(7), "{phrase} ws={week_start}");
            assert_eq!(
                compact[0].date.to_string(),
                start_str,
                "{phrase} ws={week_start}"
            );
        }
    }

    // Month range expansion & compact lengths
    o.week_start = 1;
    let feb = p.parse("Februar", &o).unwrap();
    assert_eq!(feb.len(), 28);
    assert_eq!(feb[0].date.to_string(), "2025-02-01 00:00:00");
    assert_eq!(feb[27].date.to_string(), "2025-02-28 00:00:00");

    let next_month = p.parse_ranges("nächster Monat", &o).unwrap();
    assert_eq!(next_month.len(), 1);
    assert_eq!(next_month[0].range_type, Some("month"));
    assert_eq!(next_month[0].range_days, Some(31));
    assert_eq!(next_month[0].date.to_string(), "2025-03-01 00:00:00");

    // Offset minutes applies to expanded and compact ranges alike
    o.offset_minutes = 60;
    assert_eq!(
        p.parse("nächste Woche", &o).unwrap()[0].date.to_string(),
        "2025-02-10 01:00:00"
    );
    assert_eq!(
        p.parse_ranges("nächste Woche", &o).unwrap()[0]
            .date
            .to_string(),
        "2025-02-10 01:00:00"
    );
    o.offset_minutes = 0;

    // "last week Monday/Sunday" respects week_start on mid-week reference (Wed 2025-02-12)
    o.reference = "2025-02-12T11:05:00".parse().unwrap();
    for (week_start, sun_expected) in [(1u8, "2025-02-09 00:00:00"), (7u8, "2025-02-02 00:00:00")] {
        o.week_start = week_start;
        assert_date(&p, "letzte Woche Montag", "2025-02-03 00:00:00", &o);
        assert_date(&p, "letzte Woche Sonntag", sun_expected, &o);
    }
}

#[test]
fn negative_and_boundary_cases() {
    let p = Parser::default();
    let mut o = opts();

    // Empty and ordinary German prose without date/time expressions
    for text in ["", "Das Wetter ist schön.", "Wir kaufen Brot und Kaffee."] {
        assert_empty(&p, text, &o);
    }

    // Attached letters / German compound words rejected by word-boundary guards
    for text in [
        "Morgenstern",
        "Morgenrot",
        "Maikäfer",
        "Augustus",
        "heuteX",
        "Xheute",
        "morgenX",
        "Xmorgen",
        "MontagX",
        "XMontag",
        "MoX",
        "XSo",
        "MärzA",
        "12 UhrB",
        "abendsX",
        "in 3 TagenX",
        "vor 2 WochenX",
    ] {
        assert_empty(&p, text, &o);
    }

    // Standalone meridiems resolve to None without a clock time
    for text in [
        "morgens",
        "vormittags",
        "nachmittags",
        "abends",
        "nachts",
        "am frühen Morgen",
        "in der Früh",
        "des Abends",
        "in der Nacht",
    ] {
        assert_empty(&p, text, &o);
    }

    // False-positive guard checks on lowercase "so", unit words, and German ordinal phrases
    for text in [
        "so",
        "so geht das",
        "um 10 Euro",
        "um 5 Prozent",
        "um 3 km",
        "um 2 Dinge",
        "am 1. Platz",
        "am 2. Stock",
        "am 1. Weltkrieg",
        "am 20. Jahrhundert",
        "auf den 1. Blick",
        "zum 3. Versuch",
        "10ten Euro",
        "15.03. Euro",
        "15/03 km",
        "dreiviertel vor 3",
    ] {
        assert_empty(&p, text, &o);
    }
    assert_date(&p, "März 15 Euro", "2025-03-01 00:00:00", &o);

    // Invalid calendar dates, invalid times, overflowing numbers, and impossible nth/weekday dates
    for text in [
        "30. Februar 2025",
        "30.02.2025",
        "29. Februar 2025",
        "29.02.2025",
        "31. April 2025",
        "31.04.2025",
        "31. Juni 2025",
        "31. September 2025",
        "31. November 2025",
        "32. März 2025",
        "0. März 2025",
        "15.13.2025",
        "2025-02-30",
        "2025-04-31",
        "25:00",
        "12:60",
        "14:60",
        "14.60 Uhr",
        "25 Uhr",
        "halb 25",
        "Viertel nach 25",
        "fünfter Montag im Februar",
        "Montag 11. Februar",
        "in 999999999999999999999 Tagen",
        "vor 999999999999999999999 Tagen",
        "innerhalb von 999999999999999999999 Tagen",
    ] {
        assert_empty(&p, text, &o);
    }

    // "14 Uhr 60" / "14 Uhr sechzig" must never accept 60 as minutes (either empty or "14 Uhr" prefix only)
    for text in ["14 Uhr 60", "14 Uhr sechzig"] {
        for m in p.parse(text, &o).unwrap() {
            assert_eq!(&text[m.start..m.end], "14 Uhr", "{text}");
            assert_eq!(m.date.to_string(), "2025-02-08 14:00:00", "{text}");
        }
    }

    // "14 Uhr 60 Minuten" (duration following a time) preserves the valid "14 Uhr" prefix
    let uhr_only = parse_one(&p, "14 Uhr 60 Minuten", &o);
    assert_eq!(&"14 Uhr 60 Minuten"[uhr_only.start..uhr_only.end], "14 Uhr");
    assert_eq!(uhr_only.date.to_string(), "2025-02-08 14:00:00");

    // Non-date words must not be swallowed by glue when combining in range mode
    o.range = true;
    assert_empty(&p, "Montag 11. Februar", &o);

    for (text, expected_spans) in [
        ("morgen vielleicht 15 Uhr", ["morgen", "15 Uhr"]),
        ("Montag oder Mittwoch", ["Montag", "Mittwoch"]),
        ("gestern Kaffee und morgen Tee", ["gestern", "morgen"]),
    ] {
        let mut results = p.parse(text, &o).unwrap();
        results.sort_by_key(|m| m.start);
        let spans: Vec<_> = results.iter().map(|m| &text[m.start..m.end]).collect();
        assert_eq!(spans, expected_spans, "{text}");
    }

    // Range and week_start error boundaries
    assert_eq!(
        p.parse("innerhalb von 999999 Tagen", &o),
        Err(Error::RangeTooLarge)
    );
    assert_eq!(
        p.parse_ranges("innerhalb von 36600 Tagen", &o),
        Err(Error::RangeTooLarge)
    );
    o.week_start = 2;
    assert_eq!(p.parse("", &o), Err(Error::InvalidWeekStart));
}
