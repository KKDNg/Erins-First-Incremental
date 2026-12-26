//! A bot that plays the game through the real rules, as well as it can, and checks them as it goes.
//! Run it with `cargo run --release --example bot`.
//!
//! Three players:
//! - `play_best` plays every hit. Every few minutes of game time it tries every `Plan` (what to buy for, whether
//!   to save up, when to press skills) from each of its best positions so far, and keeps the best few results.
//!   No bot can prove its play is perfect: the test is that letting it try many more positions hardly makes it
//!   faster (`keep`).
//! - `play_year` plays the whole journey with one good plan. It skips ahead while farming, so a year takes
//!   seconds. `examples/tune.rs` uses it to set the HP in `data/balance.json`.
//! - `play_casual` looks at the game now and then.
//!
//! When a new feature is added:
//! - something to buy: add it to `Buy` and `offers`.
//! - something to press or decide: add it to `Plan`, so both ways get tried.
//! - something that must always be true: add it to `Watch::check`.

use crate::rules::*;

/// One way of playing for the next few minutes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Value damage against this creature only, or also against the next ones and open gyms.
    pub think_ahead: bool,
    /// Wait for the best deal, or take the best one you can afford now.
    pub save_up: bool,
    pub skills: SkillUse,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkillUse {
    Never,
    /// Keep them for Big creatures and trainers.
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
    /// Hero, and which move.
    Learn(usize, u16),
}

fn apply(g: &mut Game, d: &Data, b: Buy) -> bool {
    match b {
        Buy::Levels(i, n) => g.buy(i, Qty::N(n), &mut vec![]),
        Buy::Learn(i, m) => g.learn(d, i, m),
    }
}

fn price(g: &Game, d: &Data, b: Buy) -> f64 {
    match b {
        Buy::Levels(i, n) => g.bulk(i, Qty::N(n)).1,
        Buy::Learn(i, m) => g.heroes[i].move_price(g.move_level(d, i, m).unwrap_or(0)),
    }
}

/// A goal on sale: some levels of one hero, and maybe a move at the end of them.
/// Goals matter because one level does little, but the level that doubles a hero's damage does a lot.
#[derive(Clone, Copy, Debug)]
struct Offer {
    hero: usize,
    levels: u32,
    learn: Option<u16>,
    price: f64,
    /// The hero's damage afterwards, and what the team gets.
    raw: f64,
    team: f64,
    gold: i32,
}

impl Offer {
    /// The first step towards it.
    fn first(&self) -> Buy {
        match self.learn {
            Some(m) if self.levels == 0 => Buy::Learn(self.hero, m),
            _ => Buy::Levels(self.hero, 1),
        }
    }
}

fn offers(g: &Game, d: &Data) -> Vec<Offer> {
    let mut out = Vec::with_capacity(g.heroes.len() * 4);
    for (i, h) in g.heroes.iter().enumerate() {
        let mut add = |levels: u32, learn: Option<(u32, u16)>| {
            let mut o = Offer { hero: i, levels, learn: learn.map(|l| l.1), price: 0.0, raw: 0.0, team: 1.0, gold: 0 };
            if levels > 0 {
                o.price += g.bulk(i, Qty::N(levels)).1;
            }
            let level = h.level + levels;
            if h.number == TRAINER {
                o.team = (1.0 + TRAINER_TEAM * level as f64) / g.trainer_mult();
            }
            o.raw = h.raw_at(level);
            if let Some((at, m)) = learn {
                o.price += h.move_price(at);
                match d.moves[m as usize].kind {
                    MoveKind::Attack(x) => o.raw *= x,
                    MoveKind::Team => o.team *= TEAM_MOVE,
                    MoveKind::Gold => o.gold = 1,
                }
            }
            out.push(o);
        };
        add(1, None);
        add(DOUBLE - h.level % DOUBLE, None);
        for &(at, m) in h.learns(d).iter().filter(|l| !h.knows(l.1)).take(2) {
            add(at.saturating_sub(h.level), Some((at, m)));
        }
    }
    out
}

/// What damage is for: creatures by position in the Pokédex, and how much each one matters.
type Targets = Vec<(usize, f64)>;

