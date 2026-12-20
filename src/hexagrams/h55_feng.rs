//! ䷶ 55 豐 · Feng — Abundance
//! 雷上火下 · https://zh.wikisource.org/wiki/周易/豐
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 55,
    symbol: '䷶',
    name: Text::new("豐", "Abundance"),
    pinyin: "Feng",
    bits: 0b001_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "豐：亨。王假之，勿憂，宜日中。",
        "Success. The king attains abundance. Do not worry; be like the sun at noon.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：遇其配主，雖旬无咎，往有尚。",
            "You meet a host who is your match. Even ten days together bring no blame. Go and win esteem.",
        ),
        Text::new(
            "六二：豐其蔀，日中見斗，往得疑疾，有孚發若，吉。",
            "So thick the screen that the Dipper shows at noon. Going ahead arouses suspicion. Sincerity dispels it. Good fortune.",
        ),
        Text::new(
            "九三：豐其沛，日中見沬，折其右肱，无咎。",
            "So dense the canopy that faint stars show at noon. The right arm breaks. No blame.",
        ),
        Text::new(
            "九四：豐其蔀，日中見斗，遇其夷主，吉。",
            "So thick the screen that the Dipper shows at noon. You meet a host who is your equal. Good fortune.",
        ),
        Text::new(
            "六五：來章，有慶譽，吉。",
            "Brilliance comes, bringing celebration and praise. Good fortune.",
        ),
        Text::new(
            "上六：豐其屋，蔀其家，窺其戶，闃其无人，三歲不觌，凶。",
            "A grand roof shrouds the household. Peer through the door: silence, no one there. No one seen for three years. Misfortune.",
        ),
    ],
    all_moving: None,
};
