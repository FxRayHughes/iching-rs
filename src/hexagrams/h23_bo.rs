//! ䷖ 23 剝 · Bo — Splitting Apart
//! 山上地下 · https://zh.wikisource.org/wiki/周易/剝
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 23,
    symbol: '䷖',
    name: Text::new("剝", "Splitting Apart"),
    pinyin: "Bo",
    bits: 0b100_000,
    // 卦辭 / Judgment
    judgment: Text::new("剝：不利。有攸往。", "It is unwise to set out."),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：剝牀以足，蔑貞凶。",
            "The bed is stripped at the feet. Its firm support gives way. Misfortune.",
        ),
        Text::new(
            "六二：剝牀以辨，蔑貞凶。",
            "The bed is stripped at the frame. Its firm support gives way. Misfortune.",
        ),
        Text::new("六三：剝之，无咎。", "Strip it away. No blame."),
        Text::new(
            "六四：剝牀以膚，凶。",
            "The stripping of the bed reaches the skin. Misfortune.",
        ),
        Text::new(
            "六五：貫魚，以宮人寵，无不利。",
            "Like fish on a string, the palace women receive favor in turn. All goes well.",
        ),
        Text::new(
            "上九：碩果不食，君子德車，小人剝廬。",
            "One great fruit remains uneaten. The noble person gains a carriage; the petty one strips the roof off his hut.",
        ),
    ],
    all_moving: None,
};
