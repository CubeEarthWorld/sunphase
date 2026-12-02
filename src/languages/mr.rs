use crate::{Component, Language, Pattern};

// WORD_CHAR covers ASCII alphanumerics plus Devanagari letters/marks (ऀ-ॣ, ॱ-ॿ),
// excluding punctuation (। U+0964, ॥ U+0965, ॰ U+0970) and digits (०-९ U+0966..=U+096F).
const WORD_CHAR: &str = "[0-9a-zA-Zऀ-ॣॱ-ॿ]";
const TIME_START: &str = "[0-9a-zA-Zऀ-ॣॱ-ॿ.:/-]";

const WORD_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, WORD_CHAR), ("guard1", false, WORD_CHAR)];
const TIME_WORD_GUARDS: &[(&str, bool, &str)] =
    &[("guard0", true, TIME_START), ("guard1", false, WORD_CHAR)];
const DATE_GUARDS: &[(&str, bool, &str)] = &[
    ("guard0", true, "[0-9a-zA-Zऀ-ॣॱ-ॿ./-]"),
    ("guard1", false, "[0-9a-zA-Zऀ-ॣॱ-ॿ]|[./-][0-9]"),
];

const WEEKDAYS: &[(&str, &[Component])] = &[
    ("सोमवार", &[Component::Weekday(1)]),
    ("सोमवारी", &[Component::Weekday(1)]),
    ("सोम.", &[Component::Weekday(1)]),
    ("सोम॰", &[Component::Weekday(1)]),
    ("मंगळवार", &[Component::Weekday(2)]),
    ("मंगळवारी", &[Component::Weekday(2)]),
    ("मंगळ.", &[Component::Weekday(2)]),
    ("मंगळ॰", &[Component::Weekday(2)]),
    ("बुधवार", &[Component::Weekday(3)]),
    ("बुधवारी", &[Component::Weekday(3)]),
    ("बुध.", &[Component::Weekday(3)]),
    ("बुध॰", &[Component::Weekday(3)]),
    ("गुरुवार", &[Component::Weekday(4)]),
    ("गुरुवारी", &[Component::Weekday(4)]),
    ("गुरूवार", &[Component::Weekday(4)]),
    ("गुरूवारी", &[Component::Weekday(4)]),
    ("बृहस्पतिवार", &[Component::Weekday(4)]),
    ("बृहस्पतिवारी", &[Component::Weekday(4)]),
    ("गुरु.", &[Component::Weekday(4)]),
    ("गुरु॰", &[Component::Weekday(4)]),
    ("गुरू.", &[Component::Weekday(4)]),
    ("गुरू॰", &[Component::Weekday(4)]),
    ("शुक्रवार", &[Component::Weekday(5)]),
    ("शुक्रवारी", &[Component::Weekday(5)]),
    ("शुक्र.", &[Component::Weekday(5)]),
    ("शुक्र॰", &[Component::Weekday(5)]),
    ("शनिवार", &[Component::Weekday(6)]),
    ("शनिवारी", &[Component::Weekday(6)]),
    ("शनीवार", &[Component::Weekday(6)]),
    ("शनीवारी", &[Component::Weekday(6)]),
    ("शनि.", &[Component::Weekday(6)]),
    ("शनि॰", &[Component::Weekday(6)]),
    ("रविवार", &[Component::Weekday(7)]),
    ("रविवारी", &[Component::Weekday(7)]),
    ("रवीवार", &[Component::Weekday(7)]),
    ("रवीवारी", &[Component::Weekday(7)]),
    ("आदित्यवार", &[Component::Weekday(7)]),
    ("आदित्यवारी", &[Component::Weekday(7)]),
    ("रवि.", &[Component::Weekday(7)]),
    ("रवि॰", &[Component::Weekday(7)]),
];

const MONTHS: &[(&str, &[Component])] = &[
    ("जानेवारी", &[Component::Month(1)]),
    ("जाने.", &[Component::Month(1)]),
    ("जाने॰", &[Component::Month(1)]),
    ("जान.", &[Component::Month(1)]),
    ("जान॰", &[Component::Month(1)]),
    ("फेब्रुवारी", &[Component::Month(2)]),
    ("फेब्रूवारी", &[Component::Month(2)]),
    ("फेब्रु.", &[Component::Month(2)]),
    ("फेब्रु॰", &[Component::Month(2)]),
    ("फेब.", &[Component::Month(2)]),
    ("फेब॰", &[Component::Month(2)]),
    ("मार्च", &[Component::Month(3)]),
    ("एप्रिल", &[Component::Month(4)]),
    ("ॲप्रिल", &[Component::Month(4)]),
    ("ऍप्रिल", &[Component::Month(4)]),
    ("अॅप्रिल", &[Component::Month(4)]),
    ("एप्रि.", &[Component::Month(4)]),
    ("एप्रि॰", &[Component::Month(4)]),
    ("ॲप्रि.", &[Component::Month(4)]),
    ("ॲप्रि॰", &[Component::Month(4)]),
    ("मे", &[Component::Month(5)]),
    ("जून", &[Component::Month(6)]),
    ("जुलै", &[Component::Month(7)]),
    ("जुल.", &[Component::Month(7)]),
    ("जुल॰", &[Component::Month(7)]),
    ("ऑगस्ट", &[Component::Month(8)]),
    ("आॅगस्ट", &[Component::Month(8)]),
    ("ऑग.", &[Component::Month(8)]),
    ("ऑग॰", &[Component::Month(8)]),
    ("सप्टेंबर", &[Component::Month(9)]),
    ("सप्टेम्बर", &[Component::Month(9)]),
    ("सप्टें.", &[Component::Month(9)]),
    ("सप्टें॰", &[Component::Month(9)]),
    ("सप्टे.", &[Component::Month(9)]),
    ("सप्टे॰", &[Component::Month(9)]),
    ("सप्ट.", &[Component::Month(9)]),
    ("सप्ट॰", &[Component::Month(9)]),
    ("ऑक्टोबर", &[Component::Month(10)]),
    ("ऑक्टोंबर", &[Component::Month(10)]),
    ("आॅक्टोबर", &[Component::Month(10)]),
    ("ऑक्टो.", &[Component::Month(10)]),
    ("ऑक्टो॰", &[Component::Month(10)]),
    ("ऑक्ट.", &[Component::Month(10)]),
    ("ऑक्ट॰", &[Component::Month(10)]),
    ("नोव्हेंबर", &[Component::Month(11)]),
    ("नोव्हेम्बर", &[Component::Month(11)]),
    ("नोहेंबर", &[Component::Month(11)]),
    ("नोव्हें.", &[Component::Month(11)]),
    ("नोव्हें॰", &[Component::Month(11)]),
    ("नोव्हे.", &[Component::Month(11)]),
    ("नोव्हे॰", &[Component::Month(11)]),
    ("नोव्ह.", &[Component::Month(11)]),
    ("नोव्ह॰", &[Component::Month(11)]),
    ("डिसेंबर", &[Component::Month(12)]),
    ("डिसेम्बर", &[Component::Month(12)]),
    ("डिसें.", &[Component::Month(12)]),
    ("डिसें॰", &[Component::Month(12)]),
    ("डिसे.", &[Component::Month(12)]),
    ("डिसे॰", &[Component::Month(12)]),
    ("डिस.", &[Component::Month(12)]),
    ("डिस॰", &[Component::Month(12)]),
];

