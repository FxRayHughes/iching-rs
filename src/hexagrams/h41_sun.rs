//! ䷨ 41 損 · Sun — Decrease
//! 山上澤下 · https://zh.wikisource.org/wiki/周易/損
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 41,
    symbol: '䷨',
    name: Text::new("損", "Decrease"),
    pinyin: "Sun",
    bits: 0b100_011,
    // 卦辭 / Judgment
    judgment: Text::new(
        "損：有孚，元吉。无咎，可貞，利有攸往。曷之用？二簋可用享。",
        "Sincerity brings supreme good fortune without blame. Hold firm and go ahead. What offering will do? Two bowls of grain suffice.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：祀事遄往，无咎，酌損之。",
            "Hasten away after the rites. No blame. Weigh how much to give up.",
        ),
        Text::new(
            "九二：利貞，征凶，弗損益之。",
            "Stand firm; marching out brings disaster. Help others without diminishing yourself.",
        ),
        Text::new(
            "六三：三人行，則損一人；一人行，則得其友。",
            "Three travel together and lose one. A lone traveler gains a friend.",
        ),
        Text::new(
            "六四：損其疾，使遄有喜，无咎。",
            "Ease the illness and joy comes swiftly. No blame.",
        ),
        Text::new(
            "六五：或益之，十朋之龜弗克違，元吉。",
            "Someone brings a gift that even a tortoise worth ten strings of shells cannot gainsay. Supreme good fortune.",
        ),
        Text::new(
            "上九：弗損益之，无咎，貞吉，利有攸往，得臣无家。",
            "Give without diminishing yourself. No blame. Steadiness brings luck. Go ahead and gain a servant with no household ties.",
        ),
    ],
    all_moving: None,
};
