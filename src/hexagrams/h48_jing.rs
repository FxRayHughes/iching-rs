//! ䷯ 48 井 · Jing — The Well
//! 水上風下 · https://zh.wikisource.org/wiki/周易/井
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 48,
    symbol: '䷯',
    name: Text::new("井", "The Well"),
    pinyin: "Jing",
    bits: 0b010_110,
    // 卦辭 / Judgment
    judgment: Text::new(
        "井：改邑不改井，无喪无得，往來井井。汔至亦未繘井。羸其瓶，凶。",
        "The town moves, the well stays. Neither gain nor loss; people come and go to draw water. Almost up, the pitcher breaks before the rope clears the well. Misfortune.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：井泥不食，舊井无禽。",
            "The water is muddy and undrinkable. Even birds shun the old well.",
        ),
        Text::new(
            "九二：井谷射鮒，瓮敝漏。",
            "Down in the well you shoot at little fish. The cracked jar leaks.",
        ),
        Text::new(
            "九三：井渫不食，為我心惻，可用汲，王明，並受其福。",
            "The well is clean, yet no one drinks. My heart aches. Draw the water! Under a wise king all share the blessing.",
        ),
        Text::new(
            "六四：井甃，无咎。",
            "Line the well with masonry. No blame.",
        ),
        Text::new(
            "九五：井冽，寒泉食。",
            "The well runs clear. Drink from the cold spring.",
        ),
        Text::new(
            "上六：井收勿幕，有孚元吉。",
            "Draw freely and leave the well uncovered. Trust brings supreme good fortune.",
        ),
    ],
    all_moving: None,
};
