//! Pacing check: `cargo run --release --example pace`.
//! A sensible player who never sleeps: buys the best value for money, uses skills on Big creatures,
//! and farms when a Big creature is too strong. Prints when each hero joins.
use erins_first_incremental::rules::*;

/// Buy whatever adds the most damage for its price until nothing is affordable.
fn spend(g: &mut Game, d: &Data, ev: &mut Vec<Event>) {
    loop {
        for i in 0..g.heroes.len() {
            for k in 0..7 {
                g.buy_upgrade(i, k);
            }
        }
        // Look ahead to the next doubling, so its value counts towards the levels before it.
        let value = |i: usize| {
            let (h, mut later) = (&g.heroes[i], g.clone());
            let n = DOUBLE - h.level % DOUBLE;
            later.heroes[i].level += n;
            (later.hero_dps(d, i) - g.hero_dps(d, i)) / g.bulk(i, Qty::N(n)).1
        };
        let best = (0..g.heroes.len()).filter(|&i| g.bulk(i, Qty::N(1)).1 <= g.gold).max_by(|&a, &b| value(a).partial_cmp(&value(b)).unwrap());
        match best {
            Some(i) if g.buy(i, Qty::N(1), ev) => {}
            _ => break,
        }
    }
}

fn main() {
    let d = Data::load();
    let (mut g, mut ev, mut t, mut since) = (Game::default(), vec![], 0.0f64, 0.0f64);
    while t < 8.0 * 3600.0 && g.highest < 200 {
        g.step(&d, 0.05, &mut ev);
        t += 0.05;
        // Farm the zone before a Big creature until it can be beaten.
        g.auto_advance = !is_boss(g.zone + 1) || g.can_beat_boss_at(&d, g.zone + 1);
        if ev.iter().any(|e| matches!(e, Event::Killed { .. })) {
            spend(&mut g, &d, &mut ev);
        }
        for e in &ev {
            let what = match e {
                Event::HeroJoined(n) => format!("{} joins", d.dex[*n as usize - 1].name),
                Event::HeroEvolved { to, .. } => format!("{} (evolved)", d.dex[*to as usize - 1].name),
                _ => continue,
            };
            let all: f64 = (0..g.heroes.len()).map(|i| g.hero_dps(&d, i)).sum();
            println!("{:>6.1} min  +{:>5.1}  zone {:>3}  {what:<22} Trainer does {:>3.0}%", t / 60.0, (t - since) / 60.0, g.highest - 1, 100.0 * g.hero_dps(&d, 0) / all.max(1.0));
            since = t;
        }
        ev.clear();
    }
    println!("after {:.0} min: zone {}", t / 60.0, g.highest);
}
