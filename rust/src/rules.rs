//! Erin's First Incremental game rules, with no Godot code in them, so they can be tested with `cargo test`.
//!
//! - Monster HP: zones 1 to 140 use 10 * (z - 1 + 1.55^(z - 1)), later zones multiply by 1.145 per zone.
//!   The Big creature on every 10th zone has 10x HP and a 30 second timer. Gold per kill is ceil(HP / 10).
//! - Heroes: you start with the Trainer. Beating a Big creature for the first time makes it join you;
//!   if you already have the creature it evolves from, it takes that hero's place and keeps its level.
//! - A hero's price grows 7% with each of its own levels, and its damage doubles every 14 of its own levels.
//!   Later heroes cost more and hit harder (hero_cost, hero_damage).
//! - A hero hits with the better of its types against the creature in front of it.
//! - Type skills: having a hero of a type unlocks that type's skill, which doubles the damage of all
//!   heroes of the type for a while and then recharges.
//! - There is no clicking or tapping on monsters. All damage lands as one hit a second.

use serde::{Deserialize, Serialize};

pub const TYPES: usize = 15;
/// Zones per creature. The last zone of each block of 10 is the Big creature.
pub const PER: u32 = 10;
pub const COST_GROWTH: f64 = 1.07;
/// Damage per second you always have, before any heroes.
pub const BASE_DPS: f64 = 1.0;
/// A hero's damage doubles every this many of its own levels.
pub const DOUBLE: u32 = 14;
/// HP divided by this gives the gold a monster drops.
pub const GOLD_DIV: f64 = 10.0;
/// Kills needed on a normal zone before the next zone opens.
pub const KILLS_NEEDED: u32 = 10;
/// Seconds to beat a Big creature.
pub const BOSS_TIME: f64 = 30.0;
/// Damage lands as one hit of your full DPS every this many seconds.
pub const HIT_EVERY: f64 = 1.0;
/// Seconds after a monster appears until the first hit (it has just popped in by then).
pub const FIRST_HIT: f64 = 0.25;
/// Seconds a defeated monster stays on screen before the next one appears.
pub const DEATH_TIME: f64 = 0.35;
/// A "no effect" hit (0x) still deals this fraction, so no zone can wall the player completely.
pub const NO_EFFECT: f64 = 0.25;

/// The Trainer's Pokédex number: not a creature.
pub const TRAINER: u32 = 0;
pub const TRAINER_NAME: &str = "Trainer";
pub const TRAINER_COST: f64 = 5.0;
pub const TRAINER_DAMAGE: f64 = 1.0;
/// A hero's first level costs this many kills' worth of gold from the zone where it joins.
pub const HERO_COST_KILLS: f64 = 5.0;
/// A hero's damage per level is DAMAGE_SCALE * cost^DAMAGE_POWER. The power is below 1 so progress
/// slows down over time. Tuned with the bot: `cargo run --release --example bot`.
pub const DAMAGE_SCALE: f64 = 0.6;
pub const DAMAGE_POWER: f64 = 0.8;

/// Type skills: how long the boost lasts, how strong it is, and seconds from one use to the next.
pub const SKILL_TIME: f64 = 30.0;
pub const SKILL_BOOST: f64 = 2.0;
pub const SKILL_RECHARGE: f64 = 300.0;

/// Hero levels at which each of the 7 upgrades can be bought. The Trainer has no upgrades.
pub const UPGRADE_LEVELS: [u32; 7] = [10, 25, 50, 75, 100, 125, 150];
/// Upgrade price = the hero's level price at that level times this.
pub const UPGRADE_PRICE_MULT: [f64; 7] = [10.0, 10.0, 10.0, 15.0, 20.0, 25.0, 30.0];

/// 1: types were the heroes, each with its own price. 2: types with one shared price. 3: creatures as heroes.
pub const SAVE_VERSION: u32 = 3;

pub const TYPE_NAMES: [&str; TYPES] = [
    "Normal", "Fire", "Water", "Electric", "Grass", "Ice", "Fighting", "Poison", "Ground",
    "Flying", "Psychic", "Bug", "Rock", "Ghost", "Dragon",
];
pub const TYPE_COLOURS: [&str; TYPES] = [
    "#828282", "#e4613e", "#3099e1", "#dfbc28", "#439837", "#47c8c8", "#e49021", "#9354cb",
    "#a4733c", "#74aad0", "#e96c8c", "#9f9f28", "#a9a481", "#6f4570", "#576fbc",
];

/// What one upgrade does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Upgrade {
    /// Multiplies this hero's own damage.
    Own(f64),
    /// Adds to every hero's damage (0.1 = +10%).
    All(f64),
    /// Adds to gold (0.25 = +25%).
    Gold(f64),
}

