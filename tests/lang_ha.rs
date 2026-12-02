use sunphase::{Error, NaiveDate, NaiveDateTime, Options, Parser};

fn opts() -> Options<'static> {
    let mut o = Options::new(
        NaiveDate::from_ymd_opt(2025, 2, 8)
            .unwrap()
            .and_hms_opt(11, 5, 0)
            .unwrap(),
    );
    o.languages = &["ha"];
    o
}

fn dt(y: i32, m: u32, d: u32, h: u32, min: u32, s: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, min, s)
        .unwrap()
}

fn assert_parses(p: &Parser, cases: &[(&str, &str)], o: &Options<'_>) {
    for &(text, expected) in cases {
        let res = p.parse(text, o).unwrap();
        assert!(!res.is_empty(), "expected match for `{text}`");
        assert_eq!(res[0].date.to_string(), expected, "input `{text}`");
    }
}

fn assert_exact_span(
    p: &Parser,
    input: &str,
    expected_span: &str,
    expected_dt: &str,
    o: &Options<'_>,
) {
    let res = p.parse(input, o).unwrap();
    assert_eq!(res.len(), 1, "expected 1 match for `{input}`");
    let m = &res[0];
    assert!(input.is_char_boundary(m.start) && input.is_char_boundary(m.end));
    assert_eq!(&input[m.start..m.end], expected_span, "input `{input}`");
    assert_eq!(m.date.to_string(), expected_dt, "input `{input}`");
}

#[test]
fn relative_days_and_parts_of_day() {
    let p = Parser::default();
    let o = opts();
    assert_parses(
        &p,
        &[
            ("yau", "2025-02-08 00:00:00"),
            ("Yau", "2025-02-08 00:00:00"),
            ("gobe", "2025-02-09 00:00:00"),
            ("Gobe", "2025-02-09 00:00:00"),
            ("jibi", "2025-02-10 00:00:00"),
            ("gata", "2025-02-11 00:00:00"),
            ("jiya", "2025-02-07 00:00:00"),
            ("Jiya", "2025-02-07 00:00:00"),
            ("shekaranjiya", "2025-02-06 00:00:00"),
            ("Shekaranjiya", "2025-02-06 00:00:00"),
            ("shekaran jiya", "2025-02-06 00:00:00"),
            ("shekarar jiya", "2025-02-06 00:00:00"),
            ("jiyan nan", "2025-02-07 00:00:00"),
            ("ranar jiya", "2025-02-07 00:00:00"),
            ("yau ɗin nan", "2025-02-08 00:00:00"),
            ("yau din nan", "2025-02-08 00:00:00"),
            ("ranar yau", "2025-02-08 00:00:00"),
            ("gobe ɗin nan", "2025-02-09 00:00:00"),
            ("gobe din nan", "2025-02-09 00:00:00"),
            ("ranar gobe", "2025-02-09 00:00:00"),
            ("washegari", "2025-02-09 00:00:00"),
            ("washe gari", "2025-02-09 00:00:00"),
        ],
        &o,
    );

    assert_exact_span(
        &p,
        "Zan zo gobe! A'a, jibi?",
        "gobe",
        "2025-02-09 00:00:00",
        &Options {
            range: false,
            ..o.clone()
        },
    );

    for (text, day) in [
        ("daren yau", 8),
        ("daren nan", 8),
        ("yau da dare", 8),
        ("wannan dare", 8),
        ("wannan daren", 8),
        ("yammacin yau", 8),
        ("yammacin nan", 8),
        ("yammar yau", 8),
        ("yau da yamma", 8),
        ("yau da rana", 8),
        ("wannan yammaci", 8),
        ("wannan yamma", 8),
        ("daren gobe", 9),
        ("gobe da dare", 9),
        ("yammacin gobe", 9),
        ("yammar gobe", 9),
        ("gobe da yamma", 9),
        ("gobe da rana", 9),
        ("daren jiya", 7),
        ("jiya da dare", 7),
        ("yammacin jiya", 7),
        ("yammar jiya", 7),
        ("jiya da yamma", 7),
        ("jiya da rana", 7),
    ] {
        let res = p.parse(text, &o).unwrap();
        assert_eq!(res.len(), 1, "input `{text}`");
        assert_eq!(&text[res[0].start..res[0].end], text, "span `{text}`");
        let noon = dt(2025, 2, day, 12, 0, 0);
        let eod = dt(2025, 2, day, 23, 59, 59);
        assert!(
            res[0].date >= noon && res[0].date <= eod,
            "expected evening/night time on Feb {day} for `{text}`, got {}",
            res[0].date
        );
    }

    assert_parses(
        &p,
        &[
            ("safiyar yau", "2025-02-08 00:00:00"),
            ("safiyar nan", "2025-02-08 00:00:00"),
            ("safen yau", "2025-02-08 00:00:00"),
            ("yau da safiya", "2025-02-08 00:00:00"),
            ("yau da safe", "2025-02-08 00:00:00"),
            ("yau da asuba", "2025-02-08 00:00:00"),
            ("yau da asubahi", "2025-02-08 00:00:00"),
            ("wannan safiya", "2025-02-08 00:00:00"),
            ("wannan safiyar", "2025-02-08 00:00:00"),
            ("safiyar gobe", "2025-02-09 00:00:00"),
            ("safen gobe", "2025-02-09 00:00:00"),
            ("gobe da safiya", "2025-02-09 00:00:00"),
            ("gobe da safe", "2025-02-09 00:00:00"),
            ("gobe da asuba", "2025-02-09 00:00:00"),
            ("safiyar jiya", "2025-02-07 00:00:00"),
            ("safen jiya", "2025-02-07 00:00:00"),
            ("jiya da safiya", "2025-02-07 00:00:00"),
            ("jiya da safe", "2025-02-07 00:00:00"),
            ("jiya da asubahi", "2025-02-07 00:00:00"),
        ],
        &o,
    );
}

