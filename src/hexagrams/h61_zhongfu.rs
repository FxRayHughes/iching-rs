//! ䷼ 61 中孚 · ZhongFu — Inner Truth
//! 風上澤下 · https://zh.wikisource.org/wiki/周易/中孚
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 61,
    symbol: '䷼',
    name: Text::new("中孚", "Inner Truth"),
    pinyin: "ZhongFu",
    bits: 0b110_011,
    // 卦辭 / Judgment
    judgment: Text::new(
        "中孚：豚魚吉，利涉大川，利貞。",
        "Even pigs and fish bring good fortune. Crossing the great river and staying steadfast are favorable.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：虞吉，有它不燕。",
            "Forethought brings good fortune. A divided mind finds no peace.",
        ),
        Text::new(
            "九二：鳴鶴在陰，其子和之，我有好爵，吾與爾靡之。",
            "A crane calls in the shade; its chick answers. I have a fine cup of wine; let us share it.",
        ),
        Text::new(
            "六三：得敵，或鼓或罷，或泣或歌。",
            "You meet a match. Now drumming, now stopping; now weeping, now singing.",
        ),
        Text::new(
            "六四：月既望，馬匹亡，无咎。",
            "The moon has passed full. A horse loses its mate. No blame.",
        ),
        Text::new(
            "九五：有孚攣如，无咎。",
            "Trust binds firmly together. No blame.",
        ),
        Text::new(
            "上九：翰音登于天，貞凶。",
            "A cock's crow rises to heaven. Persistence brings misfortune.",
        ),
    ],
    all_moving: None,
};
