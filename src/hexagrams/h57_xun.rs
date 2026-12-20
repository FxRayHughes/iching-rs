//! ䷸ 57 巽 · Xun — Gentle Wind
//! 風上風下 · https://zh.wikisource.org/wiki/周易/巽
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 57,
    symbol: '䷸',
    name: Text::new("巽", "Gentle Wind"),
    pinyin: "Xun",
    bits: 0b110_110,
    // 卦辭 / Judgment
    judgment: Text::new(
        "巽：小亨。利有攸往。利見大人。",
        "Modest success. It helps to have a destination and to meet a great person.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：進退，利武人之貞。",
            "Advance and retreat. A warrior's resolve helps.",
        ),
        Text::new(
            "九二：巽在牀下，用史巫紛若，吉无咎。",
            "Bow low beneath the bed. Scribes and shamans throng about. Good fortune. No blame.",
        ),
        Text::new(
            "九三：頻巽，吝。",
            "Bowing again and again brings humiliation.",
        ),
        Text::new(
            "六四：悔亡，田獲三品。",
            "Regret fades. The hunt yields three kinds of game.",
        ),
        Text::new(
            "九五：貞吉悔亡，无不利。无初有終，先庚三日，後庚三日，吉。",
            "Steadfastness brings good fortune. Regret fades; all is favorable. A poor start but a sound finish. Three days before the change and three days after: good fortune.",
        ),
        Text::new(
            "上九：巽在牀下，喪其資斧，貞凶。",
            "Bow low beneath the bed and lose both funds and axe. Persistence brings misfortune.",
        ),
    ],
    all_moving: None,
};
