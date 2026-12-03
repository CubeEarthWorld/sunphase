use crate::{Language, Pattern};
pub fn language() -> Language {
    Language::new(
        "universal",
        "[\\s,]+",
        vec![
            Pattern::new(
                "universal_iso",
                "[0-9]{4}-[0-9]{2}-[0-9]{2}[T\\s][0-9]{2}:[0-9]{2}:[0-9]{2}(?:\\.[0-9]+)?(?:Z|[+\\-][0-9]{2}:?[0-9]{2})?",
                &[],
                &[],
            ),
            Pattern::new(
                "universal_rfc",
                "(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun)\\s+(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\\s+[0-9]{1,2}\\s+[0-9]{4}\\s+[0-9]{2}:[0-9]{2}:[0-9]{2}\\s+GMT[+\\-][0-9]{4}(?:\\s*\\([^()\\r\\n]*\\))?",
                &[],
                &[],
            ),
            Pattern::new(
                "universal_date",
                "(?P<guard0>)([0-9]{4})[-/]([0-9]{1,2})[-/]([0-9]{1,2})(?P<guard1>)",
                &[
                    ("guard0", true, "[0-9a-zA-Z./-]"),
                    ("guard1", false, "[0-9a-zA-Z/-]|\\.[0-9]"),
                ],
                &[],
            ),
            Pattern::new("universal_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
        ],
    )
}
