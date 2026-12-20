//! ䷿ 64 未濟 · WeiJi — Before Completion
//! 火上水下 · https://zh.wikisource.org/wiki/周易/未濟
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 64,
    symbol: '䷿',
    name: Text::new("未濟", "Before Completion"),
    pinyin: "WeiJi",
    bits: 0b101_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "未濟：亨。小狐汔濟，濡其尾，无攸利。",
        "Success. A young fox nearly makes it across but wets its tail. Nothing is favorable.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new("初六：濡其尾，吝。", "The tail gets wet. Humiliation."),
        Text::new(
            "九二：曳其輪，貞吉。",
            "Drag the wheel back. Steadfastness brings good fortune.",
        ),
        Text::new(
            "六三：未濟，征凶，利涉大川。",
            "Not yet across. Advancing brings misfortune, yet crossing the great river is favorable.",
        ),
        Text::new(
            "九四：貞吉，悔亡，震用伐鬼方，三年有賞于大國。",
            "Steadfastness brings good fortune; regret fades. March in force against the northern tribes. In three years the great realm grants rewards.",
        ),
        Text::new(
            "六五：貞吉，无悔，君子之光，有孚，吉。",
            "Steadfastness brings good fortune. No regret. The noble one's light inspires trust. Good fortune.",
        ),
        Text::new(
            "上九：有孚于飲酒，无咎，濡其首，有孚失是。",
            "Drink wine in good faith. No blame. Once the head goes under, even good faith loses its way.",
        ),
    ],
    all_moving: None,
};