fn targets(g: &Game, d: &Data, think_ahead: bool) -> Targets {
    let team = |r: usize, who: usize, share: f64| {
        let t = &d.regions[r].trainers[who].team;
        t.iter().map(|m| (m.0 as usize - 1, share / t.len() as f64)).collect::<Targets>()
    };
    let r = d.region_of(g.highest);
    let open: Vec<usize> = (0..GYMS).filter(|&w| !g.has_badge(r, w) && g.highest >= d.gym_zone(r, w)).collect();
    if g.at_league(d).is_some() {
        // Only trainers are left in this region.
        if let Some(&w) = open.first() {
            return team(r, w, 1.0);
        }
        let left: Vec<usize> = (GYMS..TRAINERS).filter(|&w| !g.has_badge(r, w) || w == CHAMPION).collect();
        return left.iter().flat_map(|&w| team(r, w, 1.0 / left.len() as f64)).collect();
    }
    let here = d.dex_of(g.highest);
    if !think_ahead {
        return vec![(here, 1.0)];
    }
    let mut out = vec![(here, 0.6), ((here + 1) % d.dex.len(), 0.25)];
    if let Some(&w) = open.first() {
        out.extend(team(r, w, 0.3));
    }
    out
}

/// Damage per target split over the heroes, so the effect of an offer is quick to work out.
struct Team {
    /// For each target: how much it matters, everyone's multiplier, the total, and each hero's own multiplier.
    parts: Vec<(f64, f64, f64, Vec<f64>)>,
}

impl Team {
    fn new(g: &Game, d: &Data, t: &Targets) -> Team {
        let b = g.boosts(d);
        let parts = t
            .iter()
            .map(|&(sp, share)| {
                let eff: Vec<f64> = (0..TYPES).map(|t| d.effectiveness(t, sp)).collect();
                let each: Vec<f64> = g
                    .heroes
                    .iter()
                    .map(|h| match d.creature(h.number) {
                        None => 1.0,
                        Some(c) => {
                            c.types.iter().map(|&t| eff[t]).fold(0.0, f64::max) * c.types.iter().map(|&t| b.by_type[t]).product::<f64>()
                        }
                    })
                    .collect();
                let sum: f64 = g.heroes.iter().zip(&each).map(|(h, m)| h.raw() * m).sum();
                (share, b.all, sum, each)
            })
            .collect();
        Team { parts }
    }

    /// How much better off you are with this offer, as the logarithm of damage times gold.
    fn gain(&self, g: &Game, o: &Offer) -> f64 {
        let was = g.heroes[o.hero].raw();
        let mut total = if o.gold > 0 { GOLD_MOVE.ln() } else { 0.0 };
        for (share, all, sum, each) in &self.parts {
            let now = BASE_DPS + sum * all;
            let after = BASE_DPS + (sum + (o.raw - was) * each[o.hero]) * all * o.team;
            total += share * (after / now).ln();
        }
        total
    }
}

/// How strong a position is: damage times gold, against the creatures that matter.
fn strength(g: &Game, d: &Data, t: &Targets) -> f64 {
    let b = g.boosts(d);
    t.iter().map(|&(sp, w)| w * g.dps_with(d, sp, &b).ln()).sum::<f64>() / t.iter().map(|x| x.1).sum::<f64>() + g.gold_mult().ln()
}

/// How many trainers in a row would be beaten from `who` on, starting with every skill ready.
/// Bit w of `press` = press the skills when the w-th fight begins (if they have recharged).
/// Works it out hit by hit, exactly as the game does it.
pub fn forecast(g: &Game, d: &Data, r: usize, who: usize, press: u8) -> usize {
    let mut calm_game = g.clone();
    calm_game.skills = [Skill::default(); SKILLS];
    let mut b = calm_game.boosts(d);
    let (mut on, mut wait, mut won) = (0.0f64, 0.0f64, 0);
    let last = if who < GYMS { who } else { CHAMPION };
    for w in who..=last {
        on -= BATTLE_INTRO;
        wait -= BATTLE_INTRO;
        if press >> (w - who) & 1 == 1 && wait <= 1e-9 {
            on = SKILL_TIME;
            wait = SKILL_RECHARGE;
        }
        let hot = with_all_skills(g, b);
        let mut timer = battle_time(w);
        for (&(n, _), mut hp) in d.regions[r].trainers[w].team.iter().zip(d.team_hp(r, w)) {
            let sp = n as usize - 1;
            let (calm_dps, hot_dps) = (calm_game.dps_with(d, sp, &b).round(), calm_game.dps_with(d, sp, &hot).round());
            let mut next = FIRST_HIT;
            loop {
                if timer < next - 1e-9 {
                    return won;
                }
                timer -= next;
                on -= next;
                wait -= next;
                hp -= if on > 1e-9 { hot_dps } else { calm_dps };
                if hp <= 0.0 {
                    break;
                }
                if timer <= 1e-9 {
                    return won;
                }
                next = HIT_EVERY;
            }
            on -= DEATH_TIME;
            wait -= DEATH_TIME;
        }
        won += 1;
        if !g.has_badge(r, w) && w != CHAMPION {
            b.all *= BADGE_ALL;
            if let Ok(t) = usize::try_from(d.regions[r].trainers[w].kind) {
                b.by_type[t] *= BADGE_TYPE;
            }
        }
    }
    won
}

