//! Plays the game with several bots, checks it, and writes a report.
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

/// How far the hit-by-hit players go. The year player goes to the end.
const MAX_ZONE: u32 = 700;
const HOURS: f64 = 48.0;
/// Positions the best player keeps. More makes it a few percent faster at most.
const KEEP: usize = 4;
const LAST: &str = "../docs/bot-last.json";
const REPORT: &str = "../docs/BOT_REPORT.md";

type Times = BTreeMap<u32, f64>;

fn times(r: &Run) -> Times {
    r.diary.stops.iter().map(|s| (s.zone, s.seconds)).collect()
}

fn clock(s: f64) -> String {
    let m = (s / 60.0).round() as u64;
    match m {
        0..=59 => format!("{m}m"),
        60..=2879 => format!("{}h {:02}m", m / 60, m % 60),
        _ => format!("{:.1} days", s / 86400.0),
    }
}

fn change(now: f64, then: Option<&f64>) -> String {
    match then {
        None => "new".into(),
        Some(&t) if (now / t - 1.0).abs() < 0.02 => "same".into(),
        Some(&t) => format!("{:.0}% {}", 100.0 * (now / t - 1.0).abs(), if now < t { "faster" } else { "slower" }),
    }
}

/// Seconds each creature took the year player, leaving out the leagues in between.
fn waits(d: &Data, year: &Run) -> Vec<(usize, f64, u32)> {
    let mut before = 0.0;
    let mut out = vec![];
    for s in &year.diary.stops {
        if let Some(w) = year.diary.wins.iter().find(|w| w.1 == CHAMPION && w.2 > before && w.2 < s.seconds) {
            before = w.2;
        }
        out.push((d.region_of(s.zone), s.seconds - before, s.zone / PER));
        before = s.seconds;
    }
    out
}

/// Nothing here is broken, but the game's maker may want to know.
fn worth_a_look(d: &Data, best: &Run, year: &Run) -> Vec<String> {
    let mut notes = vec![];
    // The plan (see examples/tune.rs) is about 0.09 N^2 seconds for Pokémon number N. List the ones that take far longer.
    let mut slow: Vec<(f64, String)> = waits(d, year)
        .iter()
        .filter(|(_, s, n)| *s > 8.0 * 0.09 * (*n as f64).powi(2) && *s > 7200.0)
        .map(|(_, s, n)| (*s / (0.09 * (*n as f64).powi(2)), format!("{} ({})", d.dex[*n as usize - 1].name, clock(*s))))
        .collect();
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    if !slow.is_empty() {
        let names: Vec<String> = slow.iter().take(8).map(|x| x.1.clone()).collect();
        notes.push(format!("{} creatures take more than 8 times as long as planned. The worst: {}.", slow.len(), names.join(", ")));
    }
    let weak: Vec<&str> = best
        .game
        .heroes
        .iter()
        // The newest heroes may simply not have had their turn yet.
        .filter(|h| best.diary.best_share.get(&h.number).copied().unwrap_or(0.0) < 1.0 && h.number + 8 < best.game.highest / PER)
        .map(|h| d.creature(h.number).map_or(TRAINER_NAME, |c| &c.name))
        .collect();
    if !weak.is_empty() {
        notes.push(format!("Never more than 1% of the damage: {}.", weak.join(", ")));
    }
    if best.diary.moves == 0 {
        notes.push("The best player never learned a move.".into());
    }
    for t in (0..SKILLS).filter(|&t| best.game.skill_unlocked(t) && best.diary.skill_presses[t] == 0) {
        notes.push(format!("The {} skill was never used.", TYPE_NAMES[t]));
    }
    notes
}