#[test]
fn weekdays_and_relative_weekdays() {
    let p = Parser::default();
    let o = opts();
    assert_parses(
        &p,
        &[
            ("Litinin", "2025-02-10 00:00:00"),
            ("litinin", "2025-02-10 00:00:00"),
            ("littinin", "2025-02-10 00:00:00"),
            ("Lit.", "2025-02-10 00:00:00"),
            ("Lit", "2025-02-10 00:00:00"),
            ("ranar Litinin", "2025-02-10 00:00:00"),
            ("a ranar Litinin", "2025-02-10 00:00:00"),
            ("Talata", "2025-02-11 00:00:00"),
            ("Tal.", "2025-02-11 00:00:00"),
            ("Tal", "2025-02-11 00:00:00"),
            ("Laraba", "2025-02-12 00:00:00"),
            ("Lar.", "2025-02-12 00:00:00"),
            ("Lar", "2025-02-12 00:00:00"),
            ("Alhamis", "2025-02-13 00:00:00"),
            ("alhamisi", "2025-02-13 00:00:00"),
            ("alhamishi", "2025-02-13 00:00:00"),
            ("Alh.", "2025-02-13 00:00:00"),
            ("Alh", "2025-02-13 00:00:00"),
            ("Jumma'a", "2025-02-14 00:00:00"),
            ("Juma'a", "2025-02-14 00:00:00"),
            ("Jumma’a", "2025-02-14 00:00:00"),
            ("Juma’a", "2025-02-14 00:00:00"),
            ("Jummaʼa", "2025-02-14 00:00:00"),
            ("Jumaʼa", "2025-02-14 00:00:00"),
            ("jummaa", "2025-02-14 00:00:00"),
            ("jumaa", "2025-02-14 00:00:00"),
            ("Jum.", "2025-02-14 00:00:00"),
            ("Jum", "2025-02-14 00:00:00"),
            ("Asabar", "2025-02-15 00:00:00"),
            ("assabar", "2025-02-15 00:00:00"),
            ("asabari", "2025-02-15 00:00:00"),
            ("Asa.", "2025-02-15 00:00:00"),
            ("Asa", "2025-02-15 00:00:00"),
            ("Asb.", "2025-02-15 00:00:00"),
            ("Asb", "2025-02-15 00:00:00"),
            ("Lahadi", "2025-02-09 00:00:00"),
            ("Lah.", "2025-02-09 00:00:00"),
            ("Lah", "2025-02-09 00:00:00"),
            ("Litinin mai zuwa", "2025-02-10 00:00:00"),
            ("Litinin ɗin mai zuwa", "2025-02-10 00:00:00"),
            ("Litinin din mai zuwa", "2025-02-10 00:00:00"),
            ("Litinin da ke zuwa", "2025-02-10 00:00:00"),
            ("Litinin da ake tafe", "2025-02-10 00:00:00"),
            ("Litinin ta gaba", "2025-02-10 00:00:00"),
            ("Litinin na gaba", "2025-02-10 00:00:00"),
            ("Lit. mai zuwa", "2025-02-10 00:00:00"),
            ("Talata mai zuwa", "2025-02-11 00:00:00"),
            ("Jumma'a mai zuwa", "2025-02-14 00:00:00"),
            ("Asabar mai zuwa", "2025-02-15 00:00:00"),
            ("Lahadi mai zuwa", "2025-02-09 00:00:00"),
            ("Litinin da ta gabata", "2025-02-03 00:00:00"),
            ("Litinin da ta wuce", "2025-02-03 00:00:00"),
            ("Litinin da ta shige", "2025-02-03 00:00:00"),
            ("Litinin da ya gabata", "2025-02-03 00:00:00"),
            ("Litinin ɗin da ta gabata", "2025-02-03 00:00:00"),
            ("Litinin ta baya", "2025-02-03 00:00:00"),
            ("Litinin na baya", "2025-02-03 00:00:00"),
            ("Talata da ta gabata", "2025-02-04 00:00:00"),
            ("Laraba da ta wuce", "2025-02-05 00:00:00"),
            ("Alhamis da ta gabata", "2025-02-06 00:00:00"),
            ("Jumma'a da ta gabata", "2025-02-07 00:00:00"),
            ("Jum. da ta gabata", "2025-02-07 00:00:00"),
            ("Asabar da ta gabata", "2025-02-01 00:00:00"),
            ("Lahadi da ta gabata", "2025-02-02 00:00:00"),
            ("wannan Litinin", "2025-02-10 00:00:00"),
            ("wannan ranar Litinin", "2025-02-10 00:00:00"),
            ("wannan Litinin ɗin nan", "2025-02-10 00:00:00"),
            ("Litinin ɗin nan", "2025-02-10 00:00:00"),
            ("Litinin din nan", "2025-02-10 00:00:00"),
            ("Litinin ta yanzu", "2025-02-10 00:00:00"),
            ("Litinin na yanzu", "2025-02-10 00:00:00"),
        ],
        &o,
    );

    // Mid-week reference (Wednesday, 2025-02-12) distinguishes relative vs calendar last weekday.
    let mid = Options {
        reference: dt(2025, 2, 12, 11, 5, 0),
        ..o
    };
    assert_parses(
        &p,
        &[
            ("Litinin da ta gabata", "2025-02-10 00:00:00"),
            ("Litinin da ta wuce", "2025-02-10 00:00:00"),
            ("wannan Jumma'a", "2025-02-14 00:00:00"),
            ("Jumma'a mai zuwa", "2025-02-14 00:00:00"),
        ],
        &mid,
    );
}

