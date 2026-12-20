//! ䷴ 53 漸 · Jian — Gradual Progress
//! 風上山下 · https://zh.wikisource.org/wiki/周易/漸
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 53,
    symbol: '䷴',
    name: Text::new("漸", "Gradual Progress"),
    pinyin: "Jian",
    bits: 0b110_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "漸：女歸吉，利貞。",
        "A young woman's marriage brings good fortune. Steadfastness helps.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：鴻漸于干，小子厲，有言，无咎。",
            "The wild goose reaches the shore. The young one is in danger; people talk. No blame.",
        ),
        Text::new(
            "六二：鴻漸于磐，飲食衎衎，吉。",
            "The wild goose reaches a flat rock. Eating and drinking in good cheer. Good fortune.",
        ),
        Text::new(
            "九三：鴻漸于陸，夫征不復，婦孕不育，凶；利禦寇。",
            "The wild goose reaches the plain. The husband marches off and never returns; the pregnant wife bears no child. Misfortune. Favorable for repelling raiders.",
        ),
        Text::new(
            "六四：鴻漸于木，或得其桷，无咎。",
            "The wild goose reaches a tree and may find a level branch. No blame.",
        ),
        Text::new(
            "九五：鴻漸于陵，婦三歲不孕，終莫之勝，吉。",
            "The wild goose reaches the hill. For three years the wife does not conceive. In the end nothing can stand in their way. Good fortune.",
        ),
        Text::new(
            "上九：鴻漸于陸，其羽可用為儀，吉。",
            "The wild goose reaches the plain. Its feathers may adorn the rites. Good fortune.",
        ),
    ],
    all_moving: None,
};
