//! ䷧ 40 解 · Xie — Release
//! 雷上水下 · https://zh.wikisource.org/wiki/周易/解
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 40,
    symbol: '䷧',
    name: Text::new("解", "Release"),
    pinyin: "Xie",
    bits: 0b001_010,
    // 卦辭 / Judgment
    judgment: Text::new(
        "解：利西南，无所往，其來復吉。有攸往，夙吉。",
        "The southwest is favorable. With nowhere to go, return for good fortune. If duty calls, an early start brings luck.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new("初六：无咎。", "No blame."),
        Text::new(
            "九二：田獲三狐，得黃矢，貞吉。",
            "The hunt yields three foxes and a yellow arrow. Steadfastness brings luck.",
        ),
        Text::new(
            "六三：負且乘，致寇至，貞吝。",
            "Riding in a carriage with a load on your back invites robbers. Persist and face disgrace.",
        ),
        Text::new(
            "九四：解而拇，朋至斯孚。",
            "Free your big toe. Friends come and trust follows.",
        ),
        Text::new(
            "六五：君子惟有解，吉；有孚于小人。",
            "The noble find release and fare well. Even the petty show their trust.",
        ),
        Text::new(
            "上六：公用射隼，于高墉之上，獲之，无不利。",
            "The duke shoots a falcon atop a high wall and takes it. All goes well.",
        ),
    ],
    all_moving: None,
};