/// Upgrade `k` for a hero of evolution family `family` (the same before and after evolving).
pub fn upgrade(family: u32, k: usize) -> Upgrade {
    match k {
        3 => Upgrade::Own(4.0),
        4 if family % 2 == 1 => Upgrade::Gold(0.25),
        4 => Upgrade::All(0.1),
        _ => Upgrade::Own(2.0),
    }
}

/// One creature in Pokédex order.
#[derive(Clone, Debug)]
pub struct Creature {
    pub name: String,
    pub types: Vec<usize>,
    /// 0 basic, 1 first evolution, 2 second evolution.
    pub stage: u8,
    pub legendary: bool,
    /// Evolution family id.
    pub family: u32,
    /// Pokédex number it evolves from, 0 if none.
    pub evolves_from: u32,
}

pub struct Data {
    pub dex: Vec<Creature>,
    /// chart[attacker][defender] multiplier.
    pub chart: [[f64; TYPES]; TYPES],
}

impl Data {
    pub fn load() -> Data {
        let raw: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../data/dex.json")).expect("data/dex.json");
        let from: Vec<u32> =
            serde_json::from_str(include_str!("../../data/evolves_from.json")).expect("data/evolves_from.json");
        let dex = raw
            .iter()
            .zip(from)
            .map(|(e, evolves_from)| {
                let mut types = vec![e[1].as_u64().unwrap() as usize];
                if let Some(t2) = e[2].as_i64().filter(|&t| t >= 0) {
                    types.push(t2 as usize);
                }
                Creature {
                    name: e[0].as_str().unwrap().to_string(),
                    types,
                    stage: e[3].as_u64().unwrap_or(0) as u8,
                    legendary: e[4].as_u64().unwrap_or(0) == 1,
                    family: e[5].as_u64().unwrap_or(0) as u32,
                    evolves_from,
                }
            })
            .collect();
        let rows: Vec<Vec<f64>> =
            serde_json::from_str(include_str!("../../data/chart.json")).expect("data/chart.json");
        let mut chart = [[1.0; TYPES]; TYPES];
        for (a, row) in rows.iter().enumerate() {
            for (d, m) in row.iter().enumerate() {
                chart[a][d] = *m;
            }
        }
        Data { dex, chart }
    }

    /// The creature with this Pokédex number, or None for the Trainer.
    pub fn creature(&self, number: u32) -> Option<&Creature> {
        (number > 0).then(|| &self.dex[number as usize - 1])
    }

    /// How well type `attacker` hits creature `sp`. Dual types multiply; 0x counts as NO_EFFECT.
    pub fn effectiveness(&self, attacker: usize, sp: usize) -> f64 {
        let m: f64 = self.dex[sp].types.iter().map(|&d| self.chart[attacker][d]).product();
        if m == 0.0 {
            NO_EFFECT
        } else {
            m
        }
    }

    /// How well a hero hits creature `sp`: the better of its types. The Trainer has no type: always 1.
    pub fn hero_effectiveness(&self, number: u32, sp: usize) -> f64 {
        self.creature(number).map_or(1.0, |c| c.types.iter().map(|&t| self.effectiveness(t, sp)).fold(0.0, f64::max))
    }

    pub fn dex_of(&self, zone: u32) -> usize {
        ((zone - 1) / PER) as usize % self.dex.len()
    }

    /// 0 on the first trip through the Pokédex, 1 on the second ("Elder"), and so on.
    pub fn lap_of(&self, zone: u32) -> u32 {
        (zone - 1) / PER / self.dex.len() as u32
    }

    pub fn display_name(&self, zone: u32) -> String {
        let prefix = ["", "Elder ", "Ancient ", "Mythic "][self.lap_of(zone).min(3) as usize];
        let big = if is_boss(zone) { "Big " } else { "" };
        format!("{big}{prefix}{}", self.dex[self.dex_of(zone)].name)
    }
}

/// Price of a hero's first level.
pub fn hero_cost(number: u32) -> f64 {
    if number == TRAINER {
        TRAINER_COST
    } else {
        (HERO_COST_KILLS * hp_base(number * PER) / GOLD_DIV).ceil()
    }
}

/// Damage per second of each level, before doubling and upgrades.
pub fn hero_damage(number: u32) -> f64 {
    if number == TRAINER {
        TRAINER_DAMAGE
    } else {
        (DAMAGE_SCALE * hero_cost(number).powf(DAMAGE_POWER)).ceil()
    }
}

/// Levels and price for buying `q` levels when the next level costs `c0` and you have `gold`.
fn bulk_from(c0: f64, gold: f64, q: Qty) -> (u32, f64) {
    let g = COST_GROWTH;
    let n = match q {
        Qty::N(n) => n.max(1),
        Qty::Max => {
            let n = ((gold * (g - 1.0) / c0 + 1.0).ln() / g.ln()).floor();
            if n.is_finite() && n >= 1.0 {
                n as u32
            } else {
                1
            }
        }
    };
    (n, c0 * (g.powi(n as i32) - 1.0) / (g - 1.0))
}

pub fn is_boss(zone: u32) -> bool {
    zone % PER == 0
}

