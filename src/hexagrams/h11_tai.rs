//! ䷊ 11 泰 · Tai — Peace
//! 地上天下 · https://zh.wikisource.org/wiki/周易/泰
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 11,
    symbol: '䷊',
    name: Text::new("泰", "Peace"),
    pinyin: "Tai",
    bits: 0b000_111,
    // 卦辭 / Judgment
    judgment: Text::new(
        "泰：小往大來，吉亨。",
        "The small departs, the great arrives. Good fortune and success.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：拔茅茹以其彙，征吉。",
            "Pull up one tuft of grass and its tangled roots bring others with it. Advancing brings good fortune.",
        ),
        Text::new(
            "九二：包荒。用馮河，不遐遺；朋亡。得尚于中行。",
            "Embrace the uncultivated. Wade the river. Forget no one far away; set aside favoritism. The middle course wins esteem.",
        ),
        Text::new(
            "九三：无平不陂，无往不復，艱貞无咎。勿恤其孚，于食有福。",
            "Every plain slopes; whatever goes returns. Hold firm in hardship without blame. Do not fret over trust. Enjoy the blessing of food.",
        ),
        Text::new(
            "六四：翩翩，不富以其鄰；不戒以孚。",
            "They flutter down with their neighbors, needing no wealth or warnings to trust one another.",
        ),
        Text::new(
            "六五：帝乙歸妹，以祉，元吉。",
            "The emperor gives his younger sister in marriage. Blessings and great good fortune.",
        ),
        Text::new(
            "上六：城復于隍，勿用師，自邑告命，貞吝。",
            "The city wall falls back into the moat. Do not deploy the army. Issue orders from your own town. Persistence brings shame.",
        ),
    ],
    all_moving: None,
};
