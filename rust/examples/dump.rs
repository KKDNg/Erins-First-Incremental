//! Writes saves of good play at several zones, to look at on the screen: `cargo run --release --example dump -- <folder>`.
use erins_first_incremental::{bot::*, rules::*};

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let d = Data::load();
    let mut r = Run { quick: true, ascend_at: 1.0, ..Default::default() };
    for zone in [15u32, 45, 110, 330, 900, 1600, 4000, 7500, 10200] {
        r.play_ahead(&d, |g| g.highest > zone, 1e9);
        let mut g = r.game.clone();
        g.battle = None;
        g.zone = if is_boss(g.highest) { g.highest - 1 } else { g.highest };
        g.auto_advance = false;
        g.spawn(&d, &mut vec![]);
        std::fs::write(format!("{folder}/z{zone}.json"), g.to_json()).unwrap();
        println!("zone {}: {} monsters, day {:.1}", g.highest, g.heroes.len() - 1, r.seconds / 86400.0);
    }
}
