//! ䷓ 20 觀 · Guan — Contemplation
//! 風上地下 · https://zh.wikisource.org/wiki/周易/觀
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 20,
    symbol: '䷓',
    name: Text::new("觀", "Contemplation"),
    pinyin: "Guan",
    bits: 0b110_000,
    // 卦辭 / Judgment
    judgment: Text::new(
        "觀：盥而不薦，有孚顒若。",
        "Hands washed, the offering not yet made, they look up in reverent trust.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：童觀，小人无咎，君子吝。",
            "A child's view brings no blame to an ordinary person but shame to a noble one.",
        ),
        Text::new(
            "六二：窺觀，利女貞。",
            "Peering through a crack. Steadfastness favors a woman.",
        ),
        Text::new(
            "六三：觀我生，進退。",
            "Look at my own life to decide whether to advance or withdraw.",
        ),
        Text::new(
            "六四：觀國之光，利用賓于王。",
            "See the splendor of the realm. It is good to be the king's guest.",
        ),
        Text::new(
            "九五：觀我生，君子无咎。",
            "I look at my own life. The noble person is blameless.",
        ),
        Text::new(
            "上九：觀其生，君子无咎。",
            "Watch how another lives. The noble person is blameless.",
        ),
    ],
    all_moving: None,
};