#[test]
fn calendar_anchors_and_week_start() {
    let p = Parser::default();
    let mut o = opts();

    o.week_start = 7;
    assert_parses(
        &p,
        &[
            ("wannan mako", "2025-02-02 00:00:00"),
            ("wannan makon", "2025-02-02 00:00:00"),
            ("wannan makon nan", "2025-02-02 00:00:00"),
            ("makon nan", "2025-02-02 00:00:00"),
            ("satin nan", "2025-02-02 00:00:00"),
            ("mako na yanzu", "2025-02-02 00:00:00"),
            ("makon yanzu", "2025-02-02 00:00:00"),
            ("wannan sati", "2025-02-02 00:00:00"),
            ("mako mai zuwa", "2025-02-09 00:00:00"),
            ("mako da ke zuwa", "2025-02-09 00:00:00"),
            ("mako na gaba", "2025-02-09 00:00:00"),
            ("makon gobe", "2025-02-09 00:00:00"),
            ("satin gobe", "2025-02-09 00:00:00"),
            ("sati mai zuwa", "2025-02-09 00:00:00"),
            ("makon da ya gabata", "2025-01-26 00:00:00"),
            ("mako da ya gabata", "2025-01-26 00:00:00"),
            ("makon da ya wuce", "2025-01-26 00:00:00"),
            ("mako da ya shige", "2025-01-26 00:00:00"),
            ("mako na baya", "2025-01-26 00:00:00"),
            ("makon jiya", "2025-01-26 00:00:00"),
            ("satin jiya", "2025-01-26 00:00:00"),
            ("satin da ya gabata", "2025-01-26 00:00:00"),
            ("sati da ya gabata", "2025-01-26 00:00:00"),
            ("satin da ya wuce", "2025-01-26 00:00:00"),
            ("Litinin ta wannan mako", "2025-02-03 00:00:00"),
            ("Lahadi ta wannan sati", "2025-02-02 00:00:00"),
            ("Litinin ta mako mai zuwa", "2025-02-10 00:00:00"),
            ("Lahadi a mako mai zuwa", "2025-02-09 00:00:00"),
            ("mako mai zuwa Lahadi", "2025-02-09 00:00:00"),
        ],
        &o,
    );

    o.week_start = 1;
    assert_parses(
        &p,
        &[
            ("wannan mako", "2025-02-03 00:00:00"),
            ("wannan sati", "2025-02-03 00:00:00"),
            ("mako mai zuwa", "2025-02-10 00:00:00"),
            ("sati mai zuwa", "2025-02-10 00:00:00"),
            ("makon da ya gabata", "2025-01-27 00:00:00"),
            ("satin da ya gabata", "2025-01-27 00:00:00"),
            ("Litinin ta wannan mako", "2025-02-03 00:00:00"),
            ("Lahadi ta wannan sati", "2025-02-09 00:00:00"),
            ("Lahadi a mako mai zuwa", "2025-02-16 00:00:00"),
            ("mako mai zuwa Lahadi", "2025-02-16 00:00:00"),
        ],
        &o,
    );

    o.week_start = 7;
    assert_parses(
        &p,
        &[
            ("wannan wata", "2025-02-01 00:00:00"),
            ("wannan watan", "2025-02-01 00:00:00"),
            ("watan nan", "2025-02-01 00:00:00"),
            ("wata na yanzu", "2025-02-01 00:00:00"),
            ("watan yanzu", "2025-02-01 00:00:00"),
            ("wata mai zuwa", "2025-03-01 00:00:00"),
            ("wata da ke zuwa", "2025-03-01 00:00:00"),
            ("wata na gaba", "2025-03-01 00:00:00"),
            ("watan gobe", "2025-03-01 00:00:00"),
            ("watan da ya gabata", "2025-01-01 00:00:00"),
            ("wata da ya gabata", "2025-01-01 00:00:00"),
            ("watan da ya wuce", "2025-01-01 00:00:00"),
            ("wata da ya shige", "2025-01-01 00:00:00"),
            ("wata na baya", "2025-01-01 00:00:00"),
            ("watan jiya", "2025-01-01 00:00:00"),
            ("wannan shekara", "2025-02-01 00:00:00"),
            ("wannan shekarar", "2025-02-01 00:00:00"),
            ("wannan shekarar nan", "2025-02-01 00:00:00"),
            ("shekarar nan", "2025-02-01 00:00:00"),
            ("shekara ta yanzu", "2025-02-01 00:00:00"),
            ("shekarar yanzu", "2025-02-01 00:00:00"),
            ("bana", "2025-02-01 00:00:00"),
            ("shekara mai zuwa", "2026-02-01 00:00:00"),
            ("shekara da ke zuwa", "2026-02-01 00:00:00"),
            ("shekara ta gaba", "2026-02-01 00:00:00"),
            ("baɗi", "2026-02-01 00:00:00"),
            ("badi", "2026-02-01 00:00:00"),
            ("shekara da ta gabata", "2024-02-01 00:00:00"),
            ("shekarar da ta gabata", "2024-02-01 00:00:00"),
            ("shekara da ta wuce", "2024-02-01 00:00:00"),
            ("shekarar da ta wuce", "2024-02-01 00:00:00"),
            ("shekara da ta shige", "2024-02-01 00:00:00"),
            ("shekara ta baya", "2024-02-01 00:00:00"),
            ("shekara da ya gabata", "2024-02-01 00:00:00"),
            ("bara", "2024-02-01 00:00:00"),
            ("ƙarshen mako", "2025-02-09 00:00:00"),
            ("karshen mako", "2025-02-09 00:00:00"),
            ("ƙarshen sati", "2025-02-09 00:00:00"),
            ("karshen sati", "2025-02-09 00:00:00"),
            ("wannan ƙarshen mako", "2025-02-09 00:00:00"),
            ("ƙarshen mako nan", "2025-02-09 00:00:00"),
            ("ƙarshen mako mai zuwa", "2025-02-09 00:00:00"),
            ("ƙarshen sati da ke zuwa", "2025-02-09 00:00:00"),
            ("ƙarshen mako na gaba", "2025-02-09 00:00:00"),
            ("ƙarshen mako da ya gabata", "2025-02-02 00:00:00"),
            ("ƙarshen sati da ya wuce", "2025-02-02 00:00:00"),
            ("ƙarshen mako na baya", "2025-02-02 00:00:00"),
            ("ƙarshen mako jiya", "2025-02-02 00:00:00"),
        ],
        &o,
    );

    let mid = Options {
        reference: dt(2025, 2, 12, 11, 5, 0),
        ..o
    };
    assert_parses(
        &p,
        &[
            ("ƙarshen mako da ya gabata", "2025-02-09 00:00:00"),
            ("Litinin ta makon da ya gabata", "2025-02-03 00:00:00"),
            ("Litinin a satin da ya wuce", "2025-02-03 00:00:00"),
            ("Litinin a makon jiya", "2025-02-03 00:00:00"),
            ("Lahadi ta makon da ya gabata", "2025-02-02 00:00:00"),
        ],
        &mid,
    );
}

#[test]
fn all_twelve_months() {
    let p = Parser::default();
    let o = opts();
    for (text, expected) in [
        ("Janairu", "2026-01-01 00:00:00"),
        ("janairu", "2026-01-01 00:00:00"),
        ("Jan.", "2026-01-01 00:00:00"),
        ("Jan", "2026-01-01 00:00:00"),
        ("Fabrairu", "2025-02-01 00:00:00"),
        ("Faburairu", "2025-02-01 00:00:00"),
        ("Febrairu", "2025-02-01 00:00:00"),
        ("Fab.", "2025-02-01 00:00:00"),
        ("Fab", "2025-02-01 00:00:00"),
        ("Feb.", "2025-02-01 00:00:00"),
        ("Feb", "2025-02-01 00:00:00"),
        ("Maris", "2025-03-01 00:00:00"),
        ("Mar.", "2025-03-01 00:00:00"),
        ("Mar", "2025-03-01 00:00:00"),
        ("Afirilu", "2025-04-01 00:00:00"),
        ("Afrilu", "2025-04-01 00:00:00"),
        ("Afi.", "2025-04-01 00:00:00"),
        ("Afi", "2025-04-01 00:00:00"),
        ("Afr.", "2025-04-01 00:00:00"),
        ("Afr", "2025-04-01 00:00:00"),
        ("Mayu", "2025-05-01 00:00:00"),
        ("May.", "2025-05-01 00:00:00"),
        ("May", "2025-05-01 00:00:00"),
        ("Yuni", "2025-06-01 00:00:00"),
        ("Yun.", "2025-06-01 00:00:00"),
        ("Yun", "2025-06-01 00:00:00"),
        ("Yuli", "2025-07-01 00:00:00"),
        ("Yul.", "2025-07-01 00:00:00"),
        ("Yul", "2025-07-01 00:00:00"),
        ("Agusta", "2025-08-01 00:00:00"),
        ("Agu.", "2025-08-01 00:00:00"),
        ("Agu", "2025-08-01 00:00:00"),
        ("Satumba", "2025-09-01 00:00:00"),
        ("Sat.", "2025-09-01 00:00:00"),
        ("Sat", "2025-09-01 00:00:00"),
        ("Oktoba", "2025-10-01 00:00:00"),
        ("Okt.", "2025-10-01 00:00:00"),
        ("Okt", "2025-10-01 00:00:00"),
        ("Nuwamba", "2025-11-01 00:00:00"),
        ("Nuw.", "2025-11-01 00:00:00"),
        ("Nuw", "2025-11-01 00:00:00"),
        ("Disamba", "2025-12-01 00:00:00"),
        ("Dis.", "2025-12-01 00:00:00"),
        ("Dis", "2025-12-01 00:00:00"),
        ("watan Maris", "2025-03-01 00:00:00"),
        ("a watan Oktoba", "2025-10-01 00:00:00"),
    ] {
        let res = p.parse(text, &o).unwrap();
        assert_eq!(res.len(), 1, "input `{text}`");
        assert_eq!(res[0].date.to_string(), expected, "input `{text}`");
        assert_eq!(res[0].range_type, Some("month"), "input `{text}`");
    }
}

