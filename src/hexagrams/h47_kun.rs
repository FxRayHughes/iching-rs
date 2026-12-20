//! ䷮ 47 困 · Kun — Exhaustion
//! 澤上水下 · https://zh.wikisource.org/wiki/周易/困
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 47,
    symbol: '䷮',
    name: Text::new("困", "Exhaustion"),
    pinyin: "Kun",
    bits: 0b011_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "困：亨，貞大人吉，无咎，有言不信。",
        "Success amid hardship. A great person who holds firm fares well without blame. Words meet disbelief.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：臀困于株木，入于幽谷，三歲不覿。",
            "Seated painfully on a stump, you enter a dark valley and see no one for three years.",
        ),
        Text::new(
            "九二：困于酒食，朱紱方來，利用亨祀，征凶，无咎。",
            "Beset by food and wine, you see scarlet ceremonial sashes approaching. Offer sacrifice. Marching out brings disaster, but no blame.",
        ),
        Text::new(
            "六三：困于石，據于蒺蔾，入于其宮，不見其妻，凶。",
            "Hemmed in by stone, you lean on thorns. Back home you cannot find your wife. Misfortune.",
        ),
        Text::new(
            "九四：來荼荼，困于金轝，吝，有終。",
            "You come slowly, hampered by a metal carriage. Embarrassment, yet you reach the end.",
        ),
        Text::new(
            "九五：劓刖，困于赤紱，乃徐有說，利用祭祀。",
            "Nose and feet cut off, hemmed in by red ceremonial sashes. Relief comes slowly. Sacrifice helps.",
        ),
        Text::new(
            "上六：困于葛藟，于臲卼，曰動悔。有悔，征吉。",
            "Tangled in vines on unsteady ground, you say, “If I move, I'll regret it.” Once regret comes, moving on brings luck.",
        ),
    ],
    all_moving: None,
};
