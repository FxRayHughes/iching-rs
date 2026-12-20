//! ䷺ 59 渙 · Huan — Dispersion
//! 風上水下 · https://zh.wikisource.org/wiki/周易/渙
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 59,
    symbol: '䷺',
    name: Text::new("渙", "Dispersion"),
    pinyin: "Huan",
    bits: 0b110_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "渙：亨，王假有廟，利涉大川，利貞。",
        "Success. The king approaches the ancestral temple. Crossing the great river and staying steadfast are favorable.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：用拯馬壯，吉，悔亡。",
            "Strong horses come to the rescue. Good fortune; regret fades.",
        ),
        Text::new(
            "九二：渙奔其机，悔亡。",
            "Amid the scattering, run to your support. Regret fades.",
        ),
        Text::new(
            "六三：渙其躬，无悔。",
            "Let concern for yourself dissolve. No regret.",
        ),
        Text::new(
            "六四：渙其群，元吉。渙有丘，匪夷所思。",
            "Disband the faction. Supreme good fortune. What scatters gathers into a hill, beyond ordinary imagining.",
        ),
        Text::new(
            "九五：渙汗其大號，渙王居，无咎。",
            "The great proclamation spreads like sweat. The king distributes his stores. No blame.",
        ),
        Text::new(
            "上九：渙其血，去逖出，无咎。",
            "Dispel bloodshed. Leave and go far away. No blame.",
        ),
    ],
    all_moving: None,
};
