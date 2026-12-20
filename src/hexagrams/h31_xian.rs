//! ䷞ 31 咸 · Xian — Influence
//! 澤上山下 · https://zh.wikisource.org/wiki/周易/咸
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 31,
    symbol: '䷞',
    name: Text::new("咸", "Influence"),
    pinyin: "Xian",
    bits: 0b011_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "咸：亨。利貞。取女吉。",
        "Success. Steadfastness pays. Taking a bride brings good fortune.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new("初六：咸其拇。", "A stirring in the big toe."),
        Text::new(
            "六二：咸其腓，凶，居吉。",
            "A stirring in the calves. Misfortune. Stay still for good fortune.",
        ),
        Text::new(
            "九三：咸其股，執其隨，往吝。",
            "A stirring in the thighs. Bent on following others, you go forward to shame.",
        ),
        Text::new(
            "九四：貞吉悔亡，憧憧往來，朋從爾思。",
            "Steadfastness brings good fortune; regret vanishes. You hurry back and forth, and friends follow your thoughts.",
        ),
        Text::new(
            "九五：咸其脢，无悔。",
            "A stirring in the muscles along the spine. No regret.",
        ),
        Text::new(
            "上六：咸其輔，頰，舌。",
            "A stirring in the jaws, cheeks and tongue.",
        ),
    ],
    all_moving: None,
};
