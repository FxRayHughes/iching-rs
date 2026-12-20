//! ䷐ 17 隨 · Sui — Following
//! 澤上雷下 · https://zh.wikisource.org/wiki/周易/隨
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 17,
    symbol: '䷐',
    name: Text::new("隨", "Following"),
    pinyin: "Sui",
    bits: 0b011_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "隨：元亨。利貞。无咎。",
        "Great success. Steadfastness pays. No blame.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：官有渝，貞吉。出門交有功。",
            "Your duties change. Steadfastness brings good fortune. Go out and meet others to get things done.",
        ),
        Text::new(
            "六二：係小子，失丈夫。",
            "Cling to the boy and lose the grown man.",
        ),
        Text::new(
            "六三：係丈夫，失小子。隨，有求得利，居貞。",
            "Cling to the man and lose the boy. Follow him and gain what you seek. Stand firm where you are.",
        ),
        Text::new(
            "九四：隨有獲，貞凶。有孚在道，以明，何咎。",
            "Following brings gains, but persistence brings misfortune. Walk the path in good faith and clear sight. What blame can there be?",
        ),
        Text::new(
            "九五：孚于嘉，吉。",
            "Trust in what is good brings good fortune.",
        ),
        Text::new(
            "上六：拘係之，乃從維之。王用亨于西山。",
            "They bind him fast, then rope him to them. The king makes an offering on the western mountain.",
        ),
    ],
    all_moving: None,
};
