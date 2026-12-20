//! ䷒ 19 臨 · Lin — Approach
//! 地上澤下 · https://zh.wikisource.org/wiki/周易/臨
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 19,
    symbol: '䷒',
    name: Text::new("臨", "Approach"),
    pinyin: "Lin",
    bits: 0b000_011,
    // 卦辭 / Judgment
    judgment: Text::new(
        "臨：元亨。利貞。至于八月有凶。",
        "Great success. Steadfastness pays. By the eighth month, misfortune comes.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：咸臨，貞吉。",
            "Approach in mutual accord. Steadfastness brings good fortune.",
        ),
        Text::new(
            "九二：咸臨，吉无不利。",
            "Approach in mutual accord. Good fortune; all goes well.",
        ),
        Text::new(
            "六三：甘臨，无攸利。既憂之，无咎。",
            "Sweet words win nothing as you approach. Recognize the trouble and you are blameless.",
        ),
        Text::new("六四：至臨，无咎。", "Come close in person. No blame."),
        Text::new(
            "六五：知臨，大君之宜，吉。",
            "Approach with discernment, as befits a great ruler. Good fortune.",
        ),
        Text::new(
            "上六：敦臨，吉无咎。",
            "Approach with generosity. Good fortune, no blame.",
        ),
    ],
    all_moving: None,
};
