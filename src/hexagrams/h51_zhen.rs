//! ䷲ 51 震 · Zhen — Thunder
//! 雷上雷下 · https://zh.wikisource.org/wiki/周易/震
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 51,
    symbol: '䷲',
    name: Text::new("震", "Thunder"),
    pinyin: "Zhen",
    bits: 0b001_001,
    // 卦辭 / Judgment
    judgment: Text::new(
        "震：亨。震來虩虩，笑言啞啞。震驚百里，不喪匕鬯。",
        "Success. Thunder brings trembling, then laughter and talk. A hundred leagues quake, yet neither ladle nor sacred wine is lost.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：震來虩虩，後笑言啞啞，吉。",
            "Thunder brings trembling, then laughter and talk. Good fortune.",
        ),
        Text::new(
            "六二：震來厲，億喪貝，躋于九陵，勿逐，七日得。",
            "Thunder brings danger. A fortune in shells is lost. Climb the nine hills. Give no chase; in seven days the shells return.",
        ),
        Text::new(
            "六三：震蘇蘇，震行无眚。",
            "Thunder leaves you shaken. Act on the shock and escape harm.",
        ),
        Text::new("九四：震遂泥。", "The shock sinks into mud."),
        Text::new(
            "六五：震往來厲，億无喪，有事。",
            "Thunder comes and goes. Danger, but no great loss. Work remains.",
        ),
        Text::new(
            "上六：震索索，視矍矍，征凶。震不于其躬，于其鄰，无咎。婚媾有言。",
            "Trembling, eyes darting. To advance brings misfortune. If the shock strikes your neighbor, not you, no blame. The in-laws grumble.",
        ),
    ],
    all_moving: None,
};
