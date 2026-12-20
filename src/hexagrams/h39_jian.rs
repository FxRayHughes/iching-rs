//! ䷦ 39 蹇 · Jian — Obstruction
//! 水上山下 · https://zh.wikisource.org/wiki/周易/蹇
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 39,
    symbol: '䷦',
    name: Text::new("蹇", "Obstruction"),
    pinyin: "Jian",
    bits: 0b010_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "蹇：利西南，不利東北；利見大人，貞吉。",
        "Southwest favors you, northeast does not. Seek a great person. Steadfastness brings good fortune.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：往蹇，來譽。",
            "Go on and meet obstacles; return and win praise.",
        ),
        Text::new(
            "六二：王臣蹇蹇，匪躬之故。",
            "The king's servant faces hardship after hardship, not for personal gain.",
        ),
        Text::new(
            "九三：往蹇來反。",
            "The way ahead is blocked. Turn back home.",
        ),
        Text::new(
            "六四：往蹇來連。",
            "The way ahead is blocked. Return and join forces.",
        ),
        Text::new("九五：大蹇朋來。", "In great difficulty, friends arrive."),
        Text::new(
            "上六：往蹇來碩，吉；利見大人。",
            "The way ahead is blocked. Return for a great reward. Good fortune. Seek a great person.",
        ),
    ],
    all_moving: None,
};
