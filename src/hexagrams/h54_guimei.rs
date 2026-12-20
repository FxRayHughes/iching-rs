//! ䷵ 54 歸妹 · GuiMei — The Marrying Maiden
//! 雷上澤下 · https://zh.wikisource.org/wiki/周易/歸妹
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 54,
    symbol: '䷵',
    name: Text::new("歸妹", "The Marrying Maiden"),
    pinyin: "GuiMei",
    bits: 0b001_011,
    // 卦辭 / Judgment
    judgment: Text::new(
        "歸妹：征凶，无攸利。",
        "Going ahead brings misfortune. Nothing favors the venture.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：歸妹以娣，跛能履，征吉。",
            "The younger sister marries as a secondary bride. Even the lame can walk. Going ahead brings good fortune.",
        ),
        Text::new(
            "九二：眇能視，利幽人之貞。",
            "Even one dim eye can see. The steadfastness of a recluse helps.",
        ),
        Text::new(
            "六三：歸妹以須，反歸以娣。",
            "The younger sister waits to wed, then returns to marry as a secondary bride.",
        ),
        Text::new(
            "九四：歸妹愆期，遲歸有時。",
            "The younger sister misses the wedding date. Though delayed, her marriage has its season.",
        ),
        Text::new(
            "六五：帝乙歸妹，其君之袂，不如其娣之袂良，月幾望，吉。",
            "The king gives his younger sister in marriage. Her sleeves are less fine than her attendant's. The moon is nearly full. Good fortune.",
        ),
        Text::new(
            "上六：女承筐无實，士刲羊无血，无攸利。",
            "The woman holds an empty basket; the man cuts the sheep but draws no blood. Nothing is favorable.",
        ),
    ],
    all_moving: None,
};
