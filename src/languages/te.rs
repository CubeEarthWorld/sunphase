use crate::{Component, Language, Pattern};

// Telugu letters, vowel signs, and combining marks (U+0C00..=U+0C63),
// excluding Telugu digits (౦-౯ U+0C66..=U+0C6F) and fraction signs.
const WORD_CHAR: &str = r"[0-9a-zA-Z\u{0C00}-\u{0C63}]";
const PRE_DATE_CHAR: &str = r"[0-9a-zA-Z\u{0C00}-\u{0C63}.:/-]";

const WORD_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, WORD_CHAR), ("guard1", false, WORD_CHAR)];
const MONTH_END_GUARD: &str = r"(?:[0-9a-zA-Z\u{0C00}-\u{0C63}]|\s+(?:3[2-9]|[4-9][0-9]|00?)(?:$|[.,;!?]|\s*$|\s+(?:[0-9]{4}|తేదీ|తారీఖు)|వ|న))";
const MONTH_GUARDS: &[(&str, bool, &str)] = &[
    ("guard0", true, WORD_CHAR),
    ("guard1", false, MONTH_END_GUARD),
];
const NUM_PRE_GUARDS: &[(&str, bool, &str)] = &[
    ("guard0", true, PRE_DATE_CHAR),
    ("guard1", false, WORD_CHAR),
];
const DATE_GUARDS: &[(&str, bool, &str)] = &[
    ("guard0", true, PRE_DATE_CHAR),
    ("guard1", false, r"(?:[0-9:/a-zA-Z]|\.[0-9]|-[0-9])"),
];

const UNMARKED_DAY_GUARD: &str = r"(?:[:0-9a-zA-Z\u{0C00}-\u{0C63}]|\.[0-9]|\s*(?:గంటల|గంట|నిమిష|సెక|రోజు|దిన|వార|నెల|మాస|సంవత్సర|ఏడాద|ఏళ్ళ|ఏళ్ల|ఏండ్ల|మంది|శాతం|%|రూపాయ|కోట్ల|లక్ష|కిలో|మీటర్|లీటర్|[aA][mM]|[pP][mM]|[aA]\.[mM]\.|[pP]\.[mM]\.|ఏ\.?\s*ఎం|ఎ\.?\s*ఎం|పి\.?\s*ఎం|పీ\.?\s*ఎం))";
const BARE_HOUR_GUARD: &str = r"(?:[0-9a-zA-Z\u{0C00}-\u{0C63}]|\s*(?:[0-9]+\s*(?:నిమిష|ని\.)|పాటు|సేపు|వ్యవధి|తర్వాత|తరువాత|క్రితం|క్రిందట|కిందట|కింద|ముందు|లోపు|లోపల|వరకు|పైగా|ఎక్కువ|తక్కువ|పని|ప్రయాణం|నిద్ర|ఆలస్యం|పట్టింది|పడుతుంది|వెనుక|వెనక))";
const BARE_FRAC_GUARD: &str = r"(?:[0-9a-zA-Z\u{0C00}-\u{0C63}]|\s*(?:రోజు|దిన|వార|నెల|మాస|సంవత్సర|ఏడాద|ఏళ్ళ|ఏళ్ల|ఏండ్ల|నిమిష|సెక|కిలో|కోట్ల|కోటి|లక్ష|రూపాయ|శాతం|%|మీటర్|లీటర్|మంది|వేల|వంద|అడుగు|గజ|పాటు|సేపు|వ్యవధి|తర్వాత|తరువాత|క్రితం|క్రిందట|కిందట|ముందు|పైగా|ఎక్కువ|తక్కువ|పని|ప్రయాణం))";

const RELATIVE_DAYS: &[(&str, &[Component])] = &[
    ("ఈరోజు", &[Component::RelativeDay(0)]),
    ("ఇవ్వాళ", &[Component::RelativeDay(0)]),
    ("ఇవాళ", &[Component::RelativeDay(0)]),
    ("ఈవేళ", &[Component::RelativeDay(0)]),
    ("నేడు", &[Component::RelativeDay(0)]),
    ("రేపు", &[Component::RelativeDay(1)]),
    ("ఎల్లుండి", &[Component::RelativeDay(2)]),
    ("నిన్న", &[Component::RelativeDay(-1)]),
    ("మొన్న", &[Component::RelativeDay(-2)]),
];

const WEEKDAYS: &[(&str, &[Component])] = &[
    ("సోమవారము", &[Component::Weekday(1)]),
    ("సోమవారం", &[Component::Weekday(1)]),
    ("సోమ.", &[Component::Weekday(1)]),
    ("మంగళవారము", &[Component::Weekday(2)]),
    ("మంగళవారం", &[Component::Weekday(2)]),
    ("మంగళ.", &[Component::Weekday(2)]),
    ("బుధవారము", &[Component::Weekday(3)]),
    ("బుధవారం", &[Component::Weekday(3)]),
    ("బుధ.", &[Component::Weekday(3)]),
    ("బృహస్పతివారము", &[Component::Weekday(4)]),
    ("బృహస్పతివారం", &[Component::Weekday(4)]),
    ("లక్ష్మీవారము", &[Component::Weekday(4)]),
    ("లక్ష్మీవారం", &[Component::Weekday(4)]),
    ("గురువారము", &[Component::Weekday(4)]),
    ("గురువారం", &[Component::Weekday(4)]),
    ("గురు.", &[Component::Weekday(4)]),
    ("శుక్రవారము", &[Component::Weekday(5)]),
    ("శుక్రవారం", &[Component::Weekday(5)]),
    ("శుక్ర.", &[Component::Weekday(5)]),
    ("శనివారము", &[Component::Weekday(6)]),
    ("శనివారం", &[Component::Weekday(6)]),
    ("శని.", &[Component::Weekday(6)]),
    ("ఆదివారము", &[Component::Weekday(7)]),
    ("ఆదివారం", &[Component::Weekday(7)]),
    ("రవివారము", &[Component::Weekday(7)]),
    ("రవివారం", &[Component::Weekday(7)]),
    ("భానువారము", &[Component::Weekday(7)]),
    ("భానువారం", &[Component::Weekday(7)]),
    ("ఆది.", &[Component::Weekday(7)]),
    ("రవి.", &[Component::Weekday(7)]),
    ("భాను.", &[Component::Weekday(7)]),
];

const MONTHS: &[(&str, &[Component])] = &[
    ("జనవరీ", &[Component::Month(1)]),
    ("జనవరి", &[Component::Month(1)]),
    ("జన్యువరి", &[Component::Month(1)]),
    ("జనువరి", &[Component::Month(1)]),
    ("జన.", &[Component::Month(1)]),
    ("ఫిబ్రవరీ", &[Component::Month(2)]),
    ("ఫిబ్రవరి", &[Component::Month(2)]),
    ("ఫెబ్రవరీ", &[Component::Month(2)]),
    ("ఫెబ్రవరి", &[Component::Month(2)]),
    ("పిబ్రవరి", &[Component::Month(2)]),
    ("పెబ్రవరి", &[Component::Month(2)]),
    ("ఫిబ్ర.", &[Component::Month(2)]),
    ("ఫెబ్ర.", &[Component::Month(2)]),
    ("ఫిబ్.", &[Component::Month(2)]),
    ("ఫెబ్.", &[Component::Month(2)]),
    ("మార్చి", &[Component::Month(3)]),
    ("మార్చ్", &[Component::Month(3)]),
    ("మార్.", &[Component::Month(3)]),
    ("ఏప్రియల్", &[Component::Month(4)]),
    ("ఎప్రియల్", &[Component::Month(4)]),
    ("ఏప్రిల్", &[Component::Month(4)]),
    ("ఎప్రిల్", &[Component::Month(4)]),
    ("ఏప్రెల్", &[Component::Month(4)]),
    ("ఎప్రెల్", &[Component::Month(4)]),
    ("ఏప్రి.", &[Component::Month(4)]),
    ("ఎప్రి.", &[Component::Month(4)]),
    ("ఏప్ర.", &[Component::Month(4)]),
    ("ఏప్.", &[Component::Month(4)]),
    ("మే", &[Component::Month(5)]),
    ("జూన్", &[Component::Month(6)]),
    ("జున్", &[Component::Month(6)]),
    ("జూలై", &[Component::Month(7)]),
    ("జులై", &[Component::Month(7)]),
    ("ఆగస్టు", &[Component::Month(8)]),
    ("ఆగస్ట్", &[Component::Month(8)]),
    ("ఆగష్టు", &[Component::Month(8)]),
    ("ఆగష్ట్", &[Component::Month(8)]),
    ("ఆగస్తు", &[Component::Month(8)]),
    ("ఆగస్త్", &[Component::Month(8)]),
    ("ఆగ.", &[Component::Month(8)]),
    ("సెప్టెమ్బర్", &[Component::Month(9)]),
    ("సెప్టెంబరు", &[Component::Month(9)]),
    ("సెప్టెంబర్", &[Component::Month(9)]),
    ("సెప్టంబరు", &[Component::Month(9)]),
    ("సెప్టంబర్", &[Component::Month(9)]),
    ("సెప్టెం.", &[Component::Month(9)]),
    ("సెప్టె.", &[Component::Month(9)]),
    ("సెప్ట్.", &[Component::Month(9)]),
    ("సెప్.", &[Component::Month(9)]),
    ("అక్టోబరు", &[Component::Month(10)]),
    ("అక్టోబర్", &[Component::Month(10)]),
    ("ఆక్టోబరు", &[Component::Month(10)]),
    ("ఆక్టోబర్", &[Component::Month(10)]),
    ("అక్టో.", &[Component::Month(10)]),
    ("ఆక్టో.", &[Component::Month(10)]),
    ("అక్ట్.", &[Component::Month(10)]),
    ("నొవెంబరు", &[Component::Month(11)]),
    ("నొవెంబర్", &[Component::Month(11)]),
    ("నవెంబరు", &[Component::Month(11)]),
    ("నవెంబర్", &[Component::Month(11)]),
    ("నొవంబరు", &[Component::Month(11)]),
    ("నొవంబర్", &[Component::Month(11)]),
    ("నవంబరు", &[Component::Month(11)]),
    ("నవంబర్", &[Component::Month(11)]),
    ("నవం.", &[Component::Month(11)]),
    ("నవ.", &[Component::Month(11)]),
    ("డిసెంబరు", &[Component::Month(12)]),
    ("డిసెంబర్", &[Component::Month(12)]),
    ("డిసంబరు", &[Component::Month(12)]),
    ("డిసంబర్", &[Component::Month(12)]),
    ("డిసెం.", &[Component::Month(12)]),
    ("డిసె.", &[Component::Month(12)]),
    ("డిస్.", &[Component::Month(12)]),
    ("డిస.", &[Component::Month(12)]),
];

