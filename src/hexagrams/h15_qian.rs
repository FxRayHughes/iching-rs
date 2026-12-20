//! ䷎ 15 謙 · Qian — Modesty
//! 地上山下 · https://zh.wikisource.org/wiki/周易/謙
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 15,
    symbol: '䷎',
    name: Text::new("謙", "Modesty"),
    pinyin: "Qian",
    bits: 0b000_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "謙：亨，君子有終。",
        "Success. The noble one sees things through.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：謙謙君子，用涉大川，吉。",
            "The deeply humble noble one crosses the great river. Good fortune.",
        ),
        Text::new(
            "六二：鳴謙，貞吉。",
            "Humility makes itself heard. Steadfastness brings good fortune.",
        ),
        Text::new(
            "九三：勞謙君子，有終吉。",
            "The noble one works hard and stays humble, seeing things through. Good fortune.",
        ),
        Text::new(
            "六四：无不利，撝謙。",
            "Show humility in action. All goes well.",
        ),
        Text::new(
            "六五：不富，以其鄰，利用侵伐，无不利。",
            "Without wealth, rally your neighbors. A punitive attack is favorable. All goes well.",
        ),
        Text::new(
            "上六：鳴謙，利用行師，征邑國。",
            "Humility makes itself heard. Favorable to march the army against one’s own towns and lands.",
        ),
    ],
    all_moving: None,
};
