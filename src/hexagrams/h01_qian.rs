//! ䷀ 01 乾 · Qian — The Creative
//! 天上天下 · https://zh.wikisource.org/wiki/周易/乾
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 1,
    symbol: '䷀',
    name: Text::new("乾", "The Creative"),
    pinyin: "Qian",
    bits: 0b111_111,
    // 卦辭 / Judgment
    judgment: Text::new(
        "乾：元亨。利貞。",
        "Great success. Steadfastness brings advantage.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new("初九：潛龍勿用。", "The dragon lies hidden. Do not act."),
        Text::new(
            "九二：見龍在田，利見大人。",
            "A dragon appears in the fields. Seek an audience with a great person.",
        ),
        Text::new(
            "九三：君子終日乾乾，夕惕若；厲，无咎。",
            "The noble one works tirelessly all day and stays alert at dusk. Danger, but no blame.",
        ),
        Text::new(
            "九四：或躍在淵，无咎。",
            "A leap, perhaps, from the depths. No blame.",
        ),
        Text::new(
            "九五：飛龍在天，利見大人。",
            "A dragon flies in the heavens. Seek an audience with a great person.",
        ),
        Text::new(
            "上九：亢龍，有悔。",
            "The dragon flies too high. Regret follows.",
        ),
    ],
    all_moving: Some(Text::new(
        "用九：見羣龍无首，吉。",
        "A host of dragons appears, none taking the lead. Good fortune.",
    )),
};