pub fn hp_base(zone: u32) -> f64 {
    let z = zone as f64;
    if zone <= 140 {
        10.0 * (z - 1.0 + 1.55f64.powf(z - 1.0))
    } else {
        10.0 * (139.0 + 1.55f64.powi(139)) * 1.145f64.powf(z - 140.0)
    }
}

/// Damage multiplier from a hero's own level: doubles every DOUBLE levels.
pub fn level_mult(level: u32) -> f64 {
    2f64.powi((level / DOUBLE) as i32)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hero {
    /// Pokédex number, or TRAINER.
    pub number: u32,
    pub level: u32,
    /// Bit k set = upgrade k is owned.
    pub upgrades: u8,
}

impl Hero {
    pub fn new(number: u32) -> Hero {
        Hero { number, level: 0, upgrades: 0 }
    }

    pub fn cost(&self) -> f64 {
        hero_cost(self.number) * COST_GROWTH.powi(self.level as i32)
    }

    pub fn owns(&self, k: usize) -> bool {
        self.upgrades >> k & 1 == 1
    }

    pub fn has_upgrades(&self) -> bool {
        self.number != TRAINER
    }

    pub fn upgrade_price(&self, k: usize) -> f64 {
        hero_cost(self.number) * COST_GROWTH.powi(UPGRADE_LEVELS[k] as i32) * UPGRADE_PRICE_MULT[k]
    }

    fn owned<'a>(&'a self, data: &'a Data) -> impl Iterator<Item = Upgrade> + 'a {
        let family = data.creature(self.number).map_or(0, |c| c.family);
        (0..7).filter(|&k| self.owns(k)).map(move |k| upgrade(family, k))
    }
}

/// A type skill: seconds of boost left, and seconds until it can be used again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Skill {
    pub on: f64,
    pub wait: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Monster {
    pub hp: f64,
    pub max: f64,
    pub gold: f64,
    pub boss: bool,
    pub sp: usize,
    /// Seconds left on the Big creature timer.
    pub timer: f64,
    /// Above 0 while the defeat animation plays.
    pub dead: f64,
    /// Seconds until the next hit lands.
    #[serde(default)]
    pub next_hit: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stats {
    pub kills: u64,
    pub bosses: u64,
    pub gold_earned: f64,
    pub seconds: f64,
}

/// What happened during a tick, for the screens to animate.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Spawned,
    /// A hit landed; holds the damage, which is always your current DPS.
    Hit(f64),
    Killed { gold: f64, boss: bool },
    /// The player passed a zone for the first time; holds the new highest zone.
    ZoneOpened(u32),
    HeroJoined(u32),
    HeroEvolved { from: u32, to: u32 },
    SkillUnlocked(usize),
    BossFailed { auto_was_on: bool },
    /// This hero's damage doubled.
    Doubled(u32),
}

fn starting_heroes() -> Vec<Hero> {
    vec![Hero::new(TRAINER)]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub version: u32,
    pub zone: u32,
    /// Highest zone reached.
    pub highest: u32,
    /// Kills so far on the highest zone.
    pub kills: u32,
    pub gold: f64,
    /// In the order they joined; the Trainer is always first.
    #[serde(default = "starting_heroes")]
    pub heroes: Vec<Hero>,
    /// Bit t set = the skill of type t is unlocked.
    #[serde(default)]
    pub skills_unlocked: u32,
    #[serde(default)]
    pub skills: [Skill; TYPES],
    pub auto_advance: bool,
    pub monster: Option<Monster>,
    pub stats: Stats,
    /// Set when loading an old save turned its levels back into gold, so the screen can say so.
    #[serde(skip)]
    pub refunded: bool,
    /// Type levels and upgrades from saves before version 3; only read to refund them.
    #[serde(default, rename = "levels", skip_serializing)]
    old_levels: Vec<u32>,
    #[serde(default, rename = "upgrades", skip_serializing)]
    old_upgrades: Vec<u8>,
}

impl Default for Game {
    fn default() -> Self {
        Game {
            version: SAVE_VERSION,
            zone: 1,
            highest: 1,
            kills: 0,
            gold: 0.0,
            heroes: starting_heroes(),
            skills_unlocked: 0,
            skills: [Skill::default(); TYPES],
            auto_advance: true,
            monster: None,
            stats: Stats::default(),
            refunded: false,
            old_levels: vec![],
            old_upgrades: vec![],
        }
    }
}

/// How many levels to buy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Qty {
    N(u32),
    Max,
}

impl Game {
    // ----- heroes -----

    /// Levels and total price for buying `q` levels of hero `i` now.
    pub fn bulk(&self, i: usize, q: Qty) -> (u32, f64) {
        bulk_from(self.heroes[i].cost(), self.gold, q)
    }