fn main() {
    let save = std::env::args().any(|a| a == "--save");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let d = Data::load();
    let limit = HOURS * 3600.0;

    let year = play_year(&d, d.region_ends[REGIONS - 1] * PER, 1000.0 * 86400.0);
    let best = play_best(&d, &[SkillUse::Bosses, SkillUse::Always], KEEP, MAX_ZONE, limit);
    let plain = play_best(&d, &[SkillUse::Never], KEEP, MAX_ZONE, limit);
    let casual = play_casual(&d, 1800.0, MAX_ZONE, limit * 4.0);

    let last: BTreeMap<String, Times> =
        std::fs::read_to_string(root.join(LAST)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let (b, c, p, y) = (times(&best), times(&casual), times(&plain), times(&year));
    let mut out = String::new();
    let w = &mut out;
    let _ = writeln!(w, "# Bot report\n");
    let _ = writeln!(w, "Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.\n");
    let _ = writeln!(w, "- **Year**: plays the whole journey well, skipping ahead while farming.");
    let _ = writeln!(w, "- **Best**: plays every hit up to zone {MAX_ZONE}. Tries every plan it knows every few minutes and keeps the best.");
    let _ = writeln!(w, "- **No skills**: the best player, but never presses a type skill.");
    let _ = writeln!(w, "- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.\n");

    let mut problems: Vec<&String> = vec![];
    for p in [&year, &best, &plain, &casual].iter().flat_map(|r| &r.watch.problems) {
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
    list(w, "Worth a look", "Nothing stood out.", &worth_a_look(&d, &best, &year));

    let _ = writeln!(w, "## The whole journey (Year)\n");
    let _ = writeln!(w, "It takes {} of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended {} times: {}.\n", clock(year.seconds), year.diary.ascensions.len(), year.diary.ascensions.iter().map(|a| format!("day {:.1} at zone {} for {} points", a.0 / 86400.0, a.1, a.2)).collect::<Vec<_>>().join(", "));
    let _ = writeln!(w, "| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |");
    let _ = writeln!(w, "| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    let each = waits(&d, &year);
    for r in 0..REGIONS {
        let win = |who: usize| year.diary.wins.iter().find(|x| (x.0, x.1) == (r, who)).map(|x| x.2);
        let day = |s: Option<f64>| s.map_or("-".to_string(), |s| format!("day {:.1}", s / 86400.0));
        let end = d.region_ends[r] * PER;
        let mut t: Vec<(f64, u32)> = each.iter().filter(|e| e.0 == r).map(|e| (e.1, e.2)).collect();
        t.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mid, long) = (t.get(t.len() / 2), t.last());
        let _ = writeln!(
            w,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            d.regions[r].name,
            day((0..GYMS).filter_map(win).reduce(f64::min)),
            day((0..GYMS).filter_map(win).reduce(f64::max)),
            day(y.get(&end).copied()),
            day(win(GYMS)),
            day(win(CHAMPION)),
            win(CHAMPION).map_or("-".into(), |s| change(s, last.get("champions").and_then(|l| l.get(&(r as u32))))),
            mid.map_or("-".into(), |x| clock(x.0)),
            long.map_or("-".into(), |x| format!("{} ({})", clock(x.0), d.dex[x.1 as usize - 1].name)),
        );
    }

    let _ = writeln!(w, "\n## The start, hit by hit\n");
    let _ = writeln!(w, "| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |");
    let _ = writeln!(w, "| --- | --- | --- | --- | --- | --- | --- | --- |");
    let dash = |t: Option<&f64>| t.map_or("-".to_string(), |&s| clock(s));
    for s in &best.diary.stops {
        let then = last.get("best").and_then(|l| l.get(&s.zone));
        let z = &s.zone;
        let _ = writeln!(
            w,
            "| {z} | {} | {} | {} | {} | {} | {} | {} |",
            s.news, clock(s.seconds), change(s.seconds, then), dash(p.get(z)), dash(c.get(z)), dash(y.get(z)), format_number(s.dps)
        );
    }
    let badges: Vec<String> = best.diary.wins.iter().map(|x| format!("{} at {}", d.regions[x.0].trainers[x.1].name, clock(x.2))).collect();
    let _ = writeln!(w, "\nThe best player's badges: {}.", if badges.is_empty() { "none".into() } else { badges.join(", ") });
    let kanto = |f: &u32| d.dex.iter().position(|c| c.family == *f).is_some_and(|i| d.family_final(i as u32 + 1) <= d.region_ends[0]);
    let end = |r: usize| year.diary.wins.iter().find(|x| (x.0, x.1) == (r, CHAMPION)).map_or(f64::MAX, |x| x.2);
    let early = year.diary.shinies.iter().filter(|s| s.1 <= end(0)).count();
    let hunted = year.diary.shinies.iter().filter(|s| s.2).count();
    let all = d.dex.iter().map(|c| c.family).collect::<std::collections::BTreeSet<_>>();
    let _ = writeln!(w, "\n## Shinies\n");
    let _ = writeln!(w, "Counting an average hunt of {SHINY_ODDS} kills, the year player has {early} shinies out of Kanto's {} when it beats the Champion there, and {} of {} by the end of the year. It went hunting on purpose for {hunted}; the others came while farming. The casual player had {} by zone {MAX_ZONE}.\n", all.iter().filter(|f| kanto(f)).count(), year.diary.shinies.len(), all.len(), casual.game.shinies.len());
    let presses: u32 = best.diary.skill_presses.iter().sum();
    let _ = writeln!(w, "It bought {} levels and {} moves, and pressed skills {presses} times.", best.diary.levels, best.diary.moves);
    print!("{out}");

    if save {
        let champions: Times = year.diary.wins.iter().filter(|x| x.1 == CHAMPION).map(|x| (x.0 as u32, x.2)).collect();
        let now: BTreeMap<&str, &Times> = [("best", &b), ("casual", &c), ("no_skills", &p), ("champions", &champions)].into();
        std::fs::write(root.join(LAST), serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
        std::fs::write(root.join(REPORT), &out).unwrap();
        println!("\nSaved to docs/BOT_REPORT.md");
    }
    if !problems.is_empty() {
        std::process::exit(1);
    }
}
