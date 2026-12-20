//! ䷤ 37 家人 · JiaRen — The Family
//! 風上火下 · https://zh.wikisource.org/wiki/周易/家人
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 37,
    symbol: '䷤',
    name: Text::new("家人", "The Family"),
    pinyin: "JiaRen",
    bits: 0b110_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "家人：利女貞。",
        "A woman's steadfastness benefits the household.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：閑有家，悔亡。",
            "Set bounds within the home and regret fades.",
        ),
        Text::new(
            "六二：无攸遂，在中饋，貞吉。",
            "Pursue no separate aims; tend the meals at home. Steadiness brings luck.",
        ),
        Text::new(
            "九三：家人嗃嗃，悔厲吉；婦子嘻嘻，終吝。",
            "Stern voices at home bring regret and danger, yet good fortune. Wife and children giggling end in disgrace.",
        ),
        Text::new(
            "六四：富家，大吉。",
            "Enrich the household. Great good fortune.",
        ),
        Text::new(
            "九五：王假有家，勿恤。吉。",
            "The king comes to the household. Have no fear; good fortune.",
        ),
        Text::new(
            "上九：有孚威如，終吉。",
            "Trust and dignity bring good fortune in the end.",
        ),
    ],
    all_moving: None,
};