#[test]
fn calendar_dates_ordinals_and_numeric() {
    let p = Parser::default();
    let mut o = opts();
    assert_parses(
        &p,
        &[
            ("ranar 15 ga watan Maris 2025", "2025-03-15 00:00:00"),
            ("ranar 15 ga Maris 2025", "2025-03-15 00:00:00"),
            ("ranar 15 Maris 2025", "2025-03-15 00:00:00"),
            ("15 ga watan Maris 2025", "2025-03-15 00:00:00"),
            ("15 ga Maris 2025", "2025-03-15 00:00:00"),
            ("15 Maris 2025", "2025-03-15 00:00:00"),
            ("15 Maris, 2025", "2025-03-15 00:00:00"),
            ("15-Maris-2025", "2025-03-15 00:00:00"),
            ("15/Maris/2025", "2025-03-15 00:00:00"),
            ("15 Maris a shekarar 2025", "2025-03-15 00:00:00"),
            ("15 watan Maris 2025", "2025-03-15 00:00:00"),
            ("15 a cikin watan Maris 2025", "2025-03-15 00:00:00"),
            ("ranar farko Maris 2025", "2025-03-01 00:00:00"),
            ("ashirin da biyar Maris 2025", "2025-03-25 00:00:00"),
            ("talatin da ɗaya Maris 2025", "2025-03-31 00:00:00"),
            ("Maris 15, 2025", "2025-03-15 00:00:00"),
            ("Maris 15 2025", "2025-03-15 00:00:00"),
            ("watan Maris 15, 2025", "2025-03-15 00:00:00"),
            ("Maris ranar 15 2025", "2025-03-15 00:00:00"),
            ("Maris na 15", "2025-03-15 00:00:00"),
            ("Maris-15-2025", "2025-03-15 00:00:00"),
            ("Maris/15/2025", "2025-03-15 00:00:00"),
            ("Maris 15 a shekarar 2025", "2025-03-15 00:00:00"),
            ("Fabrairu 29", "2028-02-29 00:00:00"),
            ("Janairu 5", "2026-01-05 00:00:00"),
            ("Maris 2025", "2025-03-01 00:00:00"),
            ("Maris, 2026", "2026-03-01 00:00:00"),
            ("watan Maris na 2026", "2026-03-01 00:00:00"),
            ("Maris shekarar 2026", "2026-03-01 00:00:00"),
            ("shekara 2026", "2026-02-01 00:00:00"),
            ("shekarar 2026", "2026-02-01 00:00:00"),
            ("shekarar 2026 watan Maris", "2026-03-01 00:00:00"),
            ("ranar 1 ga watan Mayu", "2025-05-01 00:00:00"),
            ("ranar 20 Fabrairu", "2025-02-20 00:00:00"),
            ("ranar 5 Janairu", "2026-01-05 00:00:00"),
            ("ranar 29 Fabrairu", "2028-02-29 00:00:00"),
            ("29 ga watan Fabrairu", "2028-02-29 00:00:00"),
            ("ranar 10", "2025-02-10 00:00:00"),
            ("ranar ta 10", "2025-02-10 00:00:00"),
            ("ranar na 10", "2025-02-10 00:00:00"),
            ("rana ta 10", "2025-02-10 00:00:00"),
            ("10 ga wata", "2025-02-10 00:00:00"),
            ("ranar 10 ga wata", "2025-02-10 00:00:00"),
            ("ranar ashirin da biyar ga wata", "2025-02-25 00:00:00"),
            ("ranar farko ga wata", "2025-03-01 00:00:00"),
            ("10 ga watan nan", "2025-02-10 00:00:00"),
            ("10 ga watan mai zuwa", "2025-03-10 00:00:00"),
            ("10 ga watan da ya gabata", "2025-01-10 00:00:00"),
            ("ranar 10 ga watan jiya", "2025-01-10 00:00:00"),
            ("ranar 5", "2025-03-05 00:00:00"),
            ("ranar 31", "2025-03-31 00:00:00"),
            ("15/03/2025", "2025-03-15 00:00:00"),
            ("15/03/25", "2025-03-15 00:00:00"),
            ("15/03/99", "1999-03-15 00:00:00"),
            ("15-03-70", "1970-03-15 00:00:00"),
            ("15.03.69", "2069-03-15 00:00:00"),
            ("15/03", "2025-03-15 00:00:00"),
            ("05/01", "2026-01-05 00:00:00"),
            ("29/02", "2028-02-29 00:00:00"),
            ("05/03/2025", "2025-03-05 00:00:00"),
            ("5/3/2025", "2025-03-05 00:00:00"),
            ("25/12/2025", "2025-12-25 00:00:00"),
            ("29/02/2024", "2024-02-29 00:00:00"),
            ("15.03.2025", "2025-03-15 00:00:00"),
            ("15-03-2025", "2025-03-15 00:00:00"),
            ("2025-03-15", "2025-03-15 00:00:00"),
            ("2025/03/15", "2025-03-15 00:00:00"),
            ("2025.03.15", "2025-03-15 00:00:00"),
            ("Litinin ta farko a watan Maris", "2025-03-03 00:00:00"),
            ("Litinin ta 1 a watan Maris", "2025-03-03 00:00:00"),
            ("farkon Litinin a watan Maris", "2025-03-03 00:00:00"),
            ("ta farko Litinin a watan Maris", "2025-03-03 00:00:00"),
            ("Jumma'a ta farko cikin watan Maris", "2025-03-07 00:00:00"),
            ("Litinin ta biyu a watan Maris", "2025-03-10 00:00:00"),
            ("na biyu Litinin a watan Maris", "2025-03-10 00:00:00"),
            (
                "ranar Litinin ta biyu a cikin watan Maris",
                "2025-03-10 00:00:00",
            ),
            ("Litinin ta uku a watan Maris", "2025-03-17 00:00:00"),
            ("Litinin ta ukku ga watan Maris", "2025-03-17 00:00:00"),
            ("ta uku ranar Litinin a watan Maris", "2025-03-17 00:00:00"),
            ("Litinin ta 3 a watan Maris", "2025-03-17 00:00:00"),
            ("Litinin ta uku a Maris", "2025-03-17 00:00:00"),
            ("Litinin ta hudu a watan Maris", "2025-03-24 00:00:00"),
            ("Litinin ta huɗu a watan Maris", "2025-03-24 00:00:00"),
            ("Litinin ta biyar a watan Maris", "2025-03-31 00:00:00"),
            ("Litinin ta ƙarshe a watan Fabrairu", "2025-02-24 00:00:00"),
            ("Litinin ta karshe a watan Fabrairu", "2025-02-24 00:00:00"),
            ("ƙarshen Litinin a watan Fabrairu", "2025-02-24 00:00:00"),
            ("ta ƙarshe Litinin a watan Fabrairu", "2025-02-24 00:00:00"),
            // Feb 2025's 1st Monday (Feb 3) is before ref (Feb 8), so Nth advances to Feb 2026.
            ("Litinin ta farko a watan Fabrairu", "2026-02-02 00:00:00"),
        ],
        &o,
    );

    // Month-day guard rejects percentages, time meridiems, and duration units after the day.
    assert_parses(
        &p,
        &[
            ("Maris 15%", "2025-03-01 00:00:00"),
            ("Maris 15 na safe", "2025-03-01 00:00:00"),
            ("Maris 15 kwana", "2025-03-01 00:00:00"),
        ],
        &o,
    );

    o.reference = dt(2025, 4, 30, 0, 0, 0);
    assert_parses(&p, &[("ranar 31", "2025-05-31 00:00:00")], &o);
}

