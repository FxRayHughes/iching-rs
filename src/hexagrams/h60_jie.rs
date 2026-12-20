//! ䷻ 60 節 · Jie — Limitation
//! 水上澤下 · https://zh.wikisource.org/wiki/周易/節
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 60,
    symbol: '䷻',
    name: Text::new("節", "Limitation"),
    pinyin: "Jie",
    bits: 0b010_011,
    // 卦辭 / Judgment
    judgment: Text::new(
        "節：亨。苦節不可貞。",
        "Success. Bitter restrictions cannot be sustained.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：不出戶庭，无咎。",
            "Stay within the inner courtyard. No blame.",
        ),
        Text::new(
            "九二：不出門庭，凶。",
            "Stay within the outer gate. Misfortune.",
        ),
        Text::new(
            "六三：不節若，則嗟若，无咎。",
            "Without restraint come sighs. No blame.",
        ),
        Text::new("六四：安節，亨。", "Rest easy within limits. Success."),
        Text::new(
            "九五：甘節，吉；往有尚。",
            "Sweet restraint brings good fortune. Go ahead and win esteem.",
        ),
        Text::new(
            "上六：苦節，貞凶，悔亡。",
            "Bitter restraint. Persistence brings misfortune, but regret fades.",
        ),
    ],
    all_moving: None,
};
