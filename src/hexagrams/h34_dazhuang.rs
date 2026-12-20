//! ䷡ 34 大壯 · DaZhuang — Great Strength
//! 雷上天下 · https://zh.wikisource.org/wiki/周易/大壯
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 34,
    symbol: '䷡',
    name: Text::new("大壯", "Great Strength"),
    pinyin: "DaZhuang",
    bits: 0b001_111,
    // 卦辭 / Judgment
    judgment: Text::new("大壯：利貞。", "Strength serves those who hold firm."),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：壯于趾，征凶，有孚。",
            "Strength in the toes. March on and disaster is certain.",
        ),
        Text::new("九二：貞吉。", "Stand firm for good fortune."),
        Text::new(
            "九三：小人用壯，君子用罔，貞厲。羝羊觸藩，羸其角。",
            "The petty use force; the noble do without it. Persistence spells danger. A ram butts a fence and snags its horns.",
        ),
        Text::new(
            "九四：貞吉悔亡，藩決不羸，壯于大轝之腹。",
            "Hold firm and fare well; regret fades. The fence gives way, the horns come free. Strength lies in the great wagon's frame.",
        ),
        Text::new(
            "六五：喪羊于易，无悔。",
            "The sheep strays on level ground. No regrets.",
        ),
        Text::new(
            "上六：羝羊觸藩，不能退，不能遂，无攸利，艱則吉。",
            "A ram butts a fence and can neither back out nor push through. Nothing helps, but facing the difficulty brings luck.",
        ),
    ],
    all_moving: None,
};
