//! Sets the HP in `data/balance.json` so that perfect play takes a year from Bulbasaur to the last Champion.
//! Run `cargo run --release --example tune` (2 minutes) once all features are in: the owner wants one balance pass at the end.
//!
//! The target is a curve (`target`): quick at the start, slower and slower towards the end. Each region's league gets
//! the last tenth of the region's time. The tuner plays with `Run::play_ahead`, ascending on the way, and looks for one
//! HP growth per stretch, then for the league's HP, one region at a time.
use erins_first_incremental::{bot::*, rules::*};

const YEAR: f64 = 365.25 * 86400.0;
const LEAGUE_SHARE: f64 = 0.1;
/// Kanto starts steep and flattens out. The other regions are cut into stretches of about STRETCH Pokémon: short ones
/// keep a wall (a legendary, or types the team is bad against) from taking weeks, because the rest makes up for it.
const KANTO: [u32; 5] = [17, 42, 67, 109, 151];
const STRETCH: u32 = 36;

/// When the first `n` Pokémon should be beaten. Nearly the third power, so Pokémon number n takes about 0.09 n^2
/// seconds; the small straight part keeps the very first ones from flying by.
fn target(n: f64) -> f64 {
    let x = n / 1025.0;
    YEAR * (0.002 * x + 0.998 * x.powi(3))
}

/// The largest value for which `run` finishes in time, within `lo..hi`, and the position it leads to.
fn largest(mut lo: f64, mut hi: f64, digits: i32, mut run: impl FnMut(f64) -> Option<Run>) -> (f64, Run) {
    let round = |x: f64| (x * 10f64.powi(digits)).round() / 10f64.powi(digits);
    let mut best = None;
    while round(hi) - round(lo) > 1.5 * 10f64.powi(-digits) {
        let mid = round((lo + hi) / 2.0);
        let clock = std::time::Instant::now();
        let result = run(mid);
        eprintln!("  try {mid}: {} in {:.1}s", if result.is_some() { "in time" } else { "too slow" }, clock.elapsed().as_secs_f64());
        match result {
            Some(r) => {
                best = Some((mid, r));
                lo = mid;
            }
            None => hi = mid,
        }
    }
    best.expect("no value finishes in time")
}

fn main() {
    let mut d = Data::load();
    d.balance.growth.clear();
    let mut at = Run { quick: true, ascend_at: 1.0, ..Default::default() };
    for r in 0..REGIONS {
        let end = d.region_ends[r];
        let (from, to) = (target(d.region_start(r) as f64 - 1.0), target(end as f64));
        let league_time = LEAGUE_SHARE * (to - from);
        let (first, count) = (d.region_start(r) - 1, end + 1 - d.region_start(r));
        let parts = count.div_ceil(STRETCH);
        let stretches: Vec<u32> = if r == 0 { KANTO.to_vec() } else { (1..=parts).map(|k| first + count * k / parts).collect() };
        for &s in &stretches {
            let limit = target(s as f64) - league_time * (target(s as f64) - from) / (to - from);
            d.balance.growth.push((s, 1.0));
            let (g, run) = largest(1.0, if s <= 17 { 1.8 } else { 1.2 }, 4, |g| {
                d.balance.growth.last_mut().unwrap().1 = g;
                d.apply_balance();
                let mut run = at.clone();
                run.play_ahead(&d, |x| if s == end { x.at_league(&d) == Some(r) && x.badges[r] & 0xff == 0xff } else { x.highest > s * PER }, limit);
                (run.seconds < limit).then_some(run)
            });
            d.balance.growth.last_mut().unwrap().1 = g;
            d.apply_balance();
            at = run;
        }
        let (h, run) = largest(1.0, 1e7, 0, |h| {
            d.balance.league_hp[r] = h;
            let mut run = at.clone();
            run.play_ahead(&d, |x| x.has_badge(r, CHAMPION), to);
            (run.seconds < to).then_some(run)
        });
        d.balance.league_hp[r] = h;
        let ready = at.seconds;
        at = run;
        let hp = d.hp_base(end * PER).log10();
        println!("{:8} growth {:?} league {h}: ready day {:.2}, Champion day {:.2} (target {:.2}), HP 10^{hp:.0}, top level {}, problems {:?}", d.regions[r].name, &d.balance.growth[d.balance.growth.len() - stretches.len()..], ready / 86400.0, at.seconds / 86400.0, to / 86400.0, at.game.heroes.iter().map(|h| h.level).max().unwrap(), at.watch.problems.iter().take(3).collect::<Vec<_>>());
        println!("         dps 10^{:.0}, gold 10^{:.0}, {} ascensions, {} points", at.game.dps(&d).log10(), at.game.stats.gold_earned.log10(), at.diary.ascensions.len(), at.game.bp_earned);
    }
    let rows: Vec<String> = d.balance.growth.iter().map(|(n, g)| format!("[{n}, {g}]")).collect();
    let league: Vec<String> = d.balance.league_hp.iter().map(|h| h.to_string()).collect();
    let text = format!("{{\n  \"growth\": [{}],\n  \"gym_hp\": {},\n  \"league_hp\": [{}]\n}}\n", rows.join(", "), d.balance.gym_hp, league.join(", "));
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/balance.json"), text).unwrap();
}
