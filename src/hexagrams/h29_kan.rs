//! ䷜ 29 坎 · Kan — The Abyss
//! 水上水下 · https://zh.wikisource.org/wiki/周易/坎
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 29,
    symbol: '䷜',
    name: Text::new("坎", "The Abyss"),
    pinyin: "Kan",
    bits: 0b010_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "習坎：有孚，維心亨。行有尚。",
        "Danger repeats. With good faith the heart finds a way through. Action earns esteem.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：習坎，入于坎窞，凶。",
            "Pit after pit. Fall into a hollow at the bottom. Misfortune.",
        ),
        Text::new(
            "九二：坎有險，求小得。",
            "The pit is dangerous. Seek only small gains.",
        ),
        Text::new(
            "六三：來之坎坎，險且枕，入于坎窞，勿用。",
            "Coming or going, pit after pit. Even resting is perilous. You fall into the deepest hollow. Do not act.",
        ),
        Text::new(
            "六四：尊酒簋，貳用缶。内約自牖，終无咎。",
            "A jug of wine and a bowl of food in plain clay vessels. Pass the simple gifts through the window. No blame in the end.",
        ),
        Text::new(
            "九五：坎不盈，禔既平，无咎。",
            "The pit is not overflowing. The water has just reached level ground. No blame.",
        ),
        Text::new(
            "上六：係用徽纆，寘于叢棘，三歲不得，凶。",
            "Bound with cords and cast among thorns, no release for three years. Misfortune.",
        ),
    ],
    all_moving: None,
};
