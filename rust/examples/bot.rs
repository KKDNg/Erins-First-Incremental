//! Plays the game with three bots, checks it, and writes a report.
//!
//!     cargo run --release --example bot            compare with the last saved report
//!     cargo run --release --example bot -- --save  and save this one (docs/BOT_REPORT.md)
//!
//! Ends with an error if the bots found something broken, so a build with a bug stops here.
use erins_first_incremental::bot::*;
use erins_first_incremental::format_number;
use erins_first_incremental::rules::*;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

const MAX_ZONE: u32 = 150;
const HOURS: f64 = 12.0;
/// Positions the best player keeps. 40 instead of 8 changes its times by a few percent at most.
const KEEP: usize = 8;
const LAST: &str = "../docs/bot-last.json";
const REPORT: &str = "../docs/BOT_REPORT.md";

type Times = BTreeMap<u32, f64>;

fn times(r: &Run) -> Times {
    r.diary.stops.iter().map(|s| (s.zone, s.seconds)).collect()
}

fn clock(s: f64) -> String {
    let m = (s / 60.0).round() as u64;
    if m >= 60 {
        format!("{}h {:02}m", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}

fn change(now: f64, then: Option<&f64>) -> String {
    match then {
        None => "new".into(),
        Some(&t) if (now / t - 1.0).abs() < 0.02 => "same".into(),
        Some(&t) => format!("{:.0}% {}", 100.0 * (now / t - 1.0).abs(), if now < t { "faster" } else { "slower" }),
    }
}

/// Nothing here is broken, but the game's maker may want to know.
fn worth_a_look(d: &Data, best: &Run) -> Vec<String> {
    let mut notes = vec![];
    let mut before = 0.0;
    // The quickest 10 zones can possibly go: 90 creatures and a Big one, each beaten with a single hit.
    let floor = f64::from((PER - 1) * KILLS_NEEDED + 1) * (FIRST_HIT + DEATH_TIME);
    let (mut easy, mut walls): (Vec<u32>, Vec<String>) = (vec![], vec![]);
    for s in &best.diary.stops {
        let gap = s.seconds - before;
        before = s.seconds;
        if gap < 1.5 * floor {
            easy.push(s.zone);
        }
        if gap > 1800.0 {
            walls.push(format!("{} ({})", s.zone, clock(gap)));
        }
    }
    if let (Some(a), Some(b)) = (easy.first(), easy.last()) {
        notes.push(format!("Too easy: {} of the Big creatures between zones {a} and {b} fall about as fast as the animations allow, so nothing resists the best player there.", easy.len()));
    }
    if !walls.is_empty() {
        notes.push(format!("Walls: these zones take the best player more than half an hour each: {}.", walls.join(", ")));
    }
    for h in &best.game.heroes {
        let share = best.diary.best_share.get(&h.number).copied().unwrap_or(0.0);
        // The newest hero may simply not have had its turn yet.
        if share < 5.0 && h.number + 1 < best.game.highest / PER {
            let name = d.creature(h.number).map_or(TRAINER_NAME, |c| &c.name);
            notes.push(format!("{name} is never worth much: at most {share:.0}% of the damage."));
        }
    }
    if best.diary.upgrades == 0 {
        notes.push("The best player never bought an upgrade.".into());
    }
    for t in (0..TYPES).filter(|&t| best.game.skill_unlocked(t) && best.diary.skill_presses[t] == 0) {
        notes.push(format!("The {} skill was never used.", TYPE_NAMES[t]));
    }
    notes
}

fn main() {
    let save = std::env::args().any(|a| a == "--save");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let d = Data::load();
    let limit = HOURS * 3600.0;

    let best = play_best(&d, &[SkillUse::Bosses, SkillUse::Always], KEEP, MAX_ZONE, limit);
    let plain = play_best(&d, &[SkillUse::Never], KEEP, MAX_ZONE, limit);
    let casual = play_casual(&d, 120.0, MAX_ZONE, limit);

    let last: BTreeMap<String, Times> =
        std::fs::read_to_string(root.join(LAST)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let (b, c, p) = (times(&best), times(&casual), times(&plain));
    let mut out = String::new();
    let w = &mut out;
    let _ = writeln!(w, "# Bot report\n");
    let _ = writeln!(w, "Made by `cargo run --release --example bot` (in `rust/`). Three bots play {HOURS:.0} hours of the real game rules.\n");
    let _ = writeln!(w, "- **Best**: never sleeps, tries every plan it knows every few minutes and keeps the best.");
    let _ = writeln!(w, "- **Casual**: looks at the game every 2 minutes, spends its gold and presses its skills.");
    let _ = writeln!(w, "- **No skills**: the best player, but never presses a skill.\n");

    let mut problems: Vec<&String> = vec![];
    for p in [&best, &plain, &casual].iter().flat_map(|r| &r.watch.problems) {
        if !problems.contains(&p) {
            problems.push(p);
        }
    }
    let list = |w: &mut String, title: &str, none: &str, items: &[String]| {
        let _ = writeln!(w, "## {title}\n");
        if items.is_empty() {
            let _ = writeln!(w, "{none}");
        }
        for i in items {
            let _ = writeln!(w, "- {i}");
        }
        let _ = writeln!(w);
    };
    list(w, "Problems", "None found.", &problems.iter().map(|p| p.to_string()).collect::<Vec<_>>());
    list(w, "Worth a look", "Nothing stood out.", &worth_a_look(&d, &best));

    let _ = writeln!(w, "## How long it takes\n");
    let _ = writeln!(w, "| Zone | Big creature | Best | Since last time | Casual | No skills | Best player's DPS |");
    let _ = writeln!(w, "| --- | --- | --- | --- | --- | --- | --- |");
    let dash = |t: Option<&f64>| t.map_or("-".to_string(), |&s| clock(s));
    for s in &best.diary.stops {
        let then = last.get("best").and_then(|l| l.get(&s.zone));
        let _ = writeln!(
            w,
            "| {} | {} | {} | {} | {} | {} | {} |",
            s.zone, s.news, clock(s.seconds), change(s.seconds, then), dash(c.get(&s.zone)), dash(p.get(&s.zone)), format_number(s.dps)
        );
    }
    let end = |r: &Run| r.diary.stops.last().map_or(0, |s| s.zone);
    let _ = writeln!(w, "\nIn {HOURS:.0} hours the Big creatures fall up to zone {} (best), {} (casual) and {} (no skills).", end(&best), end(&casual), end(&plain));
    let presses: u32 = best.diary.skill_presses.iter().sum();
    let _ = writeln!(w, "The best player bought {} levels and {} upgrades, and pressed skills {presses} times.", best.diary.levels, best.diary.upgrades);
    print!("{out}");

    if save {
        let now: BTreeMap<&str, &Times> = [("best", &b), ("casual", &c), ("no_skills", &p)].into();
        std::fs::write(root.join(LAST), serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
        std::fs::write(root.join(REPORT), &out).unwrap();
        println!("\nSaved to docs/BOT_REPORT.md");
    }
    if !problems.is_empty() {
        std::process::exit(1);
    }
}
