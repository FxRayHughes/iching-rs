//! ䷇ 08 比 · Bi — Holding Together
//! 水上地下 · https://zh.wikisource.org/wiki/周易/比
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 8,
    symbol: '䷇',
    name: Text::new("比", "Holding Together"),
    pinyin: "Bi",
    bits: 0b010_000,
    // 卦辭 / Judgment
    judgment: Text::new(
        "比：吉。原筮元永貞，无咎。不寧方來，後夫凶。",
        "Good fortune. Consult the oracle anew about deep and lasting commitment. No blame. The restless come to join; the latecomer fares badly.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：有孚，比之，无咎。有孚盈缶，終來有它，吉。",
            "Join in good faith. No blame. Trust fills an earthen jar to the brim. Unexpected good fortune comes at last.",
        ),
        Text::new(
            "六二：比之自內，貞吉。",
            "The bond comes from within. Steadfastness brings good fortune.",
        ),
        Text::new("六三：比之匪人。", "You join the wrong people."),
        Text::new(
            "六四：外比之，貞吉。",
            "Reach outward to form a bond. Steadfastness brings good fortune.",
        ),
        Text::new(
            "九五：顯比。王用三敺，失前禽，邑人不誡，吉。",
            "Open alliance. The king hunts from three sides, letting the game ahead escape. The townsfolk feel no alarm. Good fortune.",
        ),
        Text::new(
            "上六：比之无首，凶。",
            "A union without a head. Misfortune.",
        ),
    ],
    all_moving: None,
};
