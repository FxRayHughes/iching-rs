//! ䷝ 30 離 · Li — Clinging Fire
//! 火上火下 · https://zh.wikisource.org/wiki/周易/離
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 30,
    symbol: '䷝',
    name: Text::new("離", "Clinging Fire"),
    pinyin: "Li",
    bits: 0b101_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "離：利貞。亨。畜牝牛，吉。",
        "Steadfastness pays. Success. Raising a cow brings good fortune.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：履錯然，敬之无咎。",
            "Footsteps cross in confusion. Tread carefully and there is no blame.",
        ),
        Text::new("六二：黃離，元吉。", "A yellow glow. Great good fortune."),
        Text::new(
            "九三：日昃之離，不鼓缶而歌，則大耋之差，凶。",
            "In the glow of the setting sun, beat a clay pot and sing, or lament old age. Lament brings misfortune.",
        ),
        Text::new(
            "九四：突如其來如，焚如，死如，棄如。",
            "It comes in a rush, burns up, dies and is cast aside.",
        ),
        Text::new(
            "六五：出涕沱若，戚嗟若，吉。",
            "Tears stream down amid sighs of grief. Good fortune.",
        ),
        Text::new(
            "上九：王用出征，有嘉折首，獲匪其醜，无咎。",
            "The king goes to war. Credit for striking down the ringleaders and taking captives, not the whole band. No blame.",
        ),
    ],
    all_moving: None,
};