    pub fn buy(&mut self, i: usize, q: Qty, ev: &mut Vec<Event>) -> bool {
        if i >= self.heroes.len() {
            return false;
        }
        let (n, price) = self.bulk(i, q);
        if price > self.gold {
            return false;
        }
        self.gold -= price;
        let h = &mut self.heroes[i];
        let was = h.level;
        h.level += n;
        if was / DOUBLE < h.level / DOUBLE {
            ev.push(Event::Doubled(h.number));
        }
        true
    }

    pub fn can_buy_upgrade(&self, i: usize, k: usize) -> bool {
        self.heroes.get(i).is_some_and(|h| {
            h.has_upgrades() && k < 7 && !h.owns(k) && h.level >= UPGRADE_LEVELS[k] && self.gold >= h.upgrade_price(k)
        })
    }

    pub fn buy_upgrade(&mut self, i: usize, k: usize) -> bool {
        if !self.can_buy_upgrade(i, k) {
            return false;
        }
        self.gold -= self.heroes[i].upgrade_price(k);
        self.heroes[i].upgrades |= 1 << k;
        true
    }

    /// Creature `number` joins after its Big version is beaten for the first time.
    /// It takes the place of the creature it evolves from, keeping the level and upgrades.
    fn recruit(&mut self, data: &Data, number: u32, ev: &mut Vec<Event>) {
        if self.heroes.iter().any(|h| h.number == number) {
            return;
        }
        let c = &data.dex[number as usize - 1];
        match self.heroes.iter_mut().find(|h| c.evolves_from != 0 && h.number == c.evolves_from) {
            Some(h) => {
                h.number = number;
                ev.push(Event::HeroEvolved { from: c.evolves_from, to: number });
            }
            None => {
                self.heroes.push(Hero::new(number));
                ev.push(Event::HeroJoined(number));
            }
        }
        for &t in &c.types {
            if self.skills_unlocked >> t & 1 == 0 {
                self.skills_unlocked |= 1 << t;
                ev.push(Event::SkillUnlocked(t));
            }
        }
    }

    // ----- type skills -----

    pub fn skill_unlocked(&self, t: usize) -> bool {
        t < TYPES && self.skills_unlocked >> t & 1 == 1
    }

    pub fn use_skill(&mut self, t: usize) -> bool {
        if !self.skill_unlocked(t) || self.skills[t].wait > 0.0 {
            return false;
        }
        self.skills[t] = Skill { on: SKILL_TIME, wait: SKILL_RECHARGE };
        true
    }

    /// Let skills run down and recharge for `dt` seconds (also used for time spent away).
    pub fn pass_skill_time(&mut self, dt: f64) {
        for s in &mut self.skills {
            s.on = (s.on - dt).max(0.0);
            s.wait = (s.wait - dt).max(0.0);
        }
    }

    // ----- damage -----

    /// Multiplier on every hero's damage from upgrades.
    pub fn all_mult(&self, data: &Data) -> f64 {
        self.heroes.iter().flat_map(|h| h.owned(data)).map(|u| if let Upgrade::All(x) = u { 1.0 + x } else { 1.0 }).product()
    }

    pub fn gold_mult(&self, data: &Data) -> f64 {
        self.heroes.iter().flat_map(|h| h.owned(data)).map(|u| if let Upgrade::Gold(x) = u { 1.0 + x } else { 1.0 }).product()
    }

    /// Damage per second of one hero with its own upgrades and any active type skill, before
    /// effectiveness and all-hero upgrades.
    fn own_dps(&self, data: &Data, h: &Hero) -> f64 {
        let own: f64 = h.owned(data).map(|u| if let Upgrade::Own(x) = u { x } else { 1.0 }).product();
        let types = data.creature(h.number).map_or(&[][..], |c| &c.types);
        let boost: f64 = types.iter().map(|&t| if self.skills[t].on > 0.0 { SKILL_BOOST } else { 1.0 }).product();
        hero_damage(h.number) * h.level as f64 * level_mult(h.level) * own * boost
    }

    /// Damage per second of hero `i`, before effectiveness.
    pub fn hero_dps(&self, data: &Data, i: usize) -> f64 {
        self.own_dps(data, &self.heroes[i]) * self.all_mult(data)
    }

    /// Damage hero `i` would gain from one more level, before effectiveness.
    pub fn next_level_gain(&self, data: &Data, i: usize) -> f64 {
        let mut h = self.heroes[i].clone();
        h.level += 1;
        (self.own_dps(data, &h) - self.own_dps(data, &self.heroes[i])) * self.all_mult(data)
    }

    /// Total damage per second against the current monster: the flat base plus every hero.
    pub fn dps(&self, data: &Data) -> f64 {
        let sp = self.monster.as_ref().map(|m| m.sp).unwrap_or_else(|| data.dex_of(self.zone));
        self.dps_against(data, sp)
    }

    /// Damage per second against creature `sp`.
    /// Rounded to a whole number, so the DPS label, the damage number and the HP drop always agree.
    pub fn dps_against(&self, data: &Data, sp: usize) -> f64 {
        self.exact_dps_against(data, sp).round()
    }