const RELATIVE_DAYS: &[(&str, &[Component])] = &[
    ("आज", &[Component::RelativeDay(0)]),
    ("आजच", &[Component::RelativeDay(0)]),
    ("आजचा", &[Component::RelativeDay(0)]),
    ("आजची", &[Component::RelativeDay(0)]),
    ("आजचे", &[Component::RelativeDay(0)]),
    ("आजच्या", &[Component::RelativeDay(0)]),
    ("उद्या", &[Component::RelativeDay(1)]),
    ("उद्याच", &[Component::RelativeDay(1)]),
    ("उद्याचा", &[Component::RelativeDay(1)]),
    ("उद्याची", &[Component::RelativeDay(1)]),
    ("उद्याचे", &[Component::RelativeDay(1)]),
    ("उद्याच्या", &[Component::RelativeDay(1)]),
    ("परवा", &[Component::RelativeDay(2)]),
    ("परवाच", &[Component::RelativeDay(2)]),
    ("परवाचा", &[Component::RelativeDay(2)]),
    ("परवाची", &[Component::RelativeDay(2)]),
    ("परवाचे", &[Component::RelativeDay(2)]),
    ("परवाच्या", &[Component::RelativeDay(2)]),
    ("तेरवा", &[Component::RelativeDay(3)]),
    ("तेरवाचा", &[Component::RelativeDay(3)]),
    ("तेरवाची", &[Component::RelativeDay(3)]),
    ("तेरवाचे", &[Component::RelativeDay(3)]),
    ("तेरवाच्या", &[Component::RelativeDay(3)]),
    ("काल", &[Component::RelativeDay(-1)]),
    ("कालच", &[Component::RelativeDay(-1)]),
    ("कालचा", &[Component::RelativeDay(-1)]),
    ("कालची", &[Component::RelativeDay(-1)]),
    ("कालचे", &[Component::RelativeDay(-1)]),
    ("कालच्या", &[Component::RelativeDay(-1)]),
];

const FIXED_TIMES: &[(&str, &[Component])] = &[
    ("मध्यरात्री", &[Component::Time(0, Some(0), None)]),
    ("मध्यरात्र", &[Component::Time(0, Some(0), None)]),
    ("अर्धरात्री", &[Component::Time(0, Some(0), None)]),
    ("अर्धरात्र", &[Component::Time(0, Some(0), None)]),
    ("मध्यान्ह", &[Component::Time(12, Some(0), None)]),
    ("माध्यान्ह", &[Component::Time(12, Some(0), None)]),
];

const MERIDIEMS: &[(&str, &[Component])] = &[
    ("प्रातःकाळी", &[Component::Meridiem(false)]),
    ("प्रातःकाल", &[Component::Meridiem(false)]),
    ("प्रात:काळी", &[Component::Meridiem(false)]),
    ("प्रातः", &[Component::Meridiem(false)]),
    ("पूर्वाह्ण", &[Component::Meridiem(false)]),
    ("पूर्वाह्न", &[Component::Meridiem(false)]),
    ("पहाटे", &[Component::Meridiem(false)]),
    ("पहाट", &[Component::Meridiem(false)]),
    ("पहाटेचा", &[Component::Meridiem(false)]),
    ("पहाटेची", &[Component::Meridiem(false)]),
    ("पहाटेचे", &[Component::Meridiem(false)]),
    ("पहाटेच्या", &[Component::Meridiem(false)]),
    ("सकाळी", &[Component::Meridiem(false)]),
    ("सकाळ", &[Component::Meridiem(false)]),
    ("सकाळचा", &[Component::Meridiem(false)]),
    ("सकाळची", &[Component::Meridiem(false)]),
    ("सकाळचे", &[Component::Meridiem(false)]),
    ("सकाळच्या", &[Component::Meridiem(false)]),
    ("ए. एम.", &[Component::Meridiem(false)]),
    ("ए.एम.", &[Component::Meridiem(false)]),
    ("एएम", &[Component::Meridiem(false)]),
    ("दुपारी", &[Component::Meridiem(true)]),
    ("दुपार", &[Component::Meridiem(true)]),
    ("दुपारचा", &[Component::Meridiem(true)]),
    ("दुपारची", &[Component::Meridiem(true)]),
    ("दुपारचे", &[Component::Meridiem(true)]),
    ("दुपारच्या", &[Component::Meridiem(true)]),
    ("अपराह्ण", &[Component::Meridiem(true)]),
    ("अपराह्न", &[Component::Meridiem(true)]),
    ("संध्याकाळी", &[Component::Meridiem(true)]),
    ("संध्याकाळ", &[Component::Meridiem(true)]),
    ("संध्याकाळचा", &[Component::Meridiem(true)]),
    ("संध्याकाळची", &[Component::Meridiem(true)]),
    ("संध्याकाळचे", &[Component::Meridiem(true)]),
    ("संध्याकाळच्या", &[Component::Meridiem(true)]),
    ("सायंकाळी", &[Component::Meridiem(true)]),
    ("सायंकाळ", &[Component::Meridiem(true)]),
    ("सायंकाळचा", &[Component::Meridiem(true)]),
    ("सायंकाळची", &[Component::Meridiem(true)]),
    ("सायंकाळचे", &[Component::Meridiem(true)]),
    ("सायंकाळच्या", &[Component::Meridiem(true)]),
    ("सायं.", &[Component::Meridiem(true)]),
    ("सायं॰", &[Component::Meridiem(true)]),
    ("सायं", &[Component::Meridiem(true)]),
    ("रात्री", &[Component::Meridiem(true)]),
    ("रात्र", &[Component::Meridiem(true)]),
    ("रात्रीचा", &[Component::Meridiem(true)]),
    ("रात्रीची", &[Component::Meridiem(true)]),
    ("रात्रीचे", &[Component::Meridiem(true)]),
    ("रात्रीच्या", &[Component::Meridiem(true)]),
    ("पी. एम.", &[Component::Meridiem(true)]),
    ("पी.एम.", &[Component::Meridiem(true)]),
    ("पीएम", &[Component::Meridiem(true)]),
];

const WEEKDAY_STATIC_ALT: &str = "बृहस्पतिवारी|बृहस्पतिवार|आदित्यवारी|आदित्यवार|मंगळवारी|मंगळवार|शुक्रवारी|शुक्रवार|सोमवारी|सोमवार|बुधवारी|बुधवार|गुरूवारी|गुरुवारी|गुरूवार|गुरुवार|शनीवारी|शनिवारी|शनीवार|शनिवार|रवीवारी|रविवारी|रवीवार|रविवार|मंगळ\\.|मंगळ॰|शुक्र\\.|शुक्र॰|गुरू\\.|गुरू॰|गुरु\\.|गुरु॰|सोम\\.|सोम॰|बुध\\.|बुध॰|शनि\\.|शनि॰|रवि\\.|रवि॰";
const WEEKDAY_FULL_ALT: &str =
    "बृहस्पतिवार|आदित्यवार|मंगळवार|शुक्रवार|सोमवार|बुधवार|गुरूवार|गुरुवार|शनीवार|शनिवार|रवीवार|रविवार";
const WEEKDAY_ALL_ALT: &str = "(?:बृहस्पतिवार|आदित्यवार|मंगळवार|शुक्रवार|सोमवार|बुधवार|गुरूवार|गुरुवार|शनीवार|शनिवार|रवीवार|रविवार)(?:च्या|चा|ची|चे|ला|ी)?|मंगळ[.\u{0970}]|शुक्र[.\u{0970}]|गुरू?[.\u{0970}]|सोम[.\u{0970}]|बुध[.\u{0970}]|शनि[.\u{0970}]|रवि[.\u{0970}]";

const MONTH_NON_MAY_ALT: &str = "जानेवारी|फेब्रुवारी|फेब्रूवारी|सप्टेंबर|सप्टेम्बर|नोव्हेंबर|नोव्हेम्बर|नोहेंबर|डिसेंबर|डिसेम्बर|ऑक्टोबर|ऑक्टोंबर|आॅक्टोबर|ऑगस्ट|आॅगस्ट|एप्रिल|ॲप्रिल|ऍप्रिल|अॅप्रिल|जुलै|मार्च|जून";
const MONTH_ALT: &str = "जानेवारी|फेब्रुवारी|फेब्रूवारी|सप्टेंबर|सप्टेम्बर|नोव्हेंबर|नोव्हेम्बर|नोहेंबर|डिसेंबर|डिसेम्बर|ऑक्टोबर|ऑक्टोंबर|आॅक्टोबर|ऑगस्ट|आॅगस्ट|एप्रिल|ॲप्रिल|ऍप्रिल|अॅप्रिल|जुलै|मार्च|जून|मे|जाने\\.|जाने॰|जान\\.|जान॰|फेब्रु\\.|फेब्रु॰|फेब\\.|फेब॰|एप्रि\\.|एप्रि॰|ॲप्रि\\.|ॲप्रि॰|जुल\\.|जुल॰|ऑग\\.|ऑग॰|सप्टें\\.|सप्टें॰|सप्टे\\.|सप्टे॰|सप्ट\\.|सप्ट॰|ऑक्टो\\.|ऑक्टो॰|ऑक्ट\\.|ऑक्ट॰|नोव्हें\\.|नोव्हें॰|नोव्हे\\.|नोव्हे॰|नोव्ह\\.|नोव्ह॰|डिसें\\.|डिसें॰|डिसे\\.|डिसे॰|डिस\\.|डिस॰";

