//! How long coming back takes, for every test save. `cargo run --release --example back`
use erins_first_incremental::rules::*;
fn main() {
    let d = Data::load();
    for z in [45, 330, 900, 1600, 4000, 7500, 10200] {
        let text = std::fs::read_to_string(format!("../app/tests/saves/z{z}.json")).unwrap();
        for hours in [1.0, 12.0, 72.0] {
            let mut g = Game::from_json(&d, &text).unwrap();
            let t = std::time::Instant::now();
            let away = g.come_back(&d, hours * 3600.0);
            println!("zone {z:5}, {hours:4} hours: {:6.0} ms, {} zones, {} wins", t.elapsed().as_secs_f64() * 1e3, away.zones, g.stats.kills);
        }
    }
}
