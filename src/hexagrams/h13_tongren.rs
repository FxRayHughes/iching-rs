//! ䷌ 13 同人 · TongRen — Fellowship
//! 天上火下 · https://zh.wikisource.org/wiki/周易/同人
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 13,
    symbol: '䷌',
    name: Text::new("同人", "Fellowship"),
    pinyin: "TongRen",
    bits: 0b111_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "同人于野，亨。利涉大川，利君子貞。",
        "Gather in the open country. Success. Crossing the great river is favorable, as is the noble one’s steadfastness.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：同人于門，無咎。",
            "Meet others at the gate. No blame.",
        ),
        Text::new(
            "六二：同人于宗，吝。",
            "Fellowship confined to the clan brings shame.",
        ),
        Text::new(
            "九三：伏戎于莽，升其高陵，三歲不興。",
            "Hide troops in the thickets and climb the high ridge. For three years no attack comes.",
        ),
        Text::new(
            "九四：乘其庸，弗克攻，吉。",
            "Climb the wall but refrain from attacking. Good fortune.",
        ),
        Text::new(
            "九五：同人，先號啕而後笑。大師克相遇。",
            "Those who belong together first weep aloud, then laugh. A great army wins through and they meet.",
        ),
        Text::new(
            "上九：同人于郊，無悔。",
            "Meet on the outskirts. No regrets.",
        ),
    ],
    all_moving: None,
};
