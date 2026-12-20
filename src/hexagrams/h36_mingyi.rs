//! ䷣ 36 明夷 · MingYi — Darkening of the Light
//! 地上火下 · https://zh.wikisource.org/wiki/周易/明夷
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 36,
    symbol: '䷣',
    name: Text::new("明夷", "Darkening of the Light"),
    pinyin: "MingYi",
    bits: 0b000_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "明夷：利艱貞。",
        "When light is wounded, hold firm through hardship.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：明夷于飛，垂其翼。君子于行，三日不食，有攸往，主人有言。",
            "Wounded in flight, the bird trails its wings. The noble traveler goes hungry for three days. At the destination the host complains.",
        ),
        Text::new(
            "六二：明夷，夷于左股，用拯馬壯，吉。",
            "Wounded in the left thigh, you find rescue on a strong horse. Good fortune.",
        ),
        Text::new(
            "九三：明夷于南狩，得其大首，不可疾貞。",
            "Hunting in the south, you capture the chief. Do not rush to set things right.",
        ),
        Text::new(
            "六四：入于左腹，獲明夷之心，于出門庭。",
            "Enter the left side of the belly, find the heart of the darkness and leave through the courtyard gate.",
        ),
        Text::new(
            "六五：箕子之明夷，利貞。",
            "The prince hides his light. It pays to hold firm.",
        ),
        Text::new(
            "上六：不明晦，初登于天，後入于地。",
            "No light, only darkness. First rising to heaven, then sinking into the earth.",
        ),
    ],
    all_moving: None,
};
