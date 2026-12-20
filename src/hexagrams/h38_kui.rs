//! ䷥ 38 睽 · Kui — Opposition
//! 火上澤下 · https://zh.wikisource.org/wiki/周易/睽
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 38,
    symbol: '䷥',
    name: Text::new("睽", "Opposition"),
    pinyin: "Kui",
    bits: 0b101_011,
    // 卦辭 / Judgment
    judgment: Text::new("睽：小事吉。", "Small matters go well despite differences."),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：悔亡，喪馬勿逐，自復；見惡人无咎。",
            "Regret fades. Do not chase the lost horse; it returns on its own. No blame in meeting a wicked person.",
        ),
        Text::new(
            "九二：遇主于巷，无咎。",
            "You meet your lord in an alley. No blame.",
        ),
        Text::new(
            "六三：見輿曳，其牛𧤊，其人天且劓，无初有終。",
            "A cart dragged back, its ox pulled aside, its driver shorn and his nose cut off. A poor start, yet a sound finish.",
        ),
        Text::new(
            "九四：睽孤，遇元夫，交孚，厲无咎。",
            "Alone and estranged, you meet a worthy man. Trust grows on both sides. Danger, but no blame.",
        ),
        Text::new(
            "六五：悔亡，厥宗噬膚，往何咎。",
            "Regret fades. Your kinsman bites through tender flesh. What blame in going ahead?",
        ),
        Text::new(
            "上九：睽孤，見豕負涂，載鬼一車，先張之弧，後說之弧，匪寇婚媾，往遇雨則吉。",
            "Alone, you see a muddy pig and a cartload of ghosts. You draw the bow, then lower it. Suitors, not robbers! Go on; rain brings luck.",
        ),
    ],
    all_moving: None,
};
