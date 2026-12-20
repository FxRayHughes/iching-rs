//! ䷃ 04 蒙 · Meng — Youthful Folly
//! 山上水下 · https://zh.wikisource.org/wiki/周易/蒙
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 4,
    symbol: '䷃',
    name: Text::new("蒙", "Youthful Folly"),
    pinyin: "Meng",
    bits: 0b100_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "蒙：亨。匪我求童蒙，童蒙求我。初筮告，再三瀆，瀆則不告。利貞。",
        "Success. I do not seek the young novice; the novice seeks me. I answer the first casting. Repeated requests show disrespect, and I give no further answer. Hold firm.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：發蒙，利用刑人，用說桎梏，以往吝。",
            "To teach the ignorant, apply discipline, then remove the shackles. Going further brings shame.",
        ),
        Text::new(
            "九二：包蒙吉，納婦吉，子克家。",
            "Patience with ignorance brings good fortune, as does taking a wife. The son can manage the household.",
        ),
        Text::new(
            "六三：勿用取女，見金夫，不有躬，无攸利。",
            "Do not marry this woman. At the sight of a wealthy man she loses command of herself. Nothing favors it.",
        ),
        Text::new("六四：困蒙，吝。", "Trapped in ignorance. Humiliation."),
        Text::new("六五：童蒙，吉。", "A young beginner. Good fortune."),
        Text::new(
            "上九：擊蒙，不利為寇，利禦寇。",
            "Strike at ignorance. Repel raiders rather than become one.",
        ),
    ],
    all_moving: None,
};
