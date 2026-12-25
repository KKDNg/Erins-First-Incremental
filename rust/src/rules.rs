//! Erin's First Incremental game rules, with no Godot code in them, so they can be tested with `cargo test`.
//!
//! Numbers follow the web version (web/src/template.html):
//! - Monster HP is the Clicker Heroes curve: zones 1 to 140 use 10 * (z - 1 + 1.55^(z - 1)),
//!   later zones multiply by 1.145 per zone. The Big creature on every 10th zone has 10x HP.
//! - Gold per kill is ceil(HP / 10).
//! - Each of the 15 types costs 5 * 1.07^level, deals 1 damage per level per second,
//!   and its damage doubles every 14 levels. A new type unlocks every 10 zones.

use serde::{Deserialize, Serialize};

pub const TYPES: usize = 15;
/// Zones per creature. The last zone of each block of 10 is the Big creature.
pub const PER: u32 = 10;
pub const BASE_COST: f64 = 5.0;
pub const COST_GROWTH: f64 = 1.07;
pub const BASE_DMG: f64 = 1.0;
/// Damage per second you always have, before any types. There is no tapping in this game.
pub const BASE_DPS: f64 = 1.0;
/// A type's damage doubles every this many levels.
pub const DOUBLE: u32 = 14;
/// Type i opens once the player has passed zone UNLOCK * i.
pub const UNLOCK: u32 = 10;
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

/// Type levels at which each of the 7 upgrades can be bought.
pub const UPGRADE_LEVELS: [u32; 7] = [10, 25, 50, 75, 100, 125, 150];
/// Upgrade price = level price at that level times this.
pub const UPGRADE_PRICE_MULT: [f64; 7] = [10.0, 10.0, 10.0, 15.0, 20.0, 25.0, 30.0];

/// What one upgrade does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Upgrade {
    /// Multiplies this type's own damage.
    pub own: f64,
    /// Adds to every type's damage (0.1 = +10%).
    pub all: f64,
    /// Adds to gold (0.25 = +25%).
    pub gold: f64,
}

/// Upgrade `k` of type `i`, matching the web version (skills and crits come later).
pub fn upgrade(i: usize, k: usize) -> Upgrade {
    let mut u = Upgrade { own: 1.0, ..Default::default() };
    match k {
        0 | 1 | 2 | 5 | 6 => u.own = 2.0,
        3 => u.own = 4.0,
        _ => {
            if i % 2 == 1 {
                u.gold = 0.25
            } else {
                u.all = 0.1
            }
        }
    }
    u
}

pub fn upgrade_text(i: usize, k: usize) -> String {
    let u = upgrade(i, k);
    let mut parts = vec![];
    if u.own > 1.0 {
        parts.push(format!("x{} {} damage", u.own, TYPE_NAMES[i]));
    }
    if u.all > 0.0 {
        parts.push(format!("+{}% damage for every type", u.all * 100.0));
    }
    if u.gold > 0.0 {
        parts.push(format!("+{}% gold", u.gold * 100.0));
    }
    parts.join(", ")
}

pub const TYPE_NAMES: [&str; TYPES] = [
    "Normal", "Fire", "Water", "Electric", "Grass", "Ice", "Fighting", "Poison", "Ground",
    "Flying", "Psychic", "Bug", "Rock", "Ghost", "Dragon",
];
pub const TYPE_COLOURS: [&str; TYPES] = [
    "#828282", "#e4613e", "#3099e1", "#dfbc28", "#439837", "#47c8c8", "#e49021", "#9354cb",
    "#a4733c", "#74aad0", "#e96c8c", "#9f9f28", "#a9a481", "#6f4570", "#576fbc",
];