const MERIDIEMS: &[(&str, &[Component])] = &[
    ("తెల్లవారుజామున", &[Component::Meridiem(false)]),
    ("తెల్లవారుజాముకు", &[Component::Meridiem(false)]),
    ("తెల్లవారుజాము", &[Component::Meridiem(false)]),
    ("వేకువజామున", &[Component::Meridiem(false)]),
    ("వేకువజాము", &[Component::Meridiem(false)]),
    ("వేకువన", &[Component::Meridiem(false)]),
    ("పూర్వాహ్నము", &[Component::Meridiem(false)]),
    ("పూర్వాహ్నం", &[Component::Meridiem(false)]),
    ("ప్రభాతమున", &[Component::Meridiem(false)]),
    ("ప్రభాతం", &[Component::Meridiem(false)]),
    ("ఉదయానికి", &[Component::Meridiem(false)]),
    ("ఉదయాన్నే", &[Component::Meridiem(false)]),
    ("ఉదయాన్న", &[Component::Meridiem(false)]),
    ("ఉదయాన", &[Component::Meridiem(false)]),
    ("ఉదయము", &[Component::Meridiem(false)]),
    ("ఉదయం", &[Component::Meridiem(false)]),
    ("పొద్దున్నే", &[Component::Meridiem(false)]),
    ("పొద్దున్న", &[Component::Meridiem(false)]),
    ("పొద్దున", &[Component::Meridiem(false)]),
    ("పొద్దుట", &[Component::Meridiem(false)]),
    ("ప్రొద్దున్న", &[Component::Meridiem(false)]),
    ("ప్రొద్దున", &[Component::Meridiem(false)]),
    ("అర్ధరాత్రి", &[Component::Meridiem(false)]),
    ("అర్థరాత్రి", &[Component::Meridiem(false)]),
    ("మధ్యరాత్రి", &[Component::Meridiem(false)]),
    ("నడిరాత్రి", &[Component::Meridiem(false)]),
    ("మధ్యాహ్నానికి", &[Component::Meridiem(true)]),
    ("మధ్యాహ్నాన", &[Component::Meridiem(true)]),
    ("మధ్యాహ్నము", &[Component::Meridiem(true)]),
    ("మధ్యాహ్నం", &[Component::Meridiem(true)]),
    ("అపరాహ్ణము", &[Component::Meridiem(true)]),
    ("అపరాహ్నము", &[Component::Meridiem(true)]),
    ("అపరాహ్నం", &[Component::Meridiem(true)]),
    ("సాయంకాలానికి", &[Component::Meridiem(true)]),
    ("సాయంకాలము", &[Component::Meridiem(true)]),
    ("సాయంకాలం", &[Component::Meridiem(true)]),
    ("సాయంత్రానికి", &[Component::Meridiem(true)]),
    ("సాయంత్రాన", &[Component::Meridiem(true)]),
    ("సాయంత్రము", &[Component::Meridiem(true)]),
    ("సాయంత్రం", &[Component::Meridiem(true)]),
    ("సంధ్యాసమయం", &[Component::Meridiem(true)]),
    ("సంధ్యావేళ", &[Component::Meridiem(true)]),
    ("రాత్రివేళ", &[Component::Meridiem(true)]),
    ("రాత్రిపూట", &[Component::Meridiem(true)]),
    ("రాత్రికి", &[Component::Meridiem(true)]),
    ("రాత్రి", &[Component::Meridiem(true)]),
    ("మాపటేల", &[Component::Meridiem(true)]),
];

const WEEKDAY_ALT: &str = "(?:బృహస్పతి|లక్ష్మీ|మంగళ|సోమ|బుధ|గురు|శుక్ర|శని|ఆది|రవి|భాను)(?:వారానికి|వారమునకు|వారములో|వారమున|వారంనాడు|వారంరోజున|వారంరోజు|వారంలో|వారము|వారపు|వారం)|(?:మంగళ|సోమ|బుధ|గురు|శుక్ర|శని|ఆది|రవి|భాను)\\.";

const MONTH_FULL_NO_MAY: &str = "జనవరీ|జనవరి|జన్యువరి|జనువరి|ఫిబ్రవరీ|ఫిబ్రవరి|ఫెబ్రవరీ|ఫెబ్రవరి|పిబ్రవరి|పెబ్రవరి|మార్చి|మార్చ్|ఏప్రియల్|ఎప్రియల్|ఏప్రిల్|ఎప్రిల్|ఏప్రెల్|ఎప్రెల్|జూన్|జున్|జూలై|జులై|ఆగస్టు|ఆగస్ట్|ఆగష్టు|ఆగష్ట్|ఆగస్తు|ఆగస్త్|సెప్టెమ్బర్|సెప్టెంబరు|సెప్టెంబర్|సెప్టంబరు|సెప్టంబర్|అక్టోబరు|అక్టోబర్|ఆక్టోబరు|ఆక్టోబర్|నొవెంబరు|నొవెంబర్|నవెంబరు|నవెంబర్|నొవంబరు|నొవంబర్|నవంబరు|నవంబర్|డిసెంబరు|డిసెంబర్|డిసంబరు|డిసంబర్";
const MONTH_ALT: &str = "జనవరీ|జనవరి|జన్యువరి|జనువరి|జన\\.|ఫిబ్రవరీ|ఫిబ్రవరి|ఫెబ్రవరీ|ఫెబ్రవరి|పిబ్రవరి|పెబ్రవరి|ఫిబ్ర\\.|ఫెబ్ర\\.|ఫిబ్\\.|ఫెబ్\\.|మార్చి|మార్చ్|మార్\\.|ఏప్రియల్|ఎప్రియల్|ఏప్రిల్|ఎప్రిల్|ఏప్రెల్|ఎప్రెల్|ఏప్రి\\.|ఎప్రి\\.|ఏప్ర\\.|ఏప్\\.|మే|జూన్|జున్|జూలై|జులై|ఆగస్టు|ఆగస్ట్|ఆగష్టు|ఆగష్ట్|ఆగస్తు|ఆగస్త్|ఆగ\\.|సెప్టెమ్బర్|సెప్టెంబరు|సెప్టెంబర్|సెప్టంబరు|సెప్టంబర్|సెప్టెం\\.|సెప్టె\\.|సెప్ట్\\.|సెప్\\.|అక్టోబరు|అక్టోబర్|ఆక్టోబరు|ఆక్టోబర్|అక్టో\\.|ఆక్టో\\.|అక్ట్\\.|నొవెంబరు|నొవెంబర్|నవెంబరు|నవెంబర్|నొవంబరు|నొవంబర్|నవంబరు|నవంబర్|నవం\\.|నవ\\.|డిసెంబరు|డిసెంబర్|డిసంబరు|డిసంబర్|డిసెం\\.|డిసె\\.|డిస్\\.|డిస\\.";

const WORD_NUM_ALT: &str = "(?:పదకొండవ|పదకొండో|పదకొండు|పన్నెండవ|పన్నెండో|పన్నెండు|పదమూడవ|పదమూడో|పదమూడు|పదునాలుగవ|పద్నాలుగవ|పద్నాలుగో|పదునాలుగు|పద్నాలుగు|పదునైదవ|పదునయిదవ|పదిహేనవ|పదిహేనో|పదునైదు|పదునయిదు|పదిహేను|పదునారవ|పదహారవ|పదహారో|పదునారు|పదహారు|పదునేడవ|పదిహేడవ|పదిహేడో|పదునేడు|పదిహేడు|పదునెనిమిదవ|పద్దెనిమిదవ|పద్దెనిమిదో|పదునెనిమిది|పద్దెనిమిది|పంతొమ్మిదవ|పందొమ్మిదవ|పందొమ్మిదో|పంతొమ్మిదో|పంతొమ్మిది|పందొమ్మిది|పదవ|పదో|పది|ఇరువయ్యొకటవ|ఇరవయ్యొకటవ|ఇరువయ్యొకటో|ఇరవయ్యొకటో|ఇరువయ్యొకటి|ఇరవయ్యొకటి|ఇరవయ్యొక్క|ముప్ఫయ్యొకటవ|ముప్పయ్యొకటవ|ముప్ఫయ్యొకటో|ముప్పయ్యొకటో|ముప్ఫయ్యొకటి|ముప్పయ్యొకటి|ఇరవయ్యవ|ఇరవయ్యో|ఇరువయ్యవ|ఇరవైయవ|ముప్పయ్యవ|ముప్పయ్యో|ముప్ఫయ్యవ|ముప్ఫయ్యో|ముప్పైయవ|మొట్టమొదటి|మొదటి|ప్రథమ|ప్రధమ|ద్వితీయ|తృతీయ|చతుర్థ|చతుర్ధ|పంచమ|నూరు|వంద|సున్నా|సున్న|శూన్యం|(?:ఇరవై|ఇరువై|ముప్పై|ముప్పయి|ముప్ఫై|ముప్ఫయి|నలభై|నలభయి|యాభై|యాభయి|అరవై|అరవయి|డెబ్బై|డెబ్బయి|ఎనభై|ఎనుభై|ఎనభయి|తొంభై|తొంభయి)(?:\\s*(?:ఒకటవ|ఒకటో|ఒకటి|ఒక్క|ఒక|రెండవ|రెండో|రెండు|మూడవ|మూడో|మూడు|నాల్గవ|నాల్గో|నాలుగవ|నాలుగో|నాలుగు|అయిదవ|అయిదో|అయిదు|ఐదవ|ఐదో|ఐదు|ఆరవ|ఆరో|ఆరు|ఏడవ|ఏడో|ఏడు|ఎనిమిదవ|ఎనిమిదో|ఎనిమిది|తొమ్మిదవ|తొమ్మిదో|తొమ్మిది))?|(?:ఒకటవ|ఒకటో|ఒకటి|ఒక్క|ఒక|రెండవ|రెండో|రెండు|మూడవ|మూడో|మూడు|నాల్గవ|నాల్గో|నాలుగవ|నాలుగో|నాలుగు|అయిదవ|అయిదో|అయిదు|ఐదవ|ఐదో|ఐదు|ఆరవ|ఆరో|ఆరు|ఏడవ|ఏడో|ఏడు|ఎనిమిదవ|ఎనిమిదో|ఎనిమిది|తొమ్మిదవ|తొమ్మిదో|తొమ్మిది))";