#[test]
fn offsets_and_within() {
    let p = Parser::default();
    let mut o = opts();
    assert_parses(
        &p,
        &[
            ("nan da kwana 1", "2025-02-09 00:00:00"),
            ("nan da kwana ɗaya", "2025-02-09 00:00:00"),
            ("nan da kwana guda", "2025-02-09 00:00:00"),
            ("nan da kwana guda ɗaya", "2025-02-09 00:00:00"),
            ("nan da kwana biyu", "2025-02-10 00:00:00"),
            ("nan da kwana uku", "2025-02-11 00:00:00"),
            ("nan da kwana 3", "2025-02-11 00:00:00"),
            ("nan da 3 kwanaki", "2025-02-11 00:00:00"),
            ("bayan kwana 3", "2025-02-11 00:00:00"),
            ("nan da kwanaki 5", "2025-02-13 00:00:00"),
            ("nan da kwana ashirin da ɗaya", "2025-03-01 00:00:00"),
            ("nan da kwana ɗari", "2025-05-19 00:00:00"),
            ("nan da mako 1", "2025-02-15 00:00:00"),
            ("nan da sati 1", "2025-02-15 00:00:00"),
            ("nan da mako 2", "2025-02-22 00:00:00"),
            ("bayan mako 2", "2025-02-22 00:00:00"),
            ("nan da sati 2", "2025-02-22 00:00:00"),
            ("nan da makonni 2", "2025-02-22 00:00:00"),
            ("nan da wata 1", "2025-03-01 00:00:00"),
            ("bayan wata 1", "2025-03-01 00:00:00"),
            ("nan da wata 2", "2025-04-01 00:00:00"),
            ("nan da watanni 2", "2025-04-01 00:00:00"),
            ("nan da shekara 1", "2026-02-01 00:00:00"),
            ("bayan shekara 1", "2026-02-01 00:00:00"),
            ("nan da shekara 2", "2027-02-01 00:00:00"),
            ("nan da shekaru 2", "2027-02-01 00:00:00"),
            ("kwana 1 da ya wuce", "2025-02-07 00:00:00"),
            ("kwana 3 da suka wuce", "2025-02-05 00:00:00"),
            ("3 kwanaki da suka wuce", "2025-02-05 00:00:00"),
            ("kwanaki 3 da suka gabata", "2025-02-05 00:00:00"),
            ("kwanuka 3 da suka wuce", "2025-02-05 00:00:00"),
            ("kwana huɗu da suka wuce", "2025-02-04 00:00:00"),
            ("kwana sha biyar da suka wuce", "2025-01-24 00:00:00"),
            ("kwana 3 da suka shige", "2025-02-05 00:00:00"),
            ("kwana 3 da suka shuɗe", "2025-02-05 00:00:00"),
            ("kwana 3 baya", "2025-02-05 00:00:00"),
            ("mako 1 da ya wuce", "2025-02-01 00:00:00"),
            ("sati 1 da ya gabata", "2025-02-01 00:00:00"),
            ("mako 2 da suka wuce", "2025-01-25 00:00:00"),
            ("mako 2 na baya", "2025-01-25 00:00:00"),
            ("sati 2 da suka gabata", "2025-01-25 00:00:00"),
            ("makonni 2 da suka wuce", "2025-01-25 00:00:00"),
            ("satuttuka 2 da suka wuce", "2025-01-25 00:00:00"),
            ("wata 1 da ya wuce", "2025-01-01 00:00:00"),
            ("wata 2 da suka wuce", "2024-12-01 00:00:00"),
            ("watanni 2 da suka gabata", "2024-12-01 00:00:00"),
            ("shekara 1 da ta wuce", "2024-02-01 00:00:00"),
            ("shekara 1 da ta gabata", "2024-02-01 00:00:00"),
            ("shekara 2 da suka wuce", "2023-02-01 00:00:00"),
            ("shekarori 2 da suka wuce", "2023-02-01 00:00:00"),
            ("shekaru 2 da suka gabata", "2023-02-01 00:00:00"),
            ("kwana 1 mai zuwa", "2025-02-09 00:00:00"),
            ("kwana 3 masu zuwa", "2025-02-11 00:00:00"),
            ("kwana 3 da ke zuwa", "2025-02-11 00:00:00"),
            ("kwana 3 da ake tafe", "2025-02-11 00:00:00"),
            ("kwana 3 nan gaba", "2025-02-11 00:00:00"),
            ("kwana goma sha biyu masu zuwa", "2025-02-20 00:00:00"),
            ("ranaku 2 masu zuwa", "2025-02-10 00:00:00"),
            ("kwanaki 4 masu zuwa", "2025-02-12 00:00:00"),
            ("mako 2 masu zuwa", "2025-02-22 00:00:00"),
            ("2 makonni masu zuwa", "2025-02-22 00:00:00"),
            ("makwani 2 masu zuwa", "2025-02-22 00:00:00"),
            ("satittuka 2 masu zuwa", "2025-02-22 00:00:00"),
            ("sati 2 masu zuwa", "2025-02-22 00:00:00"),
            ("wata 2 masu zuwa", "2025-04-01 00:00:00"),
            ("watanni 2 masu zuwa", "2025-04-01 00:00:00"),
            ("shekara 2 masu zuwa", "2027-02-01 00:00:00"),
            ("shekaru 2 masu zuwa", "2027-02-01 00:00:00"),
            ("shekarun 2 masu zuwa", "2027-02-01 00:00:00"),
            ("cikin kwana 5", "2025-02-08 00:00:00"),
            ("cikin kwanaki 3", "2025-02-08 00:00:00"),
            ("a cikin kwana 5", "2025-02-08 00:00:00"),
            ("cikin waɗannan kwanaki 3", "2025-02-08 00:00:00"),
            ("cikin kwana 3 masu zuwa", "2025-02-08 00:00:00"),
            ("cikin 3 kwana", "2025-02-08 00:00:00"),
            ("cikin kwana biyar", "2025-02-08 00:00:00"),
            ("cikin mako 1", "2025-02-08 00:00:00"),
        ],
        &o,
    );

    o.range = true;
    let expanded = p.parse("cikin kwana 5", &o).unwrap();
    assert_eq!(expanded.len(), 6);
    assert_eq!(expanded[0].date.to_string(), "2025-02-08 00:00:00");
    assert_eq!(expanded[5].date.to_string(), "2025-02-13 00:00:00");
    assert_eq!(p.parse("cikin kwana 1", &o).unwrap().len(), 2);
    assert_eq!(p.parse("cikin kwanaki 3", &o).unwrap().len(), 4);
    assert_eq!(p.parse("cikin kwanuka 3", &o).unwrap().len(), 4);
    assert_eq!(p.parse("cikin ranaku 2", &o).unwrap().len(), 3);
    assert_eq!(p.parse("cikin kwana biyar", &o).unwrap().len(), 6);
    assert_eq!(p.parse("cikin mako 1", &o).unwrap().len(), 8);
    assert_eq!(p.parse("cikin sati 2", &o).unwrap().len(), 15);
    assert_eq!(p.parse("cikin makonni 1", &o).unwrap().len(), 8);
}

