//! Sets the HP in `data/balance.json` so that it takes a year from Bulbasaur to the last Champion for somebody who plays
//! all day and night and does everything right (owner's decision, 2026-12-28).
//! Run `cargo run --release --example tune` (half an hour) once all features are in: the owner wants one balance pass at the end.
//!
//! It plays LUCKS journeys with different random numbers side by side and looks at their average, because tuning for one
//! of them gave a year that took 40% longer with other luck. `--example spread` shows how far apart they are.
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
/// The first Pokémon take about as long whatever their HP does, because creatures need a moment to appear. So keep the
/// numbers small there: without this they reached 1e35 in the first 12 minutes.
const FIRST_GROWTH: f64 = 1.25;

/// When the first `n` Pokémon should be beaten. Nearly the third power, so Pokémon number n takes about 0.09 n^2
/// seconds; the small straight part keeps the very first ones from flying by.
fn target(n: f64) -> f64 {
    let x = n / 1025.0;
    YEAR * (0.002 * x + 0.998 * x.powi(3))
}

const LUCKS: u32 = 4;
/// Who the year is for: somebody who plays perfectly and never looks away (owner's decision, 2026-12-28; it was twice a
/// day for a few hours before that). Anybody who is away for hours, plays 15 minutes and leaves again takes longer.
const AWAY: f64 = 0.0;

/// Let all of them play until `done`. One that is `patience` seconds past `limit` (or past where it started, if it is
/// behind already) stops there.
fn play(d: &Data, all: &[Run], done: impl Fn(&Game) -> bool + Sync, limit: f64, patience: f64) -> Vec<Run> {
    let mut out: Vec<Run> = all.to_vec();
    let next = std::sync::Mutex::new(out.iter_mut());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            s.spawn(|| loop {
                let Some(r) = next.lock().unwrap().next() else { break };
                let stop = limit.max(r.seconds) + patience;
                r.play_ahead(d, &done, stop);
            });
        }
    });
    out
}

fn average(all: &[Run]) -> f64 {
    all.iter().map(|r| r.seconds).sum::<f64>() / all.len() as f64
}

/// The largest value for which `run` finishes in time on average, within `lo..hi`, and the positions it leads to.
fn largest(mut lo: f64, mut hi: f64, digits: i32, mut run: impl FnMut(f64) -> Option<Vec<Run>>) -> (f64, Vec<Run>) {
    let round = |x: f64| (x * 10f64.powi(digits)).round() / 10f64.powi(digits);
    let mut best = None;
    while round(hi) - round(lo) > 2.5 * 10f64.powi(-digits) {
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
    let mut at: Vec<Run> = (0..LUCKS)
        .map(|k| {
            let mut r = Run { quick: true, ascend_at: 1.0, every: AWAY, ..Default::default() };
            r.game.random = (k + 101).wrapping_mul(0x9e37_79b9) | 1;
            r
        })
        .collect();
    let mut last = 0.0;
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
            let (g, run) = largest(1.0, if s <= 17 { FIRST_GROWTH } else { 1.2 }, 4, |g| {
                d.balance.growth.last_mut().unwrap().1 = g;
                d.apply_balance();
                let done = |x: &Game| if s == end { x.at_league(&d) == Some(r) && x.badges[r] & 0xff == 0xff } else { x.highest > s * PER };
                let all = play(&d, &at, done, limit, limit - last);
                (average(&all) < limit && all.iter().all(|x| done(&x.game))).then_some(all)
            });
            last = limit;
            d.balance.growth.last_mut().unwrap().1 = g;
            d.apply_balance();
            at = run;
        }
        // Looks for its logarithm, a tenth at a time: 10% more HP is close enough for a wall
        let (h, run) = largest(0.0, 16.0, 1, |x| {
            d.balance.league_hp[r] = x.exp().round();
            let done = |x: &Game| x.has_badge(r, CHAMPION);
            let all = play(&d, &at, done, to, 0.5 * (to - from));
            (average(&all) < to && all.iter().all(|x| done(&x.game))).then_some(all)
        });
        last = to;
        let h = h.exp().round();
        d.balance.league_hp[r] = h;
        let ready = average(&at);
        at = run;
        let hp = d.hp_base(end * PER).log10();
        println!("{:8} growth {:?} league {h}: ready day {:.2}, Champion day {:.2} (target {:.2}), HP 10^{hp:.0}, top level {}, problems {:?}", d.regions[r].name, &d.balance.growth[d.balance.growth.len() - stretches.len()..], ready / 86400.0, average(&at) / 86400.0, to / 86400.0, at[0].game.heroes.iter().map(|h| h.level).max().unwrap(), at.iter().flat_map(|x| x.watch.problems.iter().take(2)).collect::<Vec<_>>());
        for x in &at {
            println!("         day {:.1}, dps 10^{:.0}, gold 10^{:.0}, {} ascensions, {} points", x.seconds / 86400.0, x.game.dps(&d).log10(), x.game.stats.gold_earned.log10(), x.diary.ascensions.len(), x.game.bp_earned);
        }
    }
    let rows: Vec<String> = d.balance.growth.iter().map(|(n, g)| format!("[{n}, {g}]")).collect();
    let league: Vec<String> = d.balance.league_hp.iter().map(|h| h.to_string()).collect();
    let text = format!("{{\n  \"growth\": [{}],\n  \"gym_hp\": {},\n  \"league_hp\": [{}]\n}}\n", rows.join(", "), d.balance.gym_hp, league.join(", "));
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/balance.json"), text).unwrap();
}
