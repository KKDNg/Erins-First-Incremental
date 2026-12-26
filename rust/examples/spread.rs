//! How much luck moves the year: several whole journeys with other random numbers, two at a time.
//! `cargo run --release --example spread -- 6` prints the day each Champion falls. With more numbers, players who
//! play for 15 minutes and are then away for so many minutes: `-- 2 60 240 720`.
use erins_first_incremental::{bot::*, rules::*};

fn main() {
    let d = Data::load();
    let n: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let looks: Vec<f64> = std::env::args().skip(2).filter_map(|s| s.parse().ok()).collect();
    let looks = if looks.is_empty() { vec![0.0] } else { looks };
    let n = n * looks.len() as u32;
    let next = std::sync::atomic::AtomicU32::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if k >= n {
                    break;
                }
                let mut r = Run { quick: true, ascend_at: 1.0, ..Default::default() };
                r.every = looks[k as usize % looks.len()] * 60.0;
                r.game.random = (k / looks.len() as u32 + 1).wrapping_mul(0x9e37_79b9) | 1;
                r.play_ahead(&d, |g| g.has_badge(REGIONS - 1, CHAMPION), 1100.0 * 86400.0);
                let days: Vec<String> = (0..REGIONS).map(|reg| r.diary.wins.iter().find(|w| w.0 == reg && w.1 == CHAMPION).map_or("-".into(), |w| format!("{:.1}", w.2 / 86400.0))).collect();
                let (mut before, mut longest) = (0.0, (0.0, String::new()));
                for s in &r.diary.stops {
                    if s.seconds - before > longest.0 {
                        longest = (s.seconds - before, s.news.clone());
                    }
                    before = s.seconds;
                }
                println!("luck {}, away {:.0} minutes at a time: Champions on day {}; longest wait {:.1} days ({}), best zone {}, {} roaming legendaries, {} shinies", k / looks.len() as u32, r.every / 60.0, days.join(" "), longest.0 / 86400.0, longest.1, r.game.best_ever.max(r.game.highest), r.diary.roamers.1, r.diary.shinies.len());
            });
        }
    });
}
