//! ䷍ 14 大有 · DaYou — Great Possession
//! 火上天下 · https://zh.wikisource.org/wiki/周易/大有
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 14,
    symbol: '䷍',
    name: Text::new("大有", "Great Possession"),
    pinyin: "DaYou",
    bits: 0b101_111,
    // 卦辭 / Judgment
    judgment: Text::new("大有：元亨。", "Great success."),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：无交害，匪咎，艱則无咎。",
            "No dealings with harm, no fault. Mind the difficulties and remain blameless.",
        ),
        Text::new(
            "九二：大轝以載，有攸往，无咎。",
            "A great wagon bears the load. Set out without blame.",
        ),
        Text::new(
            "九三：公用亨于天子，小人弗克。",
            "A duke makes an offering to the Son of Heaven. A petty person cannot do so.",
        ),
        Text::new(
            "九四：匪其尫，无咎。",
            "Do not flaunt your abundance. No blame.",
        ),
        Text::new(
            "六五：厥孚交如，威如；吉。",
            "Mutual trust joined with dignity brings good fortune.",
        ),
        Text::new(
            "上九：自天佑之，吉无不利。",
            "Heaven lends its aid. Good fortune; all goes well.",
        ),
    ],
    all_moving: None,
};
