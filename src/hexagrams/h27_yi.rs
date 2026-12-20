//! ䷚ 27 頤 · Yi — Nourishment
//! 山上雷下 · https://zh.wikisource.org/wiki/周易/頤
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 27,
    symbol: '䷚',
    name: Text::new("頤", "Nourishment"),
    pinyin: "Yi",
    bits: 0b100_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "頤：貞吉。觀頤，自求口實。",
        "Steadfastness brings good fortune. Observe how people feed themselves and what you seek to fill your own mouth.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：舍爾靈龜，觀我朵頤，凶。",
            "You abandon your sacred tortoise and watch me, your jaw hanging open. Misfortune.",
        ),
        Text::new(
            "六二：顛頤，拂經，于丘頤，征凶。",
            "Seek food from below, against the usual order, then on the hill. Going forward brings misfortune.",
        ),
        Text::new(
            "六三：拂頤，貞凶，十年勿用，无攸利。",
            "Defy the way of nourishment. Persistence brings misfortune. Take no action for ten years. Nothing helps.",
        ),
        Text::new(
            "六四：顛頤吉，虎視眈眈，其欲逐逐，无咎。",
            "Seeking food from below brings good fortune. A tiger stares intently, appetite keen as ever. No blame.",
        ),
        Text::new(
            "六五：拂經，居貞吉，不可涉大川。",
            "Go against the usual order. Stay put and stand firm for good fortune. Do not cross the great river.",
        ),
        Text::new(
            "上九：由頤，厲吉，利涉大川。",
            "Others look to you for food. Danger, yet good fortune. It pays to cross the great river.",
        ),
    ],
    all_moving: None,
};
