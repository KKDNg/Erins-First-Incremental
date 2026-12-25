//! A bot that plays the game through the real rules, as well as it can, and checks them as it goes.
//! Run it with `cargo run --release --example bot`.
//!
//! How it plays: every few minutes of game time the bot tries every `Plan` (what to buy for, whether to
//! save up, when to press skills) from each of its best positions so far, and keeps the best few results.
//! So it can change its mind as often as a person could. No bot can prove its play is perfect: the test
//! is that letting it try many more positions hardly makes it faster (`keep` in `play_best`).
//!
//! When a new feature is added:
//! - something to buy: add it to `Buy` and `offers`. The bot tries each offer on a copy of the game and
//!   measures what it does, so it needs no hints about what is good.
//! - something to press or decide: add it to `Plan`, so both ways get tried.
//! - something that must always be true: add it to `Watch::check`.

use crate::rules::*;

/// One way of playing for the next few minutes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Value damage against this creature only, or also against the next two.
    pub think_ahead: bool,
    /// Wait for the best deal, or take the best one you can afford now.
    pub save_up: bool,
    pub skills: SkillUse,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkillUse {
    Never,
    /// Keep them for Big creatures.
    Bosses,
    /// Press them whenever they are ready.
    Always,
}

impl Plan {
    pub fn all(skills: &[SkillUse]) -> Vec<Plan> {
        let mut out = vec![];
        for &skills in skills {
            for think_ahead in [false, true] {
                for save_up in [false, true] {
                    out.push(Plan { think_ahead, save_up, skills });
                }
            }
        }
        out
    }
}

/// Things to spend gold on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Buy {
    /// Hero, and how many levels.
    Levels(usize, u32),
    /// Hero, and which upgrade.
    Upgrade(usize, usize),
}

/// Everything on sale: a first step to buy now, and the price and result of the goal it leads to.
/// Goals matter because one level does little, but the level that doubles a hero's damage does a lot.
struct Offer {
    first: Buy,
    first_price: f64,
    price: f64,
    after: Game,
}

fn apply(g: &mut Game, b: Buy) -> bool {
    match b {
        Buy::Levels(i, n) => g.buy(i, Qty::N(n), &mut vec![]),
        Buy::Upgrade(i, k) => g.buy_upgrade(i, k),
    }
}

fn price(g: &Game, b: Buy) -> f64 {
    match b {
        Buy::Levels(i, n) => g.bulk(i, Qty::N(n)).1,
        Buy::Upgrade(i, k) => g.heroes[i].upgrade_price(k),
    }
}

fn offers(g: &Game) -> Vec<Offer> {
    let mut out = vec![];
    let mut add = |goal: &[Buy]| {
        let mut after = g.clone();
        let mut total = 0.0;
        for &b in goal {
            total += price(&after, b);
            after.gold = f64::MAX;
            if !apply(&mut after, b) {
                return;
            }
        }
        let first = match goal[0] {
            Buy::Levels(i, _) => Buy::Levels(i, 1),
            b => b,
        };
        out.push(Offer { first, first_price: price(g, first), price: total, after });
    };
    for (i, h) in g.heroes.iter().enumerate() {
        add(&[Buy::Levels(i, 1)]);
        add(&[Buy::Levels(i, DOUBLE - h.level % DOUBLE)]);
        if h.has_upgrades() {
            if let Some(k) = (0..7).find(|&k| !h.owns(k)) {
                let up = Buy::Upgrade(i, k);
                if h.level >= UPGRADE_LEVELS[k] {
                    add(&[up]);
                } else {
                    add(&[Buy::Levels(i, UPGRADE_LEVELS[k] - h.level), up]);
                }
            }
        }
    }
    out
}

/// How strong a position is: damage times gold, against the creatures the plan cares about.
fn strength(g: &Game, d: &Data, zones: &[u32]) -> f64 {
    zones.iter().map(|&z| g.exact_dps_against(d, d.dex_of(z)).ln()).sum::<f64>() / zones.len() as f64 + g.gold_mult(d).ln()
}

