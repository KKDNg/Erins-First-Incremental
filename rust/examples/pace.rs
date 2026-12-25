//! Pacing check: `cargo run --release --example pace`. Prints when a simple bot reaches zones.
use erins_first_incremental::rules::*;
fn main() {
    let d = Data::load();
    let mut g = Game::default();
    let mut ev = vec![];
    let (dt, mut t, mut next) = (0.1, 0.0, 25);
    while t < 3600.0 {
        if (t * 10.0f64).round() as i64 % 2 == 0 { g.tap(&d, &mut ev); }
        g.step(&d, dt, &mut ev);
        g.auto_advance = true;
        for i in 0..TYPES { for k in 0..7 { g.buy_upgrade(i, k); } }
        let sp = g.monster.as_ref().map(|m| m.sp).unwrap_or(0);
        loop {
            let best = (0..TYPES).filter(|&i| g.is_open(i))
                .max_by(|&a, &b| (d.effectiveness(a, sp) / g.cost(a)).partial_cmp(&(d.effectiveness(b, sp) / g.cost(b))).unwrap()).unwrap();
            if !g.buy(best, Qty::N(1), &mut ev) { break; }
        }
        ev.clear();
        t += dt;
        if g.highest >= next { println!("zone {next:>4} at {:>5.1} min", t / 60.0); next += 25; }
    }
    println!("after 60 min: zone {}", g.highest);
}
