//! ䷙ 26 大畜 · DaXu — Great Restraint
//! 山上天下 · https://zh.wikisource.org/wiki/周易/大畜
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 26,
    symbol: '䷙',
    name: Text::new("大畜", "Great Restraint"),
    pinyin: "DaXu",
    bits: 0b100_111,
    // 卦辭 / Judgment
    judgment: Text::new(
        "大畜：利貞，不家食吉，利涉大川。",
        "Steadfastness pays. Good fortune in eating away from home. Cross the great river.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new("初九：有厲利已。", "Danger ahead. It pays to stop."),
        Text::new("九二：輿說輹。", "The carriage loses its axle binding."),
        Text::new(
            "九三：良馬逐，利艱貞，吉。日閑輿衛，利有攸往。",
            "Fine horses race. Hold firm through hardship for good fortune. Practice driving and defense daily. It pays to set out.",
        ),
        Text::new(
            "六四：童牛之告，元吉。",
            "A crossbar guards the young bull's horns. Great good fortune.",
        ),
        Text::new(
            "六五：豶豕之牙，吉。",
            "The tusks of a gelded boar. Good fortune.",
        ),
        Text::new(
            "上九：何天之衢，亨。",
            "How wide the roads of heaven! Success.",
        ),
    ],
    all_moving: None,
};
