//! ䷂ 03 屯 · Zhun — Difficulty at the Beginning
//! 水上雷下 · https://zh.wikisource.org/wiki/周易/屯
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 3,
    symbol: '䷂',
    name: Text::new("屯", "Difficulty at the Beginning"),
    pinyin: "Zhun",
    bits: 0b010_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "屯：元亨，利貞。勿用有攸往，利建侯。",
        "Great success. Hold firm. Do not set out yet. Appointing lords is favorable.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：磐桓，利居貞，利建侯。",
            "Hesitation. Stay put and hold firm. Appointing lords is favorable.",
        ),
        Text::new(
            "六二：屯如邅如，乘馬班如，匪寇婚媾，女子貞不字，十年乃字。",
            "The team wheels about in confusion. A suitor, not a raider. The maiden holds out ten years before accepting.",
        ),
        Text::new(
            "六三：即鹿无虞，惟入于林中，君子幾不如舍，往吝。",
            "Chase a deer without a guide and only plunge deeper into the woods. The noble one sees the signs and stops. Going on brings shame.",
        ),
        Text::new(
            "六四：乘馬班如，求婚媾，往，吉无不利。",
            "The team wheels about. Go seek a marriage alliance. Good fortune; all goes well.",
        ),
        Text::new(
            "九五：屯其膏；小貞吉，大貞凶。",
            "Bounty is held back. Persistence in small matters brings luck, in great ones misfortune.",
        ),
        Text::new(
            "上六：乘馬班如，泣血漣如。",
            "The team wheels about. Tears of blood stream down.",
        ),
    ],
    all_moving: None,
};
