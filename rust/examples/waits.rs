//! Where somebody who seldom looks waits longest, and what goes on meanwhile.
//! `cargo run --release --example waits -- 720` (minutes away between sessions of 15 minutes).
use erins_first_incremental::{bot::*, rules::*};

fn main() {
    let d = Data::load();
    let away: f64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(720.0);
    let mut r = Run { quick: true, ascend_at: 1.0, every: away * 60.0, ..Default::default() };
    r.game.random = 0x9e37_79b9 | 1;
    let day = 86400.0;
    let mut log: Vec<(f64, u32, f64, usize, f64, f64)> = vec![];
    while !r.game.has_badge(REGIONS - 1, CHAMPION) && r.seconds < 6000.0 * day {
        let until = r.seconds + day;
        r.play_ahead(&d, |g| g.has_badge(REGIONS - 1, CHAMPION), until);
        let g = &r.game;
        log.push((r.seconds / day, g.highest, g.best_ever as f64, r.diary.ascensions.len(), g.gold.max(1.0).log10(), g.dps(&d).log10()));
    }
    let mut waits: Vec<(f64, f64, String)> = r.diary.stops.windows(2).map(|w| ((w[1].seconds - w[0].seconds) / day, w[0].seconds / day, w[1].news.clone())).collect();
    waits.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{:.0} days in all, {} ascensions; the ten longest waits are {:.0} days together", r.seconds / day, r.diary.ascensions.len(), waits.iter().take(10).map(|w| w.0).sum::<f64>());
    for (long, from, news) in waits.iter().take(5) {
        println!("\n{long:.0} days from day {from:.0}: {news}");
        let part: Vec<_> = log.iter().filter(|l| l.0 >= *from && l.0 <= from + long + 1.0).collect();
        for l in part.iter().step_by((part.len() / 14).max(1)) {
            println!("  day {:.0}: zone {} (best {}), {} ascensions, gold 1e{:.0}, DPS 1e{:.0}", l.0, l.1, l.2, l.3, l.4, l.5);
        }
    }
}
