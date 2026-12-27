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

use crate::mechanics::*;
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
        Buy::Learn(i, m) => g.upgrade_price(i, g.move_level(d, i, m).unwrap_or(0)),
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
    /// What it does to gold, as a logarithm.
    gold: f64,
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
    for (i, h) in g.heroes.iter().enumerate().filter(|(_, h)| !h.away) {
        let mut add = |levels: u32, learn: Option<(u32, u16)>| {
            let mut o = Offer { hero: i, levels, learn: learn.map(|l| l.1), price: 0.0, raw: 0.0, team: 1.0, gold: 0.0 };
            if levels > 0 {
                o.price += g.bulk(i, Qty::N(levels)).1;
            }
            let level = h.level + levels;
            if h.level == 0 {
                // Moves it knows from the start count from its first level on
                o.team *= TEAM_MOVE.powi(h.team_moves);
                o.gold += h.gold_moves as f64 * GOLD_MOVE.ln();
                match h.ability {
                    Some(AbilityKind::Team) => o.team *= TEAM_ABILITY,
                    Some(AbilityKind::Gold) => o.gold += GOLD_ABILITY.ln(),
                    _ => {}
                }
            }
            if h.number == TRAINER {
                o.team = (1.0 + TRAINER_TEAM * level as f64) / g.trainer_mult();
            }
            o.raw = h.raw_at(level);
            if let Some((at, m)) = learn {
                o.price += g.upgrade_price(i, at);
                match d.moves[m as usize].kind {
                    MoveKind::Attack(_) => o.raw *= d.move_mult(h.number, m),
                    MoveKind::Team => o.team *= TEAM_MOVE,
                    MoveKind::Gold => o.gold += GOLD_MOVE.ln(),
                }
            }
            out.push(o);
        };
        add(1, None);
        add(DOUBLE - h.level % DOUBLE, None);
        if h.number != TRAINER && h.level < MASTER_LEVEL {
            add(MASTER_LEVEL - h.level, None);
        }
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
        let b = Boosts { big: false, ..g.boosts(d) };
        let parts = t
            .iter()
            .map(|&(sp, share)| {
                let eff: [f64; TYPES] = std::array::from_fn(|t| d.effectiveness(t, sp));
                let each: Vec<f64> = g
                    .heroes
                    .iter()
                    .map(|h| h.type_factor(d, &eff) * h.boost_factor(d, &b) * (1.0 + h.critical_chance(d) * (g.critical_mult() - 1.0)))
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
        let mut total = o.gold;
        for (share, all, sum, each) in &self.parts {
            let now = BASE_DPS + sum * all;
            let after = BASE_DPS + (sum + (o.raw - was) * each[o.hero]) * all * o.team;
            total += share * (after / now).ln();
        }
        total
    }
}

/// Everyone that will be fought when challenging trainer `who`.
fn trainer_targets(g: &Game, d: &Data, r: usize, who: usize) -> Targets {
    if r == TOWER {
        return g.opponents(d, r, who).iter().map(|x| (x.0 as usize - 1, x.1)).collect();
    }
    let last = if who < GYMS { who } else { CHAMPION };
    (who..=last).flat_map(|w| d.regions[r].trainers[w].team.iter().map(|m| (m.0 as usize - 1, 1.0))).collect()
}

/// Put the monsters that do most against these creatures in the party.
fn pick_party(g: &mut Game, d: &Data, t: &Targets) {
    if g.busy() || g.heroes.len() < 2 {
        return;
    }
    let team = Team::new(g, d, t);
    let mut worth: Vec<(f64, usize)> = (1..g.heroes.len())
        .map(|i| {
            let h = &g.heroes[i];
            let raw = h.raw() / h.party_boost / if h.mega { MEGA_BOOST } else { 1.0 };
            (raw * team.parts.iter().map(|p| p.0 * p.3[i] / p.2.max(1e-300)).sum::<f64>(), i)
        })
        .collect();
    worth.sort_by(|a, b| b.0.total_cmp(&a.0));
    worth.retain(|x| !g.heroes[x.1].away);
    g.party = worth.iter().take(PARTY).map(|x| x.1).collect();
    g.megas = worth.iter().map(|x| x.1).filter(|&i| g.can_mega(d, i) && g.heroes[i].level > 0).take(g.megas_at_once()).collect();
    g.show_party();
    // A monster that brings good weather can be worth the last place.
    let score = |g: &Game| {
        let b = g.boosts(d);
        t.iter().map(|&(sp, w)| w * g.exact_average_dps(d, sp, &b).ln()).sum::<f64>()
    };
    let makers: Vec<usize> = worth.iter().map(|x| x.1).filter(|&i| matches!(g.heroes[i].ability, Some(AbilityKind::Brings(_))) && g.heroes[i].level > 0).collect();
    if makers.is_empty() || g.party.len() < PARTY {
        return;
    }
    let usual = g.party.clone();
    let mut best = (score(g), usual.clone());
    let mut tried = [false; WEATHERS];
    for i in makers {
        let Some(AbilityKind::Brings(w)) = g.heroes[i].ability else { continue };
        if std::mem::replace(&mut tried[w], true) {
            continue; // the strongest one that brings it was tried already
        }
        g.party = usual.iter().copied().filter(|&k| k != i).take(PARTY - 1).chain(std::iter::once(i)).collect();
        g.show_party();
        let s = score(g);
        if s > best.0 {
            best = (s, g.party.clone());
        }
    }
    g.party = best.1;
    g.show_party();
}

/// How strong a position is: damage times gold, against the creatures that matter.
fn strength(g: &Game, d: &Data, t: &Targets) -> f64 {
    let b = Boosts { big: false, ..g.boosts(d) };
    t.iter().map(|&(sp, w)| w * g.exact_average_dps(d, sp, &b).ln()).sum::<f64>() / t.iter().map(|x| x.1).sum::<f64>() + g.gold_mult().ln()
}

/// How many trainers in a row would be beaten from `who` on, starting with every skill ready.
/// Bit w of `press` = press the skills when the w-th fight begins (if they have recharged).
/// Works it out hit by hit, exactly as the game does it.
pub fn forecast(g: &Game, d: &Data, r: usize, who: usize, press: u8) -> usize {
    let mut calm_game = g.clone();
    calm_game.skills = [Skill::default(); SKILLS];
    calm_game.x_attack = 0.0;
    calm_game.treats = Default::default();
    pick_party(&mut calm_game, d, &trainer_targets(g, d, r, who));
    let g = &{
        let mut with = g.clone();
        pick_party(&mut with, d, &trainer_targets(g, d, r, who));
        with
    };
    let mut b = calm_game.boosts(d).against_big();
    let (mut on, mut wait, mut won) = (0.0f64, 0.0f64, 0);
    let last = if who < GYMS || r == TOWER { who } else { CHAMPION };
    for w in who..=last {
        on -= BATTLE_INTRO;
        wait -= BATTLE_INTRO;
        if press >> (w - who) & 1 == 1 && wait <= 1e-9 {
            on = SKILL_TIME;
            wait = g.skill_recharge();
        }
        let hot = with_all_skills(g, b);
        let mut timer = g.battle_time(w);
        for (n, mut hp) in g.opponents(d, r, w) {
            let sp = n as usize - 1;
            let (calm_dps, hot_dps) = (calm_game.dps_with(d, sp, &b).round(), calm_game.dps_with(d, sp, &hot).round());
            // Damage while the skills are on, then the rest without them
            let mut time = hp / hot_dps;
            if time > on.max(0.0) {
                hp -= hot_dps * on.max(0.0);
                time = on.max(0.0) + hp / calm_dps;
            }
            let time = time.max(APPEAR);
            timer -= time;
            if timer < 1e-6 {
                return won;
            }
            on -= time;
            wait -= time;
            on -= DEATH_TIME;
            wait -= DEATH_TIME;
        }
        won += 1;
        if r == TOWER {
            return won;
        }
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
        b.by_type[t] *= g.skill_boost();
        b.skills_on |= 1 << t;
    }
    if g.skill_unlocked(STELLAR) {
        b.all *= g.skill_boost();
    }
    b
}

/// Ways to spread the skills over a league run (5 fights, at most 90 seconds each, 5 minutes to recharge).
const LEAGUE_PRESSES: [u8; 7] = [0b11111, 0b10000, 0b11000, 0b10010, 0b10001, 0b00100, 0b01001];

/// The trainer worth challenging now, and when to press the skills.
fn worth_challenging(g: &Game, d: &Data, skills: bool) -> Option<(usize, usize, u8)> {
    if g.busy() {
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
    if g.has_tower() && forecast(g, d, TOWER, 0, press) == 1 {
        return Some((TOWER, 0, press));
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
    /// Fights with roaming legendaries, how many were won, and the Battle Points from them.
    pub roamers: (u32, u32, f64),
    pub gifts: u32,
    pub gift_points: f64,
    pub jobs: u32,
    pub job_points: f64,
    pub berries: u32,
    /// Every ascension: when, the highest zone, and the Battle Points it paid.
    pub ascensions: Vec<(f64, u32, f64)>,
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
            self.that(m.hp.is_finite() && m.hp <= m.max && m.max.fract() == 0.0, || format!("a creature in zone {z} has {} HP", m.hp));
            let roamer = g.roamer.filter(|_| g.roaming).map(|r| r.number as usize - 1);
            let right = if g.roaming { roamer.unwrap_or(m.sp) } else { g.battle.as_ref().map_or(d.dex_of(z), |b| g.opponents(d, b.region, b.who)[b.mon].0 as usize - 1) };
            self.that(m.sp == right, || format!("the wrong creature is in zone {z}"));
        }
        // The HP bar falls by the DPS shown, or up to double with critical hits.
        if let (Some(a), Some(m), true) = (&before.monster, &g.monster, ev.is_empty() && g.heroes == before.heroes) {
            let expected = before.dps_against(d, a.sp) * (g.stats.seconds - before.stats.seconds);
            let steady = a.intro <= 0.0 && a.dead <= 0.0 && m.sp == a.sp && m.dead <= 0.0;
            let slack = 1e-6 * m.max;
            self.that(!steady || (expected - slack..=before.critical_mult() * expected + slack).contains(&(a.hp - m.hp)), || {
                format!("a creature in zone {z} lost {} HP, but the DPS shown makes that {expected}", a.hp - m.hp)
            });
        }
        for e in ev {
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
        self.that(g.heroes.iter().all(|h| (h.shiny > 0) == g.is_shiny(d, h.number)) && g.heroes.iter().filter(|h| h.in_party).count() == g.party.len(), || format!("a hero has the wrong shininess at zone {z}"));

        match Game::from_json(d, &g.to_json()) {
            None => self.that(false, || format!("the save at zone {z} does not load")),
            Some(back) => {
                let same = back.heroes == g.heroes
                    && (back.gold / g.gold.max(1.0) - g.gold / g.gold.max(1.0)).abs() < 1e-9
                    && (back.zone, back.highest, back.kills, back.skills_unlocked) == (g.zone, g.highest, g.kills, g.skills_unlocked)
                    && back.badges == g.badges
                    && back.battle == g.battle
                    && (back.roamer, back.roaming, back.found == g.found) == (g.roamer, g.roaming, true)
                    && (&back.megas, &back.jobs, back.gifts, back.weather, back.tower) == (&g.megas, &g.jobs, g.gifts, g.weather, g.tower)
                    && (back.partner, &back.medals, &back.hall, &back.eggs) == (g.partner, &g.medals, &g.hall, &g.eggs)
                    && back.best_ever == g.best_ever.max(g.highest)
                    && (back.roam_wait - g.roam_wait).abs() < 1e-6
                    && back.patch.iter().zip(&g.patch).all(|(a, b)| a.berry == b.berry && (a.left - b.left).abs() < 1e-6)
                    && back.treats == g.treats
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
        for i in (0..g.heroes.len()).filter(|&i| !g.heroes[i].away) {
            let name = d.creature(g.heroes[i].number).map_or(TRAINER_NAME, |c| &c.name);
            self.that(g.next_level_gain(d, i) > 0.0, || format!("a level of {name} adds no damage at zone {z}"));
        }

        for t in (0..SKILLS).filter(|&t| g.skill_unlocked(t)) {
            let mut s = g.clone();
            s.skills = [Skill::default(); SKILLS];
            // Only the ones it is for: next to the strongest monsters the rest can be lost to rounding
            let counts = |h: &Hero| t == STELLAR || d.creature(h.number).is_some_and(|c| c.types.contains(&t));
            let has = |s: &Game| (0..s.heroes.len()).filter(|&i| counts(&s.heroes[i])).map(|i| s.hero_dps(d, i)).sum::<f64>();
            let mine = g.heroes.iter().any(|h| h.level > 0 && !h.away && (t == STELLAR || d.creature(h.number).is_some_and(|c| c.types.contains(&t))));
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
    /// Ascend once it pays this many times all Battle Points earned so far (and more waiting would pay less). 0 = never.
    pub ascend_at: f64,
    /// When this journey started, and the highest zone with the time it was reached.
    pub started: f64,
    pub reached: (u32, f64),
    /// A player with a life: plays for SESSION seconds, then is away for this long. 0 = never away.
    pub every: f64,
    /// When this session ends.
    pub until: f64,
}

pub const SESSION: f64 = 900.0;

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
            if self.diary.stops.last().is_some_and(|s| s.zone >= zone) {
                continue; // been here before an ascension
            }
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
        let here = targets(&self.game, d, false);
        pick_party(&mut self.game, d, &here);
        loop {
            self.buy_trainer_boosts();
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
        let here = targets(&self.game, d, false);
        pick_party(&mut self.game, d, &here);
        loop {
            self.buy_trainer_boosts();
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

    /// The Trainer's upgrades double everything for the price of ten levels, so they are always worth it at once.
    fn buy_trainer_boosts(&mut self) {
        while self.game.can_buy_trainer_boost() {
            let (gold, price) = (self.game.gold, self.game.trainer_boost(self.game.trainer_boosts).1);
            let ok = self.game.buy_trainer_boost();
            self.watch.that(ok && (gold - self.game.gold - price).abs() <= gold * 1e-9 + 1e-6, || "a Trainer upgrade did not cost what it said".into());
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
        // Boosts already running may end during the fight, so only count fresh ones, for as long as they last.
        for s in &mut g.skills {
            if s.on < SKILL_TIME {
                s.on = 0.0;
            }
        }
        let sp = d.dex_of(g.highest);
        g.x_attack = 0.0;
        g.treats.iter_mut().filter(|t| **t < 120.0).for_each(|t| *t = 0.0);
        let hot = g.dps_with(d, sp, &g.boosts(d).against_big()).round();
        g.skills.iter_mut().for_each(|s| s.on = 0.0);
        let calm = g.dps_with(d, sp, &g.boosts(d).against_big()).round();
        let time = g.boss_time();
        hot * time.min(SKILL_TIME) + calm * (time - SKILL_TIME).max(0.0) >= g.zone_hp(d, g.highest) * (1.0 + 1e-6)
    }

    fn skills_ready(&self) -> bool {
        (0..SKILLS).all(|t| !self.game.skill_unlocked(t) || self.game.skills[t].wait <= 0.0)
    }

    /// Challenge a trainer and fight it out, pressing the skills when the fights in `press` begin.
    fn fight(&mut self, d: &Data, r: usize, who: usize, press: u8) {
        let expected = if self.skills_ready() { forecast(&self.game, d, r, who, press) } else { 0 };
        let before = if r == TOWER { 0 } else { self.game.badges[r] };
        let foes = trainer_targets(&self.game, d, r, who);
        pick_party(&mut self.game, d, &foes);
        if r == TOWER {
            self.game.fight_tower(d, &mut vec![]);
        } else {
            self.game.challenge(d, r, who, &mut vec![]);
        }
        let mut won = 0;
        while let Some(b) = self.game.battle {
            let m = self.game.monster.as_ref().unwrap();
            if b.mon == 0 && m.intro <= 0.0 && m.hp == m.max && m.appear == APPEAR && press >> (b.who - who) & 1 == 1 {
                self.press_skills();
            }
            let ev = self.step(d, self.game.next_moment(d));
            won += ev.iter().filter(|e| matches!(e, Event::BattleWon { .. } | Event::TowerWon { .. })).count();
        }
        self.watch.that(won >= expected, || {
            format!("{} {who} should have lost {expected} fights but lost {won} (badges {before:b})", if r == TOWER { "the tower" } else { &d.regions[r].name })
        });
    }

    /// Fight the roaming legendary if one is near and the skills are ready. Even a lost fight is worth it: it stays hurt.
    fn fight_roamer(&mut self, d: &Data, skills: bool) -> bool {
        let Some(near) = self.game.roamer_near().filter(|_| !skills || self.skills_ready()) else { return false };
        pick_party(&mut self.game, d, &vec![(near.number as usize - 1, 1.0)]);
        self.game.fight_roamer(d, &mut vec![]);
        self.diary.roamers.0 += 1;
        let (mut pressed, mut seconds) = (!skills, 0.0);
        while self.game.roaming {
            if !pressed && self.game.monster.as_ref().is_some_and(|m| m.intro <= 0.0) {
                pressed = true;
                self.press_skills();
            }
            let dt = self.game.next_moment(d);
            seconds += dt;
            let ev = self.step(d, dt);
            for e in &ev {
                if let Event::RoamerBeaten { points, .. } = e {
                    self.diary.roamers.1 += 1;
                    self.diary.roamers.2 += points;
                }
            }
        }
        self.watch.that(seconds < self.game.roam_time() + BATTLE_INTRO + DEATH_TIME + 0.1, || format!("a fight with a roaming legendary took {seconds} seconds"));
        true
    }

    /// Open the gifts, collect from finished jobs and send monsters on new ones.
    fn collect(&mut self, d: &Data) {
        if self.game.partner.is_none() {
            let water = self.game.starters(d)[2]; // the most common type
            self.game.choose_partner(d, water);
        }
        while let Some(gift) = self.game.open_gift(d, &mut vec![]) {
            self.diary.gifts += 1;
            if let Gift::Points(n) = gift {
                self.diary.gift_points += n;
            }
        }
        if let Some((right, _)) = self.game.quiz(d) {
            self.game.answer_quiz(d, right);
        }
        self.tend_patch(d);
        for k in 0..self.game.jobs.len() {
            if let Some((_, points, _)) = self.game.finish_job(d, k) {
                self.diary.jobs += 1;
                self.diary.job_points += points;
            }
            if self.game.heroes.len() > 2 * PARTY + self.game.job_slots() * JOB_TEAM {
                let team = self.game.job_team(d, k); // only ones nobody will miss
                self.game.send_job(d, k, &team);
            }
        }
    }

    /// Berries: always the flavour that does the most for the damage, one after another, so it never works twice at once.
    fn tend_patch(&mut self, d: &Data) {
        if !self.game.has_patch() {
            return;
        }
        for k in 0..PLOTS {
            if self.game.treats.iter().all(|&t| t <= 0.0) && self.game.eat(k).is_some() {
                self.diary.berries += 1;
            }
        }
        if self.game.patch.iter().any(|p| p.berry.is_none()) {
            let b = self.game.boosts(d);
            let mut worth = [0.0; FLAVOURS.len()];
            for h in &self.game.heroes {
                if let Some(f) = h.flavour() {
                    worth[f] += h.raw() * h.boost_factor(d, &b);
                }
            }
            let best = (0..worth.len()).max_by(|&a, &b| worth[a].total_cmp(&worth[b])).unwrap();
            (0..PLOTS).for_each(|k| {
                self.game.plant(k, best);
            });
        }
    }

    /// Farm for `dt` seconds at this rate, opening gifts on the way. Stops when a berry starts or stops working, because
    /// the rate changes then.
    fn farm(&mut self, d: &Data, rate: f64, dt: f64) {
        let mut left = dt;
        while left > 0.0 {
            let on = self.game.treat_bits();
            let part = self.game.treats.iter().filter(|&&t| t > 0.0).fold(left.min(2.0 * GIFT_WAIT), |a, &t| a.min(t));
            self.game.earn(d, rate * part * if self.game.x_attack > 0.0 { 1.0 + self.game.x_attack.min(part) / part } else { 1.0 }, part);
            self.game.look_for_virus(part / (APPEAR + DEATH_TIME), &mut vec![]);
            self.seconds += part;
            left -= part;
            self.collect(d);
            if self.game.treat_bits() != on {
                break;
            }
        }
    }

    /// Where gold comes in fastest: always the highest normal zone (`rules` has a test for that).
    fn farm_zone(&self) -> u32 {
        let top = self.game.highest;
        if is_boss(top) { top - 1 } else { top }
    }

    /// Gold per second in a zone with these boosts.
    fn gold_rate(&self, d: &Data, zone: u32, b: &Boosts) -> f64 {
        let (gold, time) = self.game.farm_with(d, zone, b);
        gold / time
    }

    /// The shiny most worth hunting on purpose: its hero's place in the list, the seconds an average hunt still
    /// takes, and what it is worth per second. `per_gold` is what a gold piece is worth: old zones pay less.
    fn best_hunt(&self, d: &Data, b: &Boosts, per_gold: f64) -> Option<(usize, f64, f64)> {
        let g = &self.game;
        let team = Team::new(g, d, &targets(g, d, true));
        let full = self.gold_rate(d, self.farm_zone(), b);
        let mut best: Option<(usize, f64, f64)> = None;
        for (i, h) in g.heroes.iter().enumerate().filter(|(_, h)| h.number != TRAINER && !h.away && !g.found.contains(&d.creature(h.number).unwrap().family)) {
            let c = d.creature(h.number).unwrap();
            let zone = d.hunt_zone(h.number);
            let sp = d.dex_of(zone);
            if zone >= g.highest {
                continue; // its final evolution has not been beaten yet
            }
            // Every overkilled one counts, so old zones give up their shiny at once: it only takes getting there,
            // one batch, and the shiny's entrance.
            let kills = if d.hp_base(zone) * 1e7 < d.hp_base(g.highest) {
                f64::INFINITY
            } else {
                let dps = g.dps_with(d, sp, &b.against_big()).round();
                let hp = g.zone_hp(d, zone);
                if dps * g.boss_time() < hp {
                    continue;
                }
                dps / hp
            };
            let need = (SHINY_ODDS as f64 / g.shiny_luck() - self.diary.kills.get(&c.family).copied().unwrap_or(0.0)).max(1.0);
            let seconds = need / kills + SHINY_INTRO + 2.0 * (APPEAR + DEATH_TIME);
            let doubled = Offer { hero: i, levels: 0, learn: None, price: 0.0, raw: h.raw() * (2.0 + h.shiny as f64) / (1.0 + h.shiny as f64), team: if h.shiny > 0 { 1.0 } else { SHINY_TEAM }, gold: 0.0 };
            let worth = team.gain(g, &doubled) / seconds + per_gold * full * (d.zone_gold(zone) / d.zone_gold(self.farm_zone()));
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
        if *sum >= (SHINY_ODDS as f64 / self.game.shiny_luck()).floor() && !self.game.found.contains(&family) {
            let treasure = self.game.shiny_treasure(d);
            self.game.earn(d, treasure, 0.0);
            self.game.catch_shiny(d, number);
            self.diary.shinies.push((family, self.seconds, on_purpose));
        }
    }

    /// Play every hit until the clock shows `until`, or `max_zone` is beaten.
    fn play(&mut self, d: &Data, plan: Plan, until: f64, max_zone: u32) {
        let mut waiting_for = 0.0;
        while self.game.highest <= max_zone && self.seconds < until {
            let ev = self.step(d, self.game.next_moment(d));
            if ev.iter().any(|e| matches!(e, Event::BossFailed { .. })) {
                let z = self.game.highest;
                self.watch.that(false, || format!("the bot had enough damage for zone {z} but still lost"));
            }
            // Decide when a new monster appears, so no time is gained by skipping the defeat animation.
            if !ev.contains(&Event::Spawned) {
                continue;
            }
            self.collect(d);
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
            if !hold && self.fight_roamer(d, plan.skills != SkillUse::Never) {
                waiting_for = 0.0; // shop again, which also puts the usual party back
                continue;
            }
            let top = self.game.highest;
            let boss_next = is_boss(top) && self.game.at_league(d).is_none();
            let zone = if !is_boss(top) || (boss_next && self.can_win(d, false)) {
                top
            } else if boss_next && !hold && plan.skills != SkillUse::Never && self.can_win(d, true) {
                self.press_skills();
                top
            } else {
                self.farm_zone()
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

    /// Ascend when the next Pokémon would add points more slowly than this journey did on average.
    fn wants_to_ascend(&mut self) -> bool {
        if self.reached.0 != self.game.highest {
            self.reached = (self.game.highest, self.seconds);
        }
        let gain = self.game.bp_waiting();
        if self.ascend_at <= 0.0 || gain < (self.ascend_at * self.game.bp_earned).max(1.0) || self.game.busy() {
            return false;
        }
        let more = (1.0 + PER as f64 / self.game.highest as f64).powf(BP_POWER) - 1.0;
        self.seconds - self.reached.1 > more * (self.seconds - self.started)
    }

    /// Spend all Battle Points: a little on the items with a last level, the rest on what raises damage and gold.
    fn spend_points(&mut self, d: &Data) {
        let g = &mut self.game;
        for i in [DESTINY_KNOT, MACHO_BRACE, EXP_SHARE, QUICK_CLAW, EXPERT_BELT, LUCKY_EGG, LUCK_INCENSE, FOCUS_BAND, POWER_HERB, SHINY_CHARM] {
            while g.item_bulk(i, Qty::N(1)).0 >= 1.0 && g.item_bulk(i, Qty::N(1)).1 <= 0.1 * g.bp && g.buy_item(i, Qty::N(1)) {}
        }
        g.plate = 2; // Water: the most common type
        let all = g.bp;
        for (i, share) in [(AMULET_COIN, 0.3), (SCOPE_LENS, 0.1), (PLATE, 0.15)] {
            let keep = g.bp - all * share;
            while g.bp > keep {
                let n = (((2.0 * g.items[i] + 1.0).powi(2) + 8.0 * (g.bp - keep)).sqrt() - 2.0 * g.items[i] - 1.0) / 2.0;
                if n < 1.0 || !g.buy_item(i, Qty::N(n.min(4e9) as u32)) {
                    break;
                }
            }
        }
        g.buy_item(LIFE_ORB, Qty::Max);
        let ok = g.bp < 1.0 && g.gold_mult().is_finite() && g.boosts(d).all.is_finite();
        self.watch.that(ok, || "the Battle Points could not all be spent".into());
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
                if g.farm_with(d, g.highest, &calm).1 < 60.0 {
                    let mut ev = vec![];
                    self.seconds += self.game.sweep_zone(d, &calm, &mut ev);
                    continue;
                }
            }
            let ready = self.skills_ready();
            if let (Some((r, who, press)), true) = (fight, ready) {
                self.fight(d, r, who, press);
                continue;
            }
            if fight.is_none() && self.fight_roamer(d, true) {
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
                    let ev = self.step(d, self.game.next_moment(d));
                    if ev.iter().any(|e| matches!(e, Event::BossFailed { .. })) {
                        self.watch.that(false, || format!("the bot had enough damage for zone {top} but still lost ({before})"));
                        break;
                    }
                }
                self.step(d, DEATH_TIME);
                continue;
            }
            if self.wants_to_ascend() {
                self.diary.ascensions.push((self.seconds, self.game.highest, self.game.bp_waiting()));
                let before = self.game.clone();
                self.game.ascend();
                self.watch.that(self.game.badges == before.badges && self.game.shinies == before.shinies && self.game.bp > before.bp && self.game.highest == 1, || "ascending lost something".into());
                self.spend_points(d);
                self.started = self.seconds;
                self.diary.kills.clear();
                continue;
            }
            if self.every > 0.0 && self.seconds >= self.until {
                let mut quiet = self.game.clone(); // what is running now is over long before the next session
                quiet.skills.iter_mut().for_each(|s| s.on = 0.0);
                (quiet.x_attack, quiet.treats) = (0.0, Default::default());
                let rate = self.gold_rate(d, self.farm_zone(), &quiet.boosts(d));
                self.game.earn(d, rate * self.every, self.every);
                self.game.look_for_virus(self.every / (APPEAR + DEATH_TIME), &mut vec![]);
                self.seconds += self.every;
                self.until = self.seconds + SESSION;
                self.collect(d);
                continue;
            }
            // Farm until the next purchase, or until the skills are back if only they are missing.
            let g = &self.game;
            let zone = self.farm_zone();
            let rate = 0.9 * self.gold_rate(d, zone, &calm) + 0.1 * self.gold_rate(d, zone, &with_all_skills(g, calm));
            let mut dt = ((need * (1.0 + 1e-9) - g.gold) / rate).max(1.0);
            if !ready {
                dt = dt.min(g.skills.iter().map(|s| s.wait).fold(1.0, f64::max));
            }
            let dt = dt.min(limit - self.seconds + 1.0);
            let dt = if self.every > 0.0 { dt.min((self.until - self.seconds).max(1.0)) } else { dt };
            // Hunt a shiny instead when that makes the team stronger faster than gold would.
            if dt > 60.0 {
                if let Some((i, seconds, worth)) = self.best_hunt(d, &calm, deal) {
                    if worth > deal * rate {
                        let number = g.heroes[i].number;
                        let gold = self.gold_rate(d, zone, &calm) * (d.zone_gold(d.hunt_zone(number)) / d.zone_gold(zone));
                        self.game.earn(d, gold * seconds, seconds);
                        self.seconds += seconds;
                        self.count_kills(d, number, SHINY_ODDS as f64, true);
                        continue;
                    }
                }
            }
            self.farm(d, rate, dt);
        }
    }
}

/// The whole journey with one good plan, up to `zone` or `max_seconds`.
pub fn play_year(d: &Data, zone: u32, max_seconds: f64) -> Run {
    play_ascending(d, zone, max_seconds, 1.0)
}

/// The same with ascending: `ascend_at` as in `Run`.
pub fn play_ascending(d: &Data, zone: u32, max_seconds: f64, ascend_at: f64) -> Run {
    let mut r = Run { quick: true, ascend_at, ..Default::default() };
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
            r.collect(d);
            r.shop_ahead(d, true);
            match worth_challenging(&r.game, d, true) {
                Some((region, who, press)) if r.skills_ready() => r.fight(d, region, who, press),
                Some(_) => {} // wait until all skills are ready for the fight
                None => {
                    r.fight_roamer(d, true);
                    r.press_skills();
                }
            }
            r.game.auto_advance = true;
        }
        let dt = r.game.next_moment(d).min((look - r.seconds).max(1e-3));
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
        let best = play_best(&d, &[SkillUse::Bosses, SkillUse::Always], 2, 400, 24.0 * 3600.0);
        assert_eq!(best.watch.problems, Vec::<String>::new());
        assert!(best.game.has_badge(0, 0), "Brock opens at zone 170");
        let casual = play_casual(&d, 120.0, 400, 96.0 * 3600.0);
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
        assert!(find(|g| g.monster.as_mut().unwrap().hp = 1e300) > 0);
        let mut w = Watch::default();
        let mut good = good.clone();
        let m = good.monster.as_mut().unwrap();
        (m.intro, m.dead, m.hp) = (0.0, 0.0, m.max);
        let mut hurt = good.clone();
        hurt.monster.as_mut().unwrap().hp *= 0.5; // damage out of nowhere
        w.check(&good, &hurt, &d, &[]);
        assert_eq!(w.problems.len(), 1);
    }
}
