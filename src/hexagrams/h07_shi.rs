//! ䷆ 07 師 · Shi — The Army
//! 地上水下 · https://zh.wikisource.org/wiki/周易/師
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 7,
    symbol: '䷆',
    name: Text::new("師", "The Army"),
    pinyin: "Shi",
    bits: 0b000_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "師：貞丈人吉，无咎。",
        "Hold firm. A seasoned leader brings good fortune and no blame.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：師出以律，否臧，凶。",
            "The army must march in good order. Poor discipline brings disaster.",
        ),
        Text::new(
            "九二：在師中吉，无咎；王三錫命。",
            "Among the troops, good fortune and no blame. Three times the king grants a commission.",
        ),
        Text::new(
            "六三：師或輿尸，凶。",
            "The army may cart back corpses. Misfortune.",
        ),
        Text::new(
            "六四：師左次，无咎。",
            "The army withdraws to camp on the left. No blame.",
        ),
        Text::new(
            "六五：田有禽，利執言，无咎。長子帥師，弟子輿尸，貞凶。",
            "Game in the fields. Speak up without blame. The eldest leads the army; the younger sons cart back corpses. Persisting brings disaster.",
        ),
        Text::new(
            "上六：大君有命，開國承家，小人勿用。",
            "The sovereign orders new states and grants estates. Do not employ petty people.",
        ),
    ],
    all_moving: None,
};