/// What one player did, for the report.
#[derive(Clone, Debug, Default)]
pub struct Diary {
    pub stops: Vec<Stop>,
    pub levels: u64,
    pub upgrades: u64,
    pub skill_presses: [u32; TYPES],
    /// Largest share of the damage each creature (by Pokédex number) ever did, in percent.
    pub best_share: std::collections::BTreeMap<u32, f64>,
}

/// A Big creature beaten.
#[derive(Clone, Debug)]
pub struct Stop {
    pub zone: u32,
    pub seconds: f64,
    pub news: String,
    pub dps: f64,
}

/// Looks for things that should never happen. Problems are kept once each.
#[derive(Clone, Debug, Default)]
pub struct Watch {
    pub problems: Vec<String>,
}

impl Watch {
    fn that(&mut self, ok: bool, problem: impl FnOnce() -> String) {
        if !ok {
            let p = problem();
            if !self.problems.contains(&p) && self.problems.len() < 50 {
                self.problems.push(p);
            }
        }
    }

    /// After every single step.
    fn check(&mut self, before: &Game, g: &Game, d: &Data, ev: &[Event]) {
        let z = g.zone;
        self.that(g.gold.is_finite() && g.gold >= 0.0, || format!("gold is {} at zone {z}", g.gold));
        self.that(g.highest >= before.highest, || format!("the best zone went down from {}", before.highest));
        self.that(g.zone <= g.highest, || format!("in zone {z}, which is not open yet"));
        if let Some(m) = &g.monster {
            self.that(m.hp.fract() == 0.0 && (0.0..=m.max).contains(&m.hp), || format!("a creature in zone {z} has {} HP", m.hp));
            self.that(m.sp == d.dex_of(z), || format!("the wrong creature is in zone {z}"));
        }
        for e in ev {
            if let (Event::Hit(x), Some(m)) = (e, &before.monster) {
                let shown = g.dps_against(d, m.sp);
                // A boost can end in the same step as a hit, so allow either number.
                self.that(*x == shown || *x == before.dps_against(d, m.sp) || g.heroes != before.heroes, || {
                    format!("a hit in zone {z} did {x}, but the DPS shown was {shown}")
                });
            }
            if let Event::HeroEvolved { from, to } = e {
                self.that(d.creature(*to).is_some_and(|c| c.evolves_from == *from), || format!("creature {from} evolved into {to}"));
            }
        }
    }

    /// At every Big creature beaten: slower checks of saving, buying and skills.
    fn check_deeply(&mut self, g: &Game, d: &Data) {
        let z = g.highest;
        let mut seen: Vec<u32> = g.heroes.iter().map(|h| h.number).collect();
        seen.sort();
        seen.dedup();
        self.that(seen.len() == g.heroes.len(), || format!("the same hero is there twice at zone {z}"));

        match Game::from_json(d, &g.to_json()) {
            None => self.that(false, || format!("the save at zone {z} does not load")),
            Some(back) => {
                let same = back.heroes == g.heroes
                    && (back.gold / g.gold.max(1.0) - g.gold / g.gold.max(1.0)).abs() < 1e-9
                    && (back.zone, back.highest, back.kills, back.skills_unlocked) == (g.zone, g.highest, g.kills, g.skills_unlocked)
                    && back.dps(d) == g.dps(d)
                    && !back.refunded;
                self.that(same, || format!("saving and loading at zone {z} changes the game"));
            }
        }

        for o in offers(g) {
            let (was, now) = (strength(g, d, &[z]), strength(&o.after, d, &[z]));
            self.that(now >= was, || format!("buying {:?} at zone {z} makes you weaker", o.first));
        }
        for i in 0..g.heroes.len() {
            let name = d.creature(g.heroes[i].number).map_or(TRAINER_NAME, |c| &c.name);
            self.that(g.next_level_gain(d, i) > 0.0, || format!("a level of {name} adds no damage at zone {z}"));
        }

        for t in (0..TYPES).filter(|&t| g.skill_unlocked(t)) {
            let mut s = g.clone();
            s.skills = [Skill::default(); TYPES];
            let has = |s: &Game| (0..s.heroes.len()).map(|i| s.hero_dps(d, i)).sum::<f64>();
            let mine = g.heroes.iter().any(|h| h.level > 0 && d.creature(h.number).is_some_and(|c| c.types.contains(&t)));
            let calm = has(&s);
            let name = TYPE_NAMES[t];
            self.that(s.use_skill(t), || format!("the {name} skill does not start at zone {z}"));
            self.that(!mine || has(&s) > calm, || format!("the {name} skill does nothing at zone {z}"));
            self.that(!s.use_skill(t), || format!("the {name} skill can be pressed twice"));
            s.pass_skill_time(SKILL_TIME);
            self.that(has(&s) == calm, || format!("the {name} skill does not wear off"));
            s.pass_skill_time(SKILL_RECHARGE);
            self.that(s.use_skill(t), || format!("the {name} skill never recharges"));
        }
    }
}

