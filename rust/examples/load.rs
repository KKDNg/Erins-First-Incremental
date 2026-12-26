//! Shows what a save turns into after loading it, and after a night away: `cargo run --release --example load -- save.json`
//! (the "game" part of a save code). Useful to check that saves from older versions still work.
use erins_first_incremental::{rules::*};
fn main() {
    let d = Data::load();
    for f in std::env::args().skip(1) {
        let mut g = Game::from_json(&d, &std::fs::read_to_string(&f).unwrap()).expect("loads");
        let farm = |g: &Game| { let z = if is_boss(g.highest) { g.highest - 1 } else { g.highest }; g.farm(&d, z).1 };
        println!("{f}: highest {} heroes {} dps {:.2e} gold {:.2e} bp {} waiting {} asc {} registered {} seconds a win {:.2}", g.highest, g.heroes.len(), g.dps(&d), g.gold, g.bp, g.bp_waiting(), g.ascensions, g.registered(&d), farm(&g));
        let away = g.come_back(&d, 8.0 * 3600.0);
        println!("   after a night: +{} zones, {} joined, gifts {}, jobs {}, medals {}, weather {}, roamer {:?}", away.zones, away.joined.len(), g.gifts, g.jobs.len(), g.medal_count(), g.weather_now(), g.roamer_near().map(|r| r.number));
    }
}