const DAY_WORD_ALT: &str = "(?:ముప్ఫయ్యొకటవ|ముప్పయ్యొకటవ|ముప్ఫయ్యొకటో|ముప్పయ్యొకటో|ముప్ఫయ్యొకటి|ముప్పయ్యొకటి|(?:ముప్పై|ముప్పయి|ముప్ఫై|ముప్ఫయి)\\s*(?:ఒకటవ|ఒకటో|ఒకటి|మొదటి)|ముప్పయ్యవ|ముప్పయ్యో|ముప్ఫయ్యవ|ముప్ఫయ్యో|ముప్పైయవ|ఇరువయ్యొకటవ|ఇరవయ్యొకటవ|ఇరువయ్యొకటో|ఇరవయ్యొకటో|ఇరువయ్యొకటి|ఇరవయ్యొకటి|(?:ఇరవై|ఇరువై)\\s*(?:ఒకటవ|ఒకటో|ఒకటి|మొదటి|రెండవ|రెండో|రెండు|మూడవ|మూడో|మూడు|నాల్గవ|నాల్గో|నాలుగవ|నాలుగో|నాలుగు|అయిదవ|అయిదో|అయిదు|ఐదవ|ఐదో|ఐదు|ఆరవ|ఆరో|ఆరు|ఏడవ|ఏడో|ఏడు|ఎనిమిదవ|ఎనిమిదో|ఎనిమిది|తొమ్మిదవ|తొమ్మిదో|తొమ్మిది)|ఇరవయ్యవ|ఇరవయ్యో|ఇరువయ్యవ|ఇరవైయవ|పదకొండవ|పదకొండో|పదకొండు|పన్నెండవ|పన్నెండో|పన్నెండు|పదమూడవ|పదమూడో|పదమూడు|పదునాలుగవ|పద్నాలుగవ|పద్నాలుగో|పదునాలుగు|పద్నాలుగు|పదునైదవ|పదునయిదవ|పదిహేనవ|పదిహేనో|పదునైదు|పదునయిదు|పదిహేను|పదునారవ|పదహారవ|పదహారో|పదునారు|పదహారు|పదునేడవ|పదిహేడవ|పదిహేడో|పదునేడు|పదిహేడు|పదునెనిమిదవ|పద్దెనిమిదవ|పద్దెనిమిదో|పదునెనిమిది|పద్దెనిమిది|పంతొమ్మిదవ|పందొమ్మిదవ|పందొమ్మిదో|పంతొమ్మిదో|పంతొమ్మిది|పందొమ్మిది|పదవ|పదో|పది|మొట్టమొదటి|మొదటి|ప్రథమ|ప్రధమ|ద్వితీయ|తృతీయ|చతుర్థ|చతుర్ధ|పంచమ|ఒకటవ|ఒకటో|ఒకటి|రెండవ|రెండో|రెండు|మూడవ|మూడో|మూడు|నాల్గవ|నాల్గో|నాలుగవ|నాలుగో|నాలుగు|అయిదవ|అయిదో|అయిదు|ఐదవ|ఐదో|ఐదు|ఆరవ|ఆరో|ఆరు|ఏడవ|ఏడో|ఏడు|ఎనిమిదవ|ఎనిమిదో|ఎనిమిది|తొమ్మిదవ|తొమ్మిదో|తొమ్మిది)";

const HOUR_WORD_ALT: &str = "(?:ఇరవై\\s*(?:ఒకటి|రెండు|మూడు)|ఇరువై\\s*(?:ఒకటి|రెండు|మూడు)|ఇరవయ్యొకటి|ఇరవై|ఇరువై|పదకొండు|పన్నెండు|పదమూడు|పదునాలుగు|పద్నాలుగు|పదిహేను|పదునైదు|పదునయిదు|పదహారు|పదునారు|పదిహేడు|పదునేడు|పద్దెనిమిది|పదునెనిమిది|పందొమ్మిది|పంతొమ్మిది|పది|రెండు|మూడు|నాలుగు|అయిదు|ఐదు|ఆరు|ఏడు|ఎనిమిది|తొమ్మిది|సున్నా|సున్న)";
const HOUR_1_12_WORD_ALT: &str = "ఒకటి|రెండు|మూడు|నాలుగు|అయిదు|ఐదు|ఆరు|ఏడు|ఎనిమిది|తొమ్మిది|పది|పదకొండు|పన్నెండు";
const MIN_WORD_ALT: &str = "(?:(?:ఇరవై|ఇరువై|ముప్పై|ముప్పయి|ముప్ఫై|ముప్ఫయి|నలభై|నలభయి|యాభై|యాభయి)(?:\\s*(?:ఒకటి|ఒక్క|ఒక|రెండు|మూడు|నాలుగు|అయిదు|ఐదు|ఆరు|ఏడు|ఎనిమిది|తొమ్మిది))?|ఇరవయ్యొకటి|ముప్పయ్యొకటి|పదకొండు|పన్నెండు|పదమూడు|పదునాలుగు|పద్నాలుగు|పదిహేను|పదునైదు|పదునయిదు|పదహారు|పదునారు|పదిహేడు|పదునేడు|పద్దెనిమిది|పదునెనిమిది|పందొమ్మిది|పంతొమ్మిది|పది|ఒక|ఒక్క|ఒకటి|రెండు|మూడు|నాలుగు|అయిదు|ఐదు|ఆరు|ఏడు|ఎనిమిది|తొమ్మిది)";

const AP_ALT: &str = r"(?:[aA][mM]|[pP][mM]|[aA]\.[mM]\.|[pP]\.[mM]\.|ఏ\.?\s*ఎం\.?|ఎ\.?\s*ఎం\.?|పి\.?\s*ఎం\.?|పీ\.?\s*ఎం\.?)";

const DAY_UNIT_SFX: &str = r"(?:రోజుల్లోపు|రోజులలోపు|రోజుల\s*లోపు|రోజులోపు|రోజుల్లోపల|రోజులలోపల|రోజుల\s*లోపల|రోజులోపల|రోజుల్లోగా|రోజులలోగా|రోజుల\s*లోగా|రోజులోగా|రోజుల్లో|రోజులలో|రోజుల\s*లో|రోజులు|రోజుల|రోజు|దినాల్లోపు|దినాలలోపు|దినంలోపు|దినములోపు|దినాల్లోపల|దినాలలోపల|దినాల్లో|దినాలలో|దినాల|దినములు|దినముల|దినము|దినం)";
const WEEK_UNIT_SFX: &str = r"(?:వారాల్లోపు|వారాలలోపు|వారాల\s*లోపు|వారాల్లోపల|వారాలలోపల|వారాల\s*లోపల|వారాల్లోగా|వారాలలోగా|వారాల\s*లోగా|వారాల్లో|వారాలలో|వారాల\s*లో|వారాలు|వారాల|వారములలోపు|వారములలో|వారములు|వారముల|వారంలోపు|వారంలోపల|వారంలోగా|వారంలో|వారము|వారం)";
const ALL_UNIT_ALT: &str = r"రోజులు|రోజుల|రోజు|దినాలు|దినాల|దినములు|దినముల|దినము|దినం|వారాలు|వారాల|వారములు|వారముల|వారము|వారం|నెలలు|నెలల|నెల|మాసాలు|మాసాల|మాసములు|మాసముల|మాసము|మాసం|సంవత్సరాలు|సంవత్సరాల|సంవత్సరములు|సంవత్సరముల|సంవత్సరము|సంవత్సరం|ఏడాదులు|ఏడాదుల|ఏడాది|ఏళ్ళు|ఏళ్లు|ఏళ్ళ|ఏళ్ల|ఏండ్లు|ఏండ్ల";
const ALL_IN_UNIT_ALT: &str = r"రోజుల్లో|రోజులలో|రోజుల\s*లో|దినాల్లో|దినాలలో|దినములలో|వారాల్లో|వారాలలో|వారముల\s*లో|వారంలో|నెలల్లో|నెలలలో|నెలల\s*లో|మాసాల్లో|మాసాలలో|మాసంలో|సంవత్సరాల్లో|సంవత్సరాలలో|సంవత్సరముల\s*లో|సంవత్సరంలో|ఏళ్ళల్లో|ఏళ్లల్లో|ఏళ్ళలో|ఏళ్లలో|ఏండ్లలో|ఏడాదిలో";

