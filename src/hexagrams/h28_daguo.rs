//! ䷛ 28 大過 · DaGuo — Great Excess
//! 澤上風下 · https://zh.wikisource.org/wiki/周易/大過
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 28,
    symbol: '䷛',
    name: Text::new("大過", "Great Excess"),
    pinyin: "DaGuo",
    bits: 0b011_110,
    // 卦辭 / Judgment
    judgment: Text::new(
        "大過：棟橈，利有攸往，亨。",
        "The ridgepole sags. It pays to set out. Success.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：藉用白茅，无咎。",
            "Lay down white rushes as a mat. No blame.",
        ),
        Text::new(
            "九二：枯楊生稊，老夫得其女妻，无不利。",
            "A withered poplar sends up new shoots. An old man takes a young wife. All goes well.",
        ),
        Text::new("九三：棟橈，凶。", "The ridgepole sags. Misfortune."),
        Text::new(
            "九四：棟隆，吉。有它吝。",
            "The ridgepole rises high. Good fortune. A second aim brings shame.",
        ),
        Text::new(
            "九五：枯楊生華，老婦得其士夫，无咎无譽。",
            "A withered poplar flowers. An old woman takes a young husband. Neither blame nor praise.",
        ),
        Text::new(
            "上六：過涉滅頂，凶，无咎。",
            "Wade too far and the water closes over your head. Misfortune, but no blame.",
        ),
    ],
    all_moving: None,
};