fn with_all_skills(g: &Game, mut b: Boosts) -> Boosts {
    for t in (0..TYPES).filter(|&t| g.skill_unlocked(t)) {
        b.by_type[t] *= SKILL_BOOST;
    }
    if g.skill_unlocked(STELLAR) {
        b.all *= SKILL_BOOST;
    }
    b
}

/// Ways to spread the skills over a league run (5 fights, at most 90 seconds each, 5 minutes to recharge).
const LEAGUE_PRESSES: [u8; 7] = [0b11111, 0b10000, 0b11000, 0b10010, 0b10001, 0b00100, 0b01001];

/// The trainer worth challenging now, and when to press the skills.
fn worth_challenging(g: &Game, d: &Data, skills: bool) -> Option<(usize, usize, u8)> {
    if g.battle.is_some() {
        return None;
    }
    let r = d.region_of(g.highest);
    let press = skills as u8;
    if let Some(w) = (0..GYMS).find(|&w| g.can_challenge(d, r, w) && forecast(g, d, r, w, press) == 1) {
        return Some((r, w, press));
    }
    if g.can_challenge(d, r, GYMS) {
        // Worth it if anyone new gets beaten: their ribbon stays even if the run fails later.
        let have = (GYMS..TRAINERS).filter(|&w| g.has_badge(r, w)).count();
        let ways: &[u8] = if skills { &LEAGUE_PRESSES } else { &[0] };
        let (won, press) = ways.iter().map(|&p| (forecast(g, d, r, GYMS, p), p)).max_by_key(|x| (x.0, x.1.count_ones()))?;
        if won > have {
            return Some((r, GYMS, press));
        }
    }
    None
}

