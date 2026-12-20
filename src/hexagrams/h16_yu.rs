//! ䷏ 16 豫 · Yu — Enthusiasm
//! 雷上地下 · https://zh.wikisource.org/wiki/周易/豫
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 16,
    symbol: '䷏',
    name: Text::new("豫", "Enthusiasm"),
    pinyin: "Yu",
    bits: 0b001_000,
    // 卦辭 / Judgment
    judgment: Text::new(
        "豫：利建侯行師。",
        "Favorable to appoint lords and send out the army.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：鳴豫，凶。",
            "Trumpeting your delight brings misfortune.",
        ),
        Text::new(
            "六二：介于石，不終日，貞吉。",
            "Firm as stone, act before the day is out. Steadfastness brings good fortune.",
        ),
        Text::new(
            "六三：盱豫，悔。遲有悔。",
            "Look upward for delight and regret it. Delay also brings regret.",
        ),
        Text::new(
            "九四：由豫，大有得。勿疑。朋盍戠。",
            "Inspire joy and gain much. Have no doubts. Friends gather close.",
        ),
        Text::new(
            "六五：貞疾，恆不死。",
            "A lingering illness, yet life goes on.",
        ),
        Text::new(
            "上六：冥豫，成有渝，无咎。",
            "Lost in pleasure. Even at this late stage, change brings freedom from blame.",
        ),
    ],
    all_moving: None,
};
