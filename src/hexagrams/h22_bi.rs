//! ䷕ 22 賁 · Bi — Grace
//! 山上火下 · https://zh.wikisource.org/wiki/周易/賁
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 22,
    symbol: '䷕',
    name: Text::new("賁", "Grace"),
    pinyin: "Bi",
    bits: 0b100_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "賁：亨。小利有攸往。",
        "Success. A small advantage in setting out.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：賁其趾，舍車而徒。",
            "Adorn your feet, leave the carriage and walk.",
        ),
        Text::new("六二：賁其須。", "Trim the beard."),
        Text::new(
            "九三：賁如濡如，永貞吉。",
            "Adorned and gleaming as if wet. Lasting steadfastness brings good fortune.",
        ),
        Text::new(
            "六四：賁如皤如，白馬翰如，匪寇婚媾。",
            "Finery or plain white? A white horse flies toward you. A suitor, not a raider.",
        ),
        Text::new(
            "六五：賁於丘園，束帛戔戔，吝，終吉。",
            "Finery in a hillside garden, a scant bundle of silk. Embarrassment, then good fortune.",
        ),
        Text::new("上九：白賁，无咎。", "Plain white adornment. No blame."),
    ],
    all_moving: None,
};