    /// The same before rounding, to compare small improvements.
    pub fn exact_dps_against(&self, data: &Data, sp: usize) -> f64 {
        let heroes: f64 = self.heroes.iter().map(|h| self.own_dps(data, h) * data.hero_effectiveness(h.number, sp)).sum();
        BASE_DPS + heroes * self.all_mult(data)
    }

    // ----- fighting -----

    pub fn spawn(&mut self, data: &Data, ev: &mut Vec<Event>) {
        let z = self.zone;
        let boss = is_boss(z);
        let hp = (hp_base(z) * if boss { 10.0 } else { 1.0 }).ceil();
        self.monster = Some(Monster {
            hp,
            max: hp,
            gold: (hp / GOLD_DIV).ceil().max(1.0),
            boss,
            sp: data.dex_of(z),
            timer: if boss { BOSS_TIME } else { 0.0 },
            dead: 0.0,
            next_hit: FIRST_HIT,
        });
        ev.push(Event::Spawned);
    }

    fn hit(&mut self, data: &Data, dmg: f64, ev: &mut Vec<Event>) {
        let gold_mult = self.gold_mult(data);
        let Some(m) = self.monster.as_mut() else { return };
        if m.dead > 0.0 {
            return;
        }
        m.hp -= dmg;
        ev.push(Event::Hit(dmg));
        if m.hp > 0.0 {
            return;
        }
        m.hp = 0.0;
        m.dead = DEATH_TIME;
        let (gold, boss, number) = ((m.gold * gold_mult).round(), m.boss, m.sp as u32 + 1);
        self.gold += gold;
        self.stats.gold_earned += gold;
        self.stats.kills += 1;
        ev.push(Event::Killed { gold, boss });
        if self.zone != self.highest {
            return;
        }
        if boss {
            self.stats.bosses += 1;
            self.open_next_zone(ev);
            self.recruit(data, number, ev);
        } else {
            self.kills += 1;
            if self.kills >= KILLS_NEEDED {
                self.open_next_zone(ev);
            }
        }
    }

    fn open_next_zone(&mut self, ev: &mut Vec<Event>) {
        self.highest += 1;
        self.kills = 0;
        ev.push(Event::ZoneOpened(self.highest));
    }

    /// Advance time by `dt` seconds.
    pub fn step(&mut self, data: &Data, dt: f64, ev: &mut Vec<Event>) {
        self.stats.seconds += dt;
        self.pass_skill_time(dt);
        if self.monster.is_none() {
            self.spawn(data, ev);
        }
        let dead = self.monster.as_ref().unwrap().dead;
        if dead > 0.0 {
            let left = dead - dt;
            if left <= 0.0 {
                if self.auto_advance && self.zone < self.highest {
                    self.zone += 1;
                }
                self.spawn(data, ev);
            } else {
                self.monster.as_mut().unwrap().dead = left;
            }
            return;
        }
        let m = self.monster.as_mut().unwrap();
        m.next_hit -= dt;
        // The small margin keeps rounding errors in the countdown from delaying a hit by a frame.
        if m.next_hit <= 1e-9 {
            m.next_hit += HIT_EVERY;
            let dps = self.dps(data);
            self.hit(data, dps, ev);
        }
        let m = self.monster.as_mut().unwrap();
        if m.dead == 0.0 && m.boss {
            m.timer -= dt;
            if m.timer <= 0.0 {
                let auto_was_on = self.auto_advance;
                if auto_was_on {
                    // Step back a zone and stop auto advance so the player can farm.
                    self.auto_advance = false;
                    self.zone = self.zone.saturating_sub(1).max(1);
                }
                ev.push(Event::BossFailed { auto_was_on });
                self.spawn(data, ev);
            }
        }
    }

    /// Seconds until the next thing happens (a hit, a spawn, a timer or skill running out).
    /// Stepping by exactly this much plays the game correctly and very fast; the bot uses it.
    pub fn next_moment(&self) -> f64 {
        let Some(m) = &self.monster else { return 0.0 };
        if m.dead > 0.0 {
            return m.dead;
        }
        let mut t = m.next_hit;
        if m.boss {
            t = t.min(m.timer);
        }
        for s in &self.skills {
            if s.on > 0.0 {
                t = t.min(s.on);
            }
        }
        t.max(0.0)
    }

    pub fn go_zone(&mut self, data: &Data, z: u32, ev: &mut Vec<Event>) {
        let z = z.clamp(1, self.highest);
        if z != self.zone {
            self.zone = z;
            self.spawn(data, ev);
        }
    }

    /// Gold and seconds per kill when farming normal monsters in `zone` with your current damage.
    pub fn farm(&self, data: &Data, zone: u32) -> (f64, f64) {
        let hp = hp_base(zone).ceil();
        let dps = self.dps_against(data, data.dex_of(zone));
        let gold = ((hp / GOLD_DIV).ceil().max(1.0) * self.gold_mult(data)).round();
        (gold, FIRST_HIT + ((hp / dps).ceil() - 1.0) * HIT_EVERY + DEATH_TIME)
    }

