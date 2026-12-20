//! ䷄ 05 需 · Xu — Waiting
//! 水上天下 · https://zh.wikisource.org/wiki/周易/需
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 5,
    symbol: '䷄',
    name: Text::new("需", "Waiting"),
    pinyin: "Xu",
    bits: 0b010_111,
    // 卦辭 / Judgment
    judgment: Text::new(
        "需：有孚，光亨。貞吉，利涉大川。",
        "Sincerity brings radiant success. Steadfastness brings good fortune. Favorable to cross the great river.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：需于郊，利用恆，无咎。",
            "Wait on the outskirts. Keep constant. No blame.",
        ),
        Text::new(
            "九二：需于沙，小有言，終吉。",
            "Wait on the sand. A little gossip, but good fortune in the end.",
        ),
        Text::new(
            "九三：需于泥，致寇至。",
            "Wait in the mud and invite raiders.",
        ),
        Text::new(
            "六四：需于血，出自穴。",
            "Wait amid blood. Emerge from the pit.",
        ),
        Text::new(
            "九五：需于酒食，貞吉。",
            "Wait over food and wine. Steadfastness brings good fortune.",
        ),
        Text::new(
            "上六：入于穴，有不速之客三人來，敬之終吉。",
            "Enter the pit. Three uninvited guests arrive. Honor them and all ends well.",
        ),
    ],
    all_moving: None,
};