/// One creature in Pokédex order.
#[derive(Clone, Debug)]
pub struct Creature {
    pub name: String,
    pub types: Vec<usize>,
    /// 0 basic, 1 first evolution, 2 second evolution.
    pub stage: u8,
    pub legendary: bool,
    /// Evolution family id; creatures in one family share a look.
    pub family: u32,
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
        let dex = raw
            .iter()
            .map(|e| {
                let mut types = vec![e[1].as_u64().unwrap() as usize];
                if let Some(t2) = e[2].as_i64() {
                    if t2 >= 0 {
                        types.push(t2 as usize);
                    }
                }
                Creature {
                    name: e[0].as_str().unwrap().to_string(),
                    types,
                    stage: e[3].as_u64().unwrap_or(0) as u8,
                    legendary: e[4].as_u64().unwrap_or(0) == 1,
                    family: e[5].as_u64().unwrap_or(0) as u32,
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

    /// How well type `attacker` hits creature `sp`. Dual types multiply; 0x counts as NO_EFFECT.
    pub fn effectiveness(&self, attacker: usize, sp: usize) -> f64 {
        let m: f64 = self.dex[sp].types.iter().map(|&d| self.chart[attacker][d]).product();
        if m == 0.0 {
            NO_EFFECT
        } else {
            m
        }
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

/// Damage multiplier from levels: doubles every DOUBLE levels.
pub fn level_mult(level: u32) -> f64 {
    2f64.powi((level / DOUBLE) as i32)
}

/// Zone after which type `i` opens (Normal is open from the start).
pub fn unlock_zone(i: usize) -> u32 {
    UNLOCK * i as u32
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
    TypeOpened(usize),
    BossFailed { auto_was_on: bool },
    Doubled(usize),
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
    pub levels: [u32; TYPES],
    /// Bit k set = upgrade k of that type is owned.
    #[serde(default)]
    pub upgrades: [u8; TYPES],
    pub auto_advance: bool,
    pub monster: Option<Monster>,
    pub stats: Stats,
}

impl Default for Game {
    fn default() -> Self {
        Game {
            version: 1,
            zone: 1,
            highest: 1,
            kills: 0,
            gold: 0.0,
            levels: [0; TYPES],
            upgrades: [0; TYPES],
            auto_advance: true,
            monster: None,
            stats: Stats::default(),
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
    pub fn is_open(&self, i: usize) -> bool {
        i == 0 || self.highest > unlock_zone(i)
    }

    pub fn cost(&self, i: usize) -> f64 {
        BASE_COST * COST_GROWTH.powi(self.levels[i] as i32)
    }

    /// Levels and total price for buying `q` levels of type `i` now.
    pub fn bulk(&self, i: usize, q: Qty) -> (u32, f64) {
        let c0 = self.cost(i);
        let g = COST_GROWTH;
        let n = match q {
            Qty::N(n) => n.max(1),
            Qty::Max => {
                let n = ((self.gold * (g - 1.0) / c0 + 1.0).ln() / g.ln()).floor();
                if n.is_finite() && n >= 1.0 {
                    n as u32
                } else {
                    1
                }
            }
        };
        (n, c0 * (g.powi(n as i32) - 1.0) / (g - 1.0))
    }

    pub fn buy(&mut self, i: usize, q: Qty, ev: &mut Vec<Event>) -> bool {
        if i >= TYPES || !self.is_open(i) {
            return false;
        }
        let (n, price) = self.bulk(i, q);
        if price > self.gold {
            return false;
        }
        self.gold -= price;
        let was = self.levels[i];
        self.levels[i] += n;
        if was / DOUBLE < self.levels[i] / DOUBLE {
            ev.push(Event::Doubled(i));
        }
        true
    }

    pub fn owns(&self, i: usize, k: usize) -> bool {
        self.upgrades[i] >> k & 1 == 1
    }

    pub fn upgrade_price(&self, k: usize) -> f64 {
        BASE_COST * COST_GROWTH.powi(UPGRADE_LEVELS[k] as i32) * UPGRADE_PRICE_MULT[k]
    }

    pub fn can_buy_upgrade(&self, i: usize, k: usize) -> bool {
        i < TYPES && k < 7 && !self.owns(i, k) && self.levels[i] >= UPGRADE_LEVELS[k] && self.gold >= self.upgrade_price(k)
    }

    pub fn buy_upgrade(&mut self, i: usize, k: usize) -> bool {
        if !self.can_buy_upgrade(i, k) {
            return false;
        }
        self.gold -= self.upgrade_price(k);
        self.upgrades[i] |= 1 << k;
        true
    }

    fn owned_upgrades(&self) -> impl Iterator<Item = Upgrade> + '_ {
        (0..TYPES).flat_map(move |i| (0..7).filter(move |&k| self.owns(i, k)).map(move |k| upgrade(i, k)))
    }

    /// Multiplier on every type's damage from upgrades.
    pub fn all_mult(&self) -> f64 {
        self.owned_upgrades().map(|u| 1.0 + u.all).product()
    }

    pub fn gold_mult(&self) -> f64 {
        self.owned_upgrades().map(|u| 1.0 + u.gold).product()
    }

    /// Damage per second of type `i` before effectiveness, with upgrades.
    pub fn type_dps(&self, i: usize) -> f64 {
        let own: f64 = (0..7).filter(|&k| self.owns(i, k)).map(|k| upgrade(i, k).own).product();
        BASE_DMG * self.levels[i] as f64 * level_mult(self.levels[i]) * own * self.all_mult()
    }

    /// Total damage per second against the current monster: the flat base plus every type.
    pub fn dps(&self, data: &Data) -> f64 {
        let sp = self.monster.as_ref().map(|m| m.sp).unwrap_or_else(|| data.dex_of(self.zone));
        self.dps_against(data, sp)
    }

    /// Rounded to a whole number, so the DPS label, the damage number and the HP drop always agree.
    fn dps_against(&self, data: &Data, sp: usize) -> f64 {
        let types: f64 = (0..TYPES).map(|i| self.type_dps(i) * data.effectiveness(i, sp)).sum();
        (BASE_DPS + types).round()
    }

    pub fn spawn(&mut self, data: &Data, ev: &mut Vec<Event>) {
        let z = self.zone;
        let boss = is_boss(z);
        let hp = (hp_base(z) * if boss { 10.0 } else { 1.0 }).ceil();
        let gold = (hp / GOLD_DIV).ceil().max(1.0);
        self.monster = Some(Monster {
            hp,
            max: hp,
            gold,
            boss,
            sp: data.dex_of(z),
            timer: if boss { BOSS_TIME } else { 0.0 },
            dead: 0.0,
            next_hit: FIRST_HIT,
        });
        ev.push(Event::Spawned);
    }

    fn hit(&mut self, dmg: f64, ev: &mut Vec<Event>) {
        let gold_mult = self.gold_mult();
        let Some(m) = self.monster.as_mut() else { return };
        if m.dead > 0.0 {
            return;
        }
        m.hp -= dmg;
        ev.push(Event::Hit(dmg));
        if m.hp <= 0.0 {
            m.hp = 0.0;
            m.dead = DEATH_TIME;
            let (gold, boss) = (m.gold * gold_mult, m.boss);
            self.gold += gold;
            self.stats.gold_earned += gold;
            self.stats.kills += 1;
            ev.push(Event::Killed { gold, boss });
            if self.zone == self.highest {
                if boss {
                    self.stats.bosses += 1;
                    self.open_next_zone(ev);
                } else {
                    self.kills += 1;
                    if self.kills >= KILLS_NEEDED {
                        self.open_next_zone(ev);
                    }
                }
            }
        }
    }

    fn open_next_zone(&mut self, ev: &mut Vec<Event>) {
        let before: Vec<bool> = (0..TYPES).map(|i| self.is_open(i)).collect();
        self.highest += 1;
        self.kills = 0;
        ev.push(Event::ZoneOpened(self.highest));
        for i in 0..TYPES {
            if !before[i] && self.is_open(i) {
                ev.push(Event::TypeOpened(i));
            }
        }
    }

    /// Advance time by `dt` seconds.
    pub fn step(&mut self, data: &Data, dt: f64, ev: &mut Vec<Event>) {
        self.stats.seconds += dt;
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
            self.hit(dps, ev);
        }
        let m = self.monster.as_mut().unwrap();
        if m.dead == 0.0 && m.boss {
            m.timer -= dt;
            if m.timer <= 0.0 {
                let auto_was_on = self.auto_advance;
                if auto_was_on {
                    // Like Clicker Heroes: step back a zone and stop auto advance so the player can farm.
                    self.auto_advance = false;
                    self.zone = self.zone.saturating_sub(1).max(1);
                }
                ev.push(Event::BossFailed { auto_was_on });
                self.spawn(data, ev);
            }
        }
    }

    pub fn go_zone(&mut self, data: &Data, z: u32, ev: &mut Vec<Event>) {
        let z = z.clamp(1, self.highest);
        if z != self.zone {
            self.zone = z;
            self.spawn(data, ev);
        }
    }

    /// Gold earned while away: current DPS against the monster at the highest zone, capped at 24 hours.
    /// Clicker Heroes-style idle income, kept simple for now.
    pub fn offline_gold(&self, data: &Data, seconds: f64) -> f64 {
        let s = seconds.clamp(0.0, 24.0 * 3600.0);
        let z = self.zone;
        let hp = hp_base(z).ceil();
        let sp = data.dex_of(z);
        let dps = self.dps_against(data, sp);
        let kill_time = FIRST_HIT + ((hp / dps).ceil() - 1.0) * HIT_EVERY + DEATH_TIME;
        let gold = (hp / GOLD_DIV).ceil().max(1.0) * self.gold_mult();
        (s / kill_time).floor() * gold
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Option<Game> {
        let mut v: serde_json::Value = serde_json::from_str(s).ok()?;
        whole_floats_to_ints(&mut v);
        let mut g: Game = serde_json::from_value(v).ok()?;
        g.zone = g.zone.clamp(1, g.highest.max(1));
        Some(g)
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

    #[test]
    fn data_loads() {
        let d = data();
        assert_eq!(d.dex.len(), 1025);
        assert_eq!(d.dex[0].name, "Bulbasaur");
        assert_eq!(d.dex[0].types, vec![4, 7]); // Grass / Poison
    }

    #[test]
    fn hp_matches_web_version() {
        assert_eq!(hp_base(1), 10.0);
        assert!((hp_base(2) - 25.5).abs() < 1e-9);
        // continuous at 140
        assert!((hp_base(141) / hp_base(140) - 1.145).abs() < 1e-9);
    }

    #[test]
    fn creatures_follow_dex_every_10_zones() {
        let d = data();
        assert_eq!(d.dex_of(1), 0);
        assert_eq!(d.dex_of(10), 0);
        assert_eq!(d.dex_of(11), 1);
        assert_eq!(d.display_name(10), "Big Bulbasaur");
        assert_eq!(d.dex[24].name, "Pikachu");
        assert_eq!(d.lap_of(10251), 1);
        assert!(d.display_name(10251).starts_with("Elder "));
    }

    #[test]
    fn effectiveness_uses_chart() {
        let d = data();
        // Fire vs Grass/Poison: 2 x 1 = 2
        assert_eq!(d.effectiveness(1, 0), 2.0);
        // Normal vs a Ghost type gets the 0.25 floor
        let ghost = d.dex.iter().position(|c| c.types == vec![13]).unwrap();
        assert_eq!(d.effectiveness(0, ghost), NO_EFFECT);
    }

    #[test]
    fn types_unlock_every_10_zones() {
        let mut g = Game::default();
        assert!(g.is_open(0));
        assert!(!g.is_open(1));
        g.highest = 11;
        assert!(g.is_open(1));
        assert!(!g.is_open(2));
    }

    #[test]
    fn buying_costs_and_doubles() {
        let mut g = Game::default();
        let mut ev = vec![];
        g.gold = 5.0;
        assert!(g.buy(0, Qty::N(1), &mut ev));
        assert_eq!(g.levels[0], 1);
        assert!(g.gold.abs() < 1e-9);
        assert!(!g.buy(1, Qty::N(1), &mut ev), "Fire is locked");
        g.gold = 1e9;
        g.buy(0, Qty::N(13), &mut ev);
        assert_eq!(g.levels[0], 14);
        assert!(ev.contains(&Event::Doubled(0)));
        assert_eq!(g.type_dps(0), 28.0);
    }

    #[test]
    fn upgrades_need_level_and_gold() {
        let mut g = Game::default();
        g.gold = 1e12;
        assert!(!g.buy_upgrade(2, 0), "needs level 10");
        g.levels[0] = 10;
        let before = g.type_dps(0);
        assert!(g.buy_upgrade(0, 0));
        assert!(!g.buy_upgrade(0, 0), "only once");
        assert_eq!(g.type_dps(0), before * 2.0);
        let save = Game::from_json(&g.to_json()).unwrap();
        assert!(save.owns(0, 0));
    }

    #[test]
    fn max_buy_never_overspends() {
        let mut g = Game::default();
        g.gold = 12345.0;
        let (n, price) = g.bulk(0, Qty::Max);
        assert!(price <= g.gold && n > 1);
        let (_, next) = g.bulk(0, Qty::N(n + 1));
        assert!(next > g.gold);
    }

    #[test]
    fn ten_kills_open_next_zone() {
        let d = data();
        let mut g = Game::default();
        let mut ev = vec![];
        // 1 base DPS against 10 HP: 10 seconds a kill, plus the defeat pause.
        for _ in 0..1200 {
            g.step(&d, 0.1, &mut ev);
            if g.highest == 2 {
                break;
            }
        }
        assert_eq!(g.highest, 2);
        assert!(ev.contains(&Event::ZoneOpened(2)));
        assert!(g.gold > 0.0);
    }

    #[test]
    fn one_hit_a_second_of_exactly_the_dps() {
        let d = data();
        let mut g = Game::default();
        let mut ev = vec![];
        g.levels[0] = 1; // 1 base + 1 from Normal
        assert_eq!(g.dps(&d), 2.0);
        g.spawn(&d, &mut ev);
        let mut seen = vec![];
        for _ in 0..240 {
            g.step(&d, 1.0 / 60.0, &mut ev);
            let hp = g.monster.as_ref().unwrap().hp;
            if seen.last() != Some(&hp) {
                seen.push(hp);
            }
        }
        // 10 HP at the start, then 4 hits in 4 seconds
        assert_eq!(seen, vec![10.0, 8.0, 6.0, 4.0, 2.0]);
        assert_eq!(ev.iter().filter(|e| **e == Event::Hit(2.0)).count(), 4);
    }

    #[test]
    fn a_big_creature_takes_30_hits_before_time_runs_out() {
        let d = data();
        let mut g = Game::default();
        g.zone = 10;
        g.highest = 10;
        let mut ev = vec![];
        g.spawn(&d, &mut ev);
        while !ev.iter().any(|e| matches!(e, Event::BossFailed { .. })) {
            g.step(&d, 1.0 / 60.0, &mut ev);
        }
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Hit(_))).count(), 30);
    }

    #[test]
    fn hp_and_damage_are_whole_numbers() {
        let d = data();
        let mut g = Game::default();
        let mut ev = vec![];
        g.highest = 200;
        g.levels = [3; TYPES];
        for z in 1..=60 {
            g.zone = z;
            g.spawn(&d, &mut ev);
            assert_eq!(g.monster.as_ref().unwrap().hp.fract(), 0.0);
            assert_eq!(g.dps(&d).fract(), 0.0);
        }
    }

    #[test]
    fn boss_timeout_steps_back_and_stops_auto() {
        let d = data();
        let mut g = Game::default();
        g.zone = 10;
        g.highest = 10;
        let mut ev = vec![];
        g.spawn(&d, &mut ev);
        for _ in 0..31 {
            g.step(&d, 1.0, &mut ev);
        }
        assert!(ev.iter().any(|e| matches!(e, Event::BossFailed { auto_was_on: true })));
        assert_eq!(g.zone, 9);
        assert!(!g.auto_advance);
    }

    #[test]
    fn save_round_trip() {
        let mut g = Game::default();
        g.gold = 42.5;
        g.levels[3] = 7;
        g.highest = 33;
        g.zone = 30;
        let back = Game::from_json(&g.to_json()).unwrap();
        assert_eq!(back.gold, 42.5);
        assert_eq!(back.levels[3], 7);
        assert_eq!(back.zone, 30);
        let godot_style = g.to_json().replace("\"highest\":33", "\"highest\":33.0");
        assert_eq!(Game::from_json(&godot_style).unwrap().highest, 33);
    }

    /// A rough pacing bot: always buys the best-value type, like the web version's bot.
    #[test]
    fn bot_reaches_zone_50_in_reasonable_time() {
        let d = data();
        let mut g = Game::default();
        let mut ev = vec![];
        let dt = 0.1;
        let mut t = 0.0;
        while t < 30.0 * 60.0 && g.highest < 50 {
            g.step(&d, dt, &mut ev);
            if !g.auto_advance {
                g.auto_advance = true;
            }
            let sp = g.monster.as_ref().map(|m| m.sp).unwrap_or(0);
            for i in 0..TYPES {
                for k in 0..7 {
                    g.buy_upgrade(i, k);
                }
            }
            loop {
                let best = (0..TYPES)
                    .filter(|&i| g.is_open(i))
                    .max_by(|&a, &b| {
                        let va = d.effectiveness(a, sp) / g.cost(a);
                        let vb = d.effectiveness(b, sp) / g.cost(b);
                        va.partial_cmp(&vb).unwrap()
                    })
                    .unwrap();
                if !g.buy(best, Qty::N(1), &mut ev) {
                    break;
                }
            }
            ev.clear();
            t += dt;
        }
        assert!(g.highest >= 50, "only reached zone {} in 30 minutes", g.highest);
    }
}