const CARD_NUM_ALT: &str = "एक्केचाळीस|एकेचाळीस|चव्वेचाळीस|पंचेचाळीस|सेहेचाळीस|शेचाळीस|सत्तेचाळीस|अठ्ठेचाळीस|एकोणचाळीस|एकुणचाळीस|एकोणपन्नास|एकुणपन्नास|एकोणतीस|एकुणतीस|एकोणसाठ|एकुणसाठ|एकोणीस|एकुणीस|बेचाळीस|त्रेचाळीस|अठ्ठावीस|अठावीस|सत्तावीस|पंचवीस|अठ्ठावन्न|एक्कावन्न|एकावन्न|पंचावन्न|सत्तावन्न|एकवीस|बावीस|तेवीस|चोवीस|सव्वीस|एकतीस|बत्तीस|तेहतीस|चौतीस|पस्तीस|छत्तीस|सदतीस|सदतिस|अडतीस|चाळीस|पन्नास|त्रेपन्न|चोपन्न|छप्पन्न|बावन्न|सत्तर|पंधरा|अकरा|बारा|तेरा|चौदा|सोळा|सतरा|अठरा|वीस|तीस|साठ|ऐंशी|नव्वद|शंभर|शून्य|दहा|नऊ|आठ|सात|सहा|पाच|पाँच|चार|तीन|दोन|एका|एक";
const ORD_DAY_ALT: &str = "पहिल्या|पहिला|पहिली|पहिले|प्रथम|दुसऱ्या|दुसरा|दुसरी|दुसरे|दुसर्या|द्वितीय|तिसऱ्या|तिसरा|तिसरी|तिसरे|तिसर्या|तृतीय|चौथ्या|चौथा|चौथी|चौथे|चतुर्थ|पंचम|(?:एकतिसा|तिसा|एकविसा|बाविसा|तेविसा|चोविसा|पंचविसा|सव्विसा|सत्ताविसा|अठ्ठाविसा|अठाविसा|एकोणतिसा|एकुणतिसा|विसा|एकोणिसा|एकुणिसा|अकरा|बारा|तेरा|चौदा|पंधरा|सोळा|सतरा|अठरा|दहा|नव|आठ|सात|सहा|पाच)(?:व्या|वा|वी|वे)|एकतीस|अठ्ठावीस|अठावीस|सत्तावीस|पंचवीस|एकोणतीस|एकुणतीस|एकोणीस|एकुणीस|एकवीस|बावीस|तेवीस|चोवीस|सव्वीस|पंधरा|अकरा|बारा|तेरा|चौदा|सोळा|सतरा|अठरा|वीस|तीस|दहा|नऊ|आठ|सात|सहा|पाच|पाँच|चार|तीन|दोन|एका|एक";
const HOUR_ALT: &str = "एकवीस|बावीस|तेवीस|एकोणीस|एकुणीस|पंधरा|अकरा|बारा|तेरा|चौदा|सोळा|सतरा|अठरा|वीस|शून्य|दहा|नऊ|आठ|सात|सहा|पाच|पाँच|चार|तीन|दोन|एक";
const HOUR_1_12: &str = "अकरा|बारा|दहा|नऊ|आठ|सात|सहा|पाच|पाँच|चार|तीन|दोन|एक";
const MIN_ALT: &str = "एक्केचाळीस|एकेचाळीस|चव्वेचाळीस|पंचेचाळीस|सेहेचाळीस|शेचाळीस|सत्तेचाळीस|अठ्ठेचाळीस|एकोणचाळीस|एकुणचाळीस|एकोणपन्नास|एकुणपन्नास|एकोणतीस|एकुणतीस|एकोणसाठ|एकुणसाठ|एकोणीस|एकुणीस|बेचाळीस|त्रेचाळीस|अठ्ठावीस|अठावीस|सत्तावीस|पंचवीस|अठ्ठावन्न|एक्कावन्न|एकावन्न|पंचावन्न|सत्तावन्न|एकवीस|बावीस|तेवीस|चोवीस|सव्वीस|एकतीस|बत्तीस|तेहतीस|चौतीस|पस्तीस|छत्तीस|सदतीस|सदतिस|अडतीस|चाळीस|पन्नास|त्रेपन्न|चोपन्न|छप्पन्न|बावन्न|पंधरा|अकरा|बारा|तेरा|चौदा|सोळा|सतरा|अठरा|वीस|तीस|शून्य|दहा|नऊ|आठ|सात|सहा|पाच|पाँच|चार|तीन|दोन|एक";
const MERIDIEM_WORD_ALT: &str = "प्रातःकाळी|प्रातःकाल|प्रात:काळी|प्रातः|पूर्वाह्ण|पूर्वाह्न|अपराह्ण|अपराह्न|संध्याकाळच्या|संध्याकाळचा|संध्याकाळची|संध्याकाळचे|संध्याकाळी|संध्याकाळ|सायंकाळच्या|सायंकाळचा|सायंकाळची|सायंकाळचे|सायंकाळी|सायंकाळ|सायं\\.|सायं॰|सायं|सकाळच्या|सकाळचा|सकाळची|सकाळचे|सकाळी|सकाळ|दुपारच्या|दुपारचा|दुपारची|दुपारचे|दुपारी|दुपार|पहाटेच्या|पहाटेचा|पहाटेची|पहाटेचे|पहाटे|पहाट|रात्रीच्या|रात्रीचा|रात्रीची|रात्रीचे|रात्री|रात्र|ए\\. एम\\.|ए\\.एम\\.|एएम|पी\\. एम\\.|पी\\.एम\\.|पीएम";

const NEXT_MOD: &str = "पुढच्या|पुढील|पुढचा|पुढची|पुढचे|पुढल्या|येत्या|येणाऱ्या|येणारा|येणारी|येणारे|आगामी";
const PREV_MOD: &str = "मागच्या|मागील|मागचा|मागची|मागचे|मागल्या|गेल्या|गेलेल्या|गेलेला|गेलेली|गेलेले|गत";
const THIS_MOD: &str = "याच|ह्याच|हाच|हीच|हेच|सध्याच्या|चालू|वर्तमान|या|ह्या|हा|ही|हे";
const ORD_DIGIT_SFX: &str = "व्या|वा|वी|वे|ल्या|ला|ली|ले|ऱ्या|रा|री|रे|थ्या|था|थी|थे";
const BAJTA_SFX: &str = "वाजताच्या|वाजताचा|वाजताची|वाजताचे|वाजताच|वाजता|वाजले|वा[.\u{0970}]";

fn lookup_weekday(s: &str) -> Option<i32> {
    if let Some((_, cs)) = WEEKDAYS.iter().find(|(w, _)| crate::eq_word(s, w)) {
        return match cs.first()? {
            Component::Weekday(n) => Some(*n),
            _ => None,
        };
    }
    for sfx in ["च्या", "चा", "ची", "चे", "ला"] {
        if let Some(stem) = s.strip_suffix(sfx) {
            return lookup_weekday(stem);
        }
    }
    None
}

fn lookup_month(s: &str) -> Option<i32> {
    MONTHS
        .iter()
        .find(|(w, _)| crate::eq_word(s, w))
        .and_then(|(_, cs)| match cs.first()? {
            Component::Month(n) => Some(*n),
            _ => None,
        })
}

