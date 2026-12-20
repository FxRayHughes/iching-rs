//! ䷟ 32 恆 · Heng — Duration
//! 雷上風下 · https://zh.wikisource.org/wiki/周易/恒
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 32,
    symbol: '䷟',
    name: Text::new("恆", "Duration"),
    pinyin: "Heng",
    bits: 0b001_110,
    // 卦辭 / Judgment
    judgment: Text::new(
        "恆：亨，无咎。利貞，利有攸往。",
        "Success without blame. It pays to stand firm and to set out.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：浚恆，貞凶，无攸利。",
            "Demand lasting commitment too soon. Persistence brings misfortune. Nothing helps.",
        ),
        Text::new("九二：悔亡。", "Regret vanishes."),
        Text::new(
            "九三：不恆其德，或承之羞，貞吝。",
            "Waver in your conduct and someone may put you to shame. Persistence brings embarrassment.",
        ),
        Text::new("九四：田无禽。", "The hunt yields no game."),
        Text::new(
            "六五：恆其德，貞，婦人吉，夫子凶。",
            "Hold steadily to the same conduct. Such steadfastness brings good fortune to a wife, misfortune to a husband.",
        ),
        Text::new("上六：震恆，凶。", "Constant agitation brings misfortune."),
    ],
    all_moving: None,
};