    /// Gold earned while away: current DPS against normal monsters in this zone, capped at 24 hours.
    pub fn offline_gold(&self, data: &Data, seconds: f64) -> f64 {
        let s = seconds.clamp(0.0, 24.0 * 3600.0);
        let (gold, kill_time) = self.farm(data, self.zone);
        (s / kill_time).floor() * gold
    }

    // ----- saving -----

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(data: &Data, s: &str) -> Option<Game> {
        let mut v: serde_json::Value = serde_json::from_str(s).ok()?;
        whole_floats_to_ints(&mut v);
        let mut g: Game = serde_json::from_value(v).ok()?;
        g.heroes.retain(|h| h.number as usize <= data.dex.len());
        if !g.heroes.iter().any(|h| h.number == TRAINER) {
            g.heroes.insert(0, Hero::new(TRAINER));
        }
        g.highest = g.highest.max(1);
        g.zone = g.zone.clamp(1, g.highest);
        g.upgrade_old_save(data);
        Some(g)
    }

    /// Before version 3 the 15 types were the heroes. Give back the gold spent on their levels and
    /// upgrades, and let every Big creature already beaten join. Zones and gold are kept.
    fn upgrade_old_save(&mut self, data: &Data) {
        if self.version >= SAVE_VERSION {
            return;
        }
        const TYPE_COST: f64 = 5.0;
        let g = COST_GROWTH;
        let sum = |l: u32| TYPE_COST * (g.powi(l as i32) - 1.0) / (g - 1.0);
        let total: u32 = self.old_levels.iter().sum();
        let levels: f64 = if self.version == 2 { sum(total) } else { self.old_levels.iter().map(|&l| sum(l)).sum() };
        let upgrades: f64 = self
            .old_upgrades
            .iter()
            .flat_map(|&u| (0..7).filter(move |k| u >> k & 1 == 1))
            .map(|k| TYPE_COST * g.powi(UPGRADE_LEVELS[k] as i32) * UPGRADE_PRICE_MULT[k])
            .sum();
        self.gold = (self.gold + levels + upgrades).round();
        for number in 1..=((self.highest - 1) / PER).min(data.dex.len() as u32) {
            self.recruit(data, number, &mut vec![]);
        }
        self.version = SAVE_VERSION;
        self.old_levels.clear();
        self.old_upgrades.clear();
        self.refunded = total > 0 || self.heroes.len() > 1;
    }
}

