//! ䷅ 06 訟 · Song — Conflict
//! 天上水下 · https://zh.wikisource.org/wiki/周易/訟
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 6,
    symbol: '䷅',
    name: Text::new("訟", "Conflict"),
    pinyin: "Song",
    bits: 0b111_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "訟：有孚，窒，惕，中吉，終凶。利見大人，不利涉大川。",
        "Sincere but thwarted, stay alert. Stopping halfway brings luck; fighting to the end brings disaster. Seek a great person. Do not cross the great river.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：不永所事，小有言，終吉。",
            "Do not prolong the dispute. A little gossip, but good fortune in the end.",
        ),
        Text::new(
            "九二：不克訟，歸而逋，其邑人三百戶无眚。",
            "Unable to win the case, flee home. The town’s three hundred households escape harm.",
        ),
        Text::new(
            "六三：食舊德，貞厲，終吉。或從王事，无成。",
            "Live on past merit. Holding firm is perilous, but all ends well. In royal service, claim no credit.",
        ),
        Text::new(
            "九四：不克訟，復即命渝，安貞吉。",
            "Unable to win the case, accept the decree and change course. Quiet resolve brings good fortune.",
        ),
        Text::new("九五：訟，元吉。", "The case brings great good fortune."),
        Text::new(
            "上九：或錫之鞶帶，終朝三褫之。",
            "Even if awarded a ceremonial belt, you lose it three times before morning ends.",
        ),
    ],
    all_moving: None,
};
