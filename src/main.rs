use iching_rs::{ALL, Hexagram, Text, lookup};
use std::{env, process::ExitCode};

const USAGE: &str =
    "用法 / Usage: iching-rs <1..64> [1..6 ...] | --list\n例 / Example: iching-rs 24 1";

fn title(h: &Hexagram) {
    println!(
        "{} {:02} {} · {} · {}",
        h.symbol, h.number, h.name.zh, h.pinyin, h.name.en
    );
}

fn show(t: Text) {
    println!("{}\n   {}", t.zh, t.en);
}

fn read(h: &Hexagram, moving: &[u8]) {
    title(h);
    let (upper, lower) = h.trigrams();
    println!(
        "{}上 {}下 · {} over {}",
        upper.zh, lower.zh, upper.en, lower.en
    );
    for p in (1..=6).rev() {
        let shape = if h.bits & (1 << (p - 1)) != 0 {
            "━━━━━━━"
        } else {
            "━━━ ━━━"
        };
        let mark = if moving.contains(&p) { " *" } else { "" };
        println!("  {p}  {shape}{mark}");
    }
    println!("卦辭 / Judgment");
    show(h.judgment);
    println!("爻辭 / Lines");
    for (i, &line) in h.lines.iter().enumerate() {
        let p = i as u8 + 1;
        let mark = if moving.contains(&p) { '*' } else { ' ' };
        print!("{mark}{p} ");
        show(line);
    }
    if let Some(text) = h.all_moving {
        println!("六爻皆動時 / When all six lines move:");
        show(text);
    }
}

fn run() -> Option<()> {
    let mut args = env::args().skip(1);
    let first = args.next().unwrap_or_else(|| "--help".into());
    match first.as_str() {
        "--help" | "-h" => println!("{USAGE}"),
        "--list" if args.next().is_none() => ALL.iter().for_each(title),
        _ => {
            let h = lookup(first.parse().ok()?)?;
            let moving = args.map(|s| s.parse().ok()).collect::<Option<Vec<u8>>>()?;
            let changed = h.change(&moving)?;
            read(h, &moving);
            if !moving.is_empty() {
                println!("\n之卦 / Resulting hexagram");
                title(changed);
                show(changed.judgment);
            }
        }
    }
    Some(())
}

fn main() -> ExitCode {
    if run().is_some() {
        ExitCode::SUCCESS
    } else {
        eprintln!("卦序或動爻無效，爻位不可重複。 / Invalid number or duplicate line.\n{USAGE}");
        ExitCode::from(2)
    }
}
