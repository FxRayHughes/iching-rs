//! ䷢ 35 晉 · Jin — Progress
//! 火上地下 · https://zh.wikisource.org/wiki/周易/晉
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 35,
    symbol: '䷢',
    name: Text::new("晉", "Progress"),
    pinyin: "Jin",
    bits: 0b101_000,
    // 卦辭 / Judgment
    judgment: Text::new(
        "晉：康侯用錫馬蕃庶，晝日三接。",
        "The lord who brings peace receives horses in great numbers and three audiences in a single day.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：晉如，摧如，貞吉。罔孚，裕无咎。",
            "You advance and meet a setback. Hold firm for good fortune. Though untrusted, stay patient and incur no blame.",
        ),
        Text::new(
            "六二：晉如，愁如，貞吉。受茲介福，于其王母。",
            "You advance in sorrow. Hold firm and fare well. A great blessing comes from the queen mother.",
        ),
        Text::new("六三：眾允，悔亡。", "Everyone agrees. Regret fades."),
        Text::new(
            "九四：晉如鼫鼠，貞厲。",
            "Advancing like a field rat, you court danger by persisting.",
        ),
        Text::new(
            "六五：悔亡，矢得勿恤，往吉无不利。",
            "Regret fades. Never mind gain or loss. Go ahead and prosper in every way.",
        ),
        Text::new(
            "上九：晉其角，維用伐邑，厲吉无咎，貞吝。",
            "Horns thrust forward. Use them only against your own town. Danger, then good fortune without blame. To persist is shameful.",
        ),
    ],
    all_moving: None,
};
