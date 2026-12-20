//! ䷫ 44 姤 · Gou — Encounter
//! 天上風下 · https://zh.wikisource.org/wiki/周易/姤
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 44,
    symbol: '䷫',
    name: Text::new("姤", "Encounter"),
    pinyin: "Gou",
    bits: 0b111_110,
    // 卦辭 / Judgment
    judgment: Text::new(
        "姤：女壯，勿用取女。",
        "The woman is powerful. Do not marry her.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：系于金柅，貞吉，有攸往，見凶，羸豕，孚，蹢躅。",
            "Fasten it to a metal brake. Staying put brings luck; going on brings harm. Even a lean pig is sure to kick.",
        ),
        Text::new(
            "九二：包有魚，无咎，不利賓。",
            "A fish in the wrapping. No blame, but do not serve it to guests.",
        ),
        Text::new(
            "九三：臀无膚，其行次且，厲，无大咎。",
            "With skin flayed from the buttocks, you hobble. Danger, but no great blame.",
        ),
        Text::new(
            "九四：包无魚，起凶。",
            "No fish in the wrapping. Trouble begins.",
        ),
        Text::new(
            "九五：以杞包瓜，含章，有隕自天。",
            "Wrap a melon in willow leaves. Keep your brilliance hidden; something falls from heaven.",
        ),
        Text::new(
            "上九：姤其角，吝，无咎。",
            "Meeting horns first brings embarrassment, but no blame.",
        ),
    ],
    all_moving: None,
};
