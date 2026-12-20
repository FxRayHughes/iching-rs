//! ䷳ 52 艮 · Gen — Keeping Still
//! 山上山下 · https://zh.wikisource.org/wiki/周易/艮
use crate::{Hexagram, Text};

pub(super) const GUA: Hexagram = Hexagram {
    number: 52,
    symbol: '䷳',
    name: Text::new("艮", "Keeping Still"),
    pinyin: "Gen",
    bits: 0b100_100,
    // 卦辭 / Judgment
    judgment: Text::new(
        "艮：艮其背，不獲其身，行其庭，不見其人，无咎。",
        "Still the back until the body slips from awareness. Cross the courtyard without seeing anyone. No blame.",
    ),
    // 爻辭，自下而上 / Lines, bottom to top
    lines: [
        Text::new(
            "初六：艮其趾，无咎，利永貞。",
            "Still the toes. No blame. Lasting steadfastness helps.",
        ),
        Text::new(
            "六二：艮其腓，不拯其隨，其心不快。",
            "Still the calves. You cannot save the one you follow; your heart is uneasy.",
        ),
        Text::new(
            "九三：艮其限，裂其夤，厲閽心。",
            "Lock the waist and tear the muscles along the spine. Danger smothers the heart.",
        ),
        Text::new("六四：艮其身，无咎。", "Still the body. No blame."),
        Text::new(
            "六五：艮其輔，言有孚，悔亡。",
            "Still the jaws. Words ring true; regret fades.",
        ),
        Text::new(
            "上九：敦艮，吉。",
            "Deep, settled stillness brings good fortune.",
        ),
    ],
    all_moving: None,
};
