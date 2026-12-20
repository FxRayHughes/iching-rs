//! ䷭ 46 升 · Sheng — Rising
//! 地上風下 · https://zh.wikisource.org/wiki/周易/升
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 46,
    symbol: '䷭',
    name: Text::new("升", "Rising"),
    pinyin: "Sheng",
    bits: 0b000_110,
    // 卦辭 / Judgment
    judgment: Text::new(
        "升：元亨，用見大人，勿恤，南征吉。",
        "Great success. Seek a great person without fear. A journey south brings luck.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：允升，大吉。",
            "Rise with others' approval. Great good fortune.",
        ),
        Text::new(
            "九二：孚乃利用禴，无咎。",
            "With sincerity, a modest offering suffices. No blame.",
        ),
        Text::new("九三：升虛邑。", "Climb into an empty town."),
        Text::new(
            "六四：王用享于岐山，吉无咎。",
            "The king makes an offering on the sacred mountain. Good fortune, no blame.",
        ),
        Text::new(
            "六五：貞吉，升階。",
            "Hold firm for good fortune. Climb the steps.",
        ),
        Text::new(
            "上六：冥升，利于不息之貞。",
            "Climbing in darkness, you benefit from unflagging resolve.",
        ),
    ],
    all_moving: None,
};