/// A game in progress with its clock and notes.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub game: Game,
    pub seconds: f64,
    pub diary: Diary,
    pub watch: Watch,
}

impl Run {
    /// When the last Big creature was beaten.
    fn last_stop(&self) -> f64 {
        self.diary.stops.last().map_or(0.0, |s| s.seconds)
    }

    fn step(&mut self, d: &Data, dt: f64) -> Vec<Event> {
        let before = self.game.clone();
        let mut ev = vec![];
        self.game.step(d, dt, &mut ev);
        self.seconds += dt;
        self.watch.check(&before, &self.game, d, &ev);
        for e in &ev {
            let name = |n: u32| d.creature(n).map_or(TRAINER_NAME, |c| &c.name).to_string();
            let news = match e {
                Event::HeroJoined(n) => format!("{} joins", name(*n)),
                Event::HeroEvolved { from, to } => format!("{} becomes {}", name(*from), name(*to)),
                _ => continue,
            };
            let g = &self.game;
            self.diary.stops.push(Stop { zone: g.highest - 1, seconds: self.seconds, news, dps: g.dps(d) });
            self.watch.check_deeply(g, d);
        }
        ev
    }

    fn note_shares(&mut self, d: &Data) {
        let g = &self.game;
        let sp = d.dex_of(g.zone);
        let each: Vec<f64> = (0..g.heroes.len()).map(|i| g.hero_dps(d, i) * d.hero_effectiveness(g.heroes[i].number, sp)).collect();
        let all = each.iter().sum::<f64>() + BASE_DPS;
        for (h, x) in g.heroes.iter().zip(&each) {
            let best = self.diary.best_share.entry(h.number).or_default();
            *best = best.max(100.0 * x / all);
        }
    }

    fn buy(&mut self, d: &Data, b: Buy) {
        let cost = price(&self.game, b);
        let gold = self.game.gold;
        let ok = apply(&mut self.game, b);
        self.watch.that(ok && (gold - self.game.gold - cost).abs() <= gold * 1e-9 + 1e-6, || format!("{b:?} did not cost what it said"));
        match b {
            Buy::Levels(_, n) => self.diary.levels += n as u64,
            Buy::Upgrade(..) => self.diary.upgrades += 1,
        }
        self.note_shares(d);
    }

    /// Spend gold the way the plan says. Returns the price it is waiting for.
    fn shop(&mut self, d: &Data, plan: Plan) -> f64 {
        loop {
            let g = &self.game;
            let z = g.highest;
            let zones: &[u32] = if plan.think_ahead { &[z, z, z + PER, z + 2 * PER] } else { &[z] };
            let now = strength(g, d, zones);
            let all = offers(g);
            let deal = |o: &&Offer| (strength(&o.after, d, zones) - now) / o.price;
            let best = |only_now: bool| {
                all.iter().filter(|o| !only_now || o.first_price <= g.gold).max_by(|a, b| deal(a).total_cmp(&deal(b)))
            };
            let Some(o) = best(!plan.save_up) else {
                return all.iter().map(|o| o.first_price).fold(f64::MAX, f64::min);
            };
            if o.first_price > g.gold {
                return o.first_price;
            }
            let b = o.first;
            self.buy(d, b);
        }
    }