fn te_single_word_num(s: &str) -> Option<i32> {
    Some(match s {
        "సున్నా" | "సున్న" | "శూన్యం" => 0,
        "ఒక" | "ఒక్క" | "ఒకటి" | "ఒకటవ" | "ఒకటో" | "మొదటి" | "మొట్టమొదటి" | "ప్రథమ" | "ప్రధమ" => {
            1
        }
        "రెండు" | "రెండవ" | "రెండో" | "ద్వితీయ" => 2,
        "మూడు" | "మూడవ" | "మూడో" | "తృతీయ" => 3,
        "నాలుగు" | "నాల్గవ" | "నాల్గో" | "నాలుగవ" | "నాలుగో" | "చతుర్థ" | "చతుర్ధ" => {
            4
        }
        "ఐదు" | "ఐదవ" | "ఐదో" | "అయిదు" | "అయిదవ" | "అయిదో" | "పంచమ" => {
            5
        }
        "ఆరు" | "ఆరవ" | "ఆరో" => 6,
        "ఏడు" | "ఏడవ" | "ఏడో" => 7,
        "ఎనిమిది" | "ఎనిమిదవ" | "ఎనిమిదో" => 8,
        "తొమ్మిది" | "తొమ్మిదవ" | "తొమ్మిదో" => 9,
        "పది" | "పదవ" | "పదో" => 10,
        "పదకొండు" | "పదకొండవ" | "పదకొండో" => 11,
        "పన్నెండు" | "పన్నెండవ" | "పన్నెండో" => 12,
        "పదమూడు" | "పదమూడవ" | "పదమూడో" => 13,
        "పద్నాలుగు" | "పదునాలుగు" | "పద్నాలుగవ" | "పదునాలుగవ" | "పద్నాలుగో" | "పదునాలుగో" => {
            14
        }
        "పదిహేను" | "పదునైదు" | "పదునయిదు" | "పదిహేనవ" | "పదిహేనో" | "పదునైదవ" | "పదునయిదవ" => {
            15
        }
        "పదహారు" | "పదునారు" | "పదహారవ" | "పదహారో" | "పదునారవ" => {
            16
        }
        "పదిహేడు" | "పదునేడు" | "పదిహేడవ" | "పదిహేడో" | "పదునేడవ" => {
            17
        }
        "పద్దెనిమిది" | "పదునెనిమిది" | "పద్దెనిమిదవ" | "పద్దెనిమిదో" | "పదునెనిమిదవ" => {
            18
        }
        "పందొమ్మిది" | "పంతొమ్మిది" | "పందొమ్మిదవ" | "పంతొమ్మిదవ" | "పందొమ్మిదో" | "పంతొమ్మిదో" => {
            19
        }
        "ఇరవై" | "ఇరువై" | "ఇరవయ్యవ" | "ఇరవయ్యో" | "ఇరువయ్యవ" | "ఇరవైయవ" => {
            20
        }
        "ఇరవయ్యొకటి" | "ఇరవయ్యొకటవ" | "ఇరవయ్యొకటో" | "ఇరవయ్యొక్క" | "ఇరువయ్యొకటి" | "ఇరువయ్యొకటవ" | "ఇరువయ్యొకటో" => {
            21
        }
        "ముప్పై"
        | "ముప్పయి"
        | "ముప్ఫై"
        | "ముప్ఫయి"
        | "ముప్పయ్యవ"
        | "ముప్పయ్యో"
        | "ముప్ఫయ్యవ"
        | "ముప్ఫయ్యో"
        | "ముప్పైయవ" => 30,
        "ముప్పయ్యొకటి" | "ముప్పయ్యొకటవ" | "ముప్పయ్యొకటో" | "ముప్ఫయ్యొకటి" | "ముప్ఫయ్యొకటవ" | "ముప్ఫయ్యొకటో" => {
            31
        }
        "నలభై" | "నలభయి" | "నలుబై" | "నలబై" => 40,
        "యాభై" | "యాభయి" | "ఏభై" => 50,
        "అరవై" | "అరవయి" => 60,
        "డెబ్బై" | "డెబ్బయి" => 70,
        "ఎనభై" | "ఎనుభై" | "ఎనభయి" => 80,
        "తొంభై" | "తొంభయి" => 90,
        "వంద" | "నూరు" => 100,
        _ => return None,
    })
}

fn parse_te_num(s: &str) -> Option<i32> {
    let trimmed = s.trim();
    if let Some(n) = crate::number(trimmed) {
        return Some(n);
    }
    if trimmed.as_bytes().first().is_some_and(u8::is_ascii_digit)
        && let Some(stem) = trimmed.strip_suffix('వ')
    {
        return crate::number(stem);
    }
    if let Some(n) = te_single_word_num(trimmed) {
        return Some(n);
    }
    for (prefix, base) in [
        ("ఇరవై", 20),
        ("ఇరువై", 20),
        ("ముప్పై", 30),
        ("ముప్పయి", 30),
        ("ముప్ఫై", 30),
        ("ముప్ఫయి", 30),
        ("నలభై", 40),
        ("నలభయి", 40),
        ("యాభై", 50),
        ("యాభయి", 50),
        ("అరవై", 60),
        ("అరవయి", 60),
        ("డెబ్బై", 70),
        ("డెబ్బయి", 70),
        ("ఎనభై", 80),
        ("ఎనుభై", 80),
        ("ఎనభయి", 80),
        ("తొంభై", 90),
        ("తొంభయి", 90),
    ] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            let unit = te_single_word_num(rest.trim())?;
            if (1..=9).contains(&unit) {
                return Some(base + unit);
            }
        }
    }
    None
}

fn parse_te_month(s: &str) -> Option<i32> {
    MONTHS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Month(m) => Some(*m),
            _ => None,
        })
}

fn parse_te_weekday(s: &str) -> Option<i32> {
    if let Some(wd) = WEEKDAYS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Weekday(w) => Some(*w),
            _ => None,
        })
    {
        return Some(wd);
    }
    Some(if s.starts_with("సోమ") {
        1
    } else if s.starts_with("మంగళ") {
        2
    } else if s.starts_with("బుధ") {
        3
    } else if s.starts_with("గురు") || s.starts_with("బృహస్పతి") || s.starts_with("లక్ష్మీ")
    {
        4
    } else if s.starts_with("శుక్ర") {
        5
    } else if s.starts_with("శని") {
        6
    } else if s.starts_with("ఆది") || s.starts_with("రవి") || s.starts_with("భాను")
    {
        7
    } else {
        return None;
    })
}

fn parse_te_ord(s: &str) -> Option<i32> {
    if matches!(s, "చివరి" | "చిట్టచివరి" | "ఆఖరి" | "అంతిమ" | "కడపటి")
    {
        return Some(-1);
    }
    let n = parse_te_num(s)?;
    (1..=5).contains(&n).then_some(n)
}

fn parse_te_unit(u: &str, value: i32) -> Option<Component> {
    if u.starts_with("రోజు") || u.starts_with("దిన") {
        Some(Component::RelativeDay(value))
    } else if u.starts_with("వార") {
        Some(Component::Week(value, false))
    } else if u.starts_with("నెల") || u.starts_with("మాస") {
        Some(Component::MonthOffset(value))
    } else if u.starts_with("సంవత్సర")
        || u.starts_with("ఏడాద")
        || u.starts_with("ఏళ్ళ")
        || u.starts_with("ఏళ్ల")
        || u.starts_with("ఏండ్ల")
    {
        Some(Component::YearOffset(value))
    } else {
        None
    }
}

fn parse_2_or_4_year(s: &str) -> Option<i32> {
    if s.len() != 2 && s.len() != 4 {
        return None;
    }
    let y = crate::number(s)?;
    Some(if s.len() == 2 {
        if y >= 70 { 1900 + y } else { 2000 + y }
    } else {
        y
    })
}

fn parse_te_ap(s: &str) -> Option<bool> {
    let trimmed = s.trim_start();
    if trimmed.starts_with(['a', 'A', 'ఏ', 'ఎ']) {
        Some(false)
    } else if trimmed.starts_with(['p', 'P', 'ప']) {
        Some(true)
    } else {
        None
    }
}

fn valid_year(s: &str) -> Option<i32> {
    let y = crate::number(s)?;
    (1..=9999).contains(&y).then_some(y)
}

fn build_day_month_year(m: &str, d: &str, y: Option<&str>) -> Option<Vec<Component>> {
    let month = parse_te_month(m)?;
    let day = parse_te_num(d)?;
    if !(1..=31).contains(&day) {
        return None;
    }
    let mut comps = vec![Component::Month(month), Component::Day(day)];
    if let Some(ys) = y {
        comps.push(Component::Year(valid_year(ys)?));
    }
    Some(comps)
}

fn anchor_offset(mod_s: &str) -> Option<i32> {
    if matches!(mod_s, "ఈ" | "ప్రస్తుత" | "ఇప్పటి") {
        Some(0)
    } else if matches!(
        mod_s,
        "వచ్చే"
            | "రాబోయే"
            | "రానున్న"
            | "తరువాతి"
            | "తర్వాతి"
            | "మరుసటి"
    ) {
        Some(1)
    } else if matches!(
        mod_s,
        "గత" | "పోయిన"
            | "వెళ్ళిన"
            | "వెళ్లిన"
            | "క్రితం"
            | "గడిచిన"
            | "ముందటి"
            | "చివరి"
    ) {
        Some(-1)
    } else {
        None
    }
}

fn triple_group<'t>(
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

