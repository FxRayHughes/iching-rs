//! ䷑ 18 蠱 · Gu — Repairing Decay
//! 山上風下 · https://zh.wikisource.org/wiki/周易/蠱
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 18,
    symbol: '䷑',
    name: Text::new("蠱", "Repairing Decay"),
    pinyin: "Gu",
    bits: 0b100_110,
    // 卦辭 / Judgment
    judgment: Text::new(
        "蠱：元亨。利涉大川。先甲三日，後甲三日。",
        "Great success. Cross the great river. Allow three days before the cycle begins and three days after.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：幹父之蠱，有子考，无咎，厲終吉。",
            "A son repairs the damage his father left, clearing his father of blame. Danger, then good fortune.",
        ),
        Text::new(
            "九二：幹母之蠱，不可貞。",
            "Repair the damage your mother left, but do not insist on your way.",
        ),
        Text::new(
            "九三：幹父之蠱，小有悔，无大咎。",
            "Repair the damage your father left. A little regret, no great blame.",
        ),
        Text::new(
            "六四：裕父之蠱，往見吝。",
            "Let your father's damage go unchecked and you will meet with shame as you advance.",
        ),
        Text::new(
            "六五：幹父之蠱，用譽。",
            "Repairing the damage your father left earns praise.",
        ),
        Text::new(
            "上九：不事王侯，高尚其事。",
            "Serve neither king nor lord. Hold your own work in high esteem.",
        ),
    ],
    all_moving: None,
};