/// What one player did, for the report.
#[derive(Clone, Debug, Default)]
pub struct Diary {
    pub stops: Vec<Stop>,
    pub levels: u64,
    pub moves: u64,
    /// The year player's kills so far, by evolution family. It finds a shiny after an average hunt, SHINY_ODDS kills.
    pub kills: std::collections::BTreeMap<u32, f64>,
    /// Shinies in the order they were found: the family, when, and whether it was hunted on purpose.
    pub shinies: Vec<(u32, f64, bool)>,
    pub skill_presses: [u32; SKILLS],
    /// Trainers beaten for the first time: region, who, and when.
    pub wins: Vec<(usize, usize, f64)>,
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
        self.that(g.shinies.starts_with(&before.shinies), || format!("a shiny was lost in zone {z}"));
        self.that((0..REGIONS).all(|r| g.badges[r] & before.badges[r] == before.badges[r]), || format!("a badge was lost in zone {z}"));
        for r in 0..REGIONS {
            // Nobody gets past a region without its Champion, or a badge before its gym opens.
            let passed = g.highest > d.region_ends[r] * PER;
            self.that(!passed || g.has_badge(r, CHAMPION), || format!("zone {z} is open without beating the Champion of region {r}"));
            self.that((0..GYMS).all(|w| !g.has_badge(r, w) || g.highest >= d.gym_zone(r, w)), || format!("a badge of region {r} came too early"));
        }
        if let Some(m) = &g.monster {
            self.that(m.hp.fract() == 0.0 && (0.0..=m.max).contains(&m.hp), || format!("a creature in zone {z} has {} HP", m.hp));
            let right = g.battle.as_ref().map_or(d.dex_of(z), |b| d.regions[b.region].trainers[b.who].team[b.mon].0 as usize - 1);
            self.that(m.sp == right, || format!("the wrong creature is in zone {z}"));
        }
        for e in ev {
            if let (Event::Hit(x), Some(m)) = (e, &before.monster) {
                let shown = g.dps_against(d, m.sp);
                // A boost can end in the same step as a hit, so allow either number.
                self.that(*x == shown || *x == before.dps_against(d, m.sp) || g.heroes != before.heroes || g.badges != before.badges || g.shinies != before.shinies, || {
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
        self.that(g.heroes.iter().all(|h| h.shiny == g.is_shiny(d, h.number)), || format!("a hero has the wrong shininess at zone {z}"));

        match Game::from_json(d, &g.to_json()) {
            None => self.that(false, || format!("the save at zone {z} does not load")),
            Some(back) => {
                let same = back.heroes == g.heroes
                    && (back.gold / g.gold.max(1.0) - g.gold / g.gold.max(1.0)).abs() < 1e-9
                    && (back.zone, back.highest, back.kills, back.skills_unlocked) == (g.zone, g.highest, g.kills, g.skills_unlocked)
                    && back.badges == g.badges
                    && back.battle == g.battle
                    && (&back.shinies, back.random, back.next) == (&g.shinies, g.random, g.next)
                    && back.dps(d) == g.dps(d)
                    && !back.refunded;
                self.that(same, || format!("saving and loading at zone {z} changes the game"));
            }
        }

        let here: Targets = vec![(d.dex_of(z), 1.0)];
        let team = Team::new(g, d, &here);
        for o in offers(g, d) {
            // Buy it for real on a copy, and compare with what the bot expected.
            let mut after = g.clone();
            let mut paid = 0.0;
            let steps = [(o.levels > 0).then_some(Buy::Levels(o.hero, o.levels)), o.learn.map(|m| Buy::Learn(o.hero, m))];
            let ok = steps.iter().flatten().all(|&b| {
                paid += price(&after, d, b);
                after.gold = f64::MAX;
                apply(&mut after, d, b)
            });
            let gain = strength(&after, d, &here) - strength(g, d, &here);
            let what = || format!("{:?} {:?} of hero {} at zone {z}", o.levels, o.learn, g.heroes[o.hero].number);
            self.that(ok, || format!("{} cannot be bought", what()));
            self.that(gain >= -1e-12, || format!("buying {} makes you weaker", what()));
            self.that((paid / o.price - 1.0).abs() < 1e-9 && (gain - team.gain(g, &o)).abs() < 1e-6, || format!("{} is not what the bot expected", what()));
        }
        for i in 0..g.heroes.len() {
            let name = d.creature(g.heroes[i].number).map_or(TRAINER_NAME, |c| &c.name);
            self.that(g.next_level_gain(d, i) > 0.0, || format!("a level of {name} adds no damage at zone {z}"));
        }

        for t in (0..SKILLS).filter(|&t| g.skill_unlocked(t)) {
            let mut s = g.clone();
            s.skills = [Skill::default(); SKILLS];
            let has = |s: &Game| (0..s.heroes.len()).map(|i| s.hero_dps(d, i)).sum::<f64>();
            let mine = g.heroes.iter().any(|h| h.level > 0 && (t == STELLAR || d.creature(h.number).is_some_and(|c| c.types.contains(&t))));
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
    /// Skip the checks, to go faster.
    pub quick: bool,
}

impl Run {
    /// When the last Big creature was beaten.
    fn last_stop(&self) -> f64 {
        self.diary.stops.last().map_or(0.0, |s| s.seconds)
    }

    fn step(&mut self, d: &Data, dt: f64) -> Vec<Event> {
        let before = (!self.quick).then(|| self.game.clone());
        let mut ev = vec![];
        self.game.step(d, dt, &mut ev);
        self.seconds += dt;
        if let Some(before) = before {
            self.watch.check(&before, &self.game, d, &ev);
        }
        self.note(d, &ev);
        ev
    }

    fn note(&mut self, d: &Data, ev: &[Event]) {
        for e in ev {
            let name = |n: u32| d.creature(n).map_or(TRAINER_NAME, |c| &c.name).to_string();
            let news = match e {
                Event::HeroJoined(n) => format!("{} joins", name(*n)),
                Event::HeroEvolved { from, to } => format!("{} becomes {}", name(*from), name(*to)),
                Event::BattleWon { region, who, first } => {
                    if *first {
                        self.diary.wins.push((*region, *who, self.seconds));
                    }
                    continue;
                }
                _ => continue,
            };
            let g = &self.game;
            let zone = d.creature(g.monster.as_ref().map_or(0, |m| m.sp as u32 + 1)).map_or(g.highest - 1, |_| g.monster.as_ref().unwrap().sp as u32 * PER + PER);
            self.diary.stops.push(Stop { zone, seconds: self.seconds, news, dps: g.dps(d) });
            if !self.quick {
                self.watch.check_deeply(&self.game, d);
            }
        }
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
        let cost = price(&self.game, d, b);
        let gold = self.game.gold;
        let ok = apply(&mut self.game, d, b);
        self.watch.that(ok && (gold - self.game.gold - cost).abs() <= gold * 1e-9 + 1e-6, || format!("{b:?} did not cost what it said"));
        match b {
            Buy::Levels(_, n) => self.diary.levels += n as u64,
            Buy::Learn(..) => self.diary.moves += 1,
        }
        if !self.quick {
            self.note_shares(d);
        }
    }

    /// Spend gold the way the plan says. Returns the price it is waiting for.
    fn shop(&mut self, d: &Data, plan: Plan) -> f64 {
        let aims = targets(&self.game, d, plan.think_ahead);
        loop {
            let g = &self.game;
            let team = Team::new(g, d, &aims);
            let all: Vec<(f64, f64, Offer)> =
                offers(g, d).into_iter().map(|o| (team.gain(g, &o) / o.price, price(g, d, o.first()), o)).collect();
            let best = |only_now: bool| all.iter().filter(|o| !only_now || o.1 <= g.gold).max_by(|a, b| a.0.total_cmp(&b.0));
            let Some(o) = best(!plan.save_up) else {
                return all.iter().map(|o| o.1).fold(f64::MAX, f64::min);
            };
            if o.1 > g.gold {
                return o.1;
            }
            let b = o.2.first();
            self.buy(d, b);
        }
    }

    /// Spend gold on whole goals: the best one if it can be paid, and on the way to it anything that pays for
    /// itself before then (not if `patient`). Returns the price it is saving for, and its gain per gold.
    fn shop_ahead(&mut self, d: &Data, patient: bool) -> (f64, f64) {
        let aims = targets(&self.game, d, true);
        loop {
            let g = &self.game;
            let team = Team::new(g, d, &aims);
            let can_pay = |price: f64| price * (1.0 + 1e-9) <= g.gold;
            let (mut best, mut now): (Option<(f64, Offer)>, Option<(f64, Offer)>) = (None, None);
            for o in offers(g, d) {
                let deal = team.gain(g, &o) / o.price;
                if best.as_ref().is_none_or(|b| deal > b.0) {
                    best = Some((deal, o));
                }
                if can_pay(o.price) && now.as_ref().is_none_or(|b| deal > b.0) {
                    now = Some((deal, o));
                }
            }
            let (want_deal, want) = best.unwrap();
            let o = if can_pay(want.price) {
                want
            } else {
                match now {
                    Some((deal, o)) if !patient && deal * (want.price - g.gold) > 1.0 => o,
                    _ => return (want.price, want_deal),
                }
            };
            if o.levels > 0 {
                self.buy(d, Buy::Levels(o.hero, o.levels));
            }
            if let Some(m) = o.learn {
                self.buy(d, Buy::Learn(o.hero, m));
            }
        }
    }

    fn press_skills(&mut self) {
        for t in 0..SKILLS {
            if self.game.use_skill(t) {
                self.diary.skill_presses[t] += 1;
            }
        }
    }

    /// Whether the Big creature at the best zone can be beaten now, with or without skills.
    fn can_win(&self, d: &Data, skills: bool) -> bool {
        let mut g = self.game.clone();
        if skills {
            for t in 0..SKILLS {
                g.use_skill(t);
            }
        }
        // Boosts already running may end during the fight, so only count what lasts.
        for s in &mut g.skills {
            if s.on < SKILL_TIME {
                s.on = 0.0;
            }
        }
        g.dps_against(d, d.dex_of(g.highest)) * (BOSS_TIME / HIT_EVERY) >= (d.hp_base(g.highest) * BOSS_HP).ceil()
    }

    fn skills_ready(&self) -> bool {
        (0..SKILLS).all(|t| !self.game.skill_unlocked(t) || self.game.skills[t].wait <= 0.0)
    }

    /// Challenge a trainer and fight it out, pressing the skills when the fights in `press` begin.
    fn fight(&mut self, d: &Data, r: usize, who: usize, press: u8) {
        let expected = if self.skills_ready() { forecast(&self.game, d, r, who, press) } else { 0 };
        let before = self.game.badges[r];
        self.game.challenge(d, r, who, &mut vec![]);
        let mut won = 0;
        while let Some(b) = self.game.battle {
            let m = self.game.monster.as_ref().unwrap();
            if b.mon == 0 && m.intro <= 0.0 && m.hp == m.max && m.next_hit == FIRST_HIT && press >> (b.who - who) & 1 == 1 {
                self.press_skills();
            }
            let ev = self.step(d, self.game.next_moment());
            won += ev.iter().filter(|e| matches!(e, Event::BattleWon { .. })).count();
        }
        self.watch.that(won >= expected, || {
            format!("{} should have lost {expected} fights but lost {won} (badges {before:b})", d.regions[r].trainers[who].name)
        });
    }

    /// Where gold comes in fastest, with this damage multiplier on top of the current one.
    fn best_farm(&self, d: &Data, b: &Boosts) -> (u32, f64) {
        let g = &self.game;
        let top = if g.at_league(d).is_some() { g.highest + 1 } else { g.highest };
        let mut best = (1, 0.0);
        let mut last = (usize::MAX, 0.0);
        for z in (top.saturating_sub(40).max(1)..top).rev().filter(|&z| !is_boss(z)) {
            let sp = d.dex_of(z);
            if sp != last.0 {
                last = (sp, g.dps_with(d, sp, b).round());
            }
            let (gold, time) = g.farm_with(d, z, last.1);
            if gold / time > best.1 {
                best = (z, gold / time);
            }
        }
        best
    }

    /// The year player's farm: of the zones that pay about the best, the Big one where a shiny is still to be
    /// found and most fall. Returns the zone, gold per second and kills per second.
    fn best_farm_for_shinies(&self, d: &Data, b: &Boosts) -> (u32, f64, f64) {
        let g = &self.game;
        let top = if g.at_league(d).is_some() { g.highest + 1 } else { g.highest };
        let mut all: Vec<(u32, f64, f64)> = vec![];
        let mut last = (usize::MAX, 0.0);
        for z in (top.saturating_sub(120).max(1)..top).rev().filter(|&z| !is_boss(z) || d.can_be_shiny(z)) {
            let sp = d.dex_of(z);
            if sp != last.0 {
                last = (sp, g.dps_with(d, sp, b).round());
            }
            if is_boss(z) && last.1 * BOSS_TIME < (d.hp_base(z) * BOSS_HP).ceil() {
                continue;
            }
            let (gold, time) = g.farm_with(d, z, last.1);
            all.push((z, gold / time, 1.0 / time));
        }
        let most = all.iter().map(|x| x.1).fold(0.0, f64::max);
        let fresh = |x: &&(u32, f64, f64)| x.1 >= 0.98 * most && is_boss(x.0) && !g.is_shiny(d, d.dex_of(x.0) as u32 + 1);
        let best = all.iter().filter(fresh).max_by(|a, b| a.2.total_cmp(&b.2));
        *best.or(all.iter().max_by(|a, b| a.1.total_cmp(&b.1))).unwrap_or(&(1, 1.0, 1.0))
    }

    /// The shiny most worth hunting on purpose: its hero's place in the list, the seconds an average hunt still
    /// takes, and what it is worth per second.
    fn best_hunt(&self, d: &Data, b: &Boosts) -> Option<(usize, f64, f64)> {
        let g = &self.game;
        let team = Team::new(g, d, &targets(g, d, true));
        let mut best: Option<(usize, f64, f64)> = None;
        for (i, h) in g.heroes.iter().enumerate().filter(|(_, h)| h.number != TRAINER && !h.shiny) {
            let c = d.creature(h.number).unwrap();
            let zone = d.hunt_zone(h.number);
            let sp = d.dex_of(zone);
            if zone >= g.highest {
                continue; // its final evolution has not been beaten yet
            }
            // Old zones fall to 10 a hit whatever the matchup, so only work out the damage for recent ones.
            let time = if d.hp_base(zone) * 1e7 < d.hp_base(g.highest) {
                (FIRST_HIT + DEATH_TIME) / OVERKILL as f64
            } else {
                let dps = g.dps_with(d, sp, b).round();
                if dps * BOSS_TIME < (d.hp_base(zone) * BOSS_HP).ceil() {
                    continue;
                }
                g.farm_with(d, zone, dps).1
            };
            let seconds = (SHINY_ODDS as f64 - self.diary.kills.get(&c.family).copied().unwrap_or(0.0)).max(1.0) * time;
            let doubled = Offer { hero: i, levels: 0, learn: None, price: 0.0, raw: h.raw() * SHINY_BOOST, team: SHINY_TEAM, gold: 0 };
            let worth = team.gain(g, &doubled) / seconds;
            if best.is_none_or(|x| worth > x.2) {
                best = Some((i, seconds, worth));
            }
        }
        best
    }

    /// Count kills towards the shiny of a creature's family.
    fn count_kills(&mut self, d: &Data, number: u32, kills: f64, on_purpose: bool) {
        let family = d.creature(number).unwrap().family;
        let sum = self.diary.kills.entry(family).or_default();
        *sum += kills;
        if *sum >= SHINY_ODDS as f64 && self.game.catch_shiny(d, number) {
            self.diary.shinies.push((family, self.seconds, on_purpose));
        }
    }

    /// Play every hit until the clock shows `until`, or `max_zone` is beaten.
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
            // With a trainer to beat, keep the skills until they are all ready.
            let mut hold = false;
            if let Some((r, who, press)) = worth_challenging(&self.game, d, plan.skills != SkillUse::Never) {
                if self.skills_ready() {
                    self.fight(d, r, who, press);
                } else {
                    hold = true;
                }
            }
            let top = self.game.highest;
            let boss_next = is_boss(top) && self.game.at_league(d).is_none();
            let zone = if !is_boss(top) || (boss_next && self.can_win(d, false)) {
                top
            } else if boss_next && !hold && plan.skills != SkillUse::Never && self.can_win(d, true) {
                self.press_skills();
                top
            } else {
                self.best_farm(d, &self.game.boosts(d)).0
            };
            if plan.skills == SkillUse::Always && !hold {
                self.press_skills();
            }
            self.game.auto_advance = false;
            self.game.go_zone(d, zone, &mut vec![]);
        }
    }

    /// How strong this position would be with its gold spent.
    fn potential(&self, d: &Data, aims: &Targets) -> f64 {
        let mut r = Run { game: self.game.clone(), quick: true, ..Default::default() };
        r.shop(d, Plan { think_ahead: false, save_up: false, skills: SkillUse::Never });
        strength(&r.game, d, aims)
    }

    /// Play until `done`, skipping ahead while farming. Stops early at `limit` seconds.
    /// While farming, skills are counted as on for 30 seconds out of every 300.
    pub fn play_ahead(&mut self, d: &Data, done: impl Fn(&Game) -> bool, limit: f64) {
        self.game.auto_advance = false;
        while !done(&self.game) && self.seconds < limit {
            let (need, deal) = self.shop_ahead(d, false);
            let g = &self.game;
            let fight = worth_challenging(g, d, true);
            let boss_next = is_boss(g.highest) && g.at_league(d).is_none();
            let calm = g.boosts(d);
            if fight.is_none() && !is_boss(g.highest) {
                let sp = d.dex_of(g.highest);
                let dps = g.dps_with(d, sp, &calm).round();
                if g.farm_with(d, g.highest, dps).1 < 60.0 {
                    let mut ev = vec![];
                    self.seconds += self.game.sweep_zone(d, dps, &mut ev);
                    continue;
                }
            }
            let ready = self.skills_ready();
            if let (Some((r, who, press)), true) = (fight, ready) {
                self.fight(d, r, who, press);
                continue;
            }
            if fight.is_none() && boss_next && self.can_win(d, ready) {
                self.game.zone = self.game.highest;
                self.game.monster = None;
                if !self.can_win(d, false) {
                    self.press_skills();
                }
                let before = self.game.heroes.len() + self.game.badges.len();
                let top = self.game.highest;
                while self.game.highest == top && self.game.at_league(d).is_none() {
                    let ev = self.step(d, self.game.next_moment());
                    if ev.iter().any(|e| matches!(e, Event::BossFailed { .. })) {
                        self.watch.that(false, || format!("the bot had enough damage for zone {top} but still lost ({before})"));
                        break;
                    }
                }
                self.step(d, DEATH_TIME);
                continue;
            }
            // Farm until the next purchase, or until the skills are back if only they are missing.
            let g = &self.game;
            let (farm_zone, farm_rate, kill_rate) = self.best_farm_for_shinies(d, &calm);
            let rate = 0.9 * farm_rate + 0.1 * self.best_farm(d, &with_all_skills(g, calm)).1;
            let mut dt = ((need * (1.0 + 1e-9) - g.gold) / rate).max(1.0);
            if !ready {
                dt = dt.min(g.skills.iter().map(|s| s.wait).fold(1.0, f64::max));
            }
            let mut dt = dt.min(limit - self.seconds + 1.0);
            // Hunt a shiny instead when that makes the team stronger faster than gold would.
            if dt > 60.0 {
                if let Some((i, seconds, worth)) = self.best_hunt(d, &calm) {
                    if worth > deal * rate {
                        let number = g.heroes[i].number;
                        self.game.earn(0.0, seconds); // old zones pay next to nothing
                        self.seconds += seconds;
                        self.count_kills(d, number, SHINY_ODDS as f64, true);
                        continue;
                    }
                }
            }
            // Stop when the family being farmed should have turned shiny.
            let number = d.dex_of(farm_zone) as u32 + 1;
            let shiny_here = is_boss(farm_zone) && !g.is_shiny(d, number);
            if shiny_here {
                let so_far = self.diary.kills.get(&d.dex[number as usize - 1].family).copied().unwrap_or(0.0);
                dt = dt.min(((SHINY_ODDS as f64 - so_far) / kill_rate).max(1.0));
            }
            self.game.earn(rate * dt, dt);
            if shiny_here {
                self.count_kills(d, number, dt * kill_rate, false);
            }
            self.seconds += dt;
        }
    }
}

/// The whole journey with one good plan, up to `zone` or `max_seconds`.
pub fn play_year(d: &Data, zone: u32, max_seconds: f64) -> Run {
    let mut r = Run { quick: true, ..Default::default() };
    r.play_ahead(d, |g| g.highest > zone, max_seconds);
    r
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
        let aims: Targets = vec![(d.dex_of(top), 1.0), (d.dex_of(top + PER), 1.0)];
        let mut ranked: Vec<(f64, Run)> = done.into_iter().map(|(_, r)| (r.potential(d, &aims), r)).collect();
        ranked.sort_by(|a, b| b.1.game.highest.cmp(&a.1.game.highest).then(b.0.total_cmp(&a.0)));
        ranked.dedup_by(|a, b| a.0 == b.0 && a.1.game.gold == b.1.game.gold && a.1.game.heroes == b.1.game.heroes);
        let mut strong = ranked.split_off(ranked.len().min(keep.div_ceil(2)));
        strong.sort_by(|a, b| b.0.total_cmp(&a.0));
        strong.truncate(keep / 2);
        field = ranked.into_iter().chain(strong).map(|(_, r)| r).collect();
    }
}

/// A casual player: looks at the game every `every` seconds, spends the gold, fights trainers it can beat,
/// presses the skills that are ready, and turns Auto back on. In between, the game plays itself.
pub fn play_casual(d: &Data, every: f64, max_zone: u32, max_seconds: f64) -> Run {
    let mut r = Run::default();
    let mut look = 0.0;
    while r.seconds < max_seconds && r.game.highest <= max_zone {
        if r.seconds >= look {
            look += every;
            r.shop_ahead(d, true);
            match worth_challenging(&r.game, d, true) {
                Some((region, who, press)) if r.skills_ready() => r.fight(d, region, who, press),
                Some(_) => {} // wait until all skills are ready for the fight
                None => r.press_skills(),
            }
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
        let best = play_best(&d, &[SkillUse::Bosses, SkillUse::Always], 2, 230, 24.0 * 3600.0);
        assert_eq!(best.watch.problems, Vec::<String>::new());
        assert!(best.game.has_badge(0, 0), "Brock opens at zone 170");
        let casual = play_casual(&d, 120.0, 230, 96.0 * 3600.0);
        assert_eq!(casual.watch.problems, Vec::<String>::new());
        assert!(best.game.highest > 230 && casual.game.highest > 230);
        assert!(best.seconds < casual.seconds);
    }

    /// The whole journey can be finished, and the numbers fit. How long it takes is not checked here: the owner
    /// wants one balance pass to a year at the end, not after every change (see HANDOVER.md).
    #[test]
    fn the_whole_journey_can_be_finished() {
        let d = Data::load();
        let end = d.region_ends[REGIONS - 1] * PER;
        let r = play_year(&d, end, 20_000.0 * 86400.0);
        assert_eq!(r.watch.problems, Vec::<String>::new());
        assert_eq!(r.diary.wins.len(), REGIONS * TRAINERS, "every gym leader, Elite Four member and Champion");
        assert!(r.game.highest > end);
        assert!(r.game.dps(&d).is_finite() && r.game.gold.is_finite());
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
        assert!(find(|g| g.highest = 1600) > 0, "past Mew without beating the league");
        assert!(find(|g| g.badges[0] = 1 << 7) > 0, "a badge from a gym that is not open");
        assert!(find(|g| g.heroes.push(g.heroes[1].clone())) > 0);
        assert!(find(|g| g.monster.as_mut().unwrap().hp = 0.5) > 0);
        let mut w = Watch::default();
        w.check(&good, &good, &d, &[Event::Hit(good.dps(&d) + 1.0)]);
        assert_eq!(w.problems.len(), 1);
    }
}
