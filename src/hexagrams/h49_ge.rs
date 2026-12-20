//! ䷰ 49 革 · Ge — Revolution
//! 澤上火下 · https://zh.wikisource.org/wiki/周易/革
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 49,
    symbol: '䷰',
    name: Text::new("革", "Revolution"),
    pinyin: "Ge",
    bits: 0b011_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "革：已日乃孚，元亨。利貞。悔亡。",
        "Only when the day has passed does trust come. Great success. Steadfastness helps; regret fades.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new("初九：鞏用黃牛之革。", "Bind it fast with yellow oxhide."),
        Text::new(
            "六二：已日乃革之，征吉，无咎。",
            "When the day has passed, make the change. Going ahead brings good fortune. No blame.",
        ),
        Text::new(
            "九三：征凶，貞厲，革言三就，有孚。",
            "Going ahead brings misfortune; persistence is perilous. Thrice agreed, the call for change wins trust.",
        ),
        Text::new(
            "九四：悔亡，有孚改命，吉。",
            "Regret fades. With trust, change the mandate. Good fortune.",
        ),
        Text::new(
            "九五：大人虎變，未占有孚。",
            "The great one changes like a tiger, trusted even before the oracle speaks.",
        ),
        Text::new(
            "上六：君子豹變，小人革面，征凶，居貞吉。",
            "The noble one changes like a leopard; the petty one changes only the face. To advance brings misfortune; to stay steadfast brings good fortune.",
        ),
    ],
    all_moving: None,
};
