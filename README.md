# ䷀ 易经 · The Book of Changes in Rust

> 反復其道，七日來復。<br>
> The path turns back on itself. On the seventh day comes return. — [復 · Return](src/hexagrams/h24_fu.rs)

一卦一个 Rust 文件，按文王卦序排列。六十四条卦辞、三百八十四条爻辞，另收乾卦用九、坤卦用六。每条中文经文配有英文释义。无第三方依赖，编译后可离线使用。

One Rust module per hexagram, in King Wen order. The library and CLI include 64 judgments, 384 line texts and the two special readings for Qian and Kun. Every passage pairs the Chinese text with a short English gloss. No external dependencies or network access at runtime.

## 运行 · Run

安装稳定版 Rust（支持 2024 edition）后，在仓库根目录运行：<br>
With stable Rust supporting edition 2024, run from the repository root:

```sh
cargo run -- --list       # 六十四卦 / List all hexagrams
cargo run -- 24           # 地雷復 / Return, Earth over Thunder
cargo run -- 24 1         # 復初九动，之坤 / Flip the bottom line: Return → The Receptive
cargo run -- 1 1 3 5      # 多爻同变 / Change several lines at once
cargo test
```

卦图上方为上爻，下方为初爻。动爻以 `*` 标出，爻位从下往上数 1–6，不可重复。程序展示本卦经文和之卦卦辞，不替读者选取占断规则。

The diagram has line 6 at the top. Number moving lines from the bottom (1–6), without duplicates. An asterisk marks each moving line. The CLI shows the original text and the resulting judgment, leaving interpretation to the reader.

## 变卦 · Changing lines

```rust
use iching_rs::{lookup, from_bits};

let fu = lookup(24).unwrap();
assert_eq!(fu.bits, 0b000_001); // 坤上震下 / Earth over Thunder
assert_eq!(fu.change(&[1]).unwrap().name.zh, "坤");
assert_eq!(from_bits(0b111_111).unwrap().name.en, "The Creative");
```

阳为 `1`，阴为 `0`。最低位对应初爻，低三位为下卦，高三位为上卦。把动爻对应的位取反，即得之卦。卦序不是二进制值。

Yang is `1`, yin is `0`. The low three bits encode the lower trigram; the least significant bit is line 1. Flip the selected bits to obtain the new figure. The King Wen number is not the bit pattern.

## 底本与范围 · Text and scope

