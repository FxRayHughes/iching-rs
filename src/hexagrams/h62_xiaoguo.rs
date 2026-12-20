//! ䷽ 62 小過 · XiaoGuo — Small Excess
//! 雷上山下 · https://zh.wikisource.org/wiki/周易/小過
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 62,
    symbol: '䷽',
    name: Text::new("小過", "Small Excess"),
    pinyin: "XiaoGuo",
    bits: 0b001_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "小過：亨。利貞。可小事，不可大事。飛鳥遺之音，不宜上宜下，大吉。",
        "Success. Steadfastness helps. Undertake small things, not great ones. A bird flies past, leaving its call. Descend rather than climb. Great good fortune.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：飛鳥以凶。",
            "The bird takes flight and meets misfortune.",
        ),
        Text::new(
            "六二：過其祖，遇其妣；不及其君，遇其臣；无咎。",
            "Pass the grandfather and meet the grandmother. Fall short of the ruler and meet the minister. No blame.",
        ),
        Text::new(
            "九三：弗過防之，從或戕之，凶。",
            "Without extra precautions, someone following may strike you down. Misfortune.",
        ),
        Text::new(
            "九四：无咎，弗過遇之。往厲必戒，勿用永貞。",
            "No blame. Meet it without going too far. To go on is dangerous; beware. Do not persist forever.",
        ),
        Text::new(
            "六五：密雲不雨，自我西郊，公弋取彼在穴。",
            "Dense clouds from our western outskirts, but no rain. The lord takes game in its cave with a tethered arrow.",
        ),
        Text::new(
            "上六：弗遇過之，飛鳥離之，凶，是謂災眚。",
            "You overshoot and miss the meeting. The flying bird is caught in a net. Misfortune. This is calamity indeed.",
        ),
    ],
    all_moving: None,
};