#[test]
fn time_expressions_and_meridiems() {
    let p = Parser::default();
    let o = opts();
    assert_parses(
        &p,
        &[
            ("tsakar rana", "2025-02-08 12:00:00"),
            ("tsaka rana", "2025-02-08 12:00:00"),
            ("rana", "2025-02-08 12:00:00"),
            ("tsakar dare", "2025-02-09 00:00:00"),
            ("tsakiyar dare", "2025-02-09 00:00:00"),
            ("tsaka dare", "2025-02-09 00:00:00"),
            ("ƙarfe 15", "2025-02-08 15:00:00"),
            ("karfe 15", "2025-02-08 15:00:00"),
            ("ƙarfe goma sha biyar", "2025-02-08 15:00:00"),
            ("ƙarfe 3", "2025-02-09 03:00:00"),
            ("karfe 3", "2025-02-09 03:00:00"),
            ("ƙarfe 12", "2025-02-08 12:00:00"),
            ("ƙarfe 0", "2025-02-09 00:00:00"),
            ("ƙarfe sifili", "2025-02-09 00:00:00"),
            ("ƙarfe 8 na safe", "2025-02-09 08:00:00"),
            ("karfe 8 na safe", "2025-02-09 08:00:00"),
            ("ƙarfe 8 da safe", "2025-02-09 08:00:00"),
            ("ƙarfe 8 na safiya", "2025-02-09 08:00:00"),
            ("ƙarfe 11 na safe", "2025-02-09 11:00:00"),
            ("ƙarfe 6 na asuba", "2025-02-09 06:00:00"),
            ("ƙarfe 6 na asubahi", "2025-02-09 06:00:00"),
            ("ƙarfe 5 na jijjifi", "2025-02-09 05:00:00"),
            ("ƙarfe 9 na hantsi", "2025-02-09 09:00:00"),
            ("ƙarfe 12 na rana", "2025-02-08 12:00:00"),
            ("ƙarfe 2 na rana", "2025-02-08 14:00:00"),
            ("karfe 2 na rana", "2025-02-08 14:00:00"),
            ("ƙarfe 1 na azahar", "2025-02-08 13:00:00"),
            ("ƙarfe 4 na la'asar", "2025-02-08 16:00:00"),
            ("ƙarfe 4 na la’asar", "2025-02-08 16:00:00"),
            ("ƙarfe 5 na yamma", "2025-02-08 17:00:00"),
            ("karfe 5 na yamma", "2025-02-08 17:00:00"),
            ("ƙarfe 5 na yammaci", "2025-02-08 17:00:00"),
            ("ƙarfe 5 da yamma", "2025-02-08 17:00:00"),
            ("ƙarfe 6 na magariba", "2025-02-08 18:00:00"),
            ("ƙarfe 6 na magriba", "2025-02-08 18:00:00"),
            ("ƙarfe 8 na lisha", "2025-02-08 20:00:00"),
            ("ƙarfe 9 na dare", "2025-02-08 21:00:00"),
            ("karfe 9 na dare", "2025-02-08 21:00:00"),
            ("ƙarfe 9 da dare", "2025-02-08 21:00:00"),
            ("ƙarfe 12 na dare", "2025-02-09 00:00:00"),
            ("ƙarfe 2 na dare", "2025-02-09 02:00:00"),
            ("ƙarfe 3 da rabi na yamma", "2025-02-08 15:30:00"),
            ("karfe 3 da rabi na yamma", "2025-02-08 15:30:00"),
            ("ƙarfe uku da rabi na yamma", "2025-02-08 15:30:00"),
            ("3 da rabi na yamma", "2025-02-08 15:30:00"),
            ("3 na yamma", "2025-02-08 15:00:00"),
            ("ƙarfe 9 da rabi na safe", "2025-02-09 09:30:00"),
            ("ƙarfe 2 da rabi na rana", "2025-02-08 14:30:00"),
            ("ƙarfe 14 da rabi", "2025-02-08 14:30:00"),
            ("ƙarfe 3 da kwata na yamma", "2025-02-08 15:15:00"),
            ("ƙarfe 3 da kuwata na yamma", "2025-02-08 15:15:00"),
            ("karfe 3 da kwata na yamma", "2025-02-08 15:15:00"),
            ("ƙarfe 8 da kwata na safe", "2025-02-09 08:15:00"),
            ("ƙarfe 4 saura kwata na yamma", "2025-02-08 15:45:00"),
            ("karfe 4 saura kwata na yamma", "2025-02-08 15:45:00"),
            ("saura kwata ƙarfe 4 na yamma", "2025-02-08 15:45:00"),
            ("ƙarfe 4 ba kwata na yamma", "2025-02-08 15:45:00"),
            ("4 saura kwata na yamma", "2025-02-08 15:45:00"),
            ("ƙarfe 1 saura kwata na rana", "2025-02-08 12:45:00"),
            ("ƙarfe 12 saura kwata na dare", "2025-02-08 23:45:00"),
            ("ƙarfe 10 saura kwata na safe", "2025-02-09 09:45:00"),
            ("ƙarfe 3 da minti 20 na yamma", "2025-02-08 15:20:00"),
            ("ƙarfe 3 da mintuna ashirin na yamma", "2025-02-08 15:20:00"),
            ("ƙarfe 3 da ashirin na yamma", "2025-02-08 15:20:00"),
            ("ƙarfe 4 saura minti 10 na yamma", "2025-02-08 15:50:00"),
            ("saura minti goma ƙarfe 4 na yamma", "2025-02-08 15:50:00"),
            ("ƙarfe 4 saura 10 na yamma", "2025-02-08 15:50:00"),
            ("ƙarfe 3 daidai na yamma", "2025-02-08 15:00:00"),
            ("ƙarfe 3 ɗaidai na yamma", "2025-02-08 15:00:00"),
            ("ƙarfe 3 cib na yamma", "2025-02-08 15:00:00"),
            ("3pm", "2025-02-08 15:00:00"),
            ("3 pm", "2025-02-08 15:00:00"),
            ("3 p.m.", "2025-02-08 15:00:00"),
            ("3:30pm", "2025-02-08 15:30:00"),
            ("3:30:45 pm", "2025-02-08 15:30:00"),
            ("ƙarfe 3 pm", "2025-02-08 15:00:00"),
            ("karfe 8:15 a.m.", "2025-02-09 08:15:00"),
            ("12am", "2025-02-09 00:00:00"),
            ("12pm", "2025-02-08 12:00:00"),
            ("12:30 p.m.", "2025-02-08 12:30:00"),
            ("14:30", "2025-02-08 14:30:00"),
            ("14:30:15", "2025-02-08 14:30:00"),
            ("ƙarfe 14:30", "2025-02-08 14:30:00"),
            ("ƙarfe 14:30:45", "2025-02-08 14:30:00"),
            ("09:15", "2025-02-09 09:15:00"),
            ("11:05", "2025-02-09 11:05:00"),
            ("11:06", "2025-02-08 11:06:00"),
            ("3:45 na yamma", "2025-02-08 15:45:00"),
            ("3:45:10 na yamma", "2025-02-08 15:45:00"),
            ("3:00 azahar", "2025-02-08 15:00:00"),
            ("4:00 la'asar", "2025-02-08 16:00:00"),
            ("6:00 magariba", "2025-02-08 18:00:00"),
            ("8:00 lisha", "2025-02-08 20:00:00"),
            ("9:15 na safe", "2025-02-09 09:15:00"),
            ("8:30 na dare", "2025-02-08 20:30:00"),
            ("12:30 na rana", "2025-02-08 12:30:00"),
            ("12:00 na dare", "2025-02-09 00:00:00"),
            // Bare minute guard rejects duration unit following bare number, keeping hour 10:00.
            ("ƙarfe 10 da 5 kwana", "2025-02-09 10:00:00"),
        ],
        &o,
    );

    // After noon, tsakar rana (12:00) rolls over to tomorrow.
    let afternoon = Options {
        reference: dt(2025, 2, 8, 14, 0, 0),
        ..o
    };
    assert_parses(&p, &[("tsakar rana", "2025-02-09 12:00:00")], &afternoon);
}

