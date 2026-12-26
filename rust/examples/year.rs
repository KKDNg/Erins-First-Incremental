//! The whole journey in one go: `cargo run --release --example year`. Prints when each region is reached and beaten.
use erins_first_incremental::{bot::*, rules::*};

fn main() {
    let d = Data::load();
    let days: f64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(800.0);
    let t = std::time::Instant::now();
    let r = play_year(&d, d.region_ends[REGIONS - 1] * PER, days * 86400.0);
    let day = |s: f64| s / 86400.0;
    for reg in 0..REGIONS {
        let win = |w: usize| r.diary.wins.iter().find(|x| x.0 == reg && x.1 == w).map_or("-".into(), |x| format!("{:.2}", day(x.2)));
        let last = r.diary.stops.iter().find(|s| s.zone == d.region_ends[reg] * PER).map_or("-".into(), |s| format!("{:.2}", day(s.seconds)));
        let gyms: Vec<String> = (0..GYMS).map(win).collect();
        println!("{:8} gyms {} | last creature {last} | league {} {} {} {} {}", d.regions[reg].name, gyms.join(" "), win(8), win(9), win(10), win(11), win(12));
    }
    // Longest and middle time a single creature takes in each region.
    let mut before = 0.0;
    let mut each: Vec<(usize, f64, String)> = vec![];
    for s in &r.diary.stops {
        if let Some(w) = r.diary.wins.iter().find(|w| w.1 == CHAMPION && w.2 > before && w.2 < s.seconds) {
            before = w.2; // do not count the league as part of the next creature
        }
        each.push((d.region_of(s.zone), s.seconds - before, s.news.clone()));
        before = s.seconds;
    }
    for reg in 0..REGIONS {
        let mut t: Vec<_> = each.iter().filter(|e| e.0 == reg).map(|e| (e.1, &e.2)).collect();
        t.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(l) = t.last() {
            let hours = |x: f64| x / 3600.0;
            println!("{:8} per creature: shortest {:.2}h, middle {:.2}h, longest {:.1}h ({}), over a day: {}", d.regions[reg].name, hours(t[0].0), hours(t[t.len() / 2].0), hours(l.0), l.1, t.iter().filter(|x| x.0 > 86400.0).count());
        }
    }
    let first: Vec<String> = each.iter().take(45).map(|e| format!("{:.0}", e.1 / 60.0)).collect();
    println!("first 45, minutes each: {}", first.join(" "));
    println!("reached zone {} after {:.1} days, {} levels, {} moves, problems {:?} ({:.1}s to run)", r.game.highest, day(r.seconds), r.diary.levels, r.diary.moves, r.watch.problems, t.elapsed().as_secs_f64());
    println!("ascended: {:?}", r.diary.ascensions.iter().map(|a| format!("day {:.2} z{} +{}", day(a.0), a.1, a.2)).collect::<Vec<_>>());
    println!("roaming legendaries: {:?} (fights, wins, Battle Points)", r.diary.roamers);
    println!("gifts {} (+{} points), jobs {} (+{} points), tower floor {}, points in all {}", r.diary.gifts, r.diary.gift_points, r.diary.jobs, r.diary.job_points, r.game.tower, r.game.bp_earned);
    println!("top level {}, dps 10^{:.0}", r.game.heroes.iter().map(|h| h.level).max().unwrap(), r.game.dps(&d).log10());
}