pub fn language() -> Language {
    Language::new(
        "te",
        r"(?:కి|కు|న|లో)?(?:[\s,]+(?:నాడు|రోజున|రోజు|లోని|లో|యొక్క|కి|కు|న))*[\s,]*",
        vec![
            Pattern::with_builder(
                "te_partOfDay",
                r"(?P<guard0>)(?:(?P<today>ఈ)\s*(?:(?P<t_pm>రాత్రికి|రాత్రి|సాయంత్రానికి|సాయంత్రం|సాయంకాలానికి|సాయంకాలం|మధ్యాహ్నానికి|మధ్యాహ్నం)|(?P<t_am>ఉదయానికి|ఉదయాన|ఉదయాన్నే|ఉదయం|పొద్దున్నే|పొద్దున్న|పొద్దున|వేకువజామున|తెల్లవారుజామున))|(?P<prev>నిన్నటి|నిన్న|గత|పోయిన)\s*(?:(?P<p_pm>రాత్రికి|రాత్రి|సాయంత్రం|సాయంకాలం|మధ్యాహ్నం)|(?P<p_am>ఉదయం|పొద్దున్న|పొద్దున|వేకువజామున|తెల్లవారుజామున))|(?P<p2>మొన్నటి|మొన్న)\s*(?:(?P<p2_pm>రాత్రికి|రాత్రి|సాయంత్రం|సాయంకాలం|మధ్యాహ్నం)|(?P<p2_am>ఉదయం|పొద్దున్న|పొద్దున|వేకువజామున|తెల్లవారుజామున))|(?P<tom>రేపటి|రేపు)\s*(?:(?P<tom_pm>రాత్రికి|రాత్రి|సాయంత్రం|సాయంకాలం|మధ్యాహ్నం)|(?P<tom_am>ఉదయానికి|ఉదయం|పొద్దున్న|పొద్దున|వేకువజామున|తెల్లవారుజామున))|(?P<dat>ఎల్లుండి)\s*(?:(?P<dat_pm>రాత్రికి|రాత్రి|సాయంత్రం|సాయంకాలం|మధ్యాహ్నం)|(?P<dat_am>ఉదయానికి|ఉదయం|పొద్దున్న|పొద్దున|వేకువజామున|తెల్లవారుజామున)))(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    let (rel, pm) = if c.name("today").is_some() {
                        (0, c.name("t_pm").is_some())
                    } else if c.name("prev").is_some() {
                        (-1, c.name("p_pm").is_some())
                    } else if c.name("p2").is_some() {
                        (-2, c.name("p2_pm").is_some())
                    } else if c.name("tom").is_some() {
                        (1, c.name("tom_pm").is_some())
                    } else {
                        (2, c.name("dat_pm").is_some())
                    };
                    Some(vec![Component::RelativeDay(rel), Component::Meridiem(pm)])
                },
            ),
            Pattern::with_builder(
                "te_relativeDayPhrase",
                r"(?P<guard0>)(?:(?P<p3>(?:ఆవతల|అవతల|ఆవలి|అవతలి)\s+ఎల్లుండి(?:కి|కు|న)?)|(?P<m3>(?:ఆవతల|అవతల|ఆవలి|అవతలి)\s+మొన్న(?:టి(?:కి|కు|న)?)?)|(?P<d0>ఈ\s+(?:రోజు(?:కి|కు|న)?|వేళ(?:కి|కు)?|దినము|దినం)|ఈరోజు(?:కి|కు|న)|ఇవ్వాళ్టి|ఇవాళ్టి|ఇవ్వాళ(?:కి|కు)|ఇవాళ(?:కి|కు)|ఈవేళ(?:కి|కు)|నేటి(?:కి|కు)?)|(?P<d1>రేపటి(?:కి|కు|న)?|రేపు(?:కి|కు))|(?P<d2>ఎల్లుండి(?:కి|కు|న))|(?P<m1>నిన్నటి(?:కి|కు|న)?)|(?P<m2>మొన్నటి(?:కి|కు|న)?))(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    let offset = if c.name("p3").is_some() {
                        3
                    } else if c.name("m3").is_some() {
                        -3
                    } else if c.name("d0").is_some() {
                        0
                    } else if c.name("d1").is_some() {
                        1
                    } else if c.name("d2").is_some() {
                        2
                    } else if c.name("m1").is_some() {
                        -1
                    } else {
                        -2
                    };
                    Some(vec![Component::RelativeDay(offset)])
                },
            ),
            Pattern::new(
                "te_relativeDay",
                "(?P<guard0>)(ఈరోజు|ఇవ్వాళ|ఇవాళ|ఈవేళ|నేడు|రేపు|ఎల్లుండి|నిన్న|మొన్న)(?P<guard1>)",
                WORD_GUARDS,
                RELATIVE_DAYS,
            ),
            Pattern::with_builder(
                "te_nthWeekday",
                &format!(
                    r"(?P<guard0>)(?P<m>{MONTH_ALT})(?:\s*(?:నెల|మాసం)(?:\s*(?:లో|లోని|లోపల|యొక్క))?|\s+(?:లో|లోని|లోపల|యొక్క)|లోని|లో)?\s+(?P<ord>మొట్టమొదటి|మొదటి|ప్రథమ|ప్రధమ|1వ|ఒకటవ|ఒకటో|రెండవ|రెండో|ద్వితీయ|2వ|మూడవ|మూడో|తృతీయ|3వ|నాల్గవ|నాల్గో|నాలుగవ|నాలుగో|చతుర్థ|చతుర్ధ|4వ|అయిదవ|అయిదో|ఐదవ|ఐదో|పంచమ|5వ|చిట్టచివరి|చివరి|ఆఖరి|అంతిమ|కడపటి)\s+(?P<wd>{WEEKDAY_ALT})(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let m = parse_te_month(c.name("m")?.as_str())?;
                    let ord = parse_te_ord(c.name("ord")?.as_str())?;
                    let wd = parse_te_weekday(c.name("wd")?.as_str())?;
                    Some(vec![Component::Nth(ord, wd, m)])
                },
            ),
            Pattern::with_builder(
                "te_yearMonthDay",
                &format!(
                    r"(?P<guard0>)(?P<y>(?:19|20|21)[0-9]{{2}})(?:\s*(?:వ\s*)?(?:సంవత్సరము|సంవత్సరం|ఏడాది)(?:లో|లోని|కి|కు|న)?)?(?:\s*,\s*|\s+)(?P<m>{MONTH_ALT})(?:\s*(?:నెల|మాసం)(?:లో|లోని)?)?\s+(?P<d>[0-9]{{1,2}}|{DAY_WORD_ALT})(?:(?P<mark>వ\s*(?:తేదీ|తారీఖు|తారీకు)?(?:న|కి|కు)?|\s*(?:తేదీ|తారీఖు|తారీకు)(?:న|కి|కు)?|న)(?P<guard1>)|(?P<guard2>))"
                ),
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, UNMARKED_DAY_GUARD),
                ],
                |c, _| {
                    build_day_month_year(
                        c.name("m")?.as_str(),
                        c.name("d")?.as_str(),
                        Some(c.name("y")?.as_str()),
                    )
                },
            ),
            Pattern::with_builder(
                "te_dayMonth",
                &format!(
                    r"(?P<guard0>)(?P<d>[0-9]{{1,2}}|{DAY_WORD_ALT})(?:వ\s*(?:తేదీ|తారీఖు|తారీకు)?(?:న|కి|కు)?|\s*(?:తేదీ|తారీఖు|తారీకు)(?:న|కి|కు)?|న)?(?:\s+|\s*[-/]\s*)(?P<m>{MONTH_ALT})(?:\s*(?:నెల|మాసం))?(?:లో|కి|కు|న)?(?P<guard1>)(?:(?:\s*,\s*|\s+|[-/])(?P<y>(?:19|20|21)[0-9]{{2}})(?:లో|కి|కు|న)?(?P<guard2>))?"
                ),
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, r"[:0-9a-zA-Z\u{0C00}-\u{0C63}]"),
                ],
                |c, _| {
                    build_day_month_year(
                        c.name("m")?.as_str(),
                        c.name("d")?.as_str(),
                        c.name("y").map(|m| m.as_str()),
                    )
                },
            ),
            Pattern::with_builder(
                "te_monthDay",
                &format!(
                    r"(?P<guard0>)(?P<m>{MONTH_ALT})(?:\s*(?:నెల|మాసం)(?:లో|లోని)?)?(?:\s+|\s*[-/]\s*)(?P<d>[0-9]{{1,2}}|{DAY_WORD_ALT})(?:(?P<mark>వ\s*(?:తేదీ|తారీఖు|తారీకు)?(?:న|కి|కు)?|\s*(?:తేదీ|తారీఖు|తారీకు)(?:న|కి|కు)?|న)(?P<guard1>)|(?P<guard2>))(?:(?:\s*,\s*|\s+|[-/])(?P<y>(?:19|20|21)[0-9]{{2}})(?:న|లో|కి|కు)?(?P<guard3>))?"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, UNMARKED_DAY_GUARD),
                    ("guard3", false, r"[:0-9a-zA-Z\u{0C00}-\u{0C63}]"),
                ],
                |c, _| {
                    build_day_month_year(
                        c.name("m")?.as_str(),
                        c.name("d")?.as_str(),
                        c.name("y").map(|m| m.as_str()),
                    )
                },
            ),
            Pattern::with_builder(
                "te_yearMonth",
                &format!(
                    r"(?P<guard0>)(?P<y>(?:19|20|21)[0-9]{{2}})(?:\s*(?:వ\s*)?(?:సంవత్సరము|సంవత్సరం|ఏడాది)(?:లో|లోని|కి|కు|న)?)?(?:\s*,\s*|\s+)(?P<m>{MONTH_ALT})(?:\s*(?:నెల|మాసం))?(?:లో|లోని|కి|కు|న)?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    ("guard1", false, MONTH_END_GUARD),
                ],
                |c, _| {
                    Some(vec![
                        Component::Year(valid_year(c.name("y")?.as_str())?),
                        Component::Month(parse_te_month(c.name("m")?.as_str())?),
                    ])
                },
            ),
            Pattern::with_builder(
                "te_monthYear",
                &format!(
                    r"(?P<guard0>)(?P<m>{MONTH_ALT})(?:\s*(?:నెల|మాసం)(?:లో|లోని)?)?(?:\s*,\s*|\s+)(?P<y>(?:19|20|21)[0-9]{{2}})(?:\s*(?:వ\s*)?(?:సంవత్సరము|సంవత్సరం|ఏడాది))?(?:లో|లోని|కి|కు|న)?(?P<guard1>)"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, r"[:0-9a-zA-Z\u{0C00}-\u{0C63}]"),
                ],
                |c, _| {
                    Some(vec![
                        Component::Month(parse_te_month(c.name("m")?.as_str())?),
                        Component::Year(valid_year(c.name("y")?.as_str())?),
                    ])
                },
            ),
            Pattern::with_builder(
                "te_numericDate",
                r"(?P<guard0>)(?:(?P<iy>[0-9]{4})[-/.](?P<im>[0-9]{1,2})[-/.](?P<id>[0-9]{1,2})|(?P<sd>[0-9]{1,2})/(?P<sm>[0-9]{1,2})/(?P<sy>[0-9]{4}|[0-9]{2})|(?P<dd>[0-9]{1,2})-(?P<dm>[0-9]{1,2})-(?P<dy>[0-9]{4}|[0-9]{2})|(?P<pd>[0-9]{1,2})\.(?P<pm>[0-9]{1,2})\.(?P<py>[0-9]{4}|[0-9]{2})|(?P<yd>[0-9]{1,2})/(?P<ym>0[1-9]|1[0-2]))(?P<guard1>)",
                DATE_GUARDS,
                |c, _| {
                    if let Some(iy) = c.name("iy") {
                        Some(vec![
                            Component::Year(valid_year(iy.as_str())?),
                            Component::Month(crate::number(c.name("im")?.as_str())?),
                            Component::Day(crate::number(c.name("id")?.as_str())?),
                        ])
                    } else if let Some(yd) = c.name("yd") {
                        Some(vec![
                            Component::Month(crate::number(c.name("ym")?.as_str())?),
                            Component::Day(crate::number(yd.as_str())?),
                        ])
                    } else {
                        let (ds, ms, ys) = triple_group(c, "sd", "sm", "sy")
                            .or_else(|| triple_group(c, "dd", "dm", "dy"))
                            .or_else(|| triple_group(c, "pd", "pm", "py"))?;
                        Some(vec![
                            Component::Year(parse_2_or_4_year(ys)?),
                            Component::Month(crate::number(ms)?),
                            Component::Day(crate::number(ds)?),
                        ])
                    }
                },
            ),
            Pattern::with_builder(
                "te_within",
                &format!(
                    r"(?P<guard0>)(?:(?:వచ్చే|రాబోయే|రానున్న|తరువాతి|తర్వాతి)\s+(?:(?P<n1>[0-9]+|{WORD_NUM_ALT})\s*(?P<u1>{DAY_UNIT_SFX}|{WEEK_UNIT_SFX})|(?P<bw1>వారం\s*రోజుల్లోపు|వారంలోపు|వారం\s*లోపు|వారంలోపల|వారంలోగా))(?P<guard1>)|(?:(?P<n2>[0-9]+|{WORD_NUM_ALT})\s*(?P<u2>రోజుల్లోపు|రోజులలోపు|రోజుల\s*లోపు|రోజులోపు|రోజుల్లోపల|రోజులలోపల|రోజుల\s*లోపల|రోజులోపల|రోజుల్లోగా|రోజులలోగా|రోజుల\s*లోగా|రోజులోగా|రోజుల\s*వ్యవధిలో|దినాల్లోపు|దినాలలోపు|దినంలోపు|దినములోపు|దినాల్లోపల|దినాలలోపల|వారాల్లోపు|వారాలలోపు|వారాల\s*లోపు|వారాల్లోపల|వారాలలోపల|వారాల\s*లోపల|వారాల్లోగా|వారాలలోగా|వారాల\s*లోగా|వారములలోపు|వారంలోపు|వారంలోపల|వారంలోగా)|(?P<bw2>వారం\s*రోజుల్లోపు|వారం\s*రోజులలోపు|వారం\s*రోజుల\s*లోపల|వారంలోపు|వారం\s*లోపు|వారంలోపల|వారం\s*లోపల|వారంలోగా|వారం\s*లోగా))(?P<guard2>))"
                ),
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    (
                        "guard1",
                        false,
                        r"(?:[0-9a-zA-Z\u{0C00}-\u{0C63}]|\s*(?:తర్వాత|తరువాత|క్రితం|క్రిందట|కిందట|ముందు|అనంతరం|అయ్యాక|పిమ్మట))",
                    ),
                    ("guard2", false, WORD_CHAR),
                ],
                |c, _| {
                    let (n, is_week) = if c.name("bw1").is_some() || c.name("bw2").is_some() {
                        (1, true)
                    } else if let Some(n1) = c.name("n1") {
                        let u1 = c.name("u1")?.as_str();
                        (parse_te_num(n1.as_str())?, u1.starts_with("వార"))
                    } else {
                        let n2 = c.name("n2")?;
                        let u2 = c.name("u2")?.as_str();
                        (parse_te_num(n2.as_str())?, u2.starts_with("వార"))
                    };
                    let days = if is_week { n.checked_mul(7)? } else { n };
                    Some(vec![Component::Within(days)])
                },
            ),
            Pattern::with_builder(
                "te_offset",
                &format!(
                    r"(?P<guard0>)(?:(?:(?:మరో|ఇంకో|ఇంకొక)\s+)?(?P<n1>[0-9]+|{WORD_NUM_ALT})\s*(?P<u1>{ALL_UNIT_ALT})\s*(?P<dir1>తర్వాత|తరువాత|అనంతరం|అయ్యాక|పిమ్మట)|(?P<n2>[0-9]+|{WORD_NUM_ALT})\s*(?P<u2>{ALL_UNIT_ALT})\s*(?P<dir2>క్రితం|క్రిందట|కిందట|కింద|ముందు|పూర్వం|వెనుక|వెనక)|(?:(?:మరో|ఇంకో|ఇంకొక)\s+)?(?P<n3>[0-9]+|{WORD_NUM_ALT})\s*(?P<u3>{ALL_IN_UNIT_ALT})|(?P<u4>వారం\s+రోజుల|నెల\s+రోజుల|వారం|వారము|నెల|మాసం|మాసము|సంవత్సరం|సంవత్సరము|ఏడాది)\s*(?P<dir4>తర్వాత|తరువాత|అనంతరం|అయ్యాక|పిమ్మట|క్రితం|క్రిందట|కిందట|ముందు|పూర్వం)|(?:(?:మరో|ఇంకో|ఇంకొక)\s+)?(?P<u5>వారం\s+రోజుల్లో|వారం\s+రోజులలో|నెల\s+రోజుల్లో|నెల\s+రోజులలో))(?P<guard1>)"
                ),
                NUM_PRE_GUARDS,
                |c, _| {
                    if let Some(n1) = c.name("n1") {
                        let val = parse_te_num(n1.as_str())?;
                        return parse_te_unit(c.name("u1")?.as_str(), val).map(|comp| vec![comp]);
                    }
                    if let Some(n2) = c.name("n2") {
                        let val = parse_te_num(n2.as_str())?.checked_neg()?;
                        return parse_te_unit(c.name("u2")?.as_str(), val).map(|comp| vec![comp]);
                    }
                    if let Some(n3) = c.name("n3") {
                        let val = parse_te_num(n3.as_str())?;
                        return parse_te_unit(c.name("u3")?.as_str(), val).map(|comp| vec![comp]);
                    }
                    if let Some(u5) = c.name("u5") {
                        return parse_te_unit(u5.as_str(), 1).map(|comp| vec![comp]);
                    }
                    let u4 = c.name("u4")?.as_str();
                    let dir4 = c.name("dir4")?.as_str();
                    let neg = matches!(dir4, "క్రితం" | "క్రిందట" | "కిందట" | "ముందు" | "పూర్వం");
                    let val = if neg { -1 } else { 1 };
                    parse_te_unit(u4, val).map(|comp| vec![comp])
                },
            ),
            Pattern::with_builder(
                "te_monthOffsetDay",
                &format!(
                    r"(?P<guard0>)(?P<mod>ఈ|ప్రస్తుత|ఇప్పటి|వచ్చే|రాబోయే|రానున్న|తరువాతి|తర్వాతి|గత|పోయిన|వెళ్ళిన|వెళ్లిన|క్రితం|గడిచిన|ముందటి)\s+(?:నెల|మాసం)(?:లో|లోని)?\s+(?P<d>[0-9]{{1,2}}|{DAY_WORD_ALT})(?:(?P<mark>వ\s*(?:తేదీ|తారీఖు|తారీకు)?(?:న|కి|కు)?|\s*(?:తేదీ|తారీఖు|తారీకు)(?:న|కి|కు)?|న)(?P<guard1>)|(?P<guard2>))"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, UNMARKED_DAY_GUARD),
                ],
                |c, _| {
                    let off = anchor_offset(c.name("mod")?.as_str())?;
                    let d = parse_te_num(c.name("d")?.as_str())?;
                    Some(vec![Component::MonthOffset(off), Component::Day(d)])
                },
            ),
            Pattern::with_builder(
                "te_weekend",
                r"(?P<guard0>)(?:(?P<past>గత|పోయిన|వెళ్ళిన|వెళ్లిన|క్రితం|గడిచిన|ముందటి)\s+|(?:వచ్చే|రాబోయే|రానున్న|ఈ|ప్రస్తుత)\s+)?(?:వారాంతపు|వారాంతాని(?:కి|కు)|వారాంతంలో|వారాంతము|వారాంతం|వారం\s*చివర(?:న|లో)?|వీకెండ్(?:లో|కి|కు)?)(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    if c.name("past").is_some() {
                        Some(vec![Component::Week(-1, false), Component::Weekday(7)])
                    } else {
                        Some(vec![Component::Weekend])
                    }
                },
            ),
            Pattern::with_builder(
                "te_weekAnchor",
                r"(?P<guard0>)(?P<mod>ఈ|ప్రస్తుత|ఇప్పటి|వచ్చే|రాబోయే|రానున్న|తరువాతి|తర్వాతి|గత|పోయిన|వెళ్ళిన|వెళ్లిన|క్రితం|గడిచిన|ముందటి)\s+(?:వారానికి|వారమునకు|వారములో|వారంలో|వారము|వారపు|వారం)(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    Some(vec![Component::Week(
                        anchor_offset(c.name("mod")?.as_str())?,
                        true,
                    )])
                },
            ),
            Pattern::with_builder(
                "te_monthAnchor",
                r"(?P<guard0>)(?P<mod>ఈ|ప్రస్తుత|ఇప్పటి|వచ్చే|రాబోయే|రానున్న|తరువాతి|తర్వాతి|గత|పోయిన|వెళ్ళిన|వెళ్లిన|క్రితం|గడిచిన|ముందటి)\s+(?:నెలలో|నెలకు|నెలకి|నెల|మాసంలో|మాసానికి|మాసము|మాసం)(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    Some(vec![Component::MonthOffset(anchor_offset(
                        c.name("mod")?.as_str(),
                    )?)])
                },
            ),
            Pattern::with_builder(
                "te_yearAnchor",
                r"(?P<guard0>)(?P<mod>ఈ|ప్రస్తుత|ఇప్పటి|వచ్చే|రాబోయే|రానున్న|తరువాతి|తర్వాతి|గత|పోయిన|వెళ్ళిన|వెళ్లిన|క్రితం|గడిచిన|ముందటి)\s+(?:సంవత్సరానికి|సంవత్సరానికు|సంవత్సరంలో|సంవత్సరపు|సంవత్సరము|సంవత్సరం|ఏడాదిలో|ఏడాదికి|ఏడాది)(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    Some(vec![Component::YearOffset(anchor_offset(
                        c.name("mod")?.as_str(),
                    )?)])
                },
            ),
            Pattern::with_builder(
                "te_nextLastWeekday",
                &format!(
                    r"(?P<guard0>)(?P<mod>ఈ|వచ్చే|రాబోయే|రానున్న|తరువాతి|తర్వాతి|మరుసటి|గత|పోయిన|వెళ్ళిన|వెళ్లిన|క్రితం|గడిచిన|ముందటి|చివరి)\s+(?P<wd>{WEEKDAY_ALT})(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let mod_s = c.name("mod")?.as_str();
                    let wd = parse_te_weekday(c.name("wd")?.as_str())?;
                    let off = anchor_offset(mod_s)?;
                    if off == 0 {
                        Some(vec![Component::Weekday(wd)])
                    } else {
                        Some(vec![Component::Week(off, false), Component::Weekday(wd)])
                    }
                },
            ),
            Pattern::with_builder(
                "te_weekdayInflected",
                r"(?P<guard0>)(?P<wd>(?:బృహస్పతి|లక్ష్మీ|మంగళ|సోమ|బుధ|గురు|శుక్ర|శని|ఆది|రవి|భాను)(?:వారానికి|వారమునకు|వారములో|వారమున|వారంనాడు|వారంరోజున|వారంరోజు|వారంలో|వారపు))(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    Some(vec![Component::Weekday(parse_te_weekday(
                        c.name("wd")?.as_str(),
                    )?)])
                },
            ),
            Pattern::new(
                "te_weekday",
                r"(?P<guard0>)(బృహస్పతివారము|బృహస్పతివారం|లక్ష్మీవారము|లక్ష్మీవారం|మంగళవారము|మంగళవారం|సోమవారము|సోమవారం|బుధవారము|బుధవారం|గురువారము|గురువారం|శుక్రవారము|శుక్రవారం|శనివారము|శనివారం|ఆదివారము|ఆదివారం|రవివారము|రవివారం|భానువారము|భానువారం|మంగళ\.|సోమ\.|బుధ\.|గురు\.|శుక్ర\.|శని\.|ఆది\.|రవి\.|భాను\.)(?P<guard1>)",
                WORD_GUARDS,
                WEEKDAYS,
            ),
            Pattern::with_builder(
                "te_monthInflected",
                &format!(
                    r"(?P<guard0>)(?:(?P<m>{MONTH_FULL_NO_MAY})(?:\s*(?:నెల|మాసం)(?:లో|లోని|కి|కు)?|(?:లో|లోని|కి|కు|న))|(?P<may>మే)(?:\s*నెల(?:లో|లోని|కి|కు)?|\s*లో|\s*లోని))(?P<guard1>)"
                ),
                MONTH_GUARDS,
                |c, _| {
                    let ms = c.name("m").or_else(|| c.name("may"))?.as_str();
                    Some(vec![Component::Month(parse_te_month(ms)?)])
                },
            ),
            Pattern::new(
                "te_month",
                "(?P<guard0>)(జనవరీ|జనవరి|జన్యువరి|జనువరి|జన\\.|ఫిబ్రవరీ|ఫిబ్రవరి|ఫెబ్రవరీ|ఫెబ్రవరి|పిబ్రవరి|పెబ్రవరి|ఫిబ్ర\\.|ఫెబ్ర\\.|ఫిబ్\\.|ఫెబ్\\.|మార్చి|మార్చ్|మార్\\.|ఏప్రియల్|ఎప్రియల్|ఏప్రిల్|ఎప్రిల్|ఏప్రెల్|ఎప్రెల్|ఏప్రి\\.|ఎప్రి\\.|ఏప్ర\\.|ఏప్\\.|మే|జూన్|జున్|జూలై|జులై|ఆగస్టు|ఆగస్ట్|ఆగష్టు|ఆగష్ట్|ఆగస్తు|ఆగస్త్|ఆగ\\.|సెప్టెమ్బర్|సెప్టెంబరు|సెప్టెంబర్|సెప్టంబరు|సెప్టంబర్|సెప్టెం\\.|సెప్టె\\.|సెప్ట్\\.|సెప్\\.|అక్టోబరు|అక్టోబర్|ఆక్టోబరు|ఆక్టోబర్|అక్టో\\.|ఆక్టో\\.|అక్ట్\\.|నొవెంబరు|నొవెంబర్|నవెంబరు|నవెంబర్|నొవంబరు|నొవంబర్|నవంబరు|నవంబర్|నవం\\.|నవ\\.|డిసెంబరు|డిసెంబర్|డిసంబరు|డిసంబర్|డిసెం\\.|డిసె\\.|డిస్\\.|డిస\\.)(?P<guard1>)",
                MONTH_GUARDS,
                MONTHS,
            ),
            Pattern::with_builder(
                "te_day",
                &format!(
                    r"(?P<guard0>)(?:(?P<d1>[0-9]{{1,2}})(?:వ\s*(?:తేదీ|తారీఖు|తారీకు)(?:న|కి|కు)?|\s*(?:తేదీ|తారీఖు|తారీకు)(?:న|కి|కు)?|న)|(?:తేదీ|తారీఖు|తారీకు)\s+(?P<d2>[0-9]{{1,2}})(?:వ|న)?|(?P<wd>{DAY_WORD_ALT})\s*(?:తేదీ|తారీఖు|తారీకు)(?:న|కి|కు)?)(?P<guard1>)"
                ),
                NUM_PRE_GUARDS,
                |c, _| {
                    let raw = c
                        .name("d1")
                        .or_else(|| c.name("d2"))
                        .or_else(|| c.name("wd"))?
                        .as_str();
                    Some(vec![Component::Day(parse_te_num(raw)?)])
                },
            ),
            Pattern::with_builder(
                "te_namedYear",
                r"(?P<guard0>)(?:(?P<y1>[0-9]{4})\s*(?:వ\s*)?(?:సంవత్సరానికి|సంవత్సరానికు|సంవత్సరము|సంవత్సరం|ఏడాది)(?:లో|లోని|కి|కు|న)?|(?:సంవత్సరము|సంవత్సరం|ఏడాది|క్రీ\.?\s*శ\.?)\s*(?P<y2>[0-9]{4})(?:లో|లోని|కి|కు|న)?)(?P<guard1>)",
                NUM_PRE_GUARDS,
                |c, _| {
                    let y = c.name("y1").or_else(|| c.name("y2"))?.as_str();
                    Some(vec![Component::Year(valid_year(y)?)])
                },
            ),
            Pattern::with_builder(
                "te_noonMidnight",
                r"(?P<guard0>)(?:(?P<mn_full>(?:అర్ధరాత్రి|అర్థరాత్రి|అర్ధ\s+రాత్రి|అర్థ\s+రాత్రి|మధ్యరాత్రి|మధ్య\s+రాత్రి|నడిరాత్రి|నడి\s+రాత్రి|రాత్రి)\s*(?:12|పన్నెండు)(?::(?P<mm1>[0-9]{2}))?(?:\s*గంటల?(?:కు|కి)?)?)|(?P<mn_bare>అర్ధరాత్రి|అర్థరాత్రి|అర్ధ\s+రాత్రి|అర్థ\s+రాత్రి|మధ్యరాత్రి|మధ్య\s+రాత్రి|నడిరాత్రి|నడి\s+రాత్రి)(?P<guard_bare>)|(?P<nn_full>(?:మిట్ట\s*మధ్యాహ్నం|నడి\s*మధ్యాహ్నం|సరిగ్గా\s*మధ్యాహ్నం|మధ్యాహ్నం)\s*(?:12|పన్నెండు)(?::(?P<nm1>[0-9]{2}))?(?:\s*గంటల?(?:కు|కి)?)?)|(?P<nn_bare>మిట్ట\s*మధ్యాహ్నం|నడి\s*మధ్యాహ్నం|సరిగ్గా\s*మధ్యాహ్నం))(?P<guard1>)",
                &[
                    ("guard0", true, WORD_CHAR),
                    (
                        "guard_bare",
                        false,
                        r"(?:\s*(?:[0-9]|ఒంటి|ఒక|రెండు|మూడు|నాలుగు|అయిదు|ఐదు|ఆరు|ఏడు|ఎనిమిది|తొమ్మిది|పది|పదకొండు|పావు\s+తక్కువ))",
                    ),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    if c.name("mn_full").is_some() || c.name("mn_bare").is_some() {
                        let min = match c.name("mm1") {
                            Some(m) => crate::number(m.as_str())?,
                            None => 0,
                        };
                        Some(vec![Component::Time(0, Some(min), Some(false))])
                    } else {
                        let min = match c.name("nm1") {
                            Some(m) => crate::number(m.as_str())?,
                            None => 0,
                        };
                        Some(vec![Component::Time(12, Some(min), None)])
                    }
                },
            ),
            Pattern::with_builder(
                "te_fracTime",
                &format!(
                    r"(?P<guard0>)(?:(?P<og_half>ఒంటి\s*గంటన్నర|ఒంటిగంటన్నర|ఒంటిన్నర)(?:(?P<ogh_sfx>\s*గంటల?(?:కు|కి)|కి|కు)|(?P<guard_ogh>))|(?P<og_q>ఒంటి\s*గంట\s*పావు|ఒంటింపావు|ఒంటింబావు|ఒంటి\s*పావు)(?:(?P<ogq_sfx>\s*గంటల?(?:కు|కి)|కు|కి)|(?P<guard_ogq>))|(?P<og_tq>ఒంటి\s*గంట\s*ముప్పావు|ఒంటింముప్పావు|ఒంటి\s*ముప్పావు)(?:(?P<ogtq_sfx>\s*గంటల?(?:కు|కి)|కు|కి)|(?P<guard_ogtq>))|(?P<qt>పావు\s*తక్కువ\s*(?:(?P<qt_og>ఒంటి\s*గంట)|(?P<qt_h>[0-9]{{1,2}}|{HOUR_1_12_WORD_ALT})))(?:(?P<qt_sfx>\s*(?:గంటల?(?:కు|కి)|కు|కి))|(?P<guard_qt>))|(?P<h_s>{HOUR_1_12_WORD_ALT}|[0-9]{{1,2}})\s*న్నర(?:(?P<hs_sfx>\s*గంటల?(?:కు|కి)|కు|కి)|(?P<guard_hs>))|(?P<h_q>{HOUR_1_12_WORD_ALT}|[0-9]{{1,2}})(?:\s*ంబావు|\s*ంపావు|ంబావు|ంపావు|\s+పావు|\s*గంటల\s*పావు)(?:(?P<hq_sfx>\s*గంటల?(?:కు|కి)|కు|కి)|(?P<guard_hq>))|(?P<h_tq>{HOUR_1_12_WORD_ALT}|[0-9]{{1,2}})(?:\s*ంముప్పావు|ంముప్పావు|\s+ముప్పావు)(?:(?P<htq_sfx>\s*గంటల?(?:కు|కి)|కు|కి)|(?P<guard_htq>)))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    ("guard_ogh", false, BARE_FRAC_GUARD),
                    ("guard_ogq", false, BARE_FRAC_GUARD),
                    ("guard_ogtq", false, BARE_FRAC_GUARD),
                    ("guard_qt", false, BARE_FRAC_GUARD),
                    ("guard_hs", false, BARE_FRAC_GUARD),
                    ("guard_hq", false, BARE_FRAC_GUARD),
                    ("guard_htq", false, BARE_FRAC_GUARD),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    if c.name("og_half").is_some() {
                        return Some(vec![Component::Time(1, Some(30), None)]);
                    }
                    if c.name("og_q").is_some() {
                        return Some(vec![Component::Time(1, Some(15), None)]);
                    }
                    if c.name("og_tq").is_some() {
                        return Some(vec![Component::Time(1, Some(45), None)]);
                    }
                    if c.name("qt").is_some() {
                        let h = if c.name("qt_og").is_some() {
                            1
                        } else {
                            parse_te_num(c.name("qt_h")?.as_str())?
                        };
                        if !(0..24).contains(&h) {
                            return None;
                        }
                        return Some(vec![Component::Time(
                            (h - 1).rem_euclid(24),
                            Some(45),
                            None,
                        )]);
                    }
                    if let Some(hs) = c.name("h_s") {
                        return Some(vec![Component::Time(
                            parse_te_num(hs.as_str())?,
                            Some(30),
                            None,
                        )]);
                    }
                    if let Some(hq) = c.name("h_q") {
                        return Some(vec![Component::Time(
                            parse_te_num(hq.as_str())?,
                            Some(15),
                            None,
                        )]);
                    }
                    let htq = c.name("h_tq")?;
                    Some(vec![Component::Time(
                        parse_te_num(htq.as_str())?,
                        Some(45),
                        None,
                    )])
                },
            ),
            Pattern::with_builder(
                "te_spokenTime",
                &format!(
                    r"(?P<guard0>)(?:(?P<m1>[0-9]{{1,2}}|{MIN_WORD_ALT})\s*(?:నిమిషాలు|నిమిషాల|నిమిషం|ని\.?)\s+తక్కువ\s+(?:(?P<h1g>ఒంటి\s*గంట)|(?P<h1>[0-9]{{1,2}}|{HOUR_WORD_ALT}))(?:\s*గంటల?(?:కు|కి))?|(?:(?P<h2g>ఒంటి\s*గంట)|(?P<h2>[0-9]{{1,2}}|{HOUR_WORD_ALT}))(?:\s*గంటల?(?:కు|కి))?\s+(?P<m2>[0-9]{{1,2}}|{MIN_WORD_ALT})\s*(?:నిమిషాలు|నిమిషాల|నిమిషం|ని\.?)\s+తక్కువ|(?:(?P<h3g>ఒంటి\s*గంట)|(?P<h3>[0-9]{{1,2}}|{HOUR_WORD_ALT}))(?:\s*గంటలు)?\s*కావడానికి\s+(?P<m3>[0-9]{{1,2}}|{MIN_WORD_ALT})\s*(?:నిమిషాలు|నిమిషాల|నిమిషం|ని\.?)|(?:(?P<h4g>ఒంటి\s*గంట)|(?P<h4>[0-9]{{1,2}}|{HOUR_WORD_ALT})\s*(?:గంటల|గంట))\s+(?P<m4>[0-9]{{1,2}}|{MIN_WORD_ALT})\s*(?:(?:నిమిషాలకు|నిమిషాలకి|ని\.?\s*కు|ని\.?\s*కి)|(?P<m4_bare>నిమిషాలు|నిమిషాల|నిమిషం|ని\.?)(?P<guard_m4>))(?:\s*(?P<ap4>{AP_ALT}))?|సరిగ్గా\s+(?:(?P<h5g>ఒంటి\s*గంట)|(?P<h5w>[0-9]{{1,2}}|{HOUR_WORD_ALT})\s*(?:గంటలకు|గంటలకి|గంటకు|గంటకి|గంటలు|గంటల|గంట)))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    ("guard_m4", false, BARE_HOUR_GUARD),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    if let Some(m_s) = c
                        .name("m1")
                        .or_else(|| c.name("m2"))
                        .or_else(|| c.name("m3"))
                    {
                        let m = parse_te_num(m_s.as_str())?;
                        let h = if c
                            .name("h1g")
                            .or_else(|| c.name("h2g"))
                            .or_else(|| c.name("h3g"))
                            .is_some()
                        {
                            1
                        } else {
                            let hs = c
                                .name("h1")
                                .or_else(|| c.name("h2"))
                                .or_else(|| c.name("h3"))?
                                .as_str();
                            parse_te_num(hs)?
                        };
                        if !(0..24).contains(&h) || !(1..60).contains(&m) {
                            return None;
                        }
                        let total = (h * 60 - m).rem_euclid(24 * 60);
                        return Some(vec![Component::Time(total / 60, Some(total % 60), None)]);
                    }
                    if let Some(m4) = c.name("m4") {
                        let h = if c.name("h4g").is_some() {
                            1
                        } else {
                            parse_te_num(c.name("h4")?.as_str())?
                        };
                        let m = parse_te_num(m4.as_str())?;
                        let ap = c.name("ap4").and_then(|v| parse_te_ap(v.as_str()));
                        return Some(vec![Component::Time(h, Some(m), ap)]);
                    }
                    let h = if c.name("h5g").is_some() {
                        1
                    } else {
                        parse_te_num(c.name("h5w")?.as_str())?
                    };
                    Some(vec![Component::Time(h, Some(0), None)])
                },
            ),
            Pattern::with_builder(
                "te_timeAmPm",
                &format!(
                    r"(?P<guard0>)(?P<h>[0-9]{{1,2}})(?::(?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?)?\s*(?P<ap>{AP_ALT})(?:కి|కు)?(?P<guard1>)"
                ),
                NUM_PRE_GUARDS,
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    if !(1..=12).contains(&h) {
                        return None;
                    }
                    let m = match c.name("m") {
                        Some(mm) => Some(crate::number(mm.as_str())?),
                        None => None,
                    };
                    if let Some(sm) = c.name("s")
                        && !(0..60).contains(&crate::number(sm.as_str())?)
                    {
                        return None;
                    }
                    let ap = parse_te_ap(c.name("ap")?.as_str())?;
                    Some(vec![Component::Time(h, m, Some(ap))])
                },
            ),
            Pattern::with_builder(
                "te_colonHours",
                r"(?P<guard0>)(?P<h>[0-9]{1,2}):(?P<m>[0-9]{2})(?::(?P<s>[0-9]{2}))?\s*(?:గంటలకు|గంటలకి|గంటకు|గంటకి|గంటలు|గంటల|గంట|గం\.?\s*లకు|గం\.?\s*లకి|గం\.?\s*కు|గం\.?\s*కి|గం॥\s*లకు|గం॥\s*కు)(?P<guard1>)",
                NUM_PRE_GUARDS,
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = crate::number(c.name("m")?.as_str())?;
                    if let Some(sm) = c.name("s")
                        && !(0..60).contains(&crate::number(sm.as_str())?)
                    {
                        return None;
                    }
                    Some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::with_builder(
                "te_hmsTime",
                r"(?P<guard0>)(?P<h>[0-9]{1,2}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})(?P<guard1>)",
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    ("guard1", false, r"[:0-9a-zA-Z\u{0C00}-\u{0C63}]"),
                ],
                |c, _| {
                    let h = crate::number(c.name("h")?.as_str())?;
                    let m = crate::number(c.name("m")?.as_str())?;
                    let s = crate::number(c.name("s")?.as_str())?;
                    if !(0..60).contains(&s) {
                        return None;
                    }
                    Some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::with_builder(
                "te_hours",
                &format!(
                    r"(?P<guard0>)(?:(?P<og>ఒంటి\s*గంట|ఒంటిగంట)(?:కు|కి|లో)?|(?P<h>[0-9]{{1,2}}|{HOUR_WORD_ALT})\s*(?:(?P<sfx>గంటలకు|గంటలకి|గంటకు|గంటకి|గం\.?\s*లకు|గం\.?\s*లకి|గం\.?\s*కు|గం\.?\s*కి|గం॥\s*లకు|గం॥\s*కు)|(?P<bare>గంటలు|గంటల|గంట|గం\.|గం॥)(?P<guard_bare>)))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, PRE_DATE_CHAR),
                    ("guard_bare", false, BARE_HOUR_GUARD),
                    ("guard1", false, WORD_CHAR),
                ],
                |c, _| {
                    let h = if c.name("og").is_some() {
                        1
                    } else {
                        parse_te_num(c.name("h")?.as_str())?
                    };
                    Some(vec![Component::Time(h, None, None)])
                },
            ),
            Pattern::new("te_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
            Pattern::new(
                "te_meridiem",
                "(?P<guard0>)(తెల్లవారుజామున|తెల్లవారుజాముకు|తెల్లవారుజాము|వేకువజామున|వేకువజాము|వేకువన|పూర్వాహ్నము|పూర్వాహ్నం|ప్రభాతమున|ప్రభాతం|ఉదయానికి|ఉదయాన్నే|ఉదయాన్న|ఉదయాన|ఉదయము|ఉదయం|పొద్దున్నే|పొద్దున్న|పొద్దున|పొద్దుట|ప్రొద్దున్న|ప్రొద్దున|అర్ధరాత్రి|అర్థరాత్రి|మధ్యరాత్రి|నడిరాత్రి|మధ్యాహ్నానికి|మధ్యాహ్నాన|మధ్యాహ్నము|మధ్యాహ్నం|అపరాహ్ణము|అపరాహ్నము|అపరాహ్నం|సాయంకాలానికి|సాయంకాలము|సాయంకాలం|సాయంత్రానికి|సాయంత్రాన|సాయంత్రము|సాయంత్రం|సంధ్యాసమయం|సంధ్యావేళ|రాత్రివేళ|రాత్రిపూట|రాత్రికి|రాత్రి|మాపటేల)(?P<guard1>)",
                WORD_GUARDS,
                MERIDIEMS,
            ),
        ],
    )
}
