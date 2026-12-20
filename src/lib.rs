//! 周易 · The Book of Changes. Lines are numbered from the bottom.
//!
//! ```
//! use iching_rs::lookup;
//! let fu = lookup(24).unwrap();
//! assert_eq!(fu.name.zh, "復");
//! assert_eq!(fu.change(&[1]).unwrap().name.zh, "坤");
//! ```
mod hexagrams;
pub use hexagrams::ALL;

/// 中文原文与英文释义 / Original Chinese and an English gloss.
#[derive(Debug, Clone, Copy)]
pub struct Text {
    pub zh: &'static str,
    pub en: &'static str,
}

impl Text {
    const fn new(zh: &'static str, en: &'static str) -> Self {
        Self { zh, en }
    }
}

/// 卦象与经文 / A six-line figure and its core text.
#[derive(Debug)]
pub struct Hexagram {
    pub number: u8,
    pub symbol: char,
    pub name: Text,
    pub pinyin: &'static str,
    /// 初爻为最低位，阳为 1 / Bit zero is the bottom line; one means yang.
    pub bits: u8,
    pub judgment: Text,
    /// 初爻至上爻 / Bottom to top.
    pub lines: [Text; 6],
    /// 乾用九、坤用六 / Special text for all moving lines in Qian or Kun.
    pub all_moving: Option<Text>,
}

/// 文王卦序 / King Wen number, 1 through 64.
pub fn lookup(number: u8) -> Option<&'static Hexagram> {
    ALL.get(usize::from(number.checked_sub(1)?))
}

/// 按六爻阴阳查卦 / Look up a six-bit pattern.
pub fn from_bits(bits: u8) -> Option<&'static Hexagram> {
    ALL.iter().find(|h| h.bits == bits)
}

impl Hexagram {
    /// 上卦、下卦 / Upper and lower trigrams, in that order.
    pub fn trigrams(&self) -> (Text, Text) {
        const NAMES: [Text; 8] = [
            Text::new("坤地", "Earth"),
            Text::new("震雷", "Thunder"),
            Text::new("坎水", "Water"),
            Text::new("兌澤", "Lake"),
            Text::new("艮山", "Mountain"),
            Text::new("離火", "Fire"),
            Text::new("巽風", "Wind"),
            Text::new("乾天", "Heaven"),
        ];
        let n = usize::from(self.bits);
        (NAMES[(n >> 3) & 7], NAMES[n & 7])
    }

    /// 动爻变卦 / Flip distinct positions 1–6. Reject duplicates or invalid positions.
    pub fn change(&self, positions: &[u8]) -> Option<&'static Hexagram> {
        let mut mask = 0;
        for &p in positions {
            if !(1..=6).contains(&p) {
                return None;
            }
            let bit = 1 << (p - 1);
            if mask & bit != 0 {
                return None;
            }
            mask |= bit;
        }
        from_bits(self.bits ^ mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_matches_patterns() {
        for (i, h) in ALL.iter().enumerate() {
            assert_eq!(h.number as usize, i + 1);
            assert_eq!(h.symbol as usize, 0x4dc0 + i);
            assert_eq!(from_bits(h.bits).unwrap().number, h.number);
            assert_eq!(h.all_moving.is_some(), i < 2);
            for text in [h.name, h.judgment]
                .iter()
                .chain(&h.lines)
                .chain(&h.all_moving)
            {
                assert!(!text.zh.is_empty() && !text.en.is_empty());
            }
            for (j, line) in h.lines.iter().enumerate() {
                let label = &line.zh[..6]; // Two Chinese characters in UTF-8.
                assert!(
                    label.contains(if h.bits & (1 << j) == 0 { '六' } else { '九' }),
                    "{}: {label}",
                    h.name.zh
                );
                assert!(label.contains(['初', '二', '三', '四', '五', '上'][j]));
            }
        }
    }

    #[test]
    fn every_change_is_reversible() {
        for h in &ALL {
            for mask in 0..64 {
                let positions: Vec<_> = (1..=6).filter(|p| mask & (1 << (p - 1)) != 0).collect();
                let changed = h.change(&positions).unwrap();
                assert_eq!(changed.bits, h.bits ^ mask);
                assert_eq!(changed.change(&positions).unwrap().number, h.number);
            }
        }
    }

    #[test]
    fn known_changes_and_boundaries() {
        let kun = lookup(2).unwrap();
        assert_eq!(kun.change(&[1]).unwrap().number, 24);
        assert_eq!(kun.change(&[6]).unwrap().number, 23);
        assert_eq!(kun.change(&[1, 3, 5]).unwrap().number, 63);
        assert!(lookup(0).is_none() && lookup(65).is_none() && from_bits(64).is_none());
        for bad in [&[0][..], &[7], &[1, 1]] {
            assert!(kun.change(bad).is_none());
        }
    }
}
