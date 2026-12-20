//! ䷔ 21 噬嗑 · ShiHe — Biting Through
//! 火上雷下 · https://zh.wikisource.org/wiki/周易/噬嗑
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 21,
    symbol: '䷔',
    name: Text::new("噬嗑", "Biting Through"),
    pinyin: "ShiHe",
    bits: 0b101_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "噬嗑：亨。利用獄。",
        "Success. A good time to hear legal cases.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：屨校滅趾，无咎。",
            "The foot stocks cover the toes. No blame.",
        ),
        Text::new(
            "六二：噬膚滅鼻，无咎。",
            "Bite so deep into tender meat that the nose disappears. No blame.",
        ),
        Text::new(
            "六三：噬昔肉，遇毒；小吝，无咎。",
            "Bite into cured meat and find poison. A little shame, no blame.",
        ),
        Text::new(
            "九四：噬乾胏，得金矢，利艱貞，吉。",
            "Bite into dried meat on the bone and find a metal arrowhead. Hold firm through hardship. Good fortune.",
        ),
        Text::new(
            "六五：噬乾肉，得黃金，貞厲，无咎。",
            "Bite into dried meat and find yellow gold. Steadfastness carries danger, but no blame.",
        ),
        Text::new(
            "上九：何校滅耳，凶。",
            "The wooden collar covers the ears. Misfortune.",
        ),
    ],
    all_moving: None,
};
