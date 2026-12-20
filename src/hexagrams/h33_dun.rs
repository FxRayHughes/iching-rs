//! ䷠ 33 遯 · Dun — Retreat
//! 天上山下 · https://zh.wikisource.org/wiki/周易/遯
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 33,
    symbol: '䷠',
    name: Text::new("遯", "Retreat"),
    pinyin: "Dun",
    bits: 0b111_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "遯：亨。小利貞。",
        "Retreat succeeds. Steadiness brings a small advantage.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：遯尾，厲，勿用有攸往。",
            "At the tail of the retreat, danger. Go no farther.",
        ),
        Text::new(
            "六二：執之用黃牛之革，莫之勝說。",
            "Bind it with yellow oxhide; no one can loosen it.",
        ),
        Text::new(
            "九三：係遯，有疾厲，畜臣妾吉。",
            "Ties hinder retreat. Illness threatens, but keeping household servants brings luck.",
        ),
        Text::new(
            "九四：好遯君子吉，小人否。",
            "The noble can leave what they love and fare well; the petty cannot.",
        ),
        Text::new(
            "九五：嘉遯，貞吉。",
            "A graceful retreat. Steadfastness brings good fortune.",
        ),
        Text::new("上九：肥遯，无不利。", "Retreat at ease; all goes well."),
    ],
    all_moving: None,
};
