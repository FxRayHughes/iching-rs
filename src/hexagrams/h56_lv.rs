//! ䷷ 56 旅 · Lü — The Traveler
//! 火上山下 · https://zh.wikisource.org/wiki/周易/旅
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 56,
    symbol: '䷷',
    name: Text::new("旅", "The Traveler"),
    pinyin: "Lü",
    bits: 0b101_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "旅：小亨，旅貞吉。",
        "Modest success. Steadfastness brings the traveler good fortune.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：旅瑣瑣，斯其所取災。",
            "The traveler fusses over trifles and invites disaster.",
        ),
        Text::new(
            "六二：旅即次，懷其資，得僮僕貞。",
            "The traveler reaches an inn, keeps funds close and gains a faithful servant.",
        ),
        Text::new(
            "九三：旅焚其次，喪其僮僕，貞厲。",
            "The traveler's inn burns down; the servant is lost. Persistence is dangerous.",
        ),
        Text::new(
            "九四：旅于處，得其資斧，我心不快。",
            "The traveler finds shelter and recovers funds and axe. My heart is uneasy.",
        ),
        Text::new(
            "六五：射雉一矢亡，終以譽命。",
            "Shoot a pheasant and lose one arrow. Praise and appointment come at last.",
        ),
        Text::new(
            "上九：鳥焚其巢，旅人先笑後號咷。喪牛于易，凶。",
            "A bird's nest burns. The traveler laughs first, then wails. An ox is lost through carelessness. Misfortune.",
        ),
    ],
    all_moving: None,
};