    fn press_skills(&mut self) {
        for t in 0..TYPES {
            if self.game.use_skill(t) {
                self.diary.skill_presses[t] += 1;
            }
        }
    }

    /// Whether the Big creature at the best zone can be beaten now, with or without skills.
    fn can_win(&self, d: &Data, skills: bool) -> bool {
        let mut g = self.game.clone();
        if skills {
            for t in 0..TYPES {
                g.use_skill(t);
            }
        }
        // Boosts already running may end during the fight, so only count what lasts.
        for s in &mut g.skills {
            if s.on < SKILL_TIME {
                s.on = 0.0;
            }
        }
        g.dps_against(d, d.dex_of(g.highest)) * (BOSS_TIME / HIT_EVERY) >= (hp_base(g.highest) * 10.0).ceil()
    }

    /// Play until the clock shows `until`, or `max_zone` is beaten.
    fn play(&mut self, d: &Data, plan: Plan, until: f64, max_zone: u32) {
        let mut waiting_for = 0.0;
        while self.game.highest <= max_zone && self.seconds < until {
            let ev = self.step(d, self.game.next_moment());
            if ev.iter().any(|e| matches!(e, Event::BossFailed { .. })) {
                let z = self.game.highest;
                self.watch.that(false, || format!("the bot had enough damage for zone {z} but still lost"));
            }
            // Decide when a new monster appears, so no time is gained by skipping the defeat animation.
            if !ev.contains(&Event::Spawned) {
                continue;
            }
            if self.game.gold >= waiting_for {
                waiting_for = self.shop(d, plan);
            }
            let top = self.game.highest;
            let zone = if !is_boss(top) {
                top
            } else if self.can_win(d, false) {
                top
            } else if plan.skills != SkillUse::Never && self.can_win(d, true) {
                self.press_skills();
                top
            } else {
                // Farm wherever gold comes in fastest.
                let rate = |z: &u32| {
                    let (gold, time) = self.game.farm(d, *z);
                    gold / time
                };
                (top.saturating_sub(30).max(1)..top).filter(|&z| !is_boss(z)).max_by(|a, b| rate(a).total_cmp(&rate(b))).unwrap_or(1)
            };
            if plan.skills == SkillUse::Always {
                self.press_skills();
            }
            self.game.auto_advance = false;
            self.game.go_zone(d, zone, &mut vec![]);
        }
    }

    /// How strong this position would be against `zones` with its gold spent.
    fn potential(&self, d: &Data, zones: &[u32]) -> f64 {
        let mut r = Run { game: self.game.clone(), ..Default::default() };
        r.shop(d, Plan { think_ahead: false, save_up: false, skills: SkillUse::Never });
        strength(&r.game, d, zones)
    }
}

