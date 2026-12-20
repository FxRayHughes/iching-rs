//! ䷈ 09 小畜 · XiaoXu — Small Restraint
//! 風上天下 · https://zh.wikisource.org/wiki/周易/小畜
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 9,
    symbol: '䷈',
    name: Text::new("小畜", "Small Restraint"),
    pinyin: "XiaoXu",
    bits: 0b110_111,
    // 卦辭 / Judgment
    judgment: Text::new(
        "小畜：亨。密雲不雨，自我西郊。",
        "Success. Dense clouds rise from our western outskirts, but no rain falls.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：復自道，何其咎，吉。",
            "Return by your own path. Where is the fault? Good fortune.",
        ),
        Text::new("九二：牽復，吉。", "Drawn back together. Good fortune."),
        Text::new(
            "九三：車說輹，夫妻反目。",
            "The axle straps come loose. Husband and wife glare at each other.",
        ),
        Text::new(
            "六四：有孚，血去惕出，无咎。",
            "With trust, bloodshed passes and fear departs. No blame.",
        ),
        Text::new(
            "九五：有孚攣如，富以其鄰。",
            "Trust binds people close. Share wealth with your neighbors.",
        ),
        Text::new(
            "上九：既雨既處，尚得載，婦貞厲，月幾望，君子征凶。",
            "Rain has fallen; all is still. The load is full. Persistence imperils the wife. The moon is nearly full. For the noble one, marching out brings disaster.",
        ),
    ],
    all_moving: None,
};
