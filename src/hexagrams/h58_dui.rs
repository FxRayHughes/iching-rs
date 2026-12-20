//! ䷹ 58 兌 · Dui — Joy
//! 澤上澤下 · https://zh.wikisource.org/wiki/周易/兌
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 58,
    symbol: '䷹',
    name: Text::new("兌", "Joy"),
    pinyin: "Dui",
    bits: 0b011_011,
    // 卦辭 / Judgment
    judgment: Text::new("兌：亨。利貞。", "Success. Steadfastness helps."),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new("初九：和兌，吉。", "Joy in harmony brings good fortune."),
        Text::new(
            "九二：孚兌，吉，悔亡。",
            "Sincere joy brings good fortune. Regret fades.",
        ),
        Text::new(
            "六三：來兌，凶。",
            "Seeking joy from outside brings misfortune.",
        ),
        Text::new(
            "九四：商兌，未寧，介疾有喜。",
            "Weighing pleasures brings no rest. Keep harm at bay and delight follows.",
        ),
        Text::new(
            "九五：孚于剝，有厲。",
            "To trust what strips you bare is dangerous.",
        ),
        Text::new("上六：引兌。", "Pleasure draws you in."),
    ],
    all_moving: None,
};