/// The best player: every few minutes, tries every plan from its best positions and keeps the best results.
/// `keep` is how many positions it keeps; more is slower to run and at best a little faster in the game.
/// Plays until `max_zone` is beaten or `max_seconds` have passed.
pub fn play_best(d: &Data, skills: &[SkillUse], keep: usize, max_zone: u32, max_seconds: f64) -> Run {
    let plans = Plan::all(skills);
    let mut field = vec![Run::default()];
    let mut problems: Vec<String> = vec![];
    let mut clock = 0.0f64;
    loop {
        clock = (clock + (clock * 0.05).clamp(30.0, 300.0)).min(max_seconds);
        let jobs: Vec<(&Run, Plan)> = field.iter().flat_map(|r| plans.iter().map(move |&p| (r, p))).collect();
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut done: Vec<(usize, Run)> = std::thread::scope(|s| {
            let work = || {
                let mut out = vec![];
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((run, plan)) = jobs.get(n) else { break };
                    let mut r = (*run).clone();
                    r.play(d, *plan, clock, max_zone);
                    out.push((n, r));
                }
                out
            };
            let hands: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
            hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        // Back in order, so the result never depends on which thread was quicker.
        done.sort_by_key(|(n, _)| *n);
        for p in done.iter().flat_map(|(_, r)| &r.watch.problems) {
            if !problems.contains(p) {
                problems.push(p.clone());
            }
        }

        let top = done.iter().map(|(_, r)| r.game.highest).max().unwrap();
        let fastest = |a: &Run, b: &Run| b.game.highest.cmp(&a.game.highest).then(a.last_stop().total_cmp(&b.last_stop()));
        if top > max_zone || clock >= max_seconds {
            let mut best = done.into_iter().map(|(_, r)| r).min_by(fastest).unwrap();
            best.watch.problems = problems;
            return best;
        }

        // Half the places go to the furthest positions, half to the strongest: those may overtake later.
        let zones = [top, top + PER];
        let mut ranked: Vec<(f64, Run)> = done.into_iter().map(|(_, r)| (r.potential(d, &zones), r)).collect();
        ranked.sort_by(|a, b| b.1.game.highest.cmp(&a.1.game.highest).then(b.0.total_cmp(&a.0)));
        ranked.dedup_by(|a, b| a.0 == b.0 && a.1.game.gold == b.1.game.gold && a.1.game.heroes == b.1.game.heroes);
        let mut strong = ranked.split_off(ranked.len().min(keep.div_ceil(2)));
        strong.sort_by(|a, b| b.0.total_cmp(&a.0));
        strong.truncate(keep / 2);
        field = ranked.into_iter().chain(strong).map(|(_, r)| r).collect();
    }
}

/// A casual player: looks at the game every `every` seconds, spends the gold, presses the skills that are
/// ready, and turns Auto back on. In between, the game plays itself.
pub fn play_casual(d: &Data, every: f64, max_zone: u32, max_seconds: f64) -> Run {
    let plan = Plan { think_ahead: false, save_up: false, skills: SkillUse::Always };
    let mut r = Run::default();
    let mut look = 0.0;
    while r.seconds < max_seconds && r.game.highest <= max_zone {
        if r.seconds >= look {
            look += every;
            r.shop(d, plan);
            r.press_skills();
            r.game.auto_advance = true;
        }
        let dt = r.game.next_moment().min((look - r.seconds).max(1e-3));
        r.step(d, dt);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_player_finds_no_problems_and_beats_a_casual_one() {
        let d = Data::load();
        let best = play_best(&d, &[SkillUse::Bosses, SkillUse::Always], 4, 60, 4.0 * 3600.0);
        assert_eq!(best.watch.problems, Vec::<String>::new());
        let casual = play_casual(&d, 120.0, 60, 12.0 * 3600.0);
        assert_eq!(casual.watch.problems, Vec::<String>::new());
        assert!(best.game.highest > 60 && casual.game.highest > 60);
        assert!(best.seconds < casual.seconds);
    }

    /// The bot must be able to notice a broken game, or its "no problems" means nothing.
    #[test]
    fn the_watch_notices_broken_games() {
        let d = Data::load();
        let good = play_best(&d, &[SkillUse::Bosses], 2, 20, 4.0 * 3600.0).game;
        let find = |change: fn(&mut Game)| {
            let mut bad = good.clone();
            change(&mut bad);
            let mut w = Watch::default();
            w.check(&good, &bad, &d, &[]);
            w.check_deeply(&bad, &d);
            w.problems.len()
        };
        assert_eq!(find(|_| {}), 0);
        assert!(find(|g| g.gold = f64::NAN) > 0);
        assert!(find(|g| g.gold = -5.0) > 0);
        assert!(find(|g| g.highest = 5) > 0);
        assert!(find(|g| g.heroes.push(g.heroes[1].clone())) > 0);
        assert!(find(|g| g.monster.as_mut().unwrap().hp = 0.5) > 0);
        let mut w = Watch::default();
        w.check(&good, &good, &d, &[Event::Hit(good.dps(&d) + 1.0)]);
        assert_eq!(w.problems.len(), 1);
    }
}