/// Godot's JSON writes every number as a float ("40.0"). Turn whole floats back into integers
/// so saves edited or rebuilt in GDScript still load. Gold stays a float either way.
fn whole_floats_to_ints(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                if !n.is_i64() && !n.is_u64() && f.fract() == 0.0 && f >= 0.0 && f < 9e15 {
                    *v = serde_json::Value::from(f as u64);
                }
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(whole_floats_to_ints),
        serde_json::Value::Object(o) => o.values_mut().for_each(whole_floats_to_ints),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> Data {
        Data::load()
    }

    /// A game where the Big creature of `number` has just been beaten.
    fn after(d: &Data, number: u32) -> Game {
        let mut g = Game::default();
        for n in 1..=number {
            g.recruit(d, n, &mut vec![]);
        }
        g.highest = number * PER + 1;
        g.zone = g.highest;
        g
    }

    fn numbers(g: &Game) -> Vec<u32> {
        g.heroes.iter().map(|h| h.number).collect()
    }

    #[test]
    fn data_loads() {
        let d = data();
        assert_eq!(d.dex.len(), 1025);
        assert_eq!(d.dex[0].name, "Bulbasaur");
        assert_eq!(d.dex[0].types, vec![4, 7]); // Grass / Poison
        assert_eq!((d.dex[1].evolves_from, d.dex[2].evolves_from, d.dex[3].evolves_from), (1, 2, 0));
    }

    #[test]
    fn hp_curve() {
        assert_eq!(hp_base(1), 10.0);
        assert!((hp_base(2) - 25.5).abs() < 1e-9);
        assert!((hp_base(141) / hp_base(140) - 1.145).abs() < 1e-9);
    }

    #[test]
    fn creatures_follow_dex_every_10_zones() {
        let d = data();
        assert_eq!((d.dex_of(1), d.dex_of(10), d.dex_of(11)), (0, 0, 1));
        assert_eq!(d.display_name(10), "Big Bulbasaur");
        assert!(d.display_name(10251).starts_with("Elder "));
    }

    #[test]
    fn beating_a_big_creature_makes_it_join_and_evolutions_replace() {
        let d = data();
        assert_eq!(numbers(&after(&d, 1)), vec![0, 1]);
        assert_eq!(numbers(&after(&d, 2)), vec![0, 2]); // Ivysaur took Bulbasaur's place
        assert_eq!(numbers(&after(&d, 4)), vec![0, 3, 4]); // Venusaur, Charmander
        // Eevee evolves many ways: the first takes its place, the others join as new heroes
        let all = numbers(&after(&d, 136));
        assert!(!all.contains(&133) && all.contains(&134) && all.contains(&135) && all.contains(&136));
        // Pichu comes long after Raichu, so it joins on its own and Raichu stays
        let all = numbers(&after(&d, 172));
        assert!(all.contains(&26) && all.contains(&172));
    }

    #[test]
    fn evolving_keeps_level_and_upgrades_and_hits_harder() {
        let d = data();
        let mut g = after(&d, 1);
        g.heroes[1].level = 40;
        g.heroes[1].upgrades = 0b11;
        let before = g.hero_dps(&d, 1);
        g.recruit(&d, 2, &mut vec![]);
        assert_eq!(g.heroes[1], Hero { number: 2, level: 40, upgrades: 0b11 });
        assert!(g.hero_dps(&d, 1) > before * 2.0);
    }

    #[test]
    fn a_boss_fight_recruits_once() {
        let d = data();
        let mut g = Game::default();
        g.zone = 10;
        g.highest = 10;
        g.heroes[0].level = 100;
        let mut ev = vec![];
        for _ in 0..100 {
            g.step(&d, 0.1, &mut ev);
        }
        assert_eq!(ev.iter().filter(|e| **e == Event::HeroJoined(1)).count(), 1);
        assert!(ev.contains(&Event::SkillUnlocked(4)) && ev.contains(&Event::SkillUnlocked(7)));
        g.go_zone(&d, 10, &mut ev);
        for _ in 0..100 {
            g.step(&d, 0.1, &mut ev);
        }
        assert_eq!(numbers(&g), vec![0, 1]);
    }

    #[test]
    fn heroes_hit_with_their_better_type() {
        let d = data();
        let charmander = 3;
        // Bulbasaur vs Charmander: Grass 0.5, Poison 1
        assert_eq!(d.hero_effectiveness(1, charmander), 1.0);
        // Squirtle (Water) vs Charmander: 2
        assert_eq!(d.hero_effectiveness(7, charmander), 2.0);
        assert_eq!(d.hero_effectiveness(TRAINER, charmander), 1.0);
        // Rattata (Normal) vs Gastly (Ghost): no effect still does a little
        assert_eq!(d.hero_effectiveness(19, 91), NO_EFFECT);
    }

    #[test]
    fn later_heroes_cost_more_and_hit_harder() {
        // Up to zone 4,800; beyond that the numbers are too big for f64 (a known limit).
        for n in 0..480 {
            assert!(hero_cost(n + 1) > hero_cost(n) && hero_damage(n + 1) > hero_damage(n), "hero {}", n + 1);
        }
        // More damage, but at a slightly worse price each time, so progress slows
        assert!(hero_damage(5) / hero_cost(5) < hero_damage(4) / hero_cost(4));
    }

    #[test]
    fn each_hero_has_its_own_price() {
        let d = data();
        let mut g = after(&d, 4);
        let mut ev = vec![];
        g.gold = 1e30;
        let charmander = g.bulk(2, Qty::N(1)).1;
        assert!(g.buy(1, Qty::N(30), &mut ev));
        assert_eq!(g.bulk(2, Qty::N(1)).1, charmander);
        assert!((g.heroes[1].cost() / (hero_cost(3) * 1.07f64.powi(30)) - 1.0).abs() < 1e-9);
        assert!(ev.contains(&Event::Doubled(3)));
    }

    #[test]
    fn max_buy_never_overspends() {
        let mut g = Game::default();
        g.gold = 12345.0;
        let (n, price) = g.bulk(0, Qty::Max);
        assert!(price <= g.gold && n > 1);
        assert!(g.bulk(0, Qty::N(n + 1)).1 > g.gold);
    }

    #[test]
    fn upgrades_need_level_and_gold_and_the_trainer_has_none() {
        let d = data();
        let mut g = after(&d, 1);
        g.gold = 1e12;
        g.heroes[0].level = 200;
        assert!(!g.buy_upgrade(0, 0), "the Trainer has no upgrades");
        assert!(!g.buy_upgrade(1, 0), "needs level 10");
        g.heroes[1].level = 10;
        let before = g.hero_dps(&d, 1);
        assert!(g.buy_upgrade(1, 0));
        assert!(!g.buy_upgrade(1, 0), "only once");
        assert_eq!(g.hero_dps(&d, 1), before * 2.0);
    }

    #[test]
    fn type_skill_doubles_heroes_of_that_type_then_recharges() {
        let d = data();
        let mut g = after(&d, 1);
        g.heroes[0].level = 5;
        g.heroes[1].level = 5;
        assert!(!g.use_skill(1), "no Fire hero yet");
        let (trainer, bulba) = (g.hero_dps(&d, 0), g.hero_dps(&d, 1));
        assert!(g.use_skill(4)); // Grass
        assert_eq!((g.hero_dps(&d, 0), g.hero_dps(&d, 1)), (trainer, bulba * 2.0));
        assert!(!g.use_skill(4), "recharging");
        g.pass_skill_time(SKILL_TIME);
        assert_eq!(g.hero_dps(&d, 1), bulba);
        g.pass_skill_time(SKILL_RECHARGE - SKILL_TIME);
        assert!(g.use_skill(4));
    }

    #[test]
    fn ten_kills_open_next_zone() {
        let d = data();
        let mut g = Game::default();
        let mut ev = vec![];
        for _ in 0..1200 {
            g.step(&d, 0.1, &mut ev);
            if g.highest == 2 {
                break;
            }
        }
        assert!(ev.contains(&Event::ZoneOpened(2)));
        assert_eq!(g.gold, 10.0);
    }

    #[test]
    fn one_hit_a_second_of_exactly_the_dps() {
        let d = data();
        let mut g = Game::default();
        let mut ev = vec![];
        g.heroes[0].level = 1; // 1 base + 1 from the Trainer
        g.spawn(&d, &mut ev);
        let mut seen = vec![];
        for _ in 0..240 {
            g.step(&d, 1.0 / 60.0, &mut ev);
            let hp = g.monster.as_ref().unwrap().hp;
            if seen.last() != Some(&hp) {
                seen.push(hp);
            }
        }
        assert_eq!(seen, vec![10.0, 8.0, 6.0, 4.0, 2.0]);
        assert_eq!(ev.iter().filter(|e| **e == Event::Hit(2.0)).count(), 4);
    }

    #[test]
    fn a_big_creature_takes_30_hits_then_steps_back_and_stops_auto() {
        let d = data();
        let mut g = Game::default();
        g.zone = 10;
        g.highest = 10;
        let mut ev = vec![];
        g.spawn(&d, &mut ev);
        while !ev.iter().any(|e| matches!(e, Event::BossFailed { auto_was_on: true })) {
            g.step(&d, 1.0 / 60.0, &mut ev);
        }
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Hit(_))).count(), 30);
        assert_eq!((g.zone, g.auto_advance), (9, false));
    }

    #[test]
    fn numbers_are_whole() {
        let d = data();
        for n in 1..=60 {
            let mut g = after(&d, n);
            for h in &mut g.heroes {
                h.level = 3;
            }
            g.spawn(&d, &mut vec![]);
            assert_eq!(g.monster.as_ref().unwrap().hp.fract(), 0.0);
            assert_eq!(g.dps(&d).fract(), 0.0);
            assert_eq!(hero_cost(n).fract(), 0.0);
        }
    }

    #[test]
    fn save_round_trip() {
        let d = data();
        let mut g = after(&d, 4);
        g.gold = 42.0;
        g.heroes[2].level = 7;
        g.use_skill(1);
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((back.gold, &back.heroes, back.zone, back.refunded), (42.0, &g.heroes, 41, false));
        assert_eq!(back.skills, g.skills);
        assert_eq!(back.skills_unlocked, g.skills_unlocked);
        // Godot writes whole numbers as floats
        let godot = g.to_json().replace("\"highest\":41", "\"highest\":41.0");
        assert_eq!(Game::from_json(&d, &godot).unwrap().highest, 41);
        assert!(Game::from_json(&d, "nonsense").is_none());
    }

    #[test]
    fn old_saves_get_their_gold_back_and_the_heroes_they_beat() {
        let d = data();
        let old = |version: u32, levels: &str| {
            format!(
                r#"{{"version":{version},"zone":48,"highest":49,"kills":3,"gold":100.0,"levels":{levels},"upgrades":[3,0],"auto_advance":true,"monster":null,"stats":{{"taps":9,"kills":5,"bosses":4,"gold_earned":1.0,"seconds":2.0}}}}"#
            )
        };
        let sum = |l: i32| 5.0 * (1.07f64.powi(l) - 1.0) / 0.07;
        let ups = 5.0 * 1.07f64.powi(10) * 10.0 + 5.0 * 1.07f64.powi(25) * 10.0;
        // Version 1: each type had its own price
        let g = Game::from_json(&d, &old(1, "[300,280]")).unwrap();
        assert!((g.gold / (sum(300) + sum(280) + ups + 100.0) - 1.0).abs() < 1e-9);
        assert_eq!((numbers(&g), g.zone, g.highest, g.refunded), (vec![0, 3, 4], 48, 49, true));
        // Version 2: one price for the total level
        let g = Game::from_json(&d, &old(2, "[100,80]")).unwrap();
        assert!((g.gold - (sum(180) + ups + 100.0)).abs() <= 1.0);
        // Only once
        let again = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((again.gold, again.refunded), (g.gold, false));
    }
}
