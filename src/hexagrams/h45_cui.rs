//! ䷬ 45 萃 · Cui — Gathering
//! 澤上地下 · https://zh.wikisource.org/wiki/周易/萃
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 45,
    symbol: '䷬',
    name: Text::new("萃", "Gathering"),
    pinyin: "Cui",
    bits: 0b011_000,
    // 卦辭 / Judgment
    judgment: Text::new(
        "萃：王假有廟，利見大人，亨。利貞。用大牲吉，利有攸往。",
        "The king enters the ancestral temple. Seek a great person and succeed. Hold firm. A large sacrificial animal brings luck. It pays to set out.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：有孚不終，乃亂乃萃，若號一握為笑，勿恤，往无咎。",
            "Trust falters; confusion gives way to gathering. Call out and a clasp of hands brings laughter. Fear not; go ahead without blame.",
        ),
        Text::new(
            "六二：引吉，无咎，孚乃利用禴。",
            "Let yourself be drawn in. Good fortune, no blame. With sincerity, a modest offering suffices.",
        ),
        Text::new(
            "六三：萃如，嗟如，无攸利，往无咎，小吝。",
            "Gathering with sighs brings no advantage. Go on without blame, though a little embarrassed.",
        ),
        Text::new("九四：大吉，无咎。", "Great good fortune. No blame."),
        Text::new(
            "九五：萃有位，无咎。匪孚，元永貞，悔亡。",
            "You gather people by rank. No blame. If trust is lacking, hold fast from the outset and regret fades.",
        ),
        Text::new(
            "上六：齎資涕洟，无咎。",
            "Sighs and sobs, tears and a running nose. No blame.",
        ),
    ],
    all_moving: None,
};