fn mr_number(s: &str) -> Option<i32> {
    if let Some(n) = crate::number(s) {
        return Some(n);
    }
    if s.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        for sfx in [
            "व्या",
            "ल्या",
            "ऱ्या",
            "थ्या",
            "वा",
            "वी",
            "वे",
            "ला",
            "ली",
            "ले",
            "रा",
            "री",
            "रे",
            "था",
            "थी",
            "थे",
        ] {
            if let Some(stem) = s.strip_suffix(sfx) {
                return crate::number(stem.trim());
            }
        }
    }
    match s {
        "शून्य" => return Some(0),
        "एक" | "एका" | "पहिला" | "पहिली" | "पहिले" | "पहिल्या" | "प्रथम" =>
        {
            return Some(1);
        }
        "दोन" | "दुसरा" | "दुसरी" | "दुसरे" | "दुसऱ्या" | "दुसर्या" | "द्वितीय" =>
        {
            return Some(2);
        }
        "तीन" | "तिसरा" | "तिसरी" | "तिसरे" | "तिसऱ्या" | "तिसर्या" | "तृतीय" =>
        {
            return Some(3);
        }
        "चार" | "चौथा" | "चौथी" | "चौथे" | "चौथ्या" | "चतुर्थ" =>
        {
            return Some(4);
        }
        "पंचम" => return Some(5),
        _ => {}
    }
    let stem = ["व्या", "वा", "वी", "वे"]
        .iter()
        .find_map(|sfx| s.strip_suffix(sfx))
        .unwrap_or(s);
    Some(match stem {
        "पाच" | "पाँच" => 5,
        "सहा" => 6,
        "सात" => 7,
        "आठ" => 8,
        "नऊ" | "नव" => 9,
        "दहा" => 10,
        "अकरा" => 11,
        "बारा" => 12,
        "तेरा" => 13,
        "चौदा" => 14,
        "पंधरा" => 15,
        "सोळा" => 16,
        "सतरा" => 17,
        "अठरा" => 18,
        "एकोणीस" | "एकुणीस" | "एकोणिसा" | "एकुणिसा" => {
            19
        }
        "वीस" | "विस" | "विसा" => 20,
        "एकवीस" | "एकविस" | "एकविसा" => 21,
        "बावीस" | "बाविस" | "बाविसा" => 22,
        "तेवीस" | "तेविस" | "तेविसा" => 23,
        "चोवीस" | "चोविस" | "चोविसा" => 24,
        "पंचवीस" | "पंचविस" | "पंचविसा" => 25,
        "सव्वीस" | "सव्विस" | "सव्विसा" => 26,
        "सत्तावीस" | "सत्ताविस" | "सत्ताविसा" => {
            27
        }
        "अठ्ठावीस" | "अठावीस" | "अठ्ठाविस" | "अठ्ठाविसा" | "अठाविसा" => {
            28
        }
        "एकोणतीस" | "एकुणतीस" | "एकोणतिस" | "एकुणतिस" | "एकोणतिसा" | "एकुणतिसा" => {
            29
        }
        "तीस" | "तिस" | "तिसा" => 30,
        "एकतीस" | "एकतिस" | "एकतिसा" => 31,
        "बत्तीस" => 32,
        "तेहतीस" => 33,
        "चौतीस" => 34,
        "पस्तीस" => 35,
        "छत्तीस" => 36,
        "सदतीस" | "सदतिस" => 37,
        "अडतीस" => 38,
        "एकोणचाळीस" | "एकुणचाळीस" => 39,
        "चाळीस" => 40,
        "एक्केचाळीस" | "एकेचाळीस" => 41,
        "बेचाळीस" => 42,
        "त्रेचाळीस" => 43,
        "चव्वेचाळीस" => 44,
        "पंचेचाळीस" => 45,
        "सेहेचाळीस" | "शेचाळीस" => 46,
        "सत्तेचाळीस" => 47,
        "अठ्ठेचाळीस" => 48,
        "एकोणपन्नास" | "एकुणपन्नास" => 49,
        "पन्नास" => 50,
        "एक्कावन्न" | "एकावन्न" => 51,
        "बावन्न" => 52,
        "त्रेपन्न" => 53,
        "चोपन्न" => 54,
        "पंचावन्न" => 55,
        "छप्पन्न" => 56,
        "सत्तावन्न" => 57,
        "अठ्ठावन्न" => 58,
        "एकोणसाठ" | "एकुणसाठ" => 59,
        "साठ" => 60,
        "सत्तर" => 70,
        "ऐंशी" => 80,
        "नव्वद" => 90,
        "शंभर" => 100,
        _ => return None,
    })
}

fn parse_mr_ord(s: &str) -> Option<i32> {
    if matches!(
        s,
        "शेवटचा"
            | "शेवटची"
            | "शेवटचे"
            | "शेवटच्या"
            | "अखेरचा"
            | "अखेरची"
            | "अखेरचे"
            | "अखेरच्या"
            | "अंतिम"
    ) {
        Some(-1)
    } else {
        mr_number(s).filter(|&n| (1..=5).contains(&n))
    }
}

fn parse_2_or_4_year(s: &str) -> Option<i32> {
    let mut y = crate::number(s)?;
    if s.len() == 2 {
        y += if y >= 70 { 1900 } else { 2000 };
    } else if s.len() != 4 {
        return None;
    }
    Some(y)
}

fn is_pm_meridiem(m: &str) -> bool {
    !matches!(
        m,
        "सकाळी"
            | "सकाळ"
            | "सकाळचा"
            | "सकाळची"
            | "सकाळचे"
            | "सकाळच्या"
            | "पहाटे"
            | "पहाट"
            | "पहाटेचा"
            | "पहाटेची"
            | "पहाटेचे"
            | "पहाटेच्या"
            | "प्रातःकाळी"
            | "प्रातःकाल"
            | "प्रात:काळी"
            | "प्रातः"
            | "पूर्वाह्ण"
            | "पूर्वाह्न"
    )
}

fn build_frac(
    kind: &str,
    hs: Option<&str>,
    hq: Option<&str>,
    hp: Option<&str>,
) -> Option<(i32, i32)> {
    Some(match kind {
        "did" => (1, 30),
        "adich" => (2, 30),
        "sadhe" => (mr_number(hs?)?, 30),
        "sawwa" => {
            let h = match hq {
                Some(v) => mr_number(v)?,
                None => 1,
            };
            (h, 15)
        }
        "pawne" => {
            let h = match hp {
                Some(v) => mr_number(v)?,
                None => 1,
            };
            if !(0..24).contains(&h) {
                return None;
            }
            ((h - 1).rem_euclid(24), 45)
        }
        _ => return None,
    })
}

