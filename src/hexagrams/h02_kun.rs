//! ䷁ 02 坤 · Kun — The Receptive
//! 地上地下 · https://zh.wikisource.org/wiki/周易/坤
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 2,
    symbol: '䷁',
    name: Text::new("坤", "The Receptive"),
    pinyin: "Kun",
    bits: 0b000_000,
    // 卦辭 / Judgment
    judgment: Text::new(
        "坤：元亨。利牝馬之貞。君子有攸往，先迷後得主。利西南得朋，東北喪朋。安貞，吉。",
        "Great success. A mare’s constancy serves well. The noble traveler loses the way in front but finds a guide by following. Gain friends southwest, lose them northeast. Quiet resolve brings good fortune.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：履霜，堅冰至。",
            "Underfoot, frost. Hard ice is coming.",
        ),
        Text::new(
            "六二：直方大，不習无不利。",
            "Straight, square, and vast. Even without practice, all goes well.",
        ),
        Text::new(
            "六三：含章，可貞。或從王事，无成有終。",
            "Keep your gifts hidden and hold firm. In royal service, finish the work without claiming credit.",
        ),
        Text::new(
            "六四：括囊，无咎无譽。",
            "Tie the sack shut. Neither blame nor praise.",
        ),
        Text::new("六五：黃裳，元吉。", "A yellow skirt. Great good fortune."),
        Text::new(
            "上六：龍戰于野，其血玄黃。",
            "Dragons fight in the wilds. Their blood is dark and yellow.",
        ),
    ],
    all_moving: Some(Text::new(
        "用六：利永貞。",
        "Lasting steadfastness brings advantage.",
    )),
};
