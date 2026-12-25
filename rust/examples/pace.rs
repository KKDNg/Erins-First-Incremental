//! Pacing check: `cargo run --release --example pace`.
//! Prints how far different ways of spreading levels get, playing by themselves.
use erins_first_incremental::rules::*;

type Pick = Box<dyn Fn(&Game, &Data) -> usize>;

fn over(set: &'static [usize]) -> Pick {
    Box::new(move |g, _| set.iter().copied().filter(|&i| g.is_open(i)).min_by_key(|&i| g.levels[i]).unwrap_or(0))
}

fn main() {
    let d = Data::load();
    let plans: Vec<(&str, Pick)> = vec![
        ("everything into Normal", over(&[0])),
        ("everything into Fire", over(&[1])),
        ("Fire, Water, Electric", over(&[1, 2, 3])),
        ("Fire, Electric, Ice, Ground", over(&[1, 3, 5, 8])),
        ("Water, Grass, Fighting, Flying", over(&[2, 4, 6, 9])),
        ("evenly over every type", over(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14])),
        (
            "best against this creature",
            Box::new(|g, d| {
                let sp = g.monster.as_ref().map_or(0, |m| m.sp);
                (0..TYPES).filter(|&i| g.is_open(i)).max_by(|&a, &b| d.effectiveness(a, sp).partial_cmp(&d.effectiveness(b, sp)).unwrap()).unwrap()
            }),
        ),
    ];
    let marks = [5.0, 10.0, 30.0, 60.0, 120.0];
    println!("{:<30}{}", "highest zone after (minutes)", marks.map(|m| format!("{m:>6}")).concat());
    for (name, pick) in plans {
        let (mut g, mut ev, mut t, mut row) = (Game::default(), vec![], 0.0, String::new());
        for m in marks {
            while t < m * 60.0 {
                g.step(&d, 0.1, &mut ev);
                // Farm the zone before a Big creature until it can be beaten, like a person would.
                g.auto_advance = !is_boss(g.zone + 1) || g.can_beat_boss_at(&d, g.zone + 1);
                for i in 0..TYPES {
                    for k in 0..7 {
                        g.buy_upgrade(i, k);
                    }
                }
                while g.buy(pick(&g, &d), Qty::N(1), &mut ev) {}
                ev.clear();
                t += 0.1;
            }
            row += &format!("{:>6}", g.highest);
        }
        println!("{name:<30}{row}   total level {}", g.total_level());
    }
}