中文经文取自[维基文库《周易》](https://zh.wikisource.org/wiki/周易)各卦页面（各模块头部附原页链接）。合并坤卦分段，略去异文注释和页面标签。古代原文属公有领域；维基文库编者的标点、整理等如涉及版权，依 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) 署名并相同方式共享。英文为本项目撰写的简释，并非逐字校译。未收《彖传》《象传》等传文。

Chinese passages follow the individual pages of [Zhouyi on Chinese Wikisource](https://zh.wikisource.org/wiki/周易), linked in each module. Kun's split judgment is joined; variant notes and page labels are omitted. The ancient text is public domain. Copyrightable editorial contributions by Wikisource contributors remain under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The English glosses are original, interpretive summaries, not a critical translation. The commentaries known as the Ten Wings are outside this edition.

## 卦序 · Index

| # | 卦 · Source | 拼音 · Pinyin | English | 上 / 下 · Upper / Lower |
|---:|---|---|---|---|
| 01 | [䷀ 乾](src/hexagrams/h01_qian.rs) | Qian | The Creative | 天 / 天 |
| 02 | [䷁ 坤](src/hexagrams/h02_kun.rs) | Kun | The Receptive | 地 / 地 |
| 03 | [䷂ 屯](src/hexagrams/h03_zhun.rs) | Zhun | Difficulty at the Beginning | 水 / 雷 |
| 04 | [䷃ 蒙](src/hexagrams/h04_meng.rs) | Meng | Youthful Folly | 山 / 水 |
| 05 | [䷄ 需](src/hexagrams/h05_xu.rs) | Xu | Waiting | 水 / 天 |
| 06 | [䷅ 訟](src/hexagrams/h06_song.rs) | Song | Conflict | 天 / 水 |
| 07 | [䷆ 師](src/hexagrams/h07_shi.rs) | Shi | The Army | 地 / 水 |
| 08 | [䷇ 比](src/hexagrams/h08_bi.rs) | Bi | Holding Together | 水 / 地 |
| 09 | [䷈ 小畜](src/hexagrams/h09_xiaoxu.rs) | XiaoXu | Small Restraint | 風 / 天 |
| 10 | [䷉ 履](src/hexagrams/h10_lv.rs) | Lü | Treading | 天 / 澤 |
| 11 | [䷊ 泰](src/hexagrams/h11_tai.rs) | Tai | Peace | 地 / 天 |
| 12 | [䷋ 否](src/hexagrams/h12_pi.rs) | Pi | Standstill | 天 / 地 |
| 13 | [䷌ 同人](src/hexagrams/h13_tongren.rs) | TongRen | Fellowship | 天 / 火 |
| 14 | [䷍ 大有](src/hexagrams/h14_dayou.rs) | DaYou | Great Possession | 火 / 天 |
| 15 | [䷎ 謙](src/hexagrams/h15_qian.rs) | Qian | Modesty | 地 / 山 |
| 16 | [䷏ 豫](src/hexagrams/h16_yu.rs) | Yu | Enthusiasm | 雷 / 地 |
| 17 | [䷐ 隨](src/hexagrams/h17_sui.rs) | Sui | Following | 澤 / 雷 |
| 18 | [䷑ 蠱](src/hexagrams/h18_gu.rs) | Gu | Repairing Decay | 山 / 風 |
| 19 | [䷒ 臨](src/hexagrams/h19_lin.rs) | Lin | Approach | 地 / 澤 |
| 20 | [䷓ 觀](src/hexagrams/h20_guan.rs) | Guan | Contemplation | 風 / 地 |
| 21 | [䷔ 噬嗑](src/hexagrams/h21_shihe.rs) | ShiHe | Biting Through | 火 / 雷 |
| 22 | [䷕ 賁](src/hexagrams/h22_bi.rs) | Bi | Grace | 山 / 火 |
| 23 | [䷖ 剝](src/hexagrams/h23_bo.rs) | Bo | Splitting Apart | 山 / 地 |
| 24 | [䷗ 復](src/hexagrams/h24_fu.rs) | Fu | Return | 地 / 雷 |
| 25 | [䷘ 无妄](src/hexagrams/h25_wuwang.rs) | WuWang | Innocence | 天 / 雷 |
| 26 | [䷙ 大畜](src/hexagrams/h26_daxu.rs) | DaXu | Great Restraint | 山 / 天 |
| 27 | [䷚ 頤](src/hexagrams/h27_yi.rs) | Yi | Nourishment | 山 / 雷 |
| 28 | [䷛ 大過](src/hexagrams/h28_daguo.rs) | DaGuo | Great Excess | 澤 / 風 |
| 29 | [䷜ 坎](src/hexagrams/h29_kan.rs) | Kan | The Abyss | 水 / 水 |
| 30 | [䷝ 離](src/hexagrams/h30_li.rs) | Li | Clinging Fire | 火 / 火 |
| 31 | [䷞ 咸](src/hexagrams/h31_xian.rs) | Xian | Influence | 澤 / 山 |
| 32 | [䷟ 恆](src/hexagrams/h32_heng.rs) | Heng | Duration | 雷 / 風 |
| 33 | [䷠ 遯](src/hexagrams/h33_dun.rs) | Dun | Retreat | 天 / 山 |
| 34 | [䷡ 大壯](src/hexagrams/h34_dazhuang.rs) | DaZhuang | Great Strength | 雷 / 天 |
| 35 | [䷢ 晉](src/hexagrams/h35_jin.rs) | Jin | Progress | 火 / 地 |
| 36 | [䷣ 明夷](src/hexagrams/h36_mingyi.rs) | MingYi | Darkening of the Light | 地 / 火 |
| 37 | [䷤ 家人](src/hexagrams/h37_jiaren.rs) | JiaRen | The Family | 風 / 火 |
| 38 | [䷥ 睽](src/hexagrams/h38_kui.rs) | Kui | Opposition | 火 / 澤 |
| 39 | [䷦ 蹇](src/hexagrams/h39_jian.rs) | Jian | Obstruction | 水 / 山 |
| 40 | [䷧ 解](src/hexagrams/h40_xie.rs) | Xie | Release | 雷 / 水 |
| 41 | [䷨ 損](src/hexagrams/h41_sun.rs) | Sun | Decrease | 山 / 澤 |
| 42 | [䷩ 益](src/hexagrams/h42_yi.rs) | Yi | Increase | 風 / 雷 |
| 43 | [䷪ 夬](src/hexagrams/h43_guai.rs) | Guai | Breakthrough | 澤 / 天 |
| 44 | [䷫ 姤](src/hexagrams/h44_gou.rs) | Gou | Encounter | 天 / 風 |
| 45 | [䷬ 萃](src/hexagrams/h45_cui.rs) | Cui | Gathering | 澤 / 地 |
| 46 | [䷭ 升](src/hexagrams/h46_sheng.rs) | Sheng | Rising | 地 / 風 |
| 47 | [䷮ 困](src/hexagrams/h47_kun.rs) | Kun | Exhaustion | 澤 / 水 |
| 48 | [䷯ 井](src/hexagrams/h48_jing.rs) | Jing | The Well | 水 / 風 |
| 49 | [䷰ 革](src/hexagrams/h49_ge.rs) | Ge | Revolution | 澤 / 火 |
| 50 | [䷱ 鼎](src/hexagrams/h50_ding.rs) | Ding | The Cauldron | 火 / 風 |
| 51 | [䷲ 震](src/hexagrams/h51_zhen.rs) | Zhen | Thunder | 雷 / 雷 |
| 52 | [䷳ 艮](src/hexagrams/h52_gen.rs) | Gen | Keeping Still | 山 / 山 |
| 53 | [䷴ 漸](src/hexagrams/h53_jian.rs) | Jian | Gradual Progress | 風 / 山 |
| 54 | [䷵ 歸妹](src/hexagrams/h54_guimei.rs) | GuiMei | The Marrying Maiden | 雷 / 澤 |
| 55 | [䷶ 豐](src/hexagrams/h55_feng.rs) | Feng | Abundance | 雷 / 火 |
| 56 | [䷷ 旅](src/hexagrams/h56_lv.rs) | Lü | The Traveler | 火 / 山 |
| 57 | [䷸ 巽](src/hexagrams/h57_xun.rs) | Xun | Gentle Wind | 風 / 風 |
| 58 | [䷹ 兌](src/hexagrams/h58_dui.rs) | Dui | Joy | 澤 / 澤 |
| 59 | [䷺ 渙](src/hexagrams/h59_huan.rs) | Huan | Dispersion | 風 / 水 |
| 60 | [䷻ 節](src/hexagrams/h60_jie.rs) | Jie | Limitation | 水 / 澤 |
| 61 | [䷼ 中孚](src/hexagrams/h61_zhongfu.rs) | ZhongFu | Inner Truth | 風 / 澤 |
| 62 | [䷽ 小過](src/hexagrams/h62_xiaoguo.rs) | XiaoGuo | Small Excess | 雷 / 山 |
| 63 | [䷾ 既濟](src/hexagrams/h63_jiji.rs) | JiJi | After Completion | 水 / 火 |
| 64 | [䷿ 未濟](src/hexagrams/h64_weiji.rs) | WeiJi | Before Completion | 火 / 水 |
