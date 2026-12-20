//! ䷱ 50 鼎 · Ding — The Cauldron
//! 火上風下 · https://zh.wikisource.org/wiki/周易/鼎
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 50,
    symbol: '䷱',
    name: Text::new("鼎", "The Cauldron"),
    pinyin: "Ding",
    bits: 0b101_110,
    // 卦辭 / Judgment
    judgment: Text::new("鼎：元吉，亨。", "Supreme good fortune. Success."),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：鼎顛趾，利出否，得妾以其子，无咎。",
            "Tip the cauldron feet up to clear out the dregs. Take a concubine for the sake of her son. No blame.",
        ),
        Text::new(
            "九二：鼎有實，我仇有疾，不我能即，吉。",
            "The cauldron is full. My rival is ill and cannot approach me. Good fortune.",
        ),
        Text::new(
            "九三：鼎耳革，其行塞，雉膏不食，方雨虧悔，終吉。",
            "The cauldron's ears have changed; it cannot be moved. Rich pheasant goes uneaten. Rain eases regret. Good fortune in the end.",
        ),
        Text::new(
            "九四：鼎折足，覆公餗，其刑渥，凶。",
            "A leg breaks; the lord's stew spills. A heavy penalty follows. Misfortune.",
        ),
        Text::new(
            "六五：鼎黃耳金鉉，利貞。",
            "Yellow ears and a golden carrying bar on the cauldron. Steadfastness helps.",
        ),
        Text::new(
            "上九：鼎玉鉉，大吉，无不利。",
            "A jade bar carries the cauldron. Great good fortune. All is favorable.",
        ),
    ],
    all_moving: None,
};