#[test]
fn native_digits_and_utf8_spans() {
    let p = Parser::default();
    let mut o = opts();

    assert_exact_span(
        &p,
        "😀 gobe ƙarfe 3 da rabi na yamma!",
        "gobe ƙarfe 3 da rabi na yamma",
        "2025-02-09 15:30:00",
        &o,
    );
    assert_exact_span(
        &p,
        "Za mu hadu 15/03/2025 a Kano",
        "15/03/2025",
        "2025-03-15 00:00:00",
        &o,
    );
    assert_exact_span(
        &p,
        "😀 ١٥ ga Maris ٢٠٢٥ — sai an jima",
        "١٥ ga Maris ٢٠٢٥",
        "2025-03-15 00:00:00",
        &o,
    );
    assert_exact_span(
        &p,
        "Zan dawo nan da kwana ３.",
        "nan da kwana ３",
        "2025-02-11 00:00:00",
        &o,
    );

    // Earlier non-ASCII digits must not shift UTF-8 byte spans of subsequent matches.
    o.range = true;
    let input = "٩😀 nan da kwana ٣；😀 gobe ƙarfe ٨:٣٠ na dare；ƙarshe";
    let mut matches = p.parse(input, &o).unwrap();
    matches.sort_by_key(|m| m.start);
    let spans: Vec<_> = matches
        .iter()
        .map(|m| {
            assert!(input.is_char_boundary(m.start) && input.is_char_boundary(m.end));
            (&input[m.start..m.end], m.date.to_string())
        })
        .collect();
    assert_eq!(
        spans,
        [
            ("nan da kwana ٣", "2025-02-11 00:00:00".to_string()),
            ("gobe ƙarfe ٨:٣٠ na dare", "2025-02-09 20:30:00".to_string()),
        ]
    );
}

