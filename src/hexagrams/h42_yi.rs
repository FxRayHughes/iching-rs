//! ䷩ 42 益 · Yi — Increase
//! 風上雷下 · https://zh.wikisource.org/wiki/周易/益
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 42,
    symbol: '䷩',
    name: Text::new("益", "Increase"),
    pinyin: "Yi",
    bits: 0b110_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "益：利有攸往。利涉大川。",
        "It pays to set out and cross the great river.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：利用為大作，元吉，无咎。",
            "Undertake great works. Supreme good fortune, no blame.",
        ),
        Text::new(
            "六二：或益之，十朋之龜弗克違，永貞吉。王用享于帝，吉。",
            "Someone brings a gift that even a tortoise worth ten strings of shells cannot gainsay. Lasting devotion brings luck. The king offers sacrifice to heaven and fares well.",
        ),
        Text::new(
            "六三：益之用凶事，无咎。有孚中行，告公用圭。",
            "Gain comes through calamity. No blame. Act sincerely, keep to the middle way and report to the duke with a jade tablet.",
        ),
        Text::new(
            "六四：中行，告公從。利用為依遷國。",
            "Keep to the middle way. The duke accepts your report. Rely on his support to move the capital.",
        ),
        Text::new(
            "九五：有孚惠心，勿問元吉。有孚惠我德。",
            "A sincere and generous heart need not ask: supreme good fortune. Others truly appreciate my kindness.",
        ),
        Text::new(
            "上九：莫益之，或擊之，立心勿恆，凶。",
            "No one helps; someone strikes. A fickle heart brings disaster.",
        ),
    ],
    all_moving: None,
};