fn make_month_day(m: i32, d: i32, year: Option<&str>) -> Option<Vec<Component>> {
    let mut comps = vec![Component::Month(m), Component::Day(d)];
    if let Some(ym) = year {
        comps.push(Component::Year(crate::number(ym)?));
    }
    Some(comps)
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
        "mr",
        "(?:[\\s,]+(?:(?:रोजी|मध्ये|मधे|मधील|च्या|चा|ची|चे|तील|ला|वेळी|वेळेस)[\\s,]+)*)",
        vec![
            Pattern::with_builder(
                "mr_ymdDate",
                "(?P<guard0>)(?:(?P<y1>[0-9]{4})-(?P<m1>[0-9]{1,2})-(?P<d1>[0-9]{1,2})|(?P<y2>[0-9]{4})/(?P<m2>[0-9]{1,2})/(?P<d2>[0-9]{1,2})|(?P<y3>[0-9]{4})\\.(?P<m3>[0-9]{1,2})\\.(?P<d3>[0-9]{1,2}))(?P<guard1>)",
                DATE_GUARDS,
                |c, _| {
                    let (ys, ms, ds) = triple_group(c, "y1", "m1", "d1")
                        .or_else(|| triple_group(c, "y2", "m2", "d2"))
                        .or_else(|| triple_group(c, "y3", "m3", "d3"))?;
                    Some(vec![
                        Component::Year(crate::number(ys)?),
                        Component::Month(crate::number(ms)?),
                        Component::Day(crate::number(ds)?),
                    ])
                },
            ),
            Pattern::with_builder(
                "mr_dmyDate",
                "(?P<guard0>)(?:(?P<d1>[0-9]{1,2})-(?P<m1>[0-9]{1,2})-(?P<y1>[0-9]{4}|[0-9]{2})|(?P<d2>[0-9]{1,2})/(?P<m2>[0-9]{1,2})/(?P<y2>[0-9]{4}|[0-9]{2})|(?P<d3>[0-9]{1,2})\\.(?P<m3>[0-9]{1,2})\\.(?P<y3>[0-9]{4}|[0-9]{2}))(?P<guard1>)",
                DATE_GUARDS,
                |c, _| {
                    let (ds, ms, ys) = triple_group(c, "d1", "m1", "y1")
                        .or_else(|| triple_group(c, "d2", "m2", "y2"))
                        .or_else(|| triple_group(c, "d3", "m3", "y3"))?;
                    Some(vec![
                        Component::Year(parse_2_or_4_year(ys)?),
                        Component::Month(crate::number(ms)?),
                        Component::Day(crate::number(ds)?),
                    ])
                },
            ),
            Pattern::with_builder(
                "mr_nthWeekday",
                &format!(
                    "(?P<guard0>)(?P<month>{MONTH_ALT})(?:\\s*(?:महिन्याच्या|महिन्याचा|महिन्याची|महिन्याचे|महिन्यातील|महिन्यात|महिन्यांत|मधील|मध्ये|मधे|तील|च्या|चा|ची|चे|त))\\s+(?P<ord>पहिल्या|पहिला|पहिली|पहिले|प्रथम|1ल्या|1ला|1ली|1ले|1व्या|1वा|1वी|1वे|दुसऱ्या|दुसरा|दुसरी|दुसरे|दुसर्या|द्वितीय|2ऱ्या|2रा|2री|2रे|2व्या|2वा|2वी|2वे|तिसऱ्या|तिसरा|तिसरी|तिसरे|तिसर्या|तृतीय|3ऱ्या|3रा|3री|3रे|3व्या|3वा|3वी|3वे|चौथ्या|चौथा|चौथी|चौथे|चतुर्थ|4थ्या|4था|4थी|4थे|4व्या|4वा|4वी|4वे|पाचव्या|पाचवा|पाचवी|पाचवे|पाँचव्या|पाँचवा|पाँचवी|पाँचवे|पंचम|5व्या|5वा|5वी|5वे|शेवटच्या|शेवटचा|शेवटची|शेवटचे|अखेरच्या|अखेरचा|अखेरची|अखेरचे|अंतिम)\\s+(?P<wd>{WEEKDAY_ALL_ALT})(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let month = lookup_month(c.name("month")?.as_str())?;
                    let ord = parse_mr_ord(c.name("ord")?.as_str())?;
                    let wd = lookup_weekday(c.name("wd")?.as_str())?;
                    Some(vec![Component::Nth(ord, wd, month)])
                },
            ),
            Pattern::with_builder(
                "mr_dayMonth",
                &format!(
                    "(?P<guard0>)(?:(?:दिनांक|तारीख)\\s+|दि[.\u{0970}]\\s*)?(?P<d>[0-9]{{1,2}})(?:\\s*(?:{ORD_DIGIT_SFX}))?(?:\\s+|[-/])(?P<m>{MONTH_ALT})(?:रोजी|ला|च्या|चा|ची|चे|स)?(?P<guard1>)(?:(?:,?\\s+|[-/])(?P<year>[0-9]{{4}})(?P<guard2>))?"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, "[0-9a-zA-Zऀ-ॣॱ-ॿ:]"),
                ],
                |c, _| {
                    let d = crate::number(c.name("d")?.as_str())?;
                    let m = lookup_month(c.name("m")?.as_str())?;
                    make_month_day(m, d, c.name("year").map(|ym| ym.as_str()))
                },
            ),
            Pattern::with_builder(
                "mr_wordDayMonth",
                &format!(
                    "(?P<guard0>)(?P<d>{ORD_DAY_ALT})\\s+(?P<m>{MONTH_ALT})(?:रोजी|ला|च्या|चा|ची|चे|स)?(?P<guard1>)(?:,?\\s+(?P<year>[0-9]{{4}})(?P<guard2>))?"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, WORD_CHAR),
                    ("guard2", false, "[0-9a-zA-Zऀ-ॣॱ-ॿ:]"),
                ],
                |c, _| {
                    let d = mr_number(c.name("d")?.as_str())?;
                    let m = lookup_month(c.name("m")?.as_str())?;
                    make_month_day(m, d, c.name("year").map(|ym| ym.as_str()))
                },
            ),
            Pattern::with_builder(
                "mr_monthDay",
                &format!(
                    "(?P<guard0>)(?P<m>{MONTH_ALT})(?:\\s*(?:महिन्याच्या|महिन्याची|महिन्याचा|महिन्याचे|च्या|ची|चा|चे))?\\s+(?P<d>[0-9]{{1,2}})(?:\\s*(?:{ORD_DIGIT_SFX}|तारखेला|तारखेस|तारीख))?(?P<guard1>)(?:,?\\s+(?P<year>[0-9]{{4}})(?P<guard2>))?"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    (
                        "guard1",
                        false,
                        "[.:0-9/\\-a-zA-Zऀ-ॣॱ-ॿ%]|\\s*(?:वाजता|वाजून|वाजायला|वाजण्यास|वाजले|वा[.\u{0970}]|मिनिट|मि[.\u{0970}]|सेकंद|तास|दिवस|आठवड|सप्ताह|महिन|मास|वर्ष|साल|टक्के|रुपये|[aA][mM]|[pP][mM]|[aA]\\.[mM]\\.|[pP]\\.[mM]\\.|ए\\.?एम\\.?|पी\\.?एम\\.?)",
                    ),
                    ("guard2", false, "[0-9a-zA-Zऀ-ॣॱ-ॿ:]"),
                ],
                |c, _| {
                    let m = lookup_month(c.name("m")?.as_str())?;
                    let d = crate::number(c.name("d")?.as_str())?;
                    make_month_day(m, d, c.name("year").map(|ym| ym.as_str()))
                },
            ),
            Pattern::with_builder(
                "mr_monthYear",
                &format!(
                    "(?P<guard0>)(?P<m>{MONTH_ALT})(?:\\s*(?:महिन्यात|महिन्यांत|महिना|मध्ये|मधे|त))?(?:,?\\s+|\\s+(?:मध्ये|मधे|चा|ची|चे|च्या)\\s+)(?P<year>[0-9]{{4}})(?P<guard1>)"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    ("guard1", false, "[0-9a-zA-Zऀ-ॣॱ-ॿ:]"),
                ],
                |c, _| {
                    Some(vec![
                        Component::Month(lookup_month(c.name("m")?.as_str())?),
                        Component::Year(crate::number(c.name("year")?.as_str())?),
                    ])
                },
            ),
            Pattern::with_builder(
                "mr_namedYear",
                "(?P<guard0>)(?:(?:साल|वर्ष|सन्|सन)\\s+(?P<y1>[0-9]{4})|(?P<y2>[0-9]{4})\\s*(?:साली|साल|वर्षी))(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    let ys = c.name("y1").or_else(|| c.name("y2"))?.as_str();
                    Some(vec![Component::Year(crate::number(ys)?)])
                },
            ),
            Pattern::with_builder(
                "mr_relativeDayPhrase",
                &format!(
                    "(?P<guard0>)(?:(?P<f2>उद्यानंतरचा\\s+दिवस)|(?P<p2>कालच्या\\s+आधीचा\\s+दिवस|कालपूर्वीचा\\s+दिवस)|(?:(?P<future>{NEXT_MOD})|(?P<past>{PREV_MOD}))\\s+(?P<day>तेरवाच्या|तेरवाचा|तेरवाची|तेरवाचे|तेरवा|परवाच्या|परवाचा|परवाची|परवाचे|परवाच|परवा|उद्याच्या|उद्याचा|उद्याची|उद्याचे|उद्याच|उद्या|कालच्या|कालचा|कालची|कालचे|कालच|काल))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    if c.name("f2").is_some() {
                        return Some(vec![Component::RelativeDay(2)]);
                    }
                    if c.name("p2").is_some() {
                        return Some(vec![Component::RelativeDay(-2)]);
                    }
                    let day = c.name("day")?.as_str();
                    let base = if day.starts_with("तेरवा") {
                        3
                    } else if day.starts_with("परवा") {
                        2
                    } else {
                        1
                    };
                    let offset = if c.name("past").is_some() {
                        -base
                    } else {
                        base
                    };
                    Some(vec![Component::RelativeDay(offset)])
                },
            ),
            Pattern::new(
                "mr_relativeDay",
                "(?P<guard0>)(परवाच्या|परवाचा|परवाची|परवाचे|परवाच|परवा|तेरवाच्या|तेरवाचा|तेरवाची|तेरवाचे|तेरवा|उद्याच्या|उद्याचा|उद्याची|उद्याचे|उद्याच|उद्या|कालच्या|कालचा|कालची|कालचे|कालच|काल|आजच्या|आजचा|आजची|आजचे|आजच|आज)(?P<guard1>)",
                WORD_GUARDS,
                RELATIVE_DAYS,
            ),
            Pattern::with_builder(
                "mr_within",
                &format!(
                    "(?P<guard0>)(?:(?:{NEXT_MOD})\\s+(?P<n1>[0-9]+|{CARD_NUM_ALT})\\s*(?P<u1>दिवसां?च्या\\s+(?:आत|आंत)|दिवसांत|दिवसात|दिवसां?मध्ये|आठवड्यां?च्या\\s+(?:आत|आंत)|आठवड्यांत|आठवड्यात|आठवड्यां?मध्ये|सप्ताहांत|सप्ताहात)|(?P<n2>[0-9]+|{CARD_NUM_ALT})\\s*(?P<u2>दिवसां?च्या\\s+(?:आत|आंत|मर्यादेत)|दिवसांत\\s+आत|आठवड्यां?च्या\\s+(?:आत|आंत|मर्यादेत)|आठवड्यांत\\s+आत|सप्ताहां?च्या\\s+(?:आत|आंत)))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let (ns, us) = if let (Some(n), Some(u)) = (c.name("n1"), c.name("u1")) {
                        (n.as_str(), u.as_str())
                    } else {
                        (c.name("n2")?.as_str(), c.name("u2")?.as_str())
                    };
                    let n = mr_number(ns)?;
                    let days = if us.starts_with("दिवस") {
                        n
                    } else {
                        n.checked_mul(7)?
                    };
                    Some(vec![Component::Within(days)])
                },
            ),
            Pattern::with_builder(
                "mr_relativeOffset",
                &format!(
                    "(?P<guard0>)(?P<n>[0-9]+|{CARD_NUM_ALT})\\s*(?:(?P<ua>दिवसांनी|दिवसांनि|दिवसानी|दिवसाने|दिवसांत|दिवसात|दिवसांनंतर|दिवसानंतर|दिवसांनतर|आठवड्यांनी|आठवड्यानि|आठवड्याने|आठवड्यांत|आठवड्यात|आठवड्यांनंतर|आठवड्यानंतर|सप्ताहांनी|सप्ताहाने|सप्ताहांत|सप्ताहात|सप्ताहानंतर|महिन्यांनी|महिन्यानि|महिन्याने|महिन्यांत|महिन्यात|महिन्यांनंतर|महिन्यानंतर|मासांनी|मासात|वर्षांनी|वर्षानि|वर्षाने|वर्षांत|वर्षात|वर्षांनंतर|वर्षानंतर|सालांनी|सालाने|सालांत|सालात)|(?P<up>दिवसांपूर्वी|दिवसापूर्वी|दिवसांआधी|दिवसाआधी|दिवसांअगोदर|दिवसाअगोदर|दिवसांमागे|दिवसामागे|आठवड्यांपूर्वी|आठवड्यापूर्वी|आठवड्यांआधी|आठवड्याआधी|आठवड्यांअगोदर|आठवड्याअगोदर|सप्ताहांपूर्वी|सप्ताहापूर्वी|महिन्यांपूर्वी|महिन्यापूर्वी|महिन्यांआधी|महिन्याआधी|महिन्यांअगोदर|महिन्याअगोदर|वर्षांपूर्वी|वर्षापूर्वी|वर्षांआधी|वर्षाआधी|वर्षांअगोदर|वर्षाअगोदर|सालांपूर्वी|सालापूर्वी)|(?P<ub>दिवसांच्या|दिवसां|दिवसा|दिवस|आठवड्यांच्या|आठवड्यां|आठवड्या|आठवडा|आठवडे|सप्ताहाच्या|सप्ताहां|सप्ताहा|सप्ताह|महिन्यांच्या|महिन्यां|महिन्या|महिना|महिने|मास|वर्षांच्या|वर्षां|वर्षा|वर्ष|वर्षे|सालां|साला|साल)\\s+(?:च्या\\s+)?(?P<dir>नंतर|पुढे|पूर्वी|आधी|अगोदर|मागे))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let n = mr_number(c.name("n")?.as_str())?;
                    let (unit, neg) = if let Some(u) = c.name("ua") {
                        (u.as_str(), false)
                    } else if let Some(u) = c.name("up") {
                        (u.as_str(), true)
                    } else {
                        let d = c.name("dir")?.as_str();
                        (
                            c.name("ub")?.as_str(),
                            matches!(d, "पूर्वी" | "आधी" | "अगोदर" | "मागे"),
                        )
                    };
                    let val = if neg { n.checked_neg()? } else { n };
                    let comp = if unit.starts_with("दिवस") {
                        Component::RelativeDay(val)
                    } else if unit.starts_with("महिन") || unit.starts_with("मास") {
                        Component::MonthOffset(val)
                    } else if unit.starts_with("वर्ष") || unit.starts_with("साल") {
                        Component::YearOffset(val)
                    } else {
                        Component::Week(val, false)
                    };
                    Some(vec![comp])
                },
            ),
            Pattern::with_builder(
                "mr_doubleAnchor",
                "(?P<guard0>)(?:(?P<next>पुढच्याच्या\\s+पुढच्या|त्याच्या\\s+पुढच्या|त्यापुढच्या|त्यापुढील)|(?P<prev>मागच्याच्या\\s+मागच्या|गेल्याच्या\\s+गेल्या|त्याच्या\\s+मागच्या|त्यामागच्या|त्यामागील))\\s+(?:(?P<w>आठवड्यात|आठवड्यांत|आठवडा|आठवड्याचा|आठवड्याची|आठवड्याचे|आठवड्याच्या|आठवड्यातील|आठवड्याला|सप्ताहात|सप्ताह)|(?P<m>महिन्यात|महिन्यांत|महिना|महिन्याचा|महिन्याची|महिन्याचे|महिन्याच्या|महिन्यातील|महिन्याला|मासात|मास)|(?P<y>वर्षी|वर्ष|वर्षात|वर्षांत|वर्षाचा|वर्षाची|वर्षाचे|वर्षाच्या|वर्षातील|साली|साल))(?P<guard1>)",
                WORD_GUARDS,
                |c, _| {
                    let off = if c.name("prev").is_some() { -2 } else { 2 };
                    let comp = if c.name("w").is_some() {
                        Component::Week(off, true)
                    } else if c.name("m").is_some() {
                        Component::MonthOffset(off)
                    } else {
                        Component::YearOffset(off)
                    };
                    Some(vec![comp])
                },
            ),
            Pattern::with_builder(
                "mr_weekend",
                &format!(
                    "(?P<guard0>)(?:(?P<past>{PREV_MOD})\\s+|(?:{NEXT_MOD}|{THIS_MOD})\\s+)?(?:आठवड्याच्या\\s+शेवटी|आठवड्याचा\\s+शेवट|सप्ताहांती|सप्ताहांत|सप्ताहान्त|वीकेंडला|विकेंडला|वीकेंड|विकेंड)(?P<guard1>)"
                ),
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
                "mr_anchor",
                &format!(
                    "(?P<guard0>)(?:(?P<this_y>यंदाच्या|यंदाचा|यंदाची|यंदाचे|यंदा)|(?P<prev_y>गतवर्षी|गतसाली)|(?:(?P<next>{NEXT_MOD})|(?P<prev>{PREV_MOD})|(?P<this>{THIS_MOD}))\\s+(?:(?P<w>आठवड्यात|आठवड्यांत|आठवडा|आठवड्याचा|आठवड्याची|आठवड्याचे|आठवड्याच्या|आठवड्यातील|आठवड्याला|सप्ताहात|सप्ताह|सप्ताहाचा|सप्ताहाची|सप्ताहाचे|सप्ताहाच्या)|(?P<m>महिन्यात|महिन्यांत|महिना|महिन्याचा|महिन्याची|महिन्याचे|महिन्याच्या|महिन्यातील|महिन्याला|मासात|मास)|(?P<y>वर्षीच्या|वर्षीचा|वर्षीची|वर्षीचे|वर्षी|वर्ष|वर्षात|वर्षांत|वर्षाचा|वर्षाची|वर्षाचे|वर्षाच्या|वर्षातील|साली|साल)))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    if c.name("this_y").is_some() {
                        return Some(vec![Component::YearOffset(0)]);
                    }
                    if c.name("prev_y").is_some() {
                        return Some(vec![Component::YearOffset(-1)]);
                    }
                    let off = if c.name("next").is_some() {
                        1
                    } else if c.name("prev").is_some() {
                        -1
                    } else {
                        0
                    };
                    let comp = if c.name("w").is_some() {
                        Component::Week(off, true)
                    } else if c.name("m").is_some() {
                        Component::MonthOffset(off)
                    } else {
                        Component::YearOffset(off)
                    };
                    Some(vec![comp])
                },
            ),
            Pattern::with_builder(
                "mr_nextLastWeekday",
                &format!(
                    "(?P<guard0>)(?:(?P<next>{NEXT_MOD})|(?P<prev>{PREV_MOD})|(?P<this>{THIS_MOD}))\\s+(?P<wd>{WEEKDAY_ALL_ALT})(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let wd = lookup_weekday(c.name("wd")?.as_str())?;
                    if c.name("next").is_some() {
                        Some(vec![Component::Week(1, false), Component::Weekday(wd)])
                    } else if c.name("prev").is_some() {
                        Some(vec![Component::Week(-1, false), Component::Weekday(wd)])
                    } else {
                        Some(vec![Component::Weekday(wd)])
                    }
                },
            ),
            Pattern::with_builder(
                "mr_weekdayInflected",
                &format!(
                    "(?P<guard0>)(?P<wd>(?:{WEEKDAY_FULL_ALT})(?:च्या|चा|ची|चे|ला))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    Some(vec![Component::Weekday(lookup_weekday(
                        c.name("wd")?.as_str(),
                    )?)])
                },
            ),
            Pattern::new(
                "mr_weekday",
                &format!("(?P<guard0>)({WEEKDAY_STATIC_ALT})(?P<guard1>)"),
                WORD_GUARDS,
                WEEKDAYS,
            ),
            Pattern::with_builder(
                "mr_monthInflected",
                &format!(
                    "(?P<guard0>)(?:(?P<m1>{MONTH_NON_MAY_ALT})(?:मध्ये|मधे|तील|रोजी|ला|च्या|चा|ची|चे|त)|(?P<m2>{MONTH_ALT})(?:\\s+(?:महिन्यात|महिन्यांत|महिना|महिन्याचा|महिन्याची|महिन्याचे|महिन्याच्या|महिन्यातील)|(?:मध्ये|मधे|तील|च्या|चा|ची|चे)))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let ms = c.name("m1").or_else(|| c.name("m2"))?.as_str();
                    Some(vec![Component::Month(lookup_month(ms)?)])
                },
            ),
            Pattern::new(
                "mr_month",
                &format!("(?P<guard0>)({MONTH_ALT})(?P<guard1>)"),
                WORD_GUARDS,
                MONTHS,
            ),
            Pattern::with_builder(
                "mr_day",
                &format!(
                    "(?P<guard0>)(?:(?P<d1>[0-9]{{1,2}})(?:\\s*(?:{ORD_DIGIT_SFX}))?\\s*(?:तारखेला|तारखेस|तारीखेला|तारीख)|(?P<d2>{ORD_DAY_ALT})\\s*(?:तारखेला|तारखेस|तारीखेला|तारीख)|(?:(?:तारीख|दिनांक)\\s+|दि[.\u{0970}]\\s*)(?P<d3>[0-9]{{1,2}}))(?P<guard1>)"
                ),
                &[
                    ("guard0", true, WORD_CHAR),
                    (
                        "guard1",
                        false,
                        "[.:0-9/\\-a-zA-Zऀ-ॣॱ-ॿ%]|\\s*(?:वाजता|वाजून|वाजायला|वाजण्यास|वाजले|वा[.\u{0970}]|मिनिट|मि[.\u{0970}]|सेकंद|तास|दिवस|आठवड|सप्ताह|महिन|मास|वर्ष|साल)",
                    ),
                ],
                |c, _| {
                    let raw = c
                        .name("d1")
                        .or_else(|| c.name("d2"))
                        .or_else(|| c.name("d3"))?
                        .as_str();
                    Some(vec![Component::Day(mr_number(raw)?)])
                },
            ),
            Pattern::with_builder(
                "mr_midnightTime",
                &format!(
                    "(?P<guard0>)(?:(?:रात्री(?:च्या|चा|ची|चे)?|मध्यरात्री)\\s*(?:(?P<sadhe>साडे\\s*(?:12|बारा))|(?P<sawwa>सव्वा\\s*(?:12|बारा))|(?P<pawne>पावणे\\s*(?:1|एक))|(?:12|बारा)(?::(?P<m>[0-9]{{2}}))?)\\s*(?:{BAJTA_SFX}|ला)|मध्यरात्री\\s+(?P<mh>[1-5]|एक|दोन|तीन|चार|पाच|पाँच)(?::(?P<mm>[0-9]{{2}}))?\\s*(?:{BAJTA_SFX}|ला))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    if c.name("sadhe").is_some() {
                        Some(vec![Component::Time(0, Some(30), Some(false))])
                    } else if c.name("sawwa").is_some() {
                        Some(vec![Component::Time(0, Some(15), Some(false))])
                    } else if c.name("pawne").is_some() {
                        Some(vec![Component::Time(0, Some(45), Some(false))])
                    } else if let Some(mh) = c.name("mh") {
                        let h = mr_number(mh.as_str())?;
                        let m = match c.name("mm") {
                            Some(mm) => Some(crate::number(mm.as_str())?),
                            None => None,
                        };
                        Some(vec![Component::Time(h, m, Some(false))])
                    } else {
                        let m = match c.name("m") {
                            Some(mm) => crate::number(mm.as_str())?,
                            None => 0,
                        };
                        Some(vec![Component::Time(0, Some(m), Some(false))])
                    }
                },
            ),
            Pattern::with_builder(
                "mr_noonMidnight",
                &format!(
                    "(?P<guard0>)(?:(?P<midnight>(?:मध्यरात्री|मध्यरात्र|अर्धरात्री|अर्धरात्र)\\s*(?:12(?::00)?\\s*(?:{BAJTA_SFX}))?)|(?P<noon>(?:ठीक\\s+)?दुपार(?:च्या|चा|ची|चे|ी)?\\s*(?:12|बारा)(?::00)?\\s*(?:{BAJTA_SFX}|ला)|(?:ठीक\\s+)?(?:मध्यान्ह|माध्यान्ह)))(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    if c.name("midnight").is_some() {
                        Some(vec![Component::Time(0, Some(0), None)])
                    } else {
                        Some(vec![Component::Time(12, Some(0), Some(true))])
                    }
                },
            ),
            Pattern::with_builder(
                "mr_meridiemFracTime",
                &format!(
                    "(?P<guard0>)(?P<mer>{MERIDIEM_WORD_ALT})\\s+(?:(?P<did>दीड|दिड)|(?P<adich>अडीच|अडिच)|(?P<sadhe>साडे\\s*(?P<hs>{HOUR_ALT}|[0-9]{{1,2}}))|(?P<sawwa>सव्?वा\\s*(?P<hq>{HOUR_ALT}|[0-9]{{1,2}})?)|(?P<pawne>(?:पावणे|पाऊणे)\\s*(?P<hp>{HOUR_ALT}|[0-9]{{1,2}})?))(?:\\s*(?:{BAJTA_SFX}|ला))?(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let mer = c.name("mer")?.as_str();
                    if mer.starts_with('ए') || mer.contains("एम") {
                        return None;
                    }
                    let (kind, hs, hq, hp) = if c.name("did").is_some() {
                        ("did", None, None, None)
                    } else if c.name("adich").is_some() {
                        ("adich", None, None, None)
                    } else if c.name("sadhe").is_some() {
                        ("sadhe", Some(c.name("hs")?.as_str()), None, None)
                    } else if c.name("sawwa").is_some() {
                        ("sawwa", None, c.name("hq").map(|m| m.as_str()), None)
                    } else {
                        ("pawne", None, None, c.name("hp").map(|m| m.as_str()))
                    };
                    let (mut h, m) = build_frac(kind, hs, hq, hp)?;
                    let mut pm = is_pm_meridiem(mer);
                    if mer.starts_with("रात्र") && (h == 12 || (kind == "pawne" && h == 0))
                    {
                        h = 0;
                        pm = false;
                    }
                    Some(vec![Component::Time(h, Some(m), Some(pm))])
                },
            ),
            Pattern::with_builder(
                "mr_fracTime",
                &format!(
                    "(?P<guard0>)(?:(?P<did>दीड|दिड)|(?P<adich>अडीच|अडिच)|(?P<sadhe>साडे\\s*(?P<hs>{HOUR_ALT}|[0-9]{{1,2}}))|(?P<sawwa>सव्?वा\\s*(?P<hq>{HOUR_ALT}|[0-9]{{1,2}})?)|(?P<pawne>(?:पावणे|पाऊणे)\\s*(?P<hp>{HOUR_ALT}|[0-9]{{1,2}})?))\\s*(?:{BAJTA_SFX}|वाजून|ला)(?P<guard1>)"
                ),
                TIME_WORD_GUARDS,
                |c, _| {
                    let (kind, hs, hq, hp) = if c.name("did").is_some() {
                        ("did", None, None, None)
                    } else if c.name("adich").is_some() {
                        ("adich", None, None, None)
                    } else if c.name("sadhe").is_some() {
                        ("sadhe", Some(c.name("hs")?.as_str()), None, None)
                    } else if c.name("sawwa").is_some() {
                        ("sawwa", None, c.name("hq").map(|m| m.as_str()), None)
                    } else {
                        ("pawne", None, None, c.name("hp").map(|m| m.as_str()))
                    };
                    let (h, m) = build_frac(kind, hs, hq, hp)?;
                    Some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::with_builder(
                "mr_toHourTime",
                &format!(
                    "(?P<guard0>)(?:(?P<h1>[0-9]{{1,2}}|{HOUR_ALT})\\s*(?:वाजायला|वाजण्यास)\\s+(?P<m1>[0-9]{{1,2}}|{MIN_ALT})\\s*(?:मिनिटांनी|मिनिटांत|मिनिटात|मिनिटे|मिनिट|मि[.\u{0970}])(?:\\s+(?:बाकी|कमी))?|(?P<h2>[0-9]{{1,2}}|{HOUR_ALT})\\s*ला\\s+(?P<m2>[0-9]{{1,2}}|{MIN_ALT})\\s*(?:मिनिटे|मिनिट|मि[.\u{0970}])\\s+(?:बाकी|कमी))(?P<guard1>)"
                ),
                TIME_WORD_GUARDS,
                |c, _| {
                    let (hs, ms) = if let Some(h1) = c.name("h1") {
                        (h1.as_str(), c.name("m1")?.as_str())
                    } else {
                        (c.name("h2")?.as_str(), c.name("m2")?.as_str())
                    };
                    let h = mr_number(hs)?;
                    let m = mr_number(ms)?;
                    if !(0..24).contains(&h) || !(1..60).contains(&m) {
                        return None;
                    }
                    let total = (h * 60 - m).rem_euclid(24 * 60);
                    Some(vec![Component::Time(total / 60, Some(total % 60), None)])
                },
            ),
            Pattern::with_builder(
                "mr_bajunTime",
                &format!(
                    "(?P<guard0>)(?P<h>[0-9]{{1,2}}|{HOUR_ALT})\\s*(?:वाजून|वाजता|वा[.\u{0970}])\\s*(?P<m>[0-9]{{1,2}}|{MIN_ALT})\\s*(?:मिनिटांनी|मिनिटांवर|मिनिटांत|मिनिटात|मिनिटे|मिनिट|मि[.\u{0970}])(?P<guard1>)"
                ),
                TIME_WORD_GUARDS,
                |c, _| {
                    let h = mr_number(c.name("h")?.as_str())?;
                    let m = mr_number(c.name("m")?.as_str())?;
                    Some(vec![Component::Time(h, Some(m), None)])
                },
            ),
            Pattern::with_builder(
                "mr_timeAmPm",
                "(?P<guard0>)(?P<h>[0-9]{1,2})(?:[:.](?P<m>[0-9]{2})(?::(?P<s>[0-9]{2}))?)?\\s*(?:(?P<am>[aA]\\s*\\.\\s*[mM]\\.?|[aA][mM]|ए\\.\\s*एम\\.?|एएम)|(?P<pm>[pP]\\s*\\.\\s*[mM]\\.?|[pP][mM]|पी\\.\\s*एम\\.?|पीएम))(?P<guard1>)",
                TIME_WORD_GUARDS,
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
                    Some(vec![Component::Time(h, m, Some(c.name("pm").is_some()))])
                },
            ),
            Pattern::with_builder(
                "mr_colonBaje",
                &format!(
                    "(?P<guard0>)(?P<h>[0-9]{{1,2}})[:.](?P<m>[0-9]{{2}})(?::(?P<s>[0-9]{{2}}))?\\s*(?:{BAJTA_SFX}|ला)(?P<guard1>)"
                ),
                TIME_WORD_GUARDS,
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
                "mr_hmsTime",
                "(?P<guard0>)(?P<h>[0-9]{1,2}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})(?P<guard1>)",
                &[
                    ("guard0", true, TIME_START),
                    ("guard1", false, "[0-9a-zA-Zऀ-ॣॱ-ॿ:]"),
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
                "mr_meridiemHourLa",
                &format!(
                    "(?P<guard0>)(?P<mer>सकाळी|पहाटे|दुपारी|संध्याकाळी|सायंकाळी|रात्री)\\s+(?P<h>1[0-2]|0?[1-9]|{HOUR_1_12})\\s*ला(?P<guard1>)"
                ),
                WORD_GUARDS,
                |c, _| {
                    let mer = c.name("mer")?.as_str();
                    let h = mr_number(c.name("h")?.as_str())?;
                    if !(1..=12).contains(&h) {
                        return None;
                    }
                    Some(vec![Component::Time(h, None, Some(is_pm_meridiem(mer)))])
                },
            ),
            Pattern::with_builder(
                "mr_wordBaje",
                &format!("(?P<guard0>)(?P<h>{HOUR_ALT})\\s*(?:{BAJTA_SFX})(?P<guard1>)"),
                WORD_GUARDS,
                |c, _| {
                    Some(vec![Component::Time(
                        mr_number(c.name("h")?.as_str())?,
                        None,
                        None,
                    )])
                },
            ),
            Pattern::with_builder(
                "mr_baje",
                &format!("(?P<guard0>)(?P<h>[0-9]{{1,2}})\\s*(?:{BAJTA_SFX})(?P<guard1>)"),
                TIME_WORD_GUARDS,
                |c, _| {
                    Some(vec![Component::Time(
                        crate::number(c.name("h")?.as_str())?,
                        None,
                        None,
                    )])
                },
            ),
            Pattern::new("mr_colonTime", "([0-9]{1,2}):([0-9]{2})", &[], &[]),
            Pattern::new(
                "mr_fixedTime",
                "(?P<guard0>)(मध्यरात्री|मध्यरात्र|अर्धरात्री|अर्धरात्र|मध्यान्ह|माध्यान्ह)(?P<guard1>)",
                WORD_GUARDS,
                FIXED_TIMES,
            ),
            Pattern::with_builder(
                "mr_meridiemPhrase",
                "(?P<guard0>)(?:(?P<am>भल्या\\s+पहाटे)|(?P<pm>भर\\s+दुपारी|तिन्ही\\s*सांजा))(?P<guard1>)",
                WORD_GUARDS,
                |c, _| Some(vec![Component::Meridiem(c.name("pm").is_some())]),
            ),
            Pattern::new(
                "mr_meridiem",
                &format!("(?P<guard0>)({MERIDIEM_WORD_ALT})(?P<guard1>)"),
                WORD_GUARDS,
                MERIDIEMS,
            ),
        ],
    )
}
