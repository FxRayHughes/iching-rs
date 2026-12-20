//! ䷘ 25 无妄 · WuWang — Innocence
//! 天上雷下 · https://zh.wikisource.org/wiki/周易/无妄
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 25,
    symbol: '䷘',
    name: Text::new("无妄", "Innocence"),
    pinyin: "WuWang",
    bits: 0b111_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "无妄：元亨。利貞。其匪正有眚，不利有攸往。",
        "Great success. Steadfastness pays. Stray from what is right and trouble comes. Do not set out then.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：无妄，往吉。",
            "Go forward without guile. Good fortune.",
        ),
        Text::new(
            "六二：不耕穫，不菑畬，則利有攸往。",
            "Reap without plowing, gain an established field without clearing it. Then it pays to set out.",
        ),
        Text::new(
            "六三：无妄之災，或繫之牛，行人之得，邑人之災。",
            "An undeserved calamity. Someone tethers an ox. A passerby gains it; the villagers suffer.",
        ),
        Text::new("九四：可貞，无咎。", "You can stand firm without blame."),
        Text::new(
            "九五：无妄之疾，勿藥有喜。",
            "An unmerited illness. Take no medicine and there will be cause for joy.",
        ),
        Text::new(
            "上九：无妄，行有眚，无攸利。",
            "Even without guile, acting brings trouble. Nothing helps.",
        ),
    ],
    all_moving: None,
};
