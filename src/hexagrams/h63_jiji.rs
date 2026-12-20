//! ䷾ 63 既濟 · JiJi — After Completion
//! 水上火下 · https://zh.wikisource.org/wiki/周易/既濟
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 63,
    symbol: '䷾',
    name: Text::new("既濟", "After Completion"),
    pinyin: "JiJi",
    bits: 0b010_101,
    // 卦辭 / Judgment
    judgment: Text::new(
        "既濟：亨小。利貞。初吉終亂。",
        "Success in small things. Steadfastness helps. Good fortune at first, disorder at the end.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初九：曳其輪，濡其尾，无咎。",
            "Drag the wheel back and wet the tail. No blame.",
        ),
        Text::new(
            "六二：婦喪其茀，勿逐，七日得。",
            "A woman loses her carriage curtain. Give no chase; in seven days she gets it back.",
        ),
        Text::new(
            "九三：高宗伐鬼方，三年克之，小人勿用。",
            "The high king campaigns against the northern tribes and conquers them in three years. Do not employ petty people.",
        ),
        Text::new(
            "六四：繻有衣袽，終日戒。",
            "Keep rags ready to plug leaks. Stay alert all day.",
        ),
        Text::new(
            "九五：東鄰殺牛，不如西鄰之禴祭，實受其福。",
            "The eastern neighbor slaughters an ox, yet the western neighbor's simple offering wins the real blessing.",
        ),
        Text::new("上六：濡其首，厲。", "The head goes under. Danger."),
    ],
    all_moving: None,
};
