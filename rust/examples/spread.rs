//! How much luck moves the year: several whole journeys with other random numbers, two at a time.
//! `cargo run --release --example spread -- 6` prints the day each Champion falls.
use erins_first_incremental::{bot::*, rules::*};

fn main() {
    let d = Data::load();
    let n: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let next = std::sync::atomic::AtomicU32::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if k >= n {
                    break;
                }
                let mut r = Run { quick: true, ascend_at: 1.0, ..Default::default() };
                r.game.random = (k + 1).wrapping_mul(0x9e37_79b9) | 1;
                r.play_ahead(&d, |g| g.has_badge(REGIONS - 1, CHAMPION), 900.0 * 86400.0);
                let days: Vec<String> = (0..REGIONS).map(|reg| r.diary.wins.iter().find(|w| w.0 == reg && w.1 == CHAMPION).map_or("-".into(), |w| format!("{:.1}", w.2 / 86400.0))).collect();
                let (mut before, mut longest) = (0.0, (0.0, String::new()));
                for s in &r.diary.stops {
                    if s.seconds - before > longest.0 {
                        longest = (s.seconds - before, s.news.clone());
                    }
                    before = s.seconds;
                }
                println!("luck {k}: Champions on day {}; longest wait {:.1} days ({})", days.join(" "), longest.0 / 86400.0, longest.1);
            });
        }
    });
}
