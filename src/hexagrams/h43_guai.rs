//! ䷪ 43 夬 · Guai — Breakthrough
//! 澤上天下 · https://zh.wikisource.org/wiki/周易/夬
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 43,
    symbol: '䷪',
    name: Text::new("夬", "Breakthrough"),
    pinyin: "Guai",
    bits: 0b011_111,
    // 卦辭 / Judgment
    judgment: Text::new(
        "夬：揚于王庭，孚號，有厲，告自邑，不利即戎，利有攸往。",
        "Speak out in the royal court. Raise a sincere cry of danger. Warn your own town. Avoid arms, but go forward.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：壯于前趾，往不勝為咎。",
            "Strength in the leading foot. To go ahead and fail invites blame.",
        ),
        Text::new(
            "九二：惕號，莫夜有戎，勿恤。",
            "Sound the alarm. Even if troops come at night, have no fear.",
        ),
        Text::new(
            "九三：壯于頄，有凶。君子夬夬，獨行遇雨，若濡有慍，无咎。",
            "A show of strength in the cheekbones bodes ill. Resolute, the noble traveler walks alone into rain, soaked and vexed but blameless.",
        ),
        Text::new(
            "九四：臀无膚，其行次且。牽羊悔亡，聞言不信。",
            "With skin flayed from the buttocks, you hobble. Lead a sheep and regret fades, yet you distrust the advice.",
        ),
        Text::new(
            "九五：莧陸夬夬，中行无咎。",
            "Root out the purslane decisively. Keep to the middle way and incur no blame.",
        ),
        Text::new(
            "上六：无號，終有凶。",
            "No cry goes up. Disaster comes in the end.",
        ),
    ],
    all_moving: None,
};
