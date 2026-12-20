//! ䷗ 24 復 · Fu — Return
//! 地上雷下 · https://zh.wikisource.org/wiki/周易/復
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 24,
    symbol: '䷗',
    name: Text::new("復", "Return"),
    pinyin: "Fu",
    bits: 0b000_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "復：亨。出入无疾，朋來无咎。反復其道，七日來復，利有攸往。",
        "Success. Come and go unharmed. Friends arrive without blame. The path circles back; in seven days comes the return. It pays to set out.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：不遠復，无祇悔，元吉。",
            "Turn back before going far. No cause for regret. Great good fortune.",
        ),
        Text::new("六二：休復，吉。", "A welcome return. Good fortune."),
        Text::new(
            "六三：頻復，厲无咎。",
            "Turning back again and again. Danger, but no blame.",
        ),
        Text::new(
            "六四：中行獨復。",
            "Walk among the others but turn back alone.",
        ),
        Text::new("六五：敦復，无悔。", "Return wholeheartedly. No regret."),
        Text::new(
            "上六：迷復，凶，有災眚。用行師，終有大敗，以其國君，凶；至于十年，不克征。",
            "Lose the way back. Misfortune and calamity. Send out an army and it ends in crushing defeat, disastrous for the ruler. No campaign is possible for ten years.",
        ),
    ],
    all_moving: None,
};
