//! ䷉ 10 履 · Lü — Treading
//! 天上澤下 · https://zh.wikisource.org/wiki/周易/履
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 10,
    symbol: '䷉',
    name: Text::new("履", "Treading"),
    pinyin: "Lü",
    bits: 0b111_011,
    // 卦辭 / Judgment
    judgment: Text::new(
        "履虎尾，不咥人，亨。",
        "Step on the tiger’s tail. It does not bite. Success.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：素履，往无咎。",
            "Walk simply. Go ahead without blame.",
        ),
        Text::new(
            "九二：履道坦坦，幽人貞吉。",
            "The road lies smooth and level. The recluse’s constancy brings good fortune.",
        ),
        Text::new(
            "六三：眇能視，跛能履，履虎尾，咥人，凶。武人為于大君。",
            "The half-blind can see, the lame can walk. Step on the tiger’s tail and it bites. Misfortune. A warrior plays the sovereign.",
        ),
        Text::new(
            "九四：履虎尾，愬愬終吉。",
            "Step on the tiger’s tail. Trembling caution brings good fortune in the end.",
        ),
        Text::new(
            "九五：夬履，貞厲。",
            "Stride decisively. Persistence is dangerous.",
        ),
        Text::new(
            "上九：視履考詳，其旋元吉。",
            "Look back at your steps and weigh the signs. Coming full circle brings great good fortune.",
        ),
    ],
    all_moving: None,
};
