//! ䷋ 12 否 · Pi — Standstill
//! 天上地下 · https://zh.wikisource.org/wiki/周易/否
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 12,
    symbol: '䷋',
    name: Text::new("否", "Standstill"),
    pinyin: "Pi",
    bits: 0b111_000,
    // 卦辭 / Judgment
    judgment: Text::new(
        "否之匪人，不利君子貞，大往小來。",
        "Unworthy people block the way. The noble one gains nothing by persisting. The great departs, the small arrives.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六，拔茅茹以其彙，貞吉。亨。",
            "Pull up one tuft of grass and its tangled roots bring others with it. Steadfastness brings good fortune and success.",
        ),
        Text::new(
            "六二，包承，小人吉，大人否。亨。",
            "Yielding compliance favors petty people. The great person meets obstruction yet succeeds.",
        ),
        Text::new("六三，包羞。", "They harbor shame."),
        Text::new(
            "九四，有命，无咎，疇離祉。",
            "With a mandate, there is no blame. Companions share the blessing.",
        ),
        Text::new(
            "九五，休否，大人吉。其亡其亡，繫于包桑。",
            "Obstruction eases. Good fortune for the great person. “What if it falls? What if it falls?” Tie it to a clump of mulberries.",
        ),
        Text::new(
            "上九，傾否，先否後喜。",
            "Obstruction is overturned. First stalemate, then joy.",
        ),
    ],
    all_moving: None,
};