#[test]
fn composition_combinations() {
    let p = Parser::default();
    let mut o = opts();
    assert_parses(
        &p,
        &[
            ("gobe ƙarfe 3 na yamma", "2025-02-09 15:00:00"),
            ("gobe da ƙarfe 3 na yamma", "2025-02-09 15:00:00"),
            ("gobe misalin ƙarfe 3 na yamma", "2025-02-09 15:00:00"),
            ("gobe wajen ƙarfe 4 na yamma", "2025-02-09 16:00:00"),
            ("gobe daidai ƙarfe 8 na safe", "2025-02-09 08:00:00"),
            ("gobe da ƙarfe 8 na safe", "2025-02-09 08:00:00"),
            ("yau da dare ƙarfe 8", "2025-02-08 20:00:00"),
            ("jiya ƙarfe 9 na dare", "2025-02-07 21:00:00"),
            ("jibi da tsakar rana", "2025-02-10 12:00:00"),
            ("gobe da tsakar dare", "2025-02-09 00:00:00"),
            ("gobe 18:45", "2025-02-09 18:45:00"),
            ("yau ƙarfe 8 na dare", "2025-02-08 20:00:00"),
            (
                "ranar 15 ga watan Maris 2025 ƙarfe 10 na safe",
                "2025-03-15 10:00:00",
            ),
            (
                "15 Maris 2025 da ƙarfe 4 da rabi na yamma",
                "2025-03-15 16:30:00",
            ),
            ("20/04/2025 14:30", "2025-04-20 14:30:00"),
            ("Litinin ƙarfe 9 na safe", "2025-02-10 09:00:00"),
            ("Litinin lokacin tsakar rana", "2025-02-10 12:00:00"),
            ("ranar Jumma'a ƙarfe 2 na rana", "2025-02-14 14:00:00"),
            ("Asabar da ƙarfe 8 na dare", "2025-02-15 20:00:00"),
            (
                "mako mai zuwa Litinin ƙarfe 9 na safe",
                "2025-02-10 09:00:00",
            ),
            ("wata mai zuwa Litinin", "2025-03-03 00:00:00"),
            ("Litinin a Fabrairu", "2025-02-03 00:00:00"),
            (
                "Litinin ta uku a watan Maris ƙarfe 3 na yamma",
                "2025-03-17 15:00:00",
            ),
            (
                "Litinin 10 Fabrairu 2025 ƙarfe 3 na yamma",
                "2025-02-10 15:00:00",
            ),
            ("ƙarshen mako ƙarfe 10 na safe", "2025-02-09 10:00:00"),
        ],
        &o,
    );

    // Previous calendar week + weekday respecting week_start on Wednesday 2025-02-12.
    let mut mid = opts();
    mid.reference = dt(2025, 2, 12, 11, 5, 0);
    for (ws, sun_expected) in [(1, "2025-02-09 00:00:00"), (7, "2025-02-02 00:00:00")] {
        mid.week_start = ws;
        assert_parses(
            &p,
            &[
                ("makon da ya gabata Litinin", "2025-02-03 00:00:00"),
                ("makon da ya gabata Lahadi", sun_expected),
            ],
            &mid,
        );
    }

    o.offset_minutes = 60;
    assert_parses(&p, &[("gobe ƙarfe 8 na safe", "2025-02-09 09:00:00")], &o);
}

#[test]
fn range_mode_and_compact_ranges() {
    let p = Parser::default();
    let mut o = opts();
    o.range = true;

    let text = "Zan tafi gobe ƙarfe 9 na safe kuma in dawo ranar 15 ga Maris 2025.";
    let mut results = p.parse(text, &o).unwrap();
    results.sort_by_key(|m| m.start);
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].date.to_string(), "2025-02-09 09:00:00");
    assert_eq!(results[1].date.to_string(), "2025-03-15 00:00:00");
    assert!(
        results
            .iter()
            .all(|m| !text[m.start..m.end].contains("dawo"))
    );

    let next_week = p.parse("mako mai zuwa", &o).unwrap();
    assert_eq!(next_week.len(), 7);
    assert_eq!(next_week[0].date.to_string(), "2025-02-09 00:00:00");
    assert_eq!(next_week[6].date.to_string(), "2025-02-15 00:00:00");

    let compact_week = p.parse_ranges("mako mai zuwa", &o).unwrap();
    assert_eq!(compact_week.len(), 1);
    assert_eq!(compact_week[0].range_days, Some(7));
    assert_eq!(compact_week[0].range_type, Some("week"));

    let next_month = p.parse("wata mai zuwa", &o).unwrap();
    assert_eq!(next_month.len(), 31);
    assert_eq!(next_month[0].date.to_string(), "2025-03-01 00:00:00");
    assert_eq!(next_month[30].date.to_string(), "2025-03-31 00:00:00");

    let compact_month = p.parse_ranges("wata mai zuwa", &o).unwrap();
    assert_eq!(compact_month.len(), 1);
    assert_eq!(compact_month[0].range_days, Some(31));
    assert_eq!(compact_month[0].range_type, Some("month"));

    assert_eq!(p.parse("Fabrairu", &o).unwrap().len(), 28);
    assert_eq!(
        p.parse_ranges("cikin kwana 5", &o).unwrap()[0].range_days,
        Some(6)
    );
}

#[test]
fn negative_and_boundary_cases() {
    let p = Parser::default();
    let mut o = opts();

    for input in [
        "",
        "Ina kwana, ya aiki?",
        "Sannu da zuwa gida",
        "Muna godiya sosai",
        "yaushe",
        "yauwa",
        "gatari",
        "yauA",
        "gobeB",
        "jiyaC",
        "jibiD",
        "gataE",
        "LitininF",
        "MarisG",
        "YuniH",
        "30/02/2025",
        "29/02/2025",
        "31/04/2025",
        "31/04",
        "30/02",
        "15/13/2025",
        "00/03/2025",
        "30 Fabrairu 2025",
        "31 Afirilu 2025",
        "25:00",
        "12:60",
        "10:65",
        "3pmPST",
        "8amUTC",
        "ƙarfe 25",
        "karfe 24",
        "ƙarfe 999999999999999999999",
        "nan da kwana 999999999999999999999",
        "Litinin 11 Fabrairu 2025",
        "Litinin ta biyar a watan Fabrairu",
    ] {
        assert!(
            p.parse(input, &o).unwrap().is_empty(),
            "expected no match for `{input}`"
        );
    }

    // Non-date Hausa words must not be swallowed as glue between separate tokens.
    o.range = true;
    for (text, forbidden, d0, d1) in [
        (
            "gobe ba zai yiwu ba ƙarfe 3 na yamma",
            "yiwu",
            "2025-02-09 00:00:00",
            "2025-02-08 15:00:00",
        ),
        (
            "ranar Litinin za mu tafi ƙarfe 9 na safe",
            "tafi",
            "2025-02-10 00:00:00",
            "2025-02-09 09:00:00",
        ),
    ] {
        let mut results = p.parse(text, &o).unwrap();
        results.sort_by_key(|m| m.start);
        assert_eq!(results.len(), 2, "expected 2 matches for `{text}`");
        assert!(
            results
                .iter()
                .all(|m| !text[m.start..m.end].contains(forbidden))
        );
        assert_eq!(results[0].date.to_string(), d0);
        assert_eq!(results[1].date.to_string(), d1);
    }

    assert_eq!(p.parse("cikin kwana 999999", &o), Err(Error::RangeTooLarge));
    o.week_start = 2;
    assert_eq!(p.parse("", &o), Err(Error::InvalidWeekStart));
}
