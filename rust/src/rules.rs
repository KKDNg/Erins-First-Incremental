//! Erin's First Incremental game rules, without anything about screens, so they can be tested with `cargo test`.
//!
//! - Monster HP grows by a fixed factor per zone, set for each stretch of the Pokédex in `data/balance.json`.
//!   The Big creature on every 10th zone has 10x HP and a 30 second timer.
//! - Gold: HP / 10, plus 0.2% for every zone, and more for creatures your team is weak against. So gold per hour
//!   depends only on how strong the team is and how far you are: the highest normal zone always pays best.
//! - Heroes: you start with the Trainer, whose every level also gives the whole team 1%. Beating a Big creature for the first time makes it join you;
//!   if you already have the creature it evolves from, it takes that hero's place and keeps its level and price.
//! - A hero's price grows 7% with each of its own levels, and its damage doubles every 14 of its own levels.
//!   Later heroes cost more and hit harder. Damage also scales with the creature's better attack stat.
//! - Moves are learned (bought) at 10 times the level they have in the real games. Attacks raise that hero's
//!   damage by their power in percent, and half as much again if they have the same type as the hero; other moves
//!   give the whole team 1%.
//! - A hero hits with the better of its types against the creature in front of it.
//! - Each generation is a region with 8 gyms, spread evenly over its zones, and an Elite Four and Champion at
//!   the end. All are fights against a whole team on one timer. Every badge doubles its type and gives
//!   everyone 25%. The next region opens when the Champion is beaten. Every gym can be won again once per ascension, and
//!   each time its badge does more for its type: x2, x3, x4.
//! - Overkill: damage left over after a kill goes on to the next creatures of the zone, without a limit.
//!   It works on Big creatures too once they have been beaten before.
//! - Shinies: only the Big version of a family's final evolution can be shiny, 1 time in 4,096, and every overkilled
//!   one has its own chance. Each family can be found once per ascension. It has no time limit, drops a treasure, and
//!   turns its family shiny for good: +100% damage every time it is found, and +2% for the whole team once.
//! - Roaming legendaries: from zone 100 on, one comes near every hour or two and waits for you. It has a minute on
//!   the clock and HP based on your damage. If it gets away it stays hurt, and comes back.
//! - Party: six heroes of your choice do 3 times the damage.
//! - Legendaries are walls and power spikes: more HP when Big, and much more damage once they join.
//! - Damage is a straight line: HP falls by your DPS every second, without steps. None is lost between creatures.
//! - Critical hits: once a second every creature rolls, with its base Speed / 512 as the chance. If it wins, it does
//!   double damage for that second.
//! - Evolving keeps the level and price, and everything the earlier forms could have learned counts as learned.
//! - Ascension: from the first gym on you can start the journey again for Battle Points. They buy held items, which
//!   are kept for good, as are badges and shinies. Unspent points raise damage too, but only half as much.
//! - Weather, abilities, Mega Evolution, gifts, jobs, the Pokédex bonus, Pokérus and the Battle Tower are in `mechanics.rs`.
//! - There is no clicking or tapping on monsters. The game goes on just the same while it is closed.

use crate::mechanics::*;
use serde::{Deserialize, Serialize};

pub const TYPES: usize = 18;
/// Zones per creature. The last zone of each block of 10 is the Big creature.
pub const PER: u32 = 10;
pub const COST_GROWTH: f64 = 1.07;
/// Damage per second you always have, before any heroes.
pub const BASE_DPS: f64 = 1.0;
/// A hero's damage doubles every this many of its own levels.
pub const DOUBLE: u32 = 14;
/// A monster that reaches this level does MASTER_BOOST times the damage from then on, by itself. (Moves come at ten
/// times their real level, so this is level 100.) The Trainer has upgrades of his own instead.
pub const MASTER_LEVEL: u32 = 1000;
pub const MASTER_BOOST: f64 = 10.0;
/// HP divided by this gives the gold a monster drops.
pub const GOLD_DIV: f64 = 10.0;
/// Each zone pays this much more gold for the same HP than the one before.
pub const ZONE_GOLD: f64 = 1.002;
/// Kills needed on a normal zone before the next zone opens.
pub const KILLS_NEEDED: u32 = 10;
/// A Big creature has this many times the HP of its zone.
pub const BOSS_HP: f64 = 10.0;
/// The very first one has fewer, as only the Trainer is there to beat it.
pub const FIRST_BOSS_HP: f64 = 4.0;
/// Seconds to beat a Big creature.
pub const BOSS_TIME: f64 = 30.0;
/// A new monster is on screen for at least this many seconds, however strong the team is.
pub const APPEAR: f64 = 0.25;
/// Seconds a defeated monster stays on screen before the next one appears.
pub const DEATH_TIME: f64 = 0.35;
/// One in this many Big final evolutions is shiny. 
pub const SHINY_ODDS: u32 = 4096;
/// A creature's chance of a critical hit is its base Speed out of this, as in the first games: Pikachu 18%,
/// Slowpoke 3%. Must be a power of two (see `roll_criticals`).
pub const CRITICAL_ODDS: u32 = 512;
/// A critical hit multiplies the creature's damage by this, until the next roll.
pub const CRITICAL: f64 = 2.0;
/// Every creature rolls for a critical hit once in this many seconds.
pub const CRITICAL_TIME: f64 = 1.0;
/// At least this many seconds of time away are played out (see `come_back`).
const PLAYED_OUT: f64 = 600.0;
/// A shiny family's damage: this much more every time it is found (x2, x3, x4...). It can be found once per
/// ascension. And the whole team's bonus for every family that is shiny at all.
pub const SHINY_BOOST: f64 = 1.0;
pub const SHINY_TEAM: f64 = 1.02;
/// A shiny is a treasure: as much gold as this many seconds in your best zone pay.
pub const SHINY_TREASURE: f64 = 600.0;
/// Seconds a shiny shows itself before anything hits it, so you never miss one.
pub const SHINY_INTRO: f64 = 2.0;

/// A "no effect" hit (0x) still deals this fraction, so no zone can wall the player completely.
pub const NO_EFFECT: f64 = 0.25;

/// The Trainer's Pokédex number: not a creature.
pub const TRAINER: u32 = 0;
pub const TRAINER_NAME: &str = "Trainer";
pub const TRAINER_COST: f64 = 5.0;
pub const TRAINER_DAMAGE: f64 = 1.0;
/// Each Trainer level adds this to the whole team's damage. Levels add up, so level 100 is +100%.
pub const TRAINER_TEAM: f64 = 0.01;
/// The Trainer's upgrades: one at level 0 and one more every TRAINER_STEP levels. Each multiplies the whole team's
/// damage by TRAINER_BOOST.
pub const TRAINER_STEP: u32 = 1000;
pub const TRAINER_BOOST: f64 = 2.0;
/// A hero's first level costs this many kills' worth of gold from the zone where it joins.
pub const HERO_COST_KILLS: f64 = 5.0;
/// A hero's damage per level is DAMAGE_SCALE * value^DAMAGE_POWER * its attack stat / AVERAGE_ATTACK.
/// The power is below 1 so progress slows down over time. At 0.8 the numbers outgrow f64 before the end of the year.
pub const DAMAGE_SCALE: f64 = 0.6;
pub const DAMAGE_POWER: f64 = 0.75;
pub const AVERAGE_ATTACK: f64 = 84.0;

/// Moves are learned at this many times their level in the real games.
pub const MOVE_LEVELS: u32 = 10;
/// A move costs the hero's level price at that level times this.
pub const MOVE_PRICE: f64 = 10.0;
/// An attack of power P adds P / this to the damage multiplier: power 90 is +90%.
pub const POWER_DIV: f64 = 100.0;
/// An attack of the same type as the hero has this many times the power, as in the real games.
pub const SAME_TYPE: f64 = 1.5;
/// Every other move multiplies the whole team's damage by this.
pub const TEAM_MOVE: f64 = 1.01;
/// Pay Day and friends raise gold instead.
pub const GOLD_MOVE: f64 = 1.25;
const GOLD_MOVES: [&str; 3] = ["Pay Day", "Make It Rain", "Happy Hour"];

/// Battle Points waiting for the next ascension: (highest zone beaten / BP_ZONE) to the power of BP_POWER. So the
/// first one comes with zone BP_ZONE.
pub const BP_ZONE: f64 = 100.0;
pub const BP_POWER: f64 = 1.5;
/// From zone BP_ZONE on, a Big creature beaten for the first time since the last ascension carries extra points this
/// often. It has about as many as the next BP_AHEAD zones would add, and at least 1.
pub const BP_CHANCE: f64 = 0.10;
pub const BP_AHEAD: u32 = 25;
/// Every Battle Point you own and have not spent adds this to the whole team's damage. They add up.
pub const BP_HELD: f64 = 0.05;
/// Held items, bought with Battle Points and kept for good. The Life Orb costs 1 a level and adds twice what an
/// unspent point does, to the same sum. So however many you have, spending them always beats holding on to them.
pub const LIFE_ORB: usize = 0;
pub const AMULET_COIN: usize = 1;
pub const SCOPE_LENS: usize = 2;
/// Start further on after ascending. In this place was an item for one type (Silk Scarf, Flame Plate and so on) until
/// 2026-12-28; the owner found it too complicated.
pub const MAX_REPEL: usize = 3;
pub const FOCUS_BAND: usize = 4;
pub const POWER_HERB: usize = 5;
pub const SHINY_CHARM: usize = 6;
pub const EXPERT_BELT: usize = 7;
pub const LUCKY_EGG: usize = 8;
pub const LUCK_INCENSE: usize = 9;
pub const QUICK_CLAW: usize = 10;
pub const DESTINY_KNOT: usize = 11;
pub const MACHO_BRACE: usize = 12;
/// One more Poké Job at a time. The owner asked for it, and for it to be expensive (2026-12-28).
pub const EXP_SHARE: usize = 13;
pub const ITEMS: usize = 14;
/// What a level adds: damage, gold, critical damage, zones to skip after ascending, seconds on the timer, less time for
/// berries to ripen, shiny chance, less HP for Big ones and trainers, lower prices, chance of 10 times the gold, fewer wins
/// needed per zone, and (multiplied, not added) the chance and the number of points Big creatures carry.
pub const ITEM_ADDS: [f64; ITEMS] = [0.10, 0.10, 0.10, 50.0, 1.0, 0.03, 0.25, 0.02, 0.02, 0.01, 1.0, 0.10, 0.10, 1.0];
/// The last level of an item, if it has one. The Max Repel's depends on how far you have been, see `Game::item_max`.
pub const ITEM_MAX: [f64; ITEMS] = [f64::INFINITY, f64::INFINITY, f64::INFINITY, 100.0, 30.0, 20.0, 20.0, 25.0, 25.0, 25.0, 8.0, 25.0, 25.0, 3.0];
/// The Luck Incense's lucky wins pay this many times the gold.
pub const LUCKY_GOLD: f64 = 10.0;

/// Legendaries are walls and power spikes: their Big version has this many times more HP than others, and once they
/// join they do this many times more damage.
pub const LEGENDARY_HP: f64 = 2.5;
pub const LEGENDARY_DAMAGE: f64 = 5.0;

/// Roaming legendaries come from this zone on: the first one ROAM_FIRST seconds after you get there, and later ones
/// ROAM_WAIT to twice as many seconds after the last one was beaten.
pub const ROAM_ZONE: u32 = 100;
pub const ROAM_FIRST: f64 = 600.0;
pub const ROAM_WAIT: f64 = 3600.0;
/// At most this many wait for you, one behind the other, and seconds until the one behind steps up.
pub const ROAMERS: u32 = 3;
pub const ROAM_SOON: f64 = 3.0;
/// One that got away is back after this many seconds, still hurt.
pub const ROAM_BACK: f64 = 900.0;
/// Seconds to beat it, and its HP in seconds of your damage without a party or good types. A party alone
/// just misses, so the right types or a second try have to do the rest.
pub const ROAM_TIME: f64 = 60.0;
pub const ROAM_HP: f64 = 200.0;
/// What it is worth: seconds of gold in your best zone, and how many times the Battle Points a Big creature there
/// would carry (the Macho Brace does not count, or these would be nearly all the points there are).
pub const ROAM_TREASURE: f64 = 300.0;
pub const ROAM_POINTS: f64 = 2.0;

/// Monsters you can put in your party, and what that does to their damage.
pub const PARTY: usize = 6;
pub const PARTY_BOOST: f64 = 3.0;

/// Trainer battles in a region: 8 gyms, 4 of the Elite Four and the Champion.
pub const REGIONS: usize = 9;
pub const GYMS: usize = 8;
pub const CHAMPION: usize = 12;
pub const TRAINERS: usize = 13;
/// Seconds for a gym leader's whole team, and for each member of the Elite Four and the Champion.
pub const GYM_TIME: f64 = 60.0;
pub const LEAGUE_TIME: f64 = 90.0;
/// Seconds before a trainer battle starts, to see who is next.
pub const BATTLE_INTRO: f64 = 3.0;
/// How much HP each team in the league has compared to the first one. Steep, so each member is a new wall.
pub const LEAGUE_STEPS: [f64; 5] = [1.0, 2.0, 4.0, 8.0, 20.0];
/// A badge or ribbon multiplies its type's damage and everyone's damage; a Champion's trophy only everyone's. A gym's
/// badge won again does more for its type: x2, x3, x4. What it gives everyone counts once, as with shinies: counted every
/// time, it made the year 15 days (2026-12-28).
pub const BADGE_TYPE: f64 = 2.0;
pub const BADGE_ALL: f64 = 1.25;
pub const TROPHY_ALL: f64 = 2.0;

/// 1: types were the heroes, each with its own price. 2: types with one shared price. 3: creatures as heroes.
/// 4: moves, base stats, gyms and leagues.
pub const SAVE_VERSION: u32 = 4;

pub const TYPE_NAMES: [&str; TYPES] = [
    "Normal", "Fire", "Water", "Electric", "Grass", "Ice", "Fighting", "Poison", "Ground",
    "Flying", "Psychic", "Bug", "Rock", "Ghost", "Dragon", "Dark", "Steel", "Fairy",
];
pub const TYPE_COLOURS: [&str; TYPES] = [
    "#828282", "#e4613e", "#3099e1", "#dfbc28", "#439837", "#47c8c8", "#e49021", "#9354cb",
    "#a4733c", "#74aad0", "#e96c8c", "#9f9f28", "#a9a481", "#6f4570", "#576fbc", "#4f4747",
    "#74b0cb", "#e18ce1",
];
/// The region (0 = Kanto) in which each type first appears.
pub const TYPE_REGION: [usize; TYPES] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 5];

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
    /// The higher of its Attack and Special Attack.
    pub attack: f64,
    /// Its base Speed. Decides how often it lands critical hits (see `CRITICAL_ODDS`).
    pub speed: u32,
    /// Moves it can learn: hero level needed, and position in `Data::moves`.
    pub learns: Vec<(u32, u16)>,
    /// Every move of the forms before it (the ones earlier in the Pokédex). All of these count from the start, on
    /// top of its own list, so there is never a reason to put off evolving.
    pub inherited: Vec<u16>,
    /// Position in `Data::abilities`.
    pub ability: usize,
    /// Whether it can Mega Evolve (or go through Primal Reversion).
    pub mega: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveKind {
    /// Multiplies the hero's own damage.
    Attack(f64),
    /// Multiplies the whole team's damage by TEAM_MOVE.
    Team,
    /// Multiplies gold by GOLD_MOVE.
    Gold,
}

#[derive(Clone, Debug)]
pub struct Move {
    pub name: String,
    pub kind: MoveKind,
    pub type_: usize,
}

/// A gym leader, a member of the Elite Four or a Champion.
#[derive(Clone, Debug, Deserialize)]
pub struct Leader {
    pub name: String,
    pub place: String,
    /// The badge, ribbon or trophy you get.
    pub prize: String,
    /// The type it boosts, or -1 for a Champion.
    #[serde(rename = "type")]
    pub kind: i32,
    /// Pokédex number and level of each creature, in the order they fight.
    pub team: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Region {
    #[serde(rename = "region")]
    pub name: String,
    pub trainers: Vec<Leader>,
}

/// The numbers that decide how long the game takes (`data/balance.json`). `examples/tune.rs` finds them.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Balance {
    /// Rows of (up to this Pokédex number, HP multiplier per zone). The last row also covers later zones.
    pub growth: Vec<(u32, f64)>,
    /// HP of a gym leader's whole team, in creatures of the zone where the gym opens.
    pub gym_hp: f64,
    /// HP of each region's first Elite Four team, in creatures of the region's last zone.
    pub league_hp: Vec<f64>,
}

pub struct Data {
    /// Where the crown sits in each creature's picture, by position in the Pokédex. Only the screens use it.
    pub crowns: Vec<[f32; 3]>,
    /// For the Pokédex pages: category, height in metres and weight in kilograms; and a text for each.
    pub about: Vec<(String, f64, f64)>,
    pub descriptions: Vec<&'static str>,
    pub dex: Vec<Creature>,
    pub moves: Vec<Move>,
    pub abilities: Vec<Ability>,
    /// chart[attacker][defender] multiplier.
    pub chart: [[f64; TYPES]; TYPES],
    pub regions: Vec<Region>,
    pub balance: Balance,
    /// Last Pokédex number of each region.
    pub region_ends: [u32; REGIONS],
    /// For each Pokédex number (entry 0 is not used): whether it is a final evolution, and the first final
    /// evolution of its family.
    finals: Vec<bool>,
    final_of_family: Vec<u32>,
    /// HP on zone 10n for n = 0.. and growth per zone within the 10 zones after it.
    curve: Vec<(f64, f64)>,
}

impl Data {
    pub fn load() -> Data {
        let raw: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../data/dex.json")).expect("data/dex.json");
        let from: Vec<u32> = serde_json::from_str(include_str!("../../data/evolves_from.json")).expect("data/evolves_from.json");
        let attack: Vec<f64> = serde_json::from_str(include_str!("../../data/attack.json")).expect("data/attack.json");
        let speed: Vec<u32> = serde_json::from_str(include_str!("../../data/speed.json")).expect("data/speed.json");
        #[derive(Deserialize)]
        struct RawMoves {
            moves: Vec<(String, f64)>,
            learn: Vec<Vec<(u32, u16)>>,
        }
        let moves: RawMoves = serde_json::from_str(include_str!("../../data/moves.json")).expect("data/moves.json");
        #[derive(Deserialize)]
        struct RawAbilities {
            abilities: Vec<(String, String, u32)>,
            of: Vec<usize>,
        }
        let abilities: RawAbilities = serde_json::from_str(include_str!("../../data/abilities.json")).expect("data/abilities.json");
        let mega: Vec<u32> = serde_json::from_str(include_str!("../../data/mega.json")).expect("data/mega.json");
        let dex: Vec<Creature> = raw
            .iter()
            .enumerate()
            .map(|(i, e)| {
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
                    evolves_from: from[i],
                    attack: attack[i],
                    speed: speed[i],
                    learns: moves.learn[i].iter().map(|&(level, m)| (level * MOVE_LEVELS, m)).collect(),
                    inherited: vec![],
                    ability: abilities.of[i],
                    mega: mega.contains(&(i as u32 + 1)),
                }
            })
            .collect();
        let move_types: Vec<usize> = serde_json::from_str(include_str!("../../data/move_types.json")).expect("data/move_types.json");
        let moves = moves
            .moves
            .into_iter()
            .zip(move_types)
            .map(|((name, power), type_)| {
                let kind = if GOLD_MOVES.contains(&name.as_str()) {
                    MoveKind::Gold
                } else if power > 0.0 {
                    MoveKind::Attack(1.0 + power / POWER_DIV)
                } else {
                    MoveKind::Team
                };
                Move { name, kind, type_ }
            })
            .collect();
        let rows: Vec<Vec<f64>> = serde_json::from_str(include_str!("../../data/chart.json")).expect("data/chart.json");
        let mut chart = [[1.0; TYPES]; TYPES];
        for (a, row) in rows.iter().enumerate() {
            for (d, m) in row.iter().enumerate() {
                chart[a][d] = *m;
            }
        }
        let regions = serde_json::from_str(include_str!("../../data/leagues.json")).expect("data/leagues.json");
        let balance = serde_json::from_str(include_str!("../../data/balance.json")).expect("data/balance.json");
        let crowns = serde_json::from_str(include_str!("../../data/crowns.json")).expect("data/crowns.json");
        let abilities = abilities.abilities.into_iter().map(|(name, kind, x)| read_ability(name, &kind, x)).collect();
        let about = serde_json::from_str(include_str!("../../data/about.json")).expect("data/about.json");
        // One line each: number|text
        let descriptions = include_str!("../../data/descriptions.txt").lines().filter_map(|l| l.split_once('|')).map(|x| x.1.trim()).collect();
        let mut d = Data { about, descriptions, dex, moves, abilities, chart, regions, balance, region_ends: [151, 251, 386, 493, 649, 721, 809, 905, 1025], curve: vec![], finals: vec![false], final_of_family: vec![0], crowns };
        for n in 1..=d.dex.len() as u32 {
            d.finals.push(!d.dex.iter().any(|c| c.evolves_from == n));
        }
        for c in &d.dex {
            let last = (1..=d.dex.len()).find(|&n| d.finals[n] && d.dex[n - 1].family == c.family).unwrap();
            d.final_of_family.push(last as u32);
        }
        // Earlier forms have lower numbers here, so theirs are complete by the time they are needed.
        for i in 0..d.dex.len() {
            let from = d.dex[i].evolves_from as usize;
            if (1..=i).contains(&from) {
                let before = &d.dex[from - 1];
                let all: Vec<u16> = before.inherited.iter().copied().chain(before.learns.iter().map(|l| l.1)).collect();
                d.dex[i].inherited = all;
            }
        }
        d.apply_balance();
        d
    }

    /// Work out the HP curve again after changing `balance`.
    pub fn apply_balance(&mut self) {
        self.curve.clear();
        let mut hp = first_zones_hp(10);
        self.curve.push((0.0, 0.0)); // zones 1 to 10 have their own formula
        for n in 1..=self.dex.len() as u32 {
            let rows = &self.balance.growth;
            let g = rows.iter().find(|r| n < r.0).unwrap_or(rows.last().unwrap()).1;
            self.curve.push((hp, g));
            hp *= g.powi(PER as i32);
        }
    }

    /// HP of a normal monster on `zone`, before rounding up.
    pub fn hp_base(&self, zone: u32) -> f64 {
        if zone <= PER {
            return first_zones_hp(zone);
        }
        let n = ((zone - 1) / PER).min(self.dex.len() as u32);
        let (hp, g) = self.curve[n as usize];
        hp * g.powi((zone - n * PER) as i32)
    }

    /// Whether an attack gets the bonus for having the same type as this creature.
    pub fn same_type(&self, number: u32, m: u16) -> bool {
        let m = &self.moves[m as usize];
        matches!(m.kind, MoveKind::Attack(_)) && self.creature(number).is_some_and(|c| c.types.contains(&m.type_))
    }

    /// How much more power this creature's attacks of its own type have.
    pub fn same_type_power(&self, number: u32) -> f64 {
        if self.ability(number).is_some_and(|a| a.kind == AbilityKind::Adapt) { ADAPT_POWER } else { SAME_TYPE }
    }

    /// What knowing a move multiplies this creature's own damage by.
    pub fn move_mult(&self, number: u32, m: u16) -> f64 {
        match self.moves[m as usize].kind {
            MoveKind::Attack(x) if self.same_type(number, m) => 1.0 + (x - 1.0) * self.same_type_power(number),
            MoveKind::Attack(x) => x,
            _ => 1.0,
        }
    }

    /// How many times its zone's HP a Big creature has.
    pub fn boss_hp(&self, zone: u32) -> f64 {
        if zone == PER {
            return FIRST_BOSS_HP;
        }
        BOSS_HP * if self.dex[self.dex_of(zone)].legendary { LEGENDARY_HP } else { 1.0 }
    }

    /// How often this creature lands a critical hit, from 0 to 1. The Trainer never does.
    pub fn critical_chance(&self, number: u32) -> f64 {
        self.critical_points(number) as f64 / CRITICAL_ODDS as f64
    }

    /// The same out of CRITICAL_ODDS: its base Speed, twice that with the right ability.
    pub fn critical_points(&self, number: u32) -> u32 {
        let twice = self.ability(number).is_some_and(|a| a.kind == AbilityKind::Crit);
        self.creature(number).map_or(0, |c| (c.speed * if twice { 2 } else { 1 }).min(CRITICAL_ODDS))
    }

    /// HP times the zone's gold bonus: what prices in this zone are based on.
    pub fn gold_level(&self, zone: u32) -> f64 {
        self.hp_base(zone) * ZONE_GOLD.powi(zone as i32)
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
        let least = if self.ability(number).is_some_and(|a| a.kind == AbilityKind::Wide) { 1.0 } else { 0.0 };
        self.creature(number).map_or(1.0, |c| c.types.iter().map(|&t| self.effectiveness(t, sp)).fold(least, f64::max))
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

    /// How much more a zone pays for the same HP than zone 0. A Big creature pays a little less than the normal
    /// ones right before it.
    pub fn zone_gold(&self, zone: u32) -> f64 {
        ZONE_GOLD.powi(if is_boss(zone) { zone as i32 - 2 } else { zone as i32 })
    }

    /// Gold for something with this much HP in `zone`, before the team's matchup and gold moves.
    pub fn gold_for(&self, zone: u32, hp: f64) -> f64 {
        hp / GOLD_DIV * self.zone_gold(zone)
    }

    /// Price of the first level of a hero that joined as creature `number`: some kills' worth of its zone's gold.
    pub fn hero_cost(&self, number: u32) -> f64 {
        if number == TRAINER {
            TRAINER_COST
        } else {
            (HERO_COST_KILLS * self.gold_for(number * PER, self.hp_base(number * PER))).ceil()
        }
    }

    /// The price without the zone's gold bonus, which a hero's damage is based on.
    fn hero_value(&self, number: u32) -> f64 {
        (HERO_COST_KILLS * self.hp_base(number * PER) / GOLD_DIV).ceil()
    }

    /// Whether nothing evolves from this creature.
    pub fn is_final(&self, number: u32) -> bool {
        self.finals[number as usize]
    }

    /// The first final evolution of a creature's family: the one to hunt for its shiny.
    pub fn family_final(&self, number: u32) -> u32 {
        self.final_of_family[number as usize]
    }

    /// Where to hunt for a shiny of this family: the Big zone of its final evolution.
    pub fn hunt_zone(&self, number: u32) -> u32 {
        self.family_final(number) * PER
    }

    /// Only the Big version of a final evolution can be shiny.
    pub fn can_be_shiny(&self, zone: u32) -> bool {
        is_boss(zone) && self.finals[self.dex_of(zone) + 1]
    }

    // ----- regions -----

    /// The region (0 = Kanto) of a zone. Everything after the last creature counts as the last region.
    pub fn region_of(&self, zone: u32) -> usize {
        let n = (zone - 1) / PER + 1;
        self.region_ends.iter().position(|&end| n <= end).unwrap_or(REGIONS - 1)
    }

    pub fn region_start(&self, r: usize) -> u32 {
        if r == 0 {
            1
        } else {
            self.region_ends[r - 1] + 1
        }
    }

    /// The region that ends on this zone, if any: its league has to be beaten to go on.
    pub fn league_after(&self, zone: u32) -> Option<usize> {
        self.region_ends.iter().position(|&end| end * PER == zone)
    }

    /// The zone at which a gym opens. The 8 gyms and the league split the region into 9 equal parts.
    pub fn gym_zone(&self, r: usize, gym: usize) -> u32 {
        let first = self.region_start(r) - 1;
        let count = (self.region_ends[r] - first) as f64;
        (first + (count * (gym + 1) as f64 / (GYMS + 1) as f64).round() as u32) * PER
    }

    /// Whole HP of each creature in a trainer's team. Higher levels have more, and the last one half as much again.
    pub fn team_hp(&self, r: usize, who: usize) -> Vec<f64> {
        let total = if who < GYMS {
            self.balance.gym_hp * self.hp_base(self.gym_zone(r, who))
        } else {
            self.balance.league_hp[r] * LEAGUE_STEPS[who - GYMS] * self.hp_base(self.region_ends[r] * PER)
        };
        let team = &self.regions[r].trainers[who].team;
        let weight = |i: usize| team[i].1 as f64 * if i + 1 == team.len() { 1.5 } else { 1.0 };
        let all: f64 = (0..team.len()).map(weight).sum();
        (0..team.len()).map(|i| (total * weight(i) / all).ceil()).collect()
    }
}

/// What the next BP_AHEAD zones would add to the waiting points, and at least 1.
pub fn bp_ahead(zone: u32) -> f64 {
    let more = |z: u32| (z as f64 / BP_ZONE).powf(BP_POWER);
    (more(zone + BP_AHEAD) - more(zone)).round().max(1.0)
}

/// Battle Points for beating this many zones.
fn bp_for(beaten: u32) -> f64 {
    ((beaten as f64 / BP_ZONE).powf(BP_POWER) + 1e-9).floor()
}

/// Fast and good enough: xorshift. `x` must not be 0.
pub fn next_random(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}

/// Zones 1 to 10 have their own curve, so the very start is quick.
fn first_zones_hp(zone: u32) -> f64 {
    let z = zone as f64;
    10.0 * ((z - 1.0) * 0.4 + 1.28f64.powf(z - 1.0))
}

/// Seconds for a trainer's whole team.
pub fn battle_time(who: usize) -> f64 {
    if who < GYMS {
        GYM_TIME
    } else {
        LEAGUE_TIME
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

/// Damage multiplier from a hero's own level: doubles every DOUBLE levels.
pub fn level_mult(level: u32) -> f64 {
    2f64.powi((level / DOUBLE) as i32)
}

fn one() -> f64 {
    1.0
}

fn no_nature() -> u8 {
    NO_NATURE
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hero {
    /// Pokédex number, or TRAINER.
    pub number: u32,
    /// The creature it joined as. Its price and base damage stay with that one when it evolves.
    pub joined_as: u32,
    pub level: u32,
    /// Moves it has learned, as positions in `Data::moves`.
    #[serde(default)]
    pub known: Vec<u16>,
    /// How many times its family was found shiny, and whether it is in the party. `Game` has the originals.
    #[serde(skip)]
    pub shiny: u32,
    #[serde(skip)]
    pub in_party: bool,
    #[serde(skip, default = "one")]
    pub party_boost: f64,
    /// Mega Evolved, or away on a job. `Game` has the originals of these too.
    #[serde(skip)]
    pub mega: bool,
    #[serde(skip)]
    pub away: bool,
    /// Eggs its family hatched from.
    #[serde(skip)]
    pub eggs: u32,
    /// Has had Pokérus.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub virus: bool,
    /// The ball it was given, as a position in BALLS + 1 (0 = none).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ball: u8,
    /// Position in NATURES. The Trainer has none.
    #[serde(default = "no_nature")]
    pub nature: u8,
    #[serde(skip)]
    pub ability: Option<AbilityKind>,
    // Worked out from the above by `refresh`, so damage is quick to add up.
    #[serde(skip)]
    pub first_cost: f64,
    #[serde(skip)]
    pub damage: f64,
    #[serde(skip)]
    pub mult: f64,
    #[serde(skip)]
    pub team_moves: i32,
    #[serde(skip)]
    pub gold_moves: i32,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl Hero {
    pub fn new(d: &Data, number: u32) -> Hero {
        let mut h = Hero {
            number,
            joined_as: number,
            level: 0,
            known: vec![],
            shiny: 0,
            in_party: false,
            party_boost: 1.0,
            mega: false,
            away: false,
            eggs: 0,
            virus: false,
            ball: 0,
            nature: NO_NATURE,
            ability: None,
            first_cost: 0.0,
            damage: 0.0,
            mult: 1.0,
            team_moves: 0,
            gold_moves: 0,
        };
        h.refresh(d);
        h
    }

    pub fn refresh(&mut self, d: &Data) {
        self.first_cost = d.hero_cost(self.joined_as);
        self.damage = match d.creature(self.number) {
            None => TRAINER_DAMAGE,
            Some(c) => (DAMAGE_SCALE * d.hero_value(self.joined_as).powf(DAMAGE_POWER) * c.attack / AVERAGE_ATTACK * if c.legendary { LEGENDARY_DAMAGE } else { 1.0 }).ceil(),
        };
        (self.mult, self.team_moves, self.gold_moves) = (1.0, 0, 0);
        self.ability = d.ability(self.number).map(|a| a.kind);
        if let Some(AbilityKind::Power(x)) = self.ability {
            self.mult = x;
        }
        let Some(c) = d.creature(self.number) else { return };
        self.known.retain(|&m| c.learns.iter().any(|l| l.1 == m)); // anything else is inherited
        for &m in c.inherited.iter().chain(&self.known) {
            match d.moves[m as usize].kind {
                MoveKind::Attack(_) => self.mult *= d.move_mult(self.number, m),
                MoveKind::Team => self.team_moves += 1,
                MoveKind::Gold => self.gold_moves += 1,
            }
        }
    }

    pub fn cost(&self) -> f64 {
        self.first_cost * COST_GROWTH.powi(self.level as i32)
    }

    /// Moves this creature learns: level needed and which move. The Trainer has none.
    pub fn learns<'a>(&self, d: &'a Data) -> &'a [(u32, u16)] {
        d.creature(self.number).map_or(&[], |c| &c.learns)
    }

    pub fn knows(&self, m: u16) -> bool {
        self.known.contains(&m)
    }

    pub fn move_price(&self, level: u32) -> f64 {
        (self.first_cost * COST_GROWTH.powi(level as i32) * MOVE_PRICE).ceil()
    }

    /// Damage per second from levels and its own attacks, before types and team boosts.
    pub fn raw(&self) -> f64 {
        self.raw_at(self.level)
    }

    /// Damage per second with types and badges, before what boosts the whole team.
    fn damage_with(&self, d: &Data, eff: &[f64; TYPES], b: &Boosts) -> f64 {
        self.raw() * self.type_factor(d, eff) * self.boost_factor(d, b)
    }

    /// The same at another level.
    pub fn raw_at(&self, level: u32) -> f64 {
        self.damage * level as f64 * level_mult(level) * self.mult * (1.0 + SHINY_BOOST * self.shiny as f64)
            * if level >= MASTER_LEVEL && self.number != TRAINER { MASTER_BOOST } else { 1.0 }
            * if self.flavour() == Some(SPICY) { NATURE_POWER } else { 1.0 }
            * self.party_boost
            * if self.ball > 0 { BALLS[self.ball as usize - 1].2 } else { 1.0 }
            * (1.0 + EGG_BOOST * self.eggs as f64)
            * if self.mega { MEGA_BOOST } else { 1.0 }
            * if self.virus { VIRUS_BOOST } else { 1.0 }
            * if self.away { 0.0 } else { 1.0 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Monster {
    pub hp: f64,
    pub max: f64,
    pub gold: f64,
    /// On a timer: a Big creature or one of a trainer's team.
    pub boss: bool,
    pub sp: usize,
    /// Seconds left on the timer.
    pub timer: f64,
    /// Above 0 while the defeat animation plays.
    pub dead: f64,
    /// Seconds until it can be beaten. Damage counts all the same.
    #[serde(default)]
    pub appear: f64,
    /// Seconds until a trainer battle, or the fight with a shiny, starts. Nothing happens before that.
    #[serde(default)]
    pub intro: f64,
    #[serde(default)]
    pub shiny: bool,
}

/// What overkill decided about the next creature: it is already hurt, or it is a shiny.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Next {
    pub zone: u32,
    pub shiny: bool,
    /// Damage it has already taken.
    pub carry: f64,
}

/// A roaming legendary: on its way, waiting for you, or fighting you (see `Game::roaming`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Roamer {
    pub number: u32,
    /// Share of its HP it has left, from 0 to 1.
    pub left: f64,
    /// Full HP. Decided when you first fight it; 0 before that.
    pub max: f64,
}

/// A fight against a trainer's team that is going on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    pub region: usize,
    /// 0 to 7: gyms, 8 to 11: Elite Four, 12: Champion.
    pub who: usize,
    /// Which creature of the team is fighting.
    pub mon: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stats {
    pub kills: f64,
    pub bosses: u64,
    pub gold_earned: f64,
    pub seconds: f64,
    /// Roaming legendaries beaten, gifts opened and jobs done.
    #[serde(default)]
    pub roamers: u32,
    #[serde(default)]
    pub gifts: u32,
    #[serde(default)]
    pub jobs: u32,
    /// Who's That Pokémon: right and wrong answers, and right ones in a row.
    #[serde(default)]
    pub answers: u32,
    #[serde(default)]
    pub wrong: u32,
    #[serde(default)]
    pub streak: u32,
    #[serde(default)]
    pub berries: u32,
}

/// What happened during a tick, for the screens to animate.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Spawned,
    /// Critical hits, for the next second. `share` is what they add, compared with the DPS; most of it is by `who`
    /// (a Pokédex number).
    Critical { who: u32, share: f64 },
    /// `count` is above 1 when overkill beat several at once; the gold is for all of them.
    Killed { gold: f64, boss: bool, count: f64, lucky: bool },
    ShinyAppeared(u32),
    /// `first` = its family was not shiny yet, and is now.
    ShinyBeaten { number: u32, first: bool },
    /// The Big creature just beaten carried this many Battle Points. They wait for the next ascension.
    PointsFound(f64),
    GiftArrived,
    /// Who's That Pokémon is ready.
    QuizNear,
    GiftOpened(Gift),
    /// The monsters on this job are back.
    JobDone(usize),
    /// This creature caught Pokérus.
    Virus(u32),
    TowerWon { floor: u32, points: f64 },
    /// A new medal, one of `MEDALS`; `level` counts from 1.
    Medal { kind: usize, level: u32 },
    RoamerNear(u32),
    RoamerFight(u32),
    RoamerBeaten { number: u32, points: f64 },
    /// `left` is the share of its HP that is left.
    RoamerFled { number: u32, left: f64 },
    /// The player passed a zone for the first time; holds the new highest zone.
    ZoneOpened(u32),
    HeroJoined(u32),
    HeroEvolved { from: u32, to: u32 },
    BossFailed { auto_was_on: bool },
    /// This hero's damage doubled.
    Doubled(u32),
    /// This monster reached MASTER_LEVEL.
    Mastered(u32),
    /// The berry of this plot is ripe. This flavour (or the gold, after them) has worn off.
    BerryRipe(usize),
    TreatOver(usize),
    GymOpened { region: usize, who: usize },
    /// The region's last Big creature is beaten; only the league stands in the way now.
    LeagueReached(usize),
    BattleStarted { region: usize, who: usize },
    /// `first` is false for Elite Four members beaten on an earlier try.
    BattleWon { region: usize, who: usize, first: bool },
    BattleLost { region: usize, who: usize },
    RegionOpened(usize),
}

/// What happened while the game was closed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Away {
    pub gold: f64,
    /// How many new zones were opened.
    pub zones: u32,
    /// Creatures that joined the team, or that a team member evolved into.
    pub joined: Vec<u32>,
    /// Creatures whose family turned shiny.
    pub shinies: Vec<u32>,
    /// Battle Points that Big creatures carried.
    pub points: f64,
}

impl Away {
    fn note(&mut self, ev: &[Event]) {
        for e in ev {
            match *e {
                Event::HeroJoined(n) | Event::HeroEvolved { to: n, .. } => self.joined.push(n),
                Event::PointsFound(n) => self.points += n,
                Event::ShinyBeaten { number, first: true } => self.shinies.push(number),
                _ => {}
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub version: u32,
    pub zone: u32,
    /// Highest zone reached.
    pub highest: u32,
    /// Kills so far on the highest zone. On a region's last zone, 1 means its Big creature is beaten.
    pub kills: u32,
    pub gold: f64,
    /// In the order they joined; the Trainer is always first.
    #[serde(default)]
    pub heroes: Vec<Hero>,
    /// For each region, bit w set = trainer w is beaten and their badge earned.
    #[serde(default)]
    pub badges: [u16; REGIONS],
    /// Gyms won again after an ascension: how many more times than once.
    #[serde(default)]
    pub again: [[u16; GYMS]; REGIONS],
    /// Gyms won since the last ascension, one bit each. They open again after the next one.
    #[serde(default)]
    pub gyms_done: [u16; REGIONS],
    /// False in saves from before gyms could be won again.
    #[serde(default)]
    pub gyms_again: bool,
    /// False in saves from when the Power Herb was for skills: its points come back once.
    #[serde(default)]
    pub herb_refunded: bool,
    #[serde(default)]
    pub battle: Option<Battle>,
    /// Evolution families that are shiny, in the order they were found.
    #[serde(default)]
    pub shinies: Vec<u32>,
    /// State of the random numbers.
    #[serde(default = "first_random")]
    pub random: u32,
    #[serde(default)]
    pub next: Option<Next>,
    pub auto_advance: bool,
    pub monster: Option<Monster>,
    pub stats: Stats,
    /// How many of the Trainer's upgrades are bought. They come one after another.
    #[serde(default)]
    pub trainer_boosts: u32,
    /// Families found shiny since the last ascension.
    #[serde(default)]
    pub found: Vec<u32>,
    /// False in saves whose `found` may hold families from before the last ascension (see `from_json`).
    #[serde(default)]
    pub found_right: bool,
    /// The roaming legendary, if one is known, and seconds until it (or the next one) is near.
    #[serde(default)]
    pub roamer: Option<Roamer>,
    #[serde(default = "first_roamer")]
    pub roam_wait: f64,
    /// Others that wait behind it, and seconds until the next one joins them (0 = the clock starts when one is near).
    #[serde(default)]
    pub roamers_behind: u32,
    #[serde(default)]
    pub roam_next: f64,
    /// Fighting it now.
    #[serde(default)]
    pub roaming: bool,
    /// The weather outside, and seconds until it changes.
    #[serde(default)]
    pub weather: usize,
    #[serde(default)]
    pub weather_left: f64,
    /// Mystery gifts waiting, seconds until the next, and seconds of X Attack left.
    #[serde(default)]
    pub gifts: u32,
    #[serde(default = "first_gift")]
    pub gift_wait: f64,
    #[serde(default)]
    pub x_attack: f64,
    /// The berry patch, and the seconds each flavour still works. The last one is the Pinap's gold.
    #[serde(default)]
    pub patch: [Plot; PLOTS],
    #[serde(default)]
    pub treats: [f64; FLAVOURS.len() + 1],
    #[serde(default)]
    pub jobs: Vec<Job>,
    /// The Mega Evolved heroes, by their place in the list. (`mega` is from the first version, which had only one.)
    #[serde(default)]
    pub megas: Vec<usize>,
    #[serde(default, skip_serializing)]
    pub mega: Option<usize>,
    /// The starter chosen for this journey.
    #[serde(default)]
    pub partner: Option<u32>,
    /// Saves from before Pikachu could be the partner may choose once more.
    #[serde(default)]
    pub pikachu_came: bool,
    /// Medals of every kind, and every Champion beaten with who was there.
    #[serde(default)]
    pub medals: Vec<u32>,
    #[serde(default)]
    pub hall: Vec<Fame>,
    /// Families that hatched from Eggs, one entry for each Egg.
    #[serde(default)]
    pub eggs: Vec<u32>,
    /// Seconds until the next Who's That Pokémon; 0 while one waits.
    #[serde(default = "first_quiz")]
    pub quiz_wait: f64,
    /// Seconds since you came to the Big creature that stands in the way now.
    #[serde(default)]
    pub stuck: f64,
    /// Seconds since you came to your best zone ever: that wall stays tired when you ascend.
    #[serde(default)]
    pub stuck_at_best: f64,
    /// Highest zone ever reached, in all ascensions.
    #[serde(default)]
    pub best_ever: u32,
    /// Seconds in which party members can still give each other Pokérus.
    #[serde(default)]
    pub virus_left: f64,
    /// Floors of the Battle Tower beaten.
    #[serde(default)]
    pub tower: u32,
    /// The party: places in the list of heroes.
    #[serde(default)]
    pub party: Vec<usize>,
    /// Battle Points owned, and all ever earned. The ones waiting for the next ascension are not in here.
    #[serde(default)]
    pub bp: f64,
    #[serde(default)]
    pub bp_earned: f64,
    /// Waiting points that Big creatures carried.
    #[serde(default)]
    pub bp_found: f64,
    /// What the Big creature of this zone carries (0 = nothing). Decided once, when it first appears, so the screen can show
    /// it and trying again never changes it.
    #[serde(default)]
    pub carries: Option<(u32, f64)>,
    /// Level of every held item.
    #[serde(default)]
    pub items: Vec<f64>,
    /// Only in saves from when the fourth item was for one type.
    #[serde(default, skip_serializing)]
    pub plate: Option<usize>,
    /// Zones the Max Repel skipped at the start of this journey.
    #[serde(default)]
    pub skipped: u32,
    #[serde(default)]
    pub ascensions: u32,
    /// Seconds until the next roll for critical hits, and the heroes (by place in the list) that have one now.
    #[serde(default)]
    pub critical_clock: f64,
    #[serde(skip)]
    pub critical: Vec<usize>,
    /// A zone and 10 times its gold when this was saved. If the balance has changed since, `from_json` changes
    /// the gold you have by the same factor, so it buys about as much as before.
    #[serde(default)]
    pub hp_note: Option<(u32, f64)>,
    /// Set when loading an old save turned its levels back into gold, so the screen can say so.
    #[serde(skip)]
    pub refunded: bool,
}

fn first_random() -> u32 {
    0x9e37_79b9
}

fn first_quiz() -> f64 {
    QUIZ_WAIT / 2.0
}

fn first_gift() -> f64 {
    GIFT_WAIT
}

fn first_roamer() -> f64 {
    ROAM_FIRST
}

impl Default for Game {
    fn default() -> Self {
        let trainer = Hero {
            number: TRAINER,
            joined_as: TRAINER,
            level: 0,
            known: vec![],
            shiny: 0,
            in_party: false,
            party_boost: 1.0,
            mega: false,
            away: false,
            eggs: 0,
            virus: false,
            ball: 0,
            nature: NO_NATURE,
            ability: None,
            first_cost: TRAINER_COST,
            damage: TRAINER_DAMAGE,
            mult: 1.0,
            team_moves: 0,
            gold_moves: 0,
        };
        Game {
            version: SAVE_VERSION,
            zone: 1,
            highest: 1,
            kills: 0,
            gold: 0.0,
            heroes: vec![trainer],
            badges: [0; REGIONS],
            again: Default::default(),
            gyms_done: [0; REGIONS],
            gyms_again: true,
            herb_refunded: true,
            battle: None,
            shinies: vec![],
            random: first_random(),
            next: None,
            auto_advance: true,
            monster: None,
            stats: Stats::default(),
            trainer_boosts: 0,
            found: vec![],
            found_right: true,
            roamer: None,
            roam_wait: ROAM_FIRST,
            roamers_behind: 0,
            roam_next: 0.0,
            roaming: false,
            weather: 0,
            weather_left: WEATHER_TIME,
            gifts: 0,
            gift_wait: GIFT_WAIT,
            x_attack: 0.0,
            patch: Default::default(),
            treats: Default::default(),
            jobs: vec![],
            megas: vec![],
            mega: None,
            partner: None,
            pikachu_came: true,
            medals: vec![],
            hall: vec![],
            eggs: vec![],
            quiz_wait: first_quiz(),
            stuck: 0.0,
            stuck_at_best: 0.0,
            best_ever: 1,
            virus_left: 0.0,
            tower: 0,
            party: vec![],
            bp: 0.0,
            bp_earned: 0.0,
            bp_found: 0.0,
            carries: None,
            items: vec![0.0; ITEMS],
            plate: None,
            skipped: 0,
            ascensions: 0,
            critical_clock: 0.0,
            critical: vec![],
            hp_note: Some((1, first_zones_hp(1) * ZONE_GOLD)),
            refunded: false,
        }
    }
}

/// How many levels to buy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Qty {
    N(u32),
    Max,
}

/// Damage multipliers that come from the whole team: the Trainer, moves and badges.
#[derive(Clone, Copy, Debug)]
pub struct Boosts {
    pub all: f64,
    pub by_type: [f64; TYPES],
    /// What abilities look at: the weather, whether the creature is Big or a trainer's, and whether time is nearly up.
    pub weather: usize,
    pub big: bool,
    pub late: bool,
    /// Flavours of the berries that are working, one bit each.
    pub treats: u32,
}

impl Boosts {
    /// The same against a Big creature or a trainer's, before the last seconds.
    pub fn against_big(self) -> Boosts {
        Boosts { big: true, late: false, ..self }
    }

    /// The same in the last LATE seconds against one.
    pub fn at_the_end(self) -> Boosts {
        Boosts { big: true, late: true, ..self }
    }
}

impl Game {
    /// A new game starts with enough gold for the Trainer's first level, so there is something to press right away.
    pub fn new_game() -> Game {
        Game { gold: TRAINER_COST, ..Game::default() }
    }

    // ----- heroes -----

    /// Levels and total price for buying `q` levels of hero `i` now.
    pub fn bulk(&self, i: usize, q: Qty) -> (u32, f64) {
        bulk_from(self.heroes[i].cost() * self.price_mult(), self.gold, q)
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
        if was < MASTER_LEVEL && h.level >= MASTER_LEVEL && h.number != TRAINER {
            ev.push(Event::Mastered(h.number));
        } else if was / DOUBLE < h.level / DOUBLE {
            ev.push(Event::Doubled(h.number));
        }
        true
    }

    /// Hero level at which hero `i` can learn move `m`, if it can.
    pub fn move_level(&self, data: &Data, i: usize, m: u16) -> Option<u32> {
        self.heroes.get(i)?.learns(data).iter().find(|l| l.1 == m).map(|l| l.0)
    }

    pub fn can_learn(&self, data: &Data, i: usize, m: u16) -> bool {
        self.move_level(data, i, m).is_some_and(|level| {
            let h = &self.heroes[i];
            !h.knows(m) && h.level >= level && self.gold >= self.upgrade_price(i, level)
        })
    }

    pub fn learn(&mut self, data: &Data, i: usize, m: u16) -> bool {
        if !self.can_learn(data, i, m) {
            return false;
        }
        let level = self.move_level(data, i, m).unwrap();
        self.gold -= self.upgrade_price(i, level);
        self.heroes[i].known.push(m);
        self.heroes[i].refresh(data);
        true
    }

    /// Creature `number` joins after its Big version is beaten for the first time. It takes the place of the
    /// creature it evolves from, keeping the level and price, and knows everything that one could have learned.
    pub(crate) fn recruit(&mut self, data: &Data, number: u32, ev: &mut Vec<Event>) {
        if self.heroes.iter().any(|h| h.number == number) {
            return;
        }
        let c = &data.dex[number as usize - 1];
        match self.heroes.iter_mut().find(|h| c.evolves_from != 0 && h.number == c.evolves_from) {
            Some(h) => {
                h.number = number;
                h.known.clear(); // they all count anyway, see `Creature::inherited`
                h.refresh(data);
                ev.push(Event::HeroEvolved { from: c.evolves_from, to: number });
            }
            None => {
                let mut h = Hero::new(data, number);
                h.shiny = self.times_shiny(c.family);
                h.eggs = self.eggs_of(c.family);
                h.nature = self.roll_nature();
                self.heroes.push(h);
                ev.push(Event::HeroJoined(number));
            }
        }
    }

    /// Hero level and price of one of the Trainer's upgrades, counted from 0.
    pub fn trainer_boost(&self, k: u32) -> (u32, f64) {
        (k * TRAINER_STEP, self.upgrade_price(0, k * TRAINER_STEP))
    }

    pub fn can_buy_trainer_boost(&self) -> bool {
        let (level, price) = self.trainer_boost(self.trainer_boosts);
        self.heroes[0].level >= level && self.gold >= price
    }

    pub fn buy_trainer_boost(&mut self) -> bool {
        let ok = self.can_buy_trainer_boost();
        if ok {
            self.gold -= self.trainer_boost(self.trainer_boosts).1;
            self.trainer_boosts += 1;
        }
        ok
    }

    // ----- ascension and held items -----

    /// Battle Points waiting: what ascending now would add to the ones owned. They do nothing until then.
    pub fn bp_waiting(&self) -> f64 {
        bp_for(self.highest - 1) + self.bp_found
    }

    /// How often a Big creature carries points, and how many in the zone the game is in (on average).
    pub fn bp_chance(&self) -> f64 {
        (BP_CHANCE * (1.0 + ITEM_ADDS[DESTINY_KNOT]).powf(self.items[DESTINY_KNOT])).min(1.0)
    }

    pub fn bp_carried(&self, zone: u32) -> f64 {
        bp_ahead(zone) * (1.0 + ITEM_ADDS[MACHO_BRACE]).powf(self.items[MACHO_BRACE])
    }

    /// A Big creature is beaten for the first time: it may carry Battle Points.
    fn look_for_points(&mut self, ev: &mut Vec<Event>) {
        self.decide_points();
        let n = self.points_here();
        if n > 0.0 {
            self.bp_found += n;
            ev.push(Event::PointsFound(n));
        }
    }

    fn decide_points(&mut self) {
        let z = self.zone;
        if z < BP_ZONE as u32 || self.carries.is_some_and(|c| c.0 == z) {
            return;
        }
        let lucky = (self.random() as f64) < self.bp_chance() * (u32::MAX as f64 + 1.0);
        let n = if lucky { self.round_points(self.bp_carried(z)) } else { 0.0 };
        self.carries = Some((z, n));
    }

    /// A Big creature that was not beaten since the last ascension is on screen.
    fn first_big(&self) -> bool {
        self.battle.is_none() && !self.roaming && is_boss(self.zone) && self.zone == self.highest && self.kills == 0
    }

    /// Battle Points in this zone's Big creature.
    fn points_here(&self) -> f64 {
        self.carries.filter(|c| c.0 == self.zone).map_or(0.0, |c| c.1)
    }

    /// Battle Points the creature on screen carries.
    pub fn points_on_show(&self) -> f64 {
        if self.first_big() { self.points_here() } else { 0.0 }
    }

    /// 1.4 becomes 1, and 2 every now and then.
    fn round_points(&mut self, average: f64) -> f64 {
        (average + self.random() as f64 / (u32::MAX as f64 + 1.0)).floor()
    }

    /// Add this many points on average to the ones waiting. 1.4 means 1, and 2 every now and then.
    pub fn find_points(&mut self, average: f64) -> f64 {
        let n = self.round_points(average);
        self.bp_found += n;
        n
    }

    /// The zone to beat for one more waiting point.
    pub fn bp_next_zone(&self) -> u32 {
        let want = bp_for(self.highest - 1) + 1.0;
        let mut z = (BP_ZONE * want.powf(1.0 / BP_POWER)).floor() as u32;
        while bp_for(z) < want {
            z += 1;
        }
        z
    }

    /// Start the journey again for Battle Points. Badges, shinies, held items and Battle Points stay.
    pub fn ascend(&mut self, data: &Data) -> bool {
        if !self.can_ascend() {
            return false;
        }
        // Points that monsters have brought back from a job are not lost
        for j in self.jobs.iter().filter(|j| j.points && !j.team.is_empty() && j.left <= 0.0) {
            self.bp_found += (bp_ahead(self.highest) * JOB_POINTS[j.length] * j.worth).round().max(1.0);
        }
        let gain = self.bp_waiting();
        let old = std::mem::take(self);
        *self = Game {
            bp: old.bp + gain,
            bp_earned: old.bp_earned + gain,
            items: old.items,
            ascensions: old.ascensions + 1,
            badges: old.badges,
            again: old.again,
            shinies: old.shinies,
            random: old.random,
            stats: old.stats,
            best_ever: old.best_ever.max(old.highest),
            stuck_at_best: old.stuck_at_best,
            tower: old.tower,
            medals: old.medals,
            hall: old.hall,
            eggs: old.eggs,
            quiz_wait: old.quiz_wait,
            weather: old.weather,
            weather_left: old.weather_left,
            gifts: old.gifts,
            gift_wait: old.gift_wait,
            x_attack: old.x_attack,
            patch: old.patch,
            treats: old.treats,
            ..Game::default()
        };
        self.skip_ahead(data);
        true
    }

    /// The Max Repel's start: the creatures of the first zones join at once, with a fair amount of gold to train them.
    fn skip_ahead(&mut self, data: &Data) {
        self.skipped = self.item(MAX_REPEL) as u32;
        if self.skipped == 0 {
            return;
        }
        for number in 1..=(self.skipped / PER).min(data.dex.len() as u32) {
            self.recruit(data, number, &mut vec![]);
        }
        self.gold = ((1..=self.skipped).map(|z| data.gold_level(z)).sum::<f64>() * START_GOLD).round();
        self.highest = self.skipped + 1;
        self.zone = self.highest;
        self.hp_note = Some((self.highest, data.gold_level(self.highest)));
    }

    /// The first zone that has to be beaten before ascending, whatever is waiting. Without this, starting far ahead and
    /// ascending again at once would give the points of the skipped zones over and over.
    pub fn ascend_after(&self) -> u32 {
        2 * self.skipped
    }

    pub fn can_ascend(&self) -> bool {
        self.bp_waiting() >= 1.0 && self.highest > self.ascend_after() && !self.busy()
    }

    /// The zone a journey would start in now.
    pub fn start_zone(&self) -> u32 {
        self.item(MAX_REPEL) as u32 + 1
    }

    /// The last level of an item. The Max Repel goes up to half your best zone.
    pub fn item_max(&self, i: usize) -> f64 {
        if i == MAX_REPEL {
            let half = (self.best_ever.max(self.highest) - 1) as f64 / 2.0;
            return (half / ITEM_ADDS[MAX_REPEL]).floor().min(ITEM_MAX[i]);
        }
        ITEM_MAX[i]
    }

    /// What an item adds in all.
    pub fn item(&self, i: usize) -> f64 {
        self.items.get(i).copied().unwrap_or(0.0) * ITEM_ADDS[i]
    }

    /// The whole team's damage from Battle Points in hand and the Life Orb.
    pub fn bp_mult(&self) -> f64 {
        1.0 + self.bp * BP_HELD + self.item(LIFE_ORB)
    }

    /// Levels of an item and their price in Battle Points. "Max" is at least 1 level, like for heroes, and a finished
    /// item gives 0.
    pub fn item_bulk(&self, i: usize, q: Qty) -> (f64, f64) {
        let level = self.items[i];
        let left = (self.item_max(i) - level).max(0.0);
        let price = |n: f64| match i {
            LIFE_ORB => n,
            // Level 1 costs 1, level 2 costs 2 and so on
            AMULET_COIN | SCOPE_LENS | MAX_REPEL => n * level + n * (n + 1.0) / 2.0,
            // 25, 100, 400
            EXP_SHARE => (0..n as u32).map(|k| 25.0 * 4f64.powf(level + k as f64)).sum(),
            _ => (0..n as u32).map(|k| (5.0 * 1.5f64.powf(level + k as f64)).ceil()).sum(),
        };
        let n = match q {
            Qty::N(n) => n as f64,
            Qty::Max if i == LIFE_ORB => self.bp.floor(),
            Qty::Max if left.is_finite() => (1..=left as u32).take_while(|&n| price(n as f64) <= self.bp).last().unwrap_or(1) as f64,
            Qty::Max => {
                let b = 2.0 * level + 1.0;
                let mut n = (((b * b + 8.0 * self.bp).sqrt() - b) / 2.0).floor().max(1.0);
                while n > 1.0 && price(n) > self.bp {
                    n = (n * (1.0 - 1e-12)).floor().min(n - 1.0); // rounding of very large numbers
                }
                n
            }
        };
        let n = n.max(1.0).min(left);
        (n, price(n))
    }

    pub fn buy_item(&mut self, i: usize, q: Qty) -> bool {
        let (n, price) = self.item_bulk(i, q);
        if n < 1.0 || price > self.bp {
            return false;
        }
        self.bp -= price;
        self.items[i] += n;
        true
    }

    /// Seconds to beat a Big creature.
    pub fn boss_time(&self) -> f64 {
        BOSS_TIME + self.item(FOCUS_BAND)
    }

    pub fn battle_time(&self, who: usize) -> f64 {
        battle_time(who) + self.item(FOCUS_BAND)
    }

    /// How long berries take to ripen, compared with no Power Herb. Counts when they are planted.
    pub fn berry_time(&self) -> f64 {
        1.0 - self.item(POWER_HERB)
    }

    /// How much damage a critical hit does, compared with a normal one.
    pub fn critical_mult(&self) -> f64 {
        CRITICAL + self.item(SCOPE_LENS)
    }

    /// HP of Big creatures and trainers' teams, compared with no Expert Belt.
    pub fn big_mult(&self) -> f64 {
        1.0 - self.item(EXPERT_BELT)
    }

    /// Full HP of a zone's creature.
    pub fn zone_hp(&self, data: &Data, zone: u32) -> f64 {
        let tired = if zone == self.highest { self.tired() } else { 0.0 };
        (data.hp_base(zone) * if is_boss(zone) { data.boss_hp(zone) * self.big_mult() * (1.0 - tired) } else { 1.0 }).ceil()
    }

    pub fn team_hp(&self, data: &Data, r: usize, who: usize) -> Vec<f64> {
        let mult = self.big_mult() * (1.0 - self.tired_trainers(data, r));
        data.team_hp(r, who).into_iter().map(|hp| (hp * mult).ceil()).collect()
    }

    /// All prices in gold, compared with no Lucky Egg.
    pub fn price_mult(&self) -> f64 {
        1.0 - self.item(LUCKY_EGG)
    }

    /// Price of an upgrade that hero `i` learns at `level`.
    pub fn upgrade_price(&self, i: usize, level: u32) -> f64 {
        (self.heroes[i].move_price(level) * self.price_mult()).ceil()
    }

    /// Wins needed to open the next zone.
    pub fn kills_needed(&self) -> u32 {
        // A new journey starts quickly: zone 1 takes one win, zone 2 two, up to ten
        (KILLS_NEEDED - self.item(QUICK_CLAW) as u32).min(self.zone.max(1) as u32)
    }

    fn kills_left(&self) -> f64 {
        self.kills_needed().saturating_sub(self.kills).max(1) as f64
    }

    /// How many times likelier shinies are.
    pub fn shiny_luck(&self) -> f64 {
        (1.0 + self.item(SHINY_CHARM)) * if self.has_key_item(3) { 2.0 } else { 1.0 }
    }

    // ----- shinies -----

    pub fn random(&mut self) -> u32 {
        next_random(&mut self.random)
    }

    /// Stir some outside luck in, so two games never see the same shinies.
    pub fn stir_random(&mut self, seed: u32) {
        self.random = (self.random ^ seed).max(1);
        self.random();
    }

    /// Whether at least one of `count` creatures is shiny, each with its own chance.
    fn roll_shiny(&mut self, count: f64) -> bool {
        let none = (1.0 - self.shiny_luck() / SHINY_ODDS as f64).powf(count);
        self.random() as f64 / (u32::MAX as f64 + 1.0) >= none
    }

    /// Gold for a shiny.
    pub fn shiny_treasure(&self, data: &Data) -> f64 {
        self.treasure(data, SHINY_TREASURE)
    }

    /// Gold for this many seconds in the best zone.
    pub fn treasure(&self, data: &Data, seconds: f64) -> f64 {
        let best = if is_boss(self.highest) { self.highest - 1 } else { self.highest };
        let (gold, time) = self.farm(data, best);
        (gold / time * seconds).floor()
    }

    pub fn is_shiny(&self, data: &Data, number: u32) -> bool {
        data.creature(number).is_some_and(|c| self.shinies.contains(&c.family))
    }

    /// How many times this family was found, in all ascensions.
    pub fn times_shiny(&self, family: u32) -> u32 {
        self.shinies.iter().filter(|&&f| f == family).count() as u32
    }

    /// How many different families are shiny.
    pub fn shiny_families(&self) -> usize {
        let mut all = self.shinies.clone();
        all.sort_unstable();
        all.dedup();
        all.len()
    }

    /// Whether the next Big one in this zone could be shiny: final evolutions, each family once per ascension.
    pub fn shiny_possible(&self, data: &Data, zone: u32) -> bool {
        data.can_be_shiny(zone) && !self.found.contains(&data.dex[data.dex_of(zone)].family)
    }

    /// The family of this creature turns shiny for good, or stronger if it was already. False if it was found
    /// since the last ascension.
    pub fn catch_shiny(&mut self, data: &Data, number: u32) -> bool {
        let family = data.dex[number as usize - 1].family;
        if self.found.contains(&family) {
            return false;
        }
        self.found.push(family);
        self.shinies.push(family);
        for h in self.heroes.iter_mut().filter(|h| data.creature(h.number).is_some_and(|c| c.family == family)) {
            h.shiny += 1;
        }
        true
    }

    // ----- roaming legendaries -----

    /// In a fight that has to end before anything else can start: against a trainer or a roaming legendary.
    pub fn busy(&self) -> bool {
        self.battle.is_some() || self.roaming
    }

    /// The roaming legendary that is waiting for you, if any.
    pub fn roamer_near(&self) -> Option<Roamer> {
        self.roamer.filter(|_| !self.roaming && self.roam_wait <= 0.0)
    }

    /// Seconds between one legendary and the next.
    fn roam_pause(&mut self) -> f64 {
        ROAM_WAIT * (1.0 + self.random() as f64 / (u32::MAX as f64 + 1.0)) * if self.has_key_item(1) { 0.5 } else { 1.0 }
    }

    /// While one waits for you, more come: up to ROAMERS in all, so somebody who looks in twice a day misses less.
    pub fn pass_time_behind(&mut self, dt: f64) {
        let mut left = dt;
        while self.roamer.is_some() && self.roamers_behind + 1 < ROAMERS && left > 0.0 {
            if self.roam_next <= 0.0 {
                self.roam_next = self.roam_pause();
            }
            let part = left.min(self.roam_next);
            self.roam_next -= part;
            left -= part;
            if self.roam_next <= 1e-9 {
                self.roam_next = 0.0;
                self.roamers_behind += 1;
            }
        }
    }

    /// Whether the clock for the next one is running.
    pub fn roam_clock_runs(&self) -> bool {
        self.highest > ROAM_ZONE && !self.roaming && self.roam_wait > 0.0
    }

    /// Returns true when one has just come near.
    pub fn pass_roam_time(&mut self, data: &Data, dt: f64) -> bool {
        if !self.roam_clock_runs() {
            return false;
        }
        self.roam_wait -= dt;
        if self.roam_wait > 1e-9 {
            return false;
        }
        self.roam_wait = 0.0;
        if self.roamer.is_none() {
            // Any legendary of the regions you have been to
            let last = data.region_ends[data.region_of(self.highest)];
            let all: Vec<u32> = (1..=last).filter(|&n| data.dex[n as usize - 1].legendary).collect();
            let number = all[self.random() as usize % all.len()];
            self.roamer = Some(Roamer { number, left: 1.0, max: 0.0 });
        }
        true
    }

    /// Your damage without a party and good or bad types, critical hits included.
    pub fn plain_dps(&self, data: &Data) -> f64 {
        let mut plain = self.clone();
        plain.party.clear();
        (plain.x_attack, plain.weather, plain.weather_left, plain.treats) = (0.0, NO_WEATHER, 0.0, Default::default());
        plain.show_party();
        plain.average(data, &[1.0; TYPES], &plain.boosts(data))
    }

    pub fn roam_time(&self) -> f64 {
        ROAM_TIME + self.item(FOCUS_BAND)
    }

    /// Fight the legendary that is near.
    pub fn fight_roamer(&mut self, data: &Data, ev: &mut Vec<Event>) -> bool {
        let Some(mut r) = self.roamer_near().filter(|_| !self.busy()) else { return false };
        if r.max <= 0.0 {
            r.max = (self.plain_dps(data) * ROAM_HP * self.big_mult()).ceil();
        }
        self.roamer = Some(r);
        self.roaming = true;
        self.monster = Some(Monster {
            hp: (r.max * r.left).ceil(),
            max: r.max,
            gold: 0.0, // see `beat_roamer`
            boss: true,
            sp: r.number as usize - 1,
            timer: self.roam_time(),
            dead: 0.0,
            appear: APPEAR,
            intro: BATTLE_INTRO,
            shiny: false,
        });
        ev.push(Event::RoamerFight(r.number));
        ev.push(Event::Spawned);
        true
    }

    fn beat_roamer(&mut self, data: &Data, ev: &mut Vec<Event>) {
        let number = self.roamer.take().unwrap().number;
        let gold = self.treasure(data, ROAM_TREASURE).max(1.0);
        self.gold += gold;
        self.stats.gold_earned += gold;
        self.stats.kills += 1.0;
        let points = self.find_points(bp_ahead(self.highest) * ROAM_POINTS);
        self.stats.roamers += 1;
        self.roam_wait = if self.roamers_behind > 0 {
            self.roamers_behind -= 1;
            ROAM_SOON
        } else if self.roam_next > 0.0 {
            std::mem::take(&mut self.roam_next)
        } else {
            self.roam_pause()
        };
        ev.push(Event::Killed { gold, boss: true, count: 1.0, lucky: false });
        ev.push(Event::RoamerBeaten { number, points });
    }

    /// Out of time, or you left: it gets away with the HP it has left.
    fn roamer_flees(&mut self, data: &Data, ev: &mut Vec<Event>) {
        if let (Some(r), Some(m)) = (self.roamer.as_mut(), &self.monster) {
            r.left = (m.hp / m.max).clamp(1e-9, 1.0);
            ev.push(Event::RoamerFled { number: r.number, left: r.left });
            self.roam_wait = ROAM_BACK;
        }
        self.roaming = false;
        self.spawn(data, ev);
    }

    // ----- the party -----

    /// Put a hero in the party or take it out. Not the Trainer, not during a battle, and at most PARTY.
    pub fn toggle_party(&mut self, i: usize) -> bool {
        if i == 0 || i >= self.heroes.len() || self.busy() || self.heroes[i].away {
            return false;
        }
        match self.party.iter().position(|&p| p == i) {
            Some(k) => {
                self.party.remove(k);
            }
            None if self.party.len() < PARTY => self.party.push(i),
            None => return false,
        }
        self.show_party();
        true
    }

    pub fn show_party(&mut self) {
        let party = self.party_boost();
        let first = self.party.first().copied().filter(|_| self.has_key_item(7));
        for (i, h) in self.heroes.iter_mut().enumerate() {
            h.in_party = self.party.contains(&i);
            h.mega = self.megas.contains(&i);
            h.party_boost = if h.in_party { party * if first == Some(i) { DYNAMAX } else { 1.0 } } else { 1.0 };
            h.away = self.jobs.iter().any(|j| j.left > 0.0 && j.team.contains(&i));
        }
    }

    /// Go and look for a shiny of this creature's family: fight its Big final evolution again and again. Auto stops.
    pub fn hunt(&mut self, data: &Data, number: u32, ev: &mut Vec<Event>) {
        self.auto_advance = false;
        self.go_zone(data, data.hunt_zone(number), ev);
    }

    // ----- badges -----

    pub fn has_badge(&self, r: usize, who: usize) -> bool {
        self.badges[r] >> who & 1 == 1
    }

    /// How many times this badge was won. Only gyms can be won more than once.
    pub fn times_won(&self, r: usize, who: usize) -> u32 {
        if !self.has_badge(r, who) { 0 } else { 1 + self.again[r].get(who).copied().unwrap_or(0) as u32 }
    }

    /// Whether this gym was won since the last ascension.
    pub fn gym_done(&self, r: usize, who: usize) -> bool {
        self.gyms_done[r] >> who & 1 == 1
    }

    /// What all badges together do: everyone's multiplier and each type's.
    pub fn badge_boosts(&self, data: &Data) -> Boosts {
        let mut b = Boosts { all: 1.0, by_type: [1.0; TYPES], weather: NO_WEATHER, big: false, late: false, treats: self.treat_bits() };
        for (r, region) in data.regions.iter().enumerate().filter(|(r, _)| self.badges[*r] != 0) {
            for (w, t) in region.trainers.iter().enumerate().filter(|(w, _)| self.has_badge(r, *w)) {
                if w == CHAMPION {
                    b.all *= TROPHY_ALL;
                } else {
                    b.all *= BADGE_ALL;
                    if t.kind >= 0 {
                        b.by_type[t.kind as usize] *= 1.0 + (BADGE_TYPE - 1.0) * self.times_won(r, w) as f64;
                    }
                }
            }
        }
        b
    }

    /// True when the region's last Big creature is beaten and only its league is left. Holds the region.
    pub fn at_league(&self, data: &Data) -> Option<usize> {
        data.league_after(self.highest).filter(|&r| self.kills >= 1 && !self.has_badge(r, CHAMPION))
    }

    /// Whether this trainer can be challenged now. The league always starts with its first member.
    pub fn can_challenge(&self, data: &Data, r: usize, who: usize) -> bool {
        if self.busy() || r >= REGIONS {
            return false;
        }
        if who < GYMS {
            !self.gym_done(r, who) && self.highest >= data.gym_zone(r, who)
        } else {
            who == GYMS && self.at_league(data) == Some(r) && self.badges[r] & 0xff == 0xff
        }
    }

    pub fn challenge(&mut self, data: &Data, r: usize, who: usize, ev: &mut Vec<Event>) -> bool {
        if !self.can_challenge(data, r, who) {
            return false;
        }
        self.start_battle(data, r, who, ev);
        true
    }

    pub fn start_battle(&mut self, data: &Data, r: usize, who: usize, ev: &mut Vec<Event>) {
        self.battle = Some(Battle { region: r, who, mon: 0 });
        ev.push(Event::BattleStarted { region: r, who });
        self.spawn_opponent(data, self.battle_time(who), BATTLE_INTRO, ev);
    }

    /// Give up a battle and go back to the zone.
    pub fn leave_battle(&mut self, data: &Data, ev: &mut Vec<Event>) {
        if self.roaming {
            return self.roamer_flees(data, ev);
        }
        if let Some(b) = self.battle.take() {
            ev.push(Event::BattleLost { region: b.region, who: b.who });
            self.spawn(data, ev);
        }
    }

    fn spawn_opponent(&mut self, data: &Data, timer: f64, intro: f64, ev: &mut Vec<Event>) {
        let b = self.battle.unwrap();
        let (number, hp) = self.opponents(data, b.region, b.who)[b.mon];
        let gold_zone = if b.region == TOWER { self.highest } else { data.region_ends[b.region] * PER };
        self.monster = Some(Monster {
            hp,
            max: hp,
            gold: if b.region == TOWER { data.gold_for(gold_zone, self.zone_hp(data, gold_zone)) } else { data.gold_for(gold_zone, hp) },
            boss: true,
            sp: number as usize - 1,
            timer,
            dead: 0.0,
            appear: APPEAR,
            intro,
            shiny: false,
        });
        ev.push(Event::Spawned);
    }

    /// One of the trainer's creatures is beaten: the next one, or the win.
    fn next_opponent(&mut self, data: &Data, ev: &mut Vec<Event>) {
        let Battle { region: r, who, mon } = self.battle.unwrap();
        if mon + 1 < self.opponents(data, r, who).len() {
            self.battle.as_mut().unwrap().mon += 1;
            let timer = self.monster.as_ref().map_or(0.0, |m| m.timer);
            return self.spawn_opponent(data, timer, 0.0, ev);
        }
        if r == TOWER {
            self.win_tower(data, ev);
            self.battle = None;
            return self.spawn(data, ev);
        }
        let first = !self.has_badge(r, who);
        self.badges[r] |= 1 << who;
        if who < GYMS {
            self.gyms_done[r] |= 1 << who;
            self.again[r][who] = self.again[r][who].saturating_add(!first as u16);
        }
        ev.push(Event::BattleWon { region: r, who, first });
        if (GYMS..CHAMPION).contains(&who) {
            return self.start_battle(data, r, who + 1, ev);
        }
        self.battle = None;
        if who == CHAMPION {
            if first {
                self.enter_hall(r);
            }
            self.show_party(); // key items can make it stronger
            self.open_next_zone(data, ev);
            if self.auto_advance {
                self.zone = self.highest;
            }
        }
        self.spawn(data, ev);
    }

    // ----- damage -----

    /// The whole team's multiplier from the Trainer's levels.
    pub fn trainer_mult(&self) -> f64 {
        1.0 + TRAINER_TEAM * self.heroes.iter().find(|h| h.number == TRAINER).map_or(0, |h| h.level) as f64
    }

    pub fn boosts(&self, data: &Data) -> Boosts {
        let mut b = self.badge_boosts(data);
        b.all *= self.trainer_mult() * TRAINER_BOOST.powi(self.trainer_boosts as i32) * self.bp_mult();
        b.all *= SHINY_TEAM.powi(self.shiny_families() as i32);
        b.all *= TEAM_MOVE.powi(self.on_team().map(|h| h.team_moves).sum());
        b.all *= TEAM_ABILITY.powi(self.on_team().filter(|h| h.ability == Some(AbilityKind::Team)).count() as i32);
        b.all *= self.dex_mult(data) * if self.x_attack > 0.0 { X_ATTACK } else { 1.0 };
        b.weather = self.weather_now();
        if let Some(t) = self.partner_type(data) {
            b.by_type[t] *= PARTNER_BOOST;
        }
        b.big = self.monster.as_ref().is_some_and(|m| m.boss);
        b.late = self.monster.as_ref().is_some_and(|m| m.boss && !m.shiny && m.timer <= LATE + 1e-9);
        b.all *= self.battle.map_or(1.0, |x| self.battle_boost(x.region));
        if b.weather < WEATHERS {
            WEATHER_TYPES[b.weather].iter().for_each(|&t| b.by_type[t] *= self.weather_boost());
        }
        b
    }

    pub fn gold_mult(&self) -> f64 {
        GOLD_MOVE.powi(self.on_team().map(|h| h.gold_moves).sum())
            * (1.0 + MEDAL_GOLD * self.medal_count() as f64)
            * GOLD_ABILITY.powi(self.on_team().filter(|h| h.ability == Some(AbilityKind::Gold)).count() as i32)
            * (1.0 + self.item(AMULET_COIN))
            * self.nature_gold()
            * if self.treats[SWEET + 1] > 0.0 { PINAP_GOLD } else { 1.0 }
    }

    /// Heroes with at least one level. Others do nothing yet, not even with moves they know from the start.
    fn on_team(&self) -> impl Iterator<Item = &Hero> {
        self.heroes.iter().filter(|h| h.level > 0 && !h.away)
    }

    /// Damage per second of hero `i` with every boost, before effectiveness.
    pub fn hero_dps(&self, data: &Data, i: usize) -> f64 {
        let h = &self.heroes[i];
        let b = self.boosts(data);
        h.raw() * h.boost_factor(data, &b) * b.all
    }

    /// Damage hero `i` would gain from one more level, before effectiveness.
    pub fn next_level_gain(&self, data: &Data, i: usize) -> f64 {
        let h = &self.heroes[i];
        let mut up = h.clone();
        up.level += 1;
        let b = self.boosts(data);
        (up.raw() - h.raw()) * h.boost_factor(data, &b) * b.all
    }

    /// Total damage per second against the current monster: the flat base plus every hero.
    pub fn dps(&self, data: &Data) -> f64 {
        self.dps_against(data, self.current(data))
    }

    /// The creature on screen, by position in the Pokédex.
    fn current(&self, data: &Data) -> usize {
        self.monster.as_ref().map_or_else(|| data.dex_of(self.zone), |m| m.sp)
    }

    /// Damage per second against creature `sp`.
    /// Rounded to a whole number, so the DPS label, the damage number and the HP drop always agree.
    pub fn dps_against(&self, data: &Data, sp: usize) -> f64 {
        self.exact_dps_against(data, sp).round()
    }

    /// The same before rounding, to compare small improvements.
    pub fn exact_dps_against(&self, data: &Data, sp: usize) -> f64 {
        self.dps_with(data, sp, &self.boosts(data))
    }

    pub fn dps_with(&self, data: &Data, sp: usize, b: &Boosts) -> f64 {
        self.sum_dps(data, &std::array::from_fn(|t| data.effectiveness(t, sp)), b)
    }

    /// Damage per second if every type hit everything normally.
    pub fn neutral_dps(&self, data: &Data, b: &Boosts) -> f64 {
        self.sum_dps(data, &[1.0; TYPES], b)
    }

    /// Damage per second in the long run, critical hits included.
    pub fn average_dps(&self, data: &Data, sp: usize, b: &Boosts) -> f64 {
        self.average(data, &std::array::from_fn(|t| data.effectiveness(t, sp)), b)
    }

    /// Creatures the team is weak against pay more, and easy ones less, in proportion to the time they take.
    /// That makes gold per hour the same whatever the types are. What only works against Big ones does not count as
    /// normal, so they never pay better than the zone before them.
    pub fn matchup_gold(&self, data: &Data, sp: usize, b: &Boosts) -> f64 {
        self.average(data, &[1.0; TYPES], &Boosts { big: false, ..*b }) / self.average_dps(data, sp, b)
    }

    fn average(&self, data: &Data, eff: &[f64; TYPES], b: &Boosts) -> f64 {
        self.sum_dps(data, eff, b).round() + self.average_extra(data, eff, b)
    }

    /// `average_dps` before rounding, to compare small improvements.
    pub fn exact_average_dps(&self, data: &Data, sp: usize, b: &Boosts) -> f64 {
        let eff = std::array::from_fn(|t| data.effectiveness(t, sp));
        self.sum_dps(data, &eff, b) + self.average_extra(data, &eff, b)
    }

    fn average_extra(&self, data: &Data, eff: &[f64; TYPES], b: &Boosts) -> f64 {
        self.on_team().map(|h| h.damage_with(data, eff, b) * h.critical_chance(data)).sum::<f64>() * (self.critical_mult() - 1.0) * b.all
    }

    fn sum_dps(&self, data: &Data, eff: &[f64; TYPES], b: &Boosts) -> f64 {
        BASE_DPS + self.heroes.iter().map(|h| h.damage_with(data, eff, b)).sum::<f64>() * b.all
    }

    /// Every creature on the team may land a critical hit, which lasts until the next roll.
    fn roll_criticals(&mut self, data: &Data, ev: &mut Vec<Event>) {
        self.critical.clear();
        let mut luck = self.random;
        for (i, h) in self.heroes.iter().enumerate().filter(|(_, h)| h.level > 0 && h.number != TRAINER && !h.away) {
            if next_random(&mut luck) >> (32 - CRITICAL_ODDS.trailing_zeros()) < h.critical_points(data) {
                self.critical.push(i);
            }
        }
        self.random = luck;
        let sp = self.current(data);
        let (sum, who) = self.critical_dps(data, sp);
        if who > 0 {
            ev.push(Event::Critical { who, share: sum / self.exact_dps_against(data, sp) });
        }
    }

    /// Damage per second added by the critical hits of this second, and who adds the most (or 0).
    fn critical_dps(&self, data: &Data, sp: usize) -> (f64, u32) {
        if self.critical.is_empty() {
            return (0.0, 0);
        }
        let b = self.boosts(data);
        let eff = std::array::from_fn(|t| data.effectiveness(t, sp));
        let (mut sum, mut most, mut who) = (0.0, 0.0, 0);
        for h in self.critical.iter().filter_map(|&i| self.heroes.get(i)) {
            let extra = h.damage_with(data, &eff, &b);
            sum += extra;
            if extra > most {
                (most, who) = (extra, h.number);
            }
        }
        (sum * (self.critical_mult() - 1.0) * b.all, who)
    }

    /// Damage per second right now against the creature on screen, critical hits included.
    fn power(&self, data: &Data) -> f64 {
        let sp = self.current(data);
        self.dps_against(data, sp) + self.critical_dps(data, sp).0
    }

    // ----- fighting -----

    /// Put the zone's creature on screen.
    pub fn spawn(&mut self, data: &Data, ev: &mut Vec<Event>) {
        self.hp_note = Some((self.highest, data.gold_level(self.highest)));
        self.turn_weather();
        let z = self.zone;
        let boss = is_boss(z);
        let hp = self.zone_hp(data, z);
        let (shiny, carry) = match self.next.take().filter(|n| n.zone == z) {
            Some(n) => (n.shiny, n.carry),
            None => (self.shiny_possible(data, z) && self.roll_shiny(1.0), 0.0),
        };
        let intro = if shiny { SHINY_INTRO } else { 0.0 };
        if self.first_big() {
            self.decide_points();
        }
        self.monster = Some(Monster {
            hp: hp - carry,
            max: hp,
            gold: data.gold_for(z, hp),
            boss,
            sp: data.dex_of(z),
            timer: if boss { self.boss_time() } else { 0.0 },
            dead: 0.0,
            appear: APPEAR,
            intro,
            shiny,
        });
        ev.push(Event::Spawned);
        if shiny {
            ev.push(Event::ShinyAppeared(data.dex_of(z) as u32 + 1));
        }
    }

    /// The monster has no HP left. Damage beyond that is overkill.
    fn beat(&mut self, data: &Data, ev: &mut Vec<Event>) {
        let m = self.monster.as_mut().unwrap();
        let left = -m.hp.min(0.0);
        m.hp = 0.0;
        m.dead = DEATH_TIME;
        let (gold, boss, sp, shiny, max) = (m.gold, m.boss, m.sp, m.shiny, m.max);
        if self.roaming {
            return self.beat_roamer(data, ev);
        }
        let number = sp as u32 + 1;
        let each = (gold * self.gold_mult() * self.matchup_gold(data, sp, &self.boosts(data))).round().max(1.0);
        let mut count = 1.0;
        if self.battle.is_none() {
            // Overkill: damage that is left goes on to the next ones, until it runs out or the zone is cleared.
            let most = match (self.zone == self.highest, boss) {
                (true, false) => self.kills_left(),
                (true, true) if self.kills == 0 => 1.0, // a Big creature never beaten before
                _ => f64::INFINITY,
            };
            let more = (left / max).floor().max(0.0);
            count = (1.0 + more).min(most);
            if count < most {
                // A shiny always gets its own entrance: it comes next, untouched.
                // Every one of them had its own chance, however many there were.
                let shiny = !shiny && self.shiny_possible(data, self.zone) && self.roll_shiny(count);
                self.next = Some(Next { zone: self.zone, shiny, carry: if shiny { 0.0 } else { (left - more * max).max(0.0) } });
            }
        }
        self.look_for_virus(1.0, ev);
        let lucky = self.item(LUCK_INCENSE) > 0.0 && (self.random() as f64) < self.item(LUCK_INCENSE) * u32::MAX as f64;
        let mut gold = each * count * if lucky { LUCKY_GOLD } else { 1.0 };
        if shiny {
            gold += self.shiny_treasure(data);
        }
        self.gold += gold;
        self.stats.gold_earned += gold;
        self.stats.kills += count;
        ev.push(Event::Killed { gold, boss, count, lucky });
        if shiny {
            let first = self.catch_shiny(data, number);
            ev.push(Event::ShinyBeaten { number, first });
        }
        if self.battle.is_some() || self.zone != self.highest {
            return;
        }
        if !boss {
            self.kills += count as u32;
            if self.kills >= self.kills_needed() {
                self.open_next_zone(data, ev);
            }
        } else if let Some(r) = data.league_after(self.zone).filter(|&r| !self.has_badge(r, CHAMPION)) {
            // The end of a region: the creature joins, but the way on is through the league.
            if self.kills == 0 {
                self.kills = 1;
                self.stats.bosses += 1;
                self.look_for_points(ev);
                self.recruit(data, number, ev);
                ev.push(Event::LeagueReached(r));
            }
        } else {
            self.stats.bosses += 1;
            self.look_for_points(ev);
            self.open_next_zone(data, ev);
            self.recruit(data, number, ev);
        }
    }

    fn open_next_zone(&mut self, data: &Data, ev: &mut Vec<Event>) {
        self.highest += 1;
        if self.highest > self.best_ever {
            self.best_ever = self.highest;
            self.stuck_at_best = 0.0;
        }
        self.kills = 0;
        self.stuck = 0.0;
        ev.push(Event::ZoneOpened(self.highest));
        let r = data.region_of(self.highest);
        if r > data.region_of(self.highest - 1) {
            ev.push(Event::RegionOpened(r));
        }
        for who in (0..GYMS).filter(|&w| data.gym_zone(r, w) == self.highest && !self.gym_done(r, w)) {
            ev.push(Event::GymOpened { region: r, who });
        }
    }

    /// Advance time by `dt` seconds. The result does not depend on how the time is cut up.
    pub fn step(&mut self, data: &Data, dt: f64, ev: &mut Vec<Event>) {
        let mut left = dt;
        loop {
            let t = self.next_moment(data).min(left);
            self.advance(data, t, ev);
            left -= t;
            if left <= 0.0 {
                return;
            }
        }
    }

    /// Let at most `next_moment` seconds pass.
    fn advance(&mut self, data: &Data, dt: f64, ev: &mut Vec<Event>) {
        if self.monster.is_none() {
            self.spawn(data, ev);
        }
        let damage = if dt > 0.0 { self.power(data) * dt } else { 0.0 };
        self.stats.seconds += dt;
        self.pass_time(data, dt, ev);
        self.critical_clock -= dt;
        if self.critical_clock <= 1e-9 {
            self.critical_clock = CRITICAL_TIME;
            self.roll_criticals(data, ev);
            self.look_for_medals(ev);
        }
        let m = self.monster.as_mut().unwrap();
        if m.intro > 0.0 {
            m.intro = (m.intro - dt).max(0.0);
            return;
        }
        if m.dead > 0.0 {
            // No damage is lost while the next creature is on its way.
            if let Some(n) = self.next.as_mut().filter(|n| !n.shiny) {
                n.carry += damage;
            }
            m.dead -= dt;
            if m.dead <= 1e-9 {
                m.dead = 0.0;
                if self.battle.is_some() {
                    return self.next_opponent(data, ev);
                }
                if self.roaming {
                    self.roaming = false;
                    return self.spawn(data, ev);
                }
                if self.auto_advance && self.zone < self.highest {
                    self.zone += 1;
                }
                self.spawn(data, ev);
            }
            return;
        }
        if m.boss && !m.shiny {
            m.timer -= dt; // a shiny never runs away
        }
        m.appear = (m.appear - dt).max(0.0);
        m.hp -= damage;
        // The small margins are for rounding errors.
        if m.hp <= m.max * 1e-9 && m.appear <= 1e-9 {
            return self.beat(data, ev);
        }
        if m.boss && m.timer <= 1e-9 {
            if self.busy() {
                return self.leave_battle(data, ev);
            }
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

    /// Seconds until the next thing happens (a win, a spawn, a timer running out, critical hits).
    /// Until then all damage is a straight line, so stepping by this much plays the game exactly and very fast.
    pub fn next_moment(&self, data: &Data) -> f64 {
        let Some(m) = &self.monster else { return 0.0 };
        let mut t = self.critical_clock.min(self.next_clock());
        if m.intro > 0.0 {
            t = t.min(m.intro);
        } else if m.dead > 0.0 {
            t = t.min(m.dead);
        } else {
            t = t.min(m.appear.max(m.hp / self.power(data)));
            if m.boss && !m.shiny {
                // Some abilities wake up when time is nearly up
                t = t.min(if m.timer > LATE + 1e-9 { m.timer - LATE } else { m.timer });
            }
        }
        t.max(0.0)
    }

    pub fn go_zone(&mut self, data: &Data, z: u32, ev: &mut Vec<Event>) {
        let z = z.clamp(1, self.highest);
        if z != self.zone && !self.busy() {
            self.zone = z;
            self.spawn(data, ev);
        }
    }

    /// Gold and seconds per kill when farming in `zone` with your current damage (a Big creature's timer is up to
    /// the caller).
    pub fn farm(&self, data: &Data, zone: u32) -> (f64, f64) {
        self.farm_with(data, zone, &self.boosts(data))
    }

    pub fn farm_with(&self, data: &Data, zone: u32, b: &Boosts) -> (f64, f64) {
        let b = &Boosts { big: is_boss(zone), late: false, ..*b };
        let hp = self.zone_hp(data, zone);
        let sp = data.dex_of(zone);
        let gold = (data.gold_for(zone, hp) * self.gold_mult() * self.matchup_gold(data, sp, b)).round().max(1.0);
        let gold = gold * (1.0 + self.item(LUCK_INCENSE) * (LUCKY_GOLD - 1.0));
        // No damage is ever wasted, so this is exact in the long run.
        (gold, hp / self.average_dps(data, sp, b))
    }

    /// Make up for time the game was closed or asleep: it goes on just as if it had been open. It is played out
    /// until the team gets stuck, and for at least `PLAYED_OUT` seconds. The rest is that zone over and over.
    pub fn come_back(&mut self, data: &Data, seconds: f64) -> Away {
        let mut left = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
        let must = left - PLAYED_OUT;
        let (gold, highest) = (self.stats.gold_earned, self.highest);
        let mut away = Away::default();
        let mut ev = vec![];
        while left > 0.0 && (left > must || !self.is_settled(data)) {
            let dt = self.next_moment(data).min(left);
            self.step(data, dt, &mut ev);
            left -= dt;
            away.note(&ev);
            ev.clear();
        }
        self.farm_for(data, left, &mut away);
        away.gold = self.stats.gold_earned - gold;
        away.zones = self.highest - highest;
        away
    }

    /// Nothing will change any more until the player does something.
    fn is_settled(&self, data: &Data) -> bool {
        let moving_on = self.auto_advance && !(self.zone == self.highest && self.at_league(data).is_some());
        !self.busy() && !moving_on
    }

    /// Farm the zone the game is in for a long time, in one go.
    fn farm_for(&mut self, data: &Data, seconds: f64, away: &mut Away) {
        let mut left = seconds;
        while left > 0.0 {
            // As long as the weather and everything else stay the same
            let part = left.min(if self.has_weather() { self.weather_left.max(1.0) } else { left }).min(self.next_clock().max(1.0));
            self.farm_part(data, part, away);
            left -= part;
        }
        self.gold = self.gold.round();
        self.stats.kills = self.stats.kills.round();
    }

    fn farm_part(&mut self, data: &Data, seconds: f64, away: &mut Away) {
        let boss = is_boss(self.zone);
        let (gold, time) = self.farm(data, self.zone);
        let beatable = !boss || time <= self.boss_time(); // critical hits usually help out
        let kills = if beatable { seconds / time } else { 0.0 };
        let met = if beatable { kills } else { seconds / self.boss_time() };
        self.earn(data, kills * gold, seconds);
        self.stats.kills += kills;
        let mut ev = vec![];
        self.look_for_virus(kills.min(seconds / (APPEAR + DEATH_TIME)), &mut ev);
        away.note(&ev);
        let number = data.dex_of(self.zone) as u32 + 1;
        if self.shiny_possible(data, self.zone) && self.roll_shiny(met) {
            let treasure = self.shiny_treasure(data);
            self.earn(data, treasure, 0.0);
            self.catch_shiny(data, number);
            away.shinies.push(number);
        }
    }

    /// Clear the best zone (a normal one) in one go with the current damage, for the bot. Returns the seconds it takes.
    pub fn sweep_zone(&mut self, data: &Data, b: &Boosts, ev: &mut Vec<Event>) -> f64 {
        let (gold, kill_time) = self.farm_with(data, self.highest, b);
        let kills = self.kills_left();
        let time = (kills * kill_time).max(APPEAR + DEATH_TIME);
        self.earn(data, gold * kills, time);
        self.open_next_zone(data, ev);
        self.zone = self.highest;
        self.monster = None;
        time
    }

    /// Let time pass while farming, for the bot.
    pub fn earn(&mut self, data: &Data, gold: f64, seconds: f64) {
        self.gold += gold;
        self.stats.gold_earned += gold;
        self.stats.seconds += seconds;
        self.pass_time(data, seconds, &mut vec![]);
        self.look_for_medals(&mut vec![]);
        self.turn_weather();
    }

    // ----- saving -----

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(data: &Data, s: &str) -> Option<Game> {
        let mut v: serde_json::Value = serde_json::from_str(s).ok()?;
        whole_floats_to_ints(&mut v);
        if v.get("version")?.as_u64()? < 4 {
            return Game::from_old_save(data, &v);
        }
        let mut g: Game = serde_json::from_value(v).ok()?;
        if !g.found_right {
            // The first version of "once per ascension" counted every shiny ever found as found in this one, so
            // nothing could be hunted again. Give everyone a fresh start, once.
            g.found.clear();
            g.found_right = true;
        }
        g.heroes.retain(|h| h.number as usize <= data.dex.len() && h.joined_as as usize <= data.dex.len());
        if !g.heroes.iter().any(|h| h.number == TRAINER) {
            g.heroes.insert(0, Hero::new(data, TRAINER));
        }
        g.random = g.random.max(1);
        g.items.resize(ITEMS, 0.0);
        if !g.herb_refunded {
            // The Power Herb was for skills, which are gone: its points come back
            let level = std::mem::take(&mut g.items[POWER_HERB]);
            g.bp += g.item_bulk(POWER_HERB, Qty::N(level as u32)).1 * (level >= 1.0) as u32 as f64;
            g.herb_refunded = true;
        }
        if g.plate.take().is_some() {
            // The item for one type is gone: its points come back
            let level = std::mem::take(&mut g.items[MAX_REPEL]);
            g.bp += level * (level + 1.0) / 2.0;
        }
        if !g.gyms_again {
            // On the first journey every badge is from this one. Later nobody can tell, so all gyms are open again.
            if g.ascensions == 0 {
                g.gyms_done = g.badges.map(|b| b & 0xff);
            }
            g.gyms_again = true;
        }
        let n = g.heroes.len();
        g.party.retain(|&i| i > 0 && i < n);
        g.party.truncate(PARTY);
        g.jobs.retain(|j| j.wants < TYPES && j.length < JOB_HOURS.len() && j.team.iter().all(|&i| i > 0 && i < n));
        g.jobs.truncate(g.job_slots());
        let one = g.mega.take();
        g.megas.extend(one);
        g.megas.retain(|&i| i > 0 && i < n);
        g.partner = g.partner.filter(|p| g.pikachu_came && STARTERS.iter().flatten().chain([&PIKACHU]).any(|s| s == p));
        g.pikachu_came = true;
        g.medals.resize(MEDALS.len(), 0);
        g.weather = g.weather.min(WEATHERS - 1);
        g.gifts = g.gifts.min(GIFTS);
        for p in &mut g.patch {
            p.berry = p.berry.filter(|&b| b < BERRIES.len());
        }
        if g.monster.is_some() && g.first_big() {
            g.decide_points(); // saves from before it was shown
        }
        // Saves from before natures: everyone gets one now
        for i in 0..g.heroes.len() {
            if g.heroes[i].number != TRAINER && g.heroes[i].nature as usize >= NATURES.len() {
                g.heroes[i].nature = g.roll_nature();
            }
        }
        // Saves from before the Pokédex: as far as the badges and shinies prove you have been
        let champions = (0..REGIONS).filter(|&r| g.badges[r] >> CHAMPION & 1 == 1).map(|r| data.region_ends[r] * PER + 1).max().unwrap_or(1);
        g.best_ever = g.best_ever.max(g.highest).max(champions);
        g.show_party();
        g.check_balls();
        for h in &mut g.heroes {
            h.eggs = data.creature(h.number).map_or(0, |c| g.eggs.iter().filter(|&&f| f == c.family).count() as u32);
            h.shiny = data.creature(h.number).map_or(0, |c| g.shinies.iter().filter(|&&f| f == c.family).count() as u32);
            h.known.retain(|&m| (m as usize) < data.moves.len());
            h.refresh(data);
        }
        g.highest = g.highest.max(1);
        g.zone = g.zone.clamp(1, g.highest);
        let (zone, was) = g.hp_note.unwrap_or((g.highest, first_balance_hp(g.highest)));
        let now = data.gold_level(zone.max(1));
        if (now / was - 1.0).abs() > 1e-6 {
            g.gold = (g.gold * now / was).round();
            if g.battle.is_none() {
                g.monster = None; // it still had the old HP
                g.roaming = false;
            }
            if let Some(r) = &mut g.roamer {
                r.max = 0.0; // decided again at the next fight
            }
        }
        g.hp_note = Some((g.highest, data.gold_level(g.highest)));
        let fits = |b: &Battle| (b.region == TOWER && b.who == 0 && b.mon < 3) || (b.region < REGIONS && b.who < TRAINERS && b.mon < data.regions[b.region].trainers[b.who].team.len());
        if g.battle.as_ref().is_some_and(|b| !fits(b)) || g.monster.as_ref().is_some_and(|m| m.sp >= data.dex.len()) {
            g.battle = None;
            g.monster = None;
        }
        g.roamer = g.roamer.filter(|r| (1..=data.dex.len() as u32).contains(&r.number));
        g.roaming &= g.battle.is_none() && g.monster.as_ref().is_some_and(|m| m.dead > 0.0 || g.roamer.is_some_and(|r| r.number as usize == m.sp + 1));
        if g.roamer.is_none() && !g.roaming && g.roam_wait <= 0.0 {
            g.roam_wait = ROAM_FIRST;
        }
        Some(g)
    }

    /// Before version 4 there were no moves, badges or leagues, and prices and health were very different.
    /// The zone and every creature already beaten are kept. Levels are given back as a fair amount of gold for
    /// that zone at the new prices.
    fn from_old_save(data: &Data, v: &serde_json::Value) -> Option<Game> {
        let mut g = Game::default();
        g.highest = (v.get("highest")?.as_u64()? as u32).max(1);
        g.auto_advance = v.get("auto_advance").and_then(|a| a.as_bool()).unwrap_or(true);
        if let Some(s) = v.get("stats").and_then(|s| serde_json::from_value(s.clone()).ok()) {
            g.stats = s;
        }
        let gate = data.region_ends[0] * PER;
        let mut beaten = (g.highest - 1) / PER;
        if g.highest > gate {
            (g.highest, g.kills, beaten) = (gate, 1, data.region_ends[0]);
        }
        g.zone = (v.get("zone").and_then(|z| z.as_u64()).unwrap_or(1) as u32).clamp(1, g.highest);
        g.best_ever = g.highest;
        for number in 1..=beaten {
            g.recruit(data, number, &mut vec![]);
        }
        // About what beating each zone once pays, times what a player earns by farming on the way.
        g.gold = (1..g.highest).map(|z| data.hp_base(z)).sum::<f64>().round() * OLD_SAVE_GOLD;
        g.refunded = g.highest > 1;
        Some(g)
    }
}

const OLD_SAVE_GOLD: f64 = 2.0;
/// Gold to start with after a Max Repel, as a share of what all prices in the skipped zones are based on.
const START_GOLD: f64 = 2.0;

/// HP in the first hours of version 4 (2026-12-26), whose saves have no `hp_note`.
fn first_balance_hp(zone: u32) -> f64 {
    let past = |from: u32, to: u32| (zone.clamp(from, to) - from) as i32;
    first_zones_hp(zone.min(PER)) * 1.2357f64.powi(past(10, 170)) * 1.0648f64.powi(past(170, 670)) * 1.0238f64.powi(past(670, 1510))
}

/// The first version of the screens (in Godot) wrote every number as a float ("40.0"). Turn whole floats back into integers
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
        let d = data();
        assert_eq!(d.hp_base(1), 10.0);
        // It never drops, and each stretch grows by the factor in balance.json
        for z in 1..=d.region_ends[REGIONS - 1] * PER {
            assert!(d.hp_base(z + 1) > d.hp_base(z), "zone {z}");
        }
        let (until, g) = d.balance.growth[1];
        assert!((d.hp_base(until * PER) / d.hp_base(until * PER - 1) - g).abs() < 1e-9);
        assert!((d.hp_base(until * PER + 1) / d.hp_base(until * PER) - d.balance.growth[2].1).abs() < 1e-9);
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
    fn evolving_keeps_level_and_price_and_hits_harder() {
        let d = data();
        let mut g = after(&d, 1);
        g.heroes[1].level = 100;
        let (before, price) = (g.hero_dps(&d, 1), g.heroes[1].cost());
        // Bulbasaur learned nothing, and Ivysaur still knows it all: Vine Whip, Growth and so on
        let all: Vec<u16> = d.dex[0].learns.iter().map(|l| l.1).collect();
        g.recruit(&d, 2, &mut vec![]);
        let h = &g.heroes[1];
        assert_eq!((h.number, h.joined_as, h.level, h.cost()), (2, 1, 100, price));
        assert_eq!((&d.dex[1].inherited, h.known.len()), (&all, 0), "with its own list still to learn");
        let after = g.hero_dps(&d, 1);
        assert!(after / before > 5.0);
        // Learning everything first makes no difference
        let mut g = crate::rules::tests::after(&d, 1);
        g.heroes[1].level = 100;
        g.heroes[1].known = all;
        g.heroes[1].refresh(&d);
        let before = g.hero_dps(&d, 1);
        g.recruit(&d, 2, &mut vec![]);
        assert!((g.hero_dps(&d, 1) / after - 1.0).abs() < 1e-9);
        // Ivysaur's best attack stat is 80 to Bulbasaur's 65
        assert!((after / before - 80.0 / 65.0).abs() < 0.1);
    }

    #[test]
    fn evolved_forms_know_everything_from_before() {
        let d = data();
        for (i, c) in d.dex.iter().enumerate() {
            let from = c.evolves_from as usize;
            let before = if (1..=i).contains(&from) { d.dex[from - 1].inherited.len() + d.dex[from - 1].learns.len() } else { 0 };
            assert_eq!(c.inherited.len(), before, "{}", c.name);
        }
        assert!(d.dex[24].inherited.is_empty(), "Pichu comes long after Pikachu");
        // They only start to count with the first level: Jolteon joins on its own, as Vaporeon took Eevee's place
        let mut g = after(&d, 135);
        let i = g.heroes.iter().position(|h| h.number == 135).unwrap();
        assert!(g.heroes[i].team_moves > 0 && g.boosts(&d).all == g.dex_mult(&d) && g.hero_dps(&d, i) == 0.0);
        g.heroes[i].level = 1;
        assert!(g.boosts(&d).all > g.dex_mult(&d));
        // Loading a save from before this rule keeps what was learned
        g.heroes[1].known = vec![d.dex[2].learns[0].1];
        g.heroes[1].refresh(&d);
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().heroes[1], g.heroes[1]);
    }

    #[test]
    fn a_late_evolution_does_not_break_the_balance() {
        // Golbat is number 42 and Crobat 169: keeping the level must not come with number 169's base damage.
        let d = data();
        let mut g = after(&d, 168);
        let i = g.heroes.iter().position(|h| h.number == 42).unwrap();
        g.heroes[i].level = 900;
        g.heroes[i].known = d.dex[41].learns.iter().map(|l| l.1).collect();
        g.heroes[i].refresh(&d);
        let before = g.hero_dps(&d, i);
        g.recruit(&d, 169, &mut vec![]);
        assert_eq!(g.heroes[i].number, 169);
        assert!(g.hero_dps(&d, i) / before < 2.0);
    }

    #[test]
    fn the_trainer_has_an_upgrade_every_1000_levels() {
        let d = data();
        let mut g = after(&d, 4);
        g.heroes[1].level = 50;
        let before = g.hero_dps(&d, 1);
        assert!(!g.buy_trainer_boost(), "it costs gold");
        g.gold = 60.0;
        assert_eq!(g.trainer_boost(0), (0, 50.0));
        assert!(g.buy_trainer_boost() && g.gold == 10.0, "the first one needs no level");
        assert_eq!(g.hero_dps(&d, 1), before * 2.0);
        g.gold = 1e60;
        g.heroes[0].level = 999;
        assert!(!g.buy_trainer_boost());
        g.heroes[0].level = 1000;
        assert!(g.buy_trainer_boost() && !g.buy_trainer_boost() && g.trainer_boosts == 2);
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().trainer_boosts, 2);
    }

    #[test]
    fn trainer_levels_boost_the_whole_team() {
        let d = data();
        let mut g = after(&d, 4);
        g.heroes[1].level = 50;
        let before = g.hero_dps(&d, 1);
        g.heroes[0].level = 1;
        assert!((g.hero_dps(&d, 1) / before - 1.01).abs() < 1e-12);
        g.heroes[0].level = 250;
        assert!((g.hero_dps(&d, 1) / before - 3.5).abs() < 1e-12, "+250%");
    }

    #[test]
    fn damage_follows_base_stats() {
        let d = data();
        let h = |n| Hero::new(&d, n);
        // Magikarp and Gyarados cost almost the same but hit very differently
        assert!(h(130).damage / h(129).damage > 7.0);
        assert_eq!((d.dex[128].attack, d.dex[129].attack, d.dex[149].attack), (15.0, 125.0, 154.0));
    }

    #[test]
    fn moves_come_at_ten_times_their_real_level() {
        let d = data();
        let list = |n: u32| -> Vec<(u32, &str)> { Hero::new(&d, n).learns(&d).iter().map(|&(l, m)| (l, d.moves[m as usize].name.as_str())).collect() };
        assert_eq!(list(6), vec![(90, "Ember"), (150, "Leer"), (240, "Rage"), (360, "Slash"), (460, "Flamethrower"), (550, "Fire Spin")]);
        // A stone evolution learns nothing new in the games, so it keeps the list of its earlier form
        assert_eq!(list(26), list(25));
        // Metapod never learns anything by level, so it gets the one move it starts with
        assert_eq!((list(10), list(11)), (vec![(10, "Tackle"), (10, "String Shot")], vec![(10, "Harden")]));
        assert!(list(0).is_empty() && (1..=1025).all(|n| !list(n).is_empty()));
        // Saves store moves by position, so the first ones must never move
        assert_eq!((d.moves[0].name.as_str(), d.moves[672].name.as_str(), d.moves.len()), ("Leech Seed", "Malignant Chain", 675));
    }

    #[test]
    fn moves_need_level_and_gold_and_work_once() {
        let d = data();
        let mut g = after(&d, 4); // Trainer, Venusaur, Charmander
        let find = |name: &str| d.moves.iter().position(|m| m.name == name).unwrap() as u16;
        let (ember, leer) = (find("Ember"), find("Leer"));
        g.heroes[1].level = 10;
        g.heroes[2].level = 89;
        g.gold = 1e30;
        assert!(!g.learn(&d, 2, ember), "needs level 90");
        g.heroes[2].level = 150;
        assert!(!g.learn(&d, 1, ember), "Venusaur cannot learn Ember");
        assert!(!g.learn(&d, 0, ember), "the Trainer has no moves");
        let (own, other) = (g.hero_dps(&d, 2), g.hero_dps(&d, 1));
        assert!(g.learn(&d, 2, ember));
        assert!(!g.learn(&d, 2, ember), "only once");
        // Power 40, and the same type as Charmander: +60% for Charmander only
        assert!((g.hero_dps(&d, 2) / own - 1.6).abs() < 1e-9 && g.hero_dps(&d, 1) == other);
        // Leer is not an attack: +1% for the whole team
        assert!(g.learn(&d, 2, leer));
        assert!((g.hero_dps(&d, 1) / other - TEAM_MOVE).abs() < 1e-9);
        g.gold = 0.0;
        g.heroes[2].level = 900;
        assert!(!g.can_learn(&d, 2, find("Rage")), "needs gold");
    }

    // ----- overkill and shinies -----

    /// A game standing in an open zone, with exactly this DPS.
    fn with_dps(d: &Data, zone: u32, highest: u32, dps: f64) -> Game {
        let mut g = Game { zone, highest, auto_advance: false, ..Game::default() };
        g.heroes[0].damage = dps - BASE_DPS;
        g.heroes[0].level = 1;
        g.heroes[0].damage = (dps - BASE_DPS) / g.trainer_mult() / g.dex_mult(d);
        g.weather_left = 1e12;
        assert!((g.dps_against(d, d.dex_of(zone)) / dps - 1.0).abs() < 1e-12);
        g
    }

    /// Step until something was beaten; returns how many, and the gold.
    fn next_kill(g: &mut Game, d: &Data) -> (f64, f64) {
        loop {
            let mut ev = vec![];
            g.step(d, g.next_moment(d), &mut ev);
            if let Some(Event::Killed { gold, count, .. }) = ev.iter().find(|e| matches!(e, Event::Killed { .. })) {
                return (*count, *gold);
            }
        }
    }

    #[test]
    fn overkill_damage_goes_on_without_a_limit() {
        let d = data();
        let hp = d.hp_base(23).ceil();
        // Two and a half creatures in the time one appears: 2, and the next one is hurt before it is there
        let mut g = with_dps(&d, 23, 60, (hp * 2.5 / APPEAR).ceil());
        assert_eq!(next_kill(&mut g, &d).0, 2.0);
        while g.monster.as_ref().unwrap().dead > 0.0 {
            g.step(&d, g.next_moment(&d), &mut vec![]);
        }
        let m = g.monster.as_ref().unwrap();
        let hurt = 0.5 + 2.5 * DEATH_TIME / APPEAR;
        assert!((m.hp / m.max - (1.0 - hurt)).abs() < 0.01, "{}", m.hp / m.max);
        assert_eq!(next_kill(&mut g, &d).0, (hurt + 2.5).floor());
        // However strong the team, all of it counts
        for times in [1e4, 1e9, 1e40] {
            let mut g = with_dps(&d, 23, 60, (hp * times / APPEAR).round());
            let (count, gold) = next_kill(&mut g, &d);
            assert!((count / times - 1.0).abs() < 1e-3);
            let each = (d.gold_for(23, hp) * g.matchup_gold(&d, d.dex_of(23), &g.boosts(&d))).round();
            assert!((gold / (each * count) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn overkill_stops_at_the_end_of_the_zone_and_spares_new_big_ones() {
        let d = data();
        let mut g = with_dps(&d, 9, 9, d.hp_base(9).ceil() * 1e3);
        g.auto_advance = true;
        g.kills = 6;
        assert_eq!(next_kill(&mut g, &d).0, 3.0, "only 3 were left in the zone");
        assert_eq!((g.highest, g.kills), (10, 0));
        while g.monster.as_ref().unwrap().dead > 0.0 {
            g.step(&d, g.next_moment(&d), &mut vec![]);
        }
        let m = g.monster.as_ref().unwrap();
        assert!(m.boss && m.hp == m.max, "the Big one starts at full health");
        assert_eq!(next_kill(&mut g, &d).0, 1.0, "a first win counts once");
        // Beaten before, Big ones can be farmed like any other
        g.auto_advance = false;
        g.go_zone(&d, 10, &mut vec![]);
        let hp = (d.hp_base(10) * FIRST_BOSS_HP).ceil();
        g.heroes[0].damage = hp * 3.5 / APPEAR / g.trainer_mult();
        assert_eq!(next_kill(&mut g, &d).0, 3.0);
        assert_eq!(g.heroes.len(), 2, "Bulbasaur joined once");
    }

    #[test]
    fn fast_creatures_land_critical_hits_more_often() {
        let d = data();
        assert_eq!((d.dex[24].speed, d.dex[78].speed, d.dex[100].speed), (90, 15, 150)); // Pikachu, Slowpoke, Electrode
        assert_eq!((d.critical_chance(25), d.critical_chance(TRAINER)), (90.0 / 512.0, 0.0));
        let mut g = after(&d, 60);
        for h in &mut g.heroes {
            h.level = [25, 26, 79].contains(&h.number) as u32 * 50 + (h.number == TRAINER) as u32;
        }
        g.heroes.iter_mut().for_each(|h| h.nature = NO_NATURE); // some have more critical hits
        g.zone = 599;
        g.auto_advance = false;
        g.highest = 600;
        g.spawn(&d, &mut vec![]);
        let m = g.monster.as_mut().unwrap();
        (m.hp, m.max) = (1e90, 1e90);
        g.gifts = GIFTS; // so nothing but the critical clock runs
        (g.jobs, g.roamer, g.roam_wait) = (vec![], Some(Roamer { number: 150, left: 1.0, max: 0.0 }), 0.0);
        let fast = g.heroes.iter().find(|h| h.level == 50).unwrap().number;
        let eff = std::array::from_fn(|t| d.effectiveness(t, d.dex_of(599)));
        let one = g.heroes.iter().find(|h| h.number == fast).unwrap().damage_with(&d, &eff, &g.boosts(&d)) * g.boosts(&d).all;
        let (dps, average) = (g.dps(&d), g.average_dps(&d, d.dex_of(599), &g.boosts(&d)));
        let (mut critical, mut sum) = (0, 0.0);
        for _ in 0..20_000 {
            let mut ev = vec![];
            g.step(&d, g.next_moment(&d), &mut ev); // one second
            let hits = ev.iter().any(|e| matches!(e, Event::Critical { who, .. } if *who == fast));
            assert!((g.power(&d) / (dps + if hits { one } else { 0.0 }) - 1.0).abs() < 1e-9, "a critical hit doubles its share");
            critical += hits as u32;
            sum += g.power(&d);
        }
        assert!((critical as f64 / 20_000.0 / d.critical_chance(fast) - 1.0).abs() < 0.1);
        assert!((sum / 20_000.0 / average - 1.0).abs() < 0.01);
    }

    #[test]
    fn damage_is_a_straight_line_however_time_is_cut_up() {
        let d = data();
        for per_second in [0.3, 1.7, 50.0] {
            let hp = d.hp_base(25).ceil();
            let play = |dt: f64| {
                let mut g = with_dps(&d, 25, 60, (hp * per_second).round());
                for _ in 0..(20.0 / dt).round() as u32 {
                    g.step(&d, dt, &mut vec![]);
                }
                (g.stats.kills, g.monster.unwrap().hp / hp)
            };
            let (a, b, c) = (play(1.0 / 60.0), play(0.25), play(20.0));
            assert!(a.0 == b.0 && b.0 == c.0 && (a.1 - b.1).abs() < 1e-6 && (b.1 - c.1).abs() < 1e-6, "{a:?} {b:?} {c:?}");
        }
        // The same drop in every frame
        let mut g = with_dps(&d, 25, 60, (d.hp_base(25) / 5.0).round());
        g.step(&d, 0.5, &mut vec![]);
        for _ in 0..60 {
            let before = g.monster.as_ref().unwrap().hp;
            g.step(&d, 1.0 / 60.0, &mut vec![]);
            assert!(((before - g.monster.as_ref().unwrap().hp) * 60.0 / g.dps(&d) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn farming_numbers_match_real_play() {
        // The bot, and gold while away, rely on `farm`: compare it with playing every hit.
        let d = data();
        // A real team with critical hits, first
        let mut g = after(&d, 40);
        g.auto_advance = false;
        g.zone = 385;
        g.weather_left = 1e12;
        g.medals = MEDALS.iter().map(|m| m.2.len() as u32).collect();
        while g.farm(&d, 385).1 > 3.0 {
            g.heroes.iter_mut().for_each(|h| h.level += 10);
        }
        let (gold, time) = g.farm(&d, 385);
        while g.stats.seconds < 50_000.0 {
            g.step(&d, g.next_moment(&d), &mut vec![]);
        }
        assert!((g.stats.gold_earned / g.stats.seconds / (gold / time) - 1.0).abs() < 0.01);
        for (zone, per_hit) in [25, 30].iter().flat_map(|&z| [0.13, 0.5, 0.9, 1.0, 1.7, 3.3, 9.9, 1e6].map(|x| (z, x))) {
            let hp = (d.hp_base(zone) * if is_boss(zone) { BOSS_HP } else { 1.0 }).ceil();
            let mut g = with_dps(&d, zone, 60, (hp * per_hit).round());
            g.medals = MEDALS.iter().map(|m| m.2.len() as u32).collect();
            let (gold, time) = g.farm(&d, zone);
            let mut t = 0.0;
            while t < 3000.0 {
                let dt = g.next_moment(&d);
                g.found = vec![d.dex[2].family]; // no shinies in this test
                g.step(&d, dt, &mut vec![]);
                t += dt;
            }
            let kills = g.stats.kills;
            assert!((t / kills / time - 1.0).abs() < 0.01, "zone {zone}, {per_hit} a hit: {} s a kill, expected {time}", t / kills);
            assert!((g.stats.gold_earned / kills / gold - 1.0).abs() < 1e-9);
        }
    }

    /// The owner's rule: gold per hour is always best in the highest normal zone, whatever the team and types.
    #[test]
    fn the_highest_zone_always_pays_best() {
        let d = data();
        for (number, main) in [(4, 3), (13, 6), (26, 9), (75, 6), (92, 65), (150, 74), (400, 380)] {
            let mut g = after(&d, number);
            // One very strong hero, so the types matter as much as they can
            for h in &mut g.heroes {
                h.level = if h.number == main { 400 } else { 1 };
            }
            // Weak and strong compared with the zone: many hits per kill, or many kills per hit
            for power in [1e-3, 1.0, 1e12] {
                let top = number * PER - 1;
                let level = d.hp_base(top) * power / g.neutral_dps(&d, &g.boosts(&d));
                g.heroes.iter_mut().for_each(|h| h.damage *= level);
                let rate = |z: u32| {
                    let (gold, time) = g.farm(&d, z);
                    gold / time
                };
                // Tiny amounts of gold are rounded, so compare from the second creature on
                let rates: Vec<(u32, f64)> = (20..=top).filter(|&z| g.dps_against(&d, d.dex_of(z)) > 1000.0 && d.hp_base(z) > 1e4).map(|z| (z, rate(z))).collect();
                for w in rates.windows(2) {
                    let ((a, x), (b, y)) = (w[0], w[1]);
                    if is_boss(b) {
                        assert!(y < x, "Big zone {b} pays more than zone {a}");
                    } else {
                        assert!(y > x, "zone {b} pays {y}, but zone {a} pays {x}");
                    }
                }
                if let Some(best) = rates.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
                    assert_eq!(best.0, top);
                }
            }
        }
        // And in real play: an hour each in two zones, the lower one with a far better matchup
        let mut g = after(&d, 8);
        g.heroes.iter_mut().for_each(|h| h.level = if h.number == 6 { 300 } else { 1 });
        let hour = |zone: u32| {
            let mut g = g.clone();
            (g.zone, g.auto_advance) = (zone, false);
            while g.stats.seconds < 3600.0 {
                g.step(&d, g.next_moment(&d), &mut vec![]);
            }
            g.stats.gold_earned
        };
        assert!(d.hero_effectiveness(6, 2) >= 2.0 * d.hero_effectiveness(6, 6), "Charizard: easy Venusaur, hard Squirtle");
        assert!(hour(69) > hour(29) && hour(69) > hour(61) && hour(69) > hour(70));
    }

    #[test]
    fn about_one_in_4096_is_shiny() {
        let mut g = Game::default();
        g.stir_random(12345);
        let n = 4_096_000;
        let found = (0..n).filter(|_| g.roll_shiny(1.0)).count();
        assert!((900..1100).contains(&found), "{found} in {n}");
        // Different luck, different shinies
        let mut other = Game::default();
        other.stir_random(777);
        assert_ne!(g.random(), other.random());
    }

    #[test]
    fn a_shiny_turns_the_whole_family_shiny_and_boosts_the_team() {
        let d = data();
        let mut g = after(&d, 5); // Trainer, Venusaur, Charmeleon
        g.heroes.iter_mut().for_each(|h| h.level = 20);
        let dps = |g: &Game| (0..3).map(|i| g.hero_dps(&d, i)).collect::<Vec<_>>();
        let before = dps(&g);
        // Fight Big Venusaur again, and this time it is shiny
        (g.zone, g.highest) = (30, 51);
        g.heroes[0].damage = 1e9;
        g.auto_advance = false;
        g.next = Some(Next { zone: 30, shiny: true, carry: 0.0 });
        let mut ev = vec![];
        g.spawn(&d, &mut ev);
        assert!(ev.contains(&Event::ShinyAppeared(3)) && g.monster.as_ref().unwrap().shiny);
        let mut others = 0.0;
        while !ev.iter().any(|e| matches!(e, Event::ShinyBeaten { .. })) {
            g.step(&d, g.next_moment(&d), &mut ev);
        }
        if let Some(Event::Killed { count, .. }) = ev.iter().find(|e| matches!(e, Event::Killed { .. })) {
            others = count - 1.0;
        }
        assert!(ev.contains(&Event::ShinyBeaten { number: 3, first: true }));
        // A treasure: half an hour of the best zone's gold, and ordinary gold for any overkill
        let mut plain = g.clone();
        plain.shinies.clear();
        plain.heroes.iter_mut().for_each(|h| h.shiny = 0);
        let one = (d.gold_for(30, (d.hp_base(30) * BOSS_HP).ceil()) * plain.matchup_gold(&d, 2, &plain.boosts(&d))).round();
        assert!((g.gold / (plain.shiny_treasure(&d) + one * others) - 1.0).abs() < 0.05);
        let (gold, time) = plain.farm(&d, plain.highest - is_boss(plain.highest) as u32);
        assert!((plain.shiny_treasure(&d) / (gold / time * SHINY_TREASURE) - 1.0).abs() < 1e-6);
        // Once per ascension. The next time it gets stronger still
        assert!(!g.shiny_possible(&d, 30) && !g.clone().catch_shiny(&d, 3));
        let mut again = g.clone();
        again.found.clear();
        assert!(again.shiny_possible(&d, 30) && again.catch_shiny(&d, 3) && again.shiny_families() == 1);
        let h = again.heroes.iter().zip(&g.heroes).find(|(a, _)| a.number == 3).unwrap();
        assert!((h.0.raw() / h.1.raw() - 1.5).abs() < 1e-9, "x3 instead of x2");
        g.heroes[0].refresh(&d);
        let now = dps(&g);
        assert!((now[0] / before[0] - 1.02).abs() < 1e-9 && (now[1] / before[1] - 2.04).abs() < 1e-9 && (now[2] / before[2] - 1.02).abs() < 1e-9);
        assert!(g.is_shiny(&d, 1) && g.is_shiny(&d, 3) && !g.is_shiny(&d, 5));
        // A second one changes nothing but gold
        assert!(!g.catch_shiny(&d, 2));
        // A family found before its Big one is beaten joins shiny, and evolving keeps it
        assert!(g.catch_shiny(&d, 16));
        g.recruit(&d, 16, &mut vec![]);
        g.recruit(&d, 17, &mut vec![]);
        assert!(g.heroes.last().unwrap().shiny == 1 && g.heroes.last().unwrap().number == 17);
        // Saved and loaded
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((&back.shinies, &back.heroes, back.random), (&g.shinies, &g.heroes, g.random));
    }

    #[test]
    fn only_big_final_evolutions_can_be_shiny_and_every_kill_counts() {
        let d = data();
        // Seconds until a shiny, with this many kills a second
        let wait = |zone: u32, kills: f64, seed: u32| {
            let mut g = with_dps(&d, zone, 60, (d.hp_base(zone) * if is_boss(zone) { BOSS_HP } else { 1.0 } * kills).round());
            g.stir_random(seed);
            let mut ev = vec![];
            while g.stats.seconds < 20_000.0 && !ev.iter().any(|e| matches!(e, Event::ShinyAppeared(_))) {
                ev.clear();
                g.step(&d, g.next_moment(&d), &mut ev);
            }
            g.stats.seconds
        };
        // However many normal creatures or Big Ivysaurs you beat, none is shiny
        assert!(wait(5, 1e9, 1) >= 20_000.0 && wait(20, 1e9, 1) >= 20_000.0);
        // Big Venusaur: 4,096 kills on average, whether one at a time or 100 at once
        for kills in [2.0, 200.0] {
            let average = (1..=100).map(|s| wait(30, kills, s * 7919)).sum::<f64>() / 100.0 * kills;
            assert!((2800.0..5600.0).contains(&average), "{average} kills");
        }
        // By the million: at once
        assert!(wait(30, 1e7, 5) < 2.0);
    }

    #[test]
    fn big_creatures_sometimes_carry_points() {
        let d = data();
        // Beat every Big creature from zone 1000 to 3000 once, and count
        let play = |knot: f64, brace: f64| {
            let mut g = strong(&d, 100);
            (g.items[DESTINY_KNOT], g.items[MACHO_BRACE]) = (knot, brace);
            g.badges = [0x1fff; REGIONS];
            g.heroes[0].damage = 1e200;
            (g.highest, g.zone, g.auto_advance) = (1001, 1001, true);
            let ev = run(&mut g, &d, |g| g.highest > 3000);
            let found: Vec<f64> = ev.iter().filter_map(|e| if let Event::PointsFound(n) = e { Some(*n) } else { None }).collect();
            assert_eq!(g.bp_waiting(), bp_for(g.highest - 1) + found.iter().sum::<f64>());
            assert!(found.iter().all(|n| n.fract() == 0.0 && *n >= 1.0));
            (found.len(), found.iter().sum::<f64>() / found.len() as f64)
        };
        let (often, many) = play(0.0, 0.0);
        assert!((8..36).contains(&often) && many < 3.0, "{often} of 200, {many} each");
        let (often, more) = play(25.0, 10.0);
        assert!(often == 200 && (1.8..3.6).contains(&(more / many)), "all of them, 1.1^10 = 2.6 times as many: {often}, {more} against {many}");
        // None below zone 100, and only the first time
        let mut g = strong(&d, 5);
        g.items[DESTINY_KNOT] = 25.0;
        g.zone = g.highest;
        g.auto_advance = true;
        run(&mut g, &d, |g| g.highest == 100);
        assert_eq!(g.bp_waiting(), 0.0);
        // It shows beforehand, and neither trying again nor loading changes it
        g.zone = 100;
        g.spawn(&d, &mut vec![]);
        assert_eq!(g.points_on_show(), 1.0);
        let random = g.random;
        g.spawn(&d, &mut vec![]);
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().carries, Some((100, 1.0)));
        assert_eq!((g.points_on_show(), g.random == random), (1.0, true));
        run(&mut g, &d, |g| g.highest == 101);
        assert_eq!(g.bp_waiting(), 2.0, "one for the zone, one carried");
        (g.zone, g.auto_advance) = (100, false);
        g.spawn(&d, &mut vec![]);
        assert_eq!(g.points_on_show(), 0.0, "only the first time");
        let until = g.stats.seconds + 60.0;
        run(&mut g, &d, |g| g.stats.seconds > until);
        assert_eq!(g.bp_waiting(), 2.0);
    }

    #[test]
    fn attacks_of_the_same_type_have_half_as_much_power_again() {
        let d = data();
        let find = |name: &str| d.moves.iter().position(|m| m.name == name).unwrap() as u16;
        assert_eq!(d.moves.len(), 675);
        for (move_, type_) in [("Ember", 1), ("Water Gun", 2), ("Vine Whip", 4), ("Bite", 15), ("Moonblast", 17), ("Tackle", 0)] {
            assert_eq!(d.moves[find(move_) as usize].type_, type_, "{move_}");
        }
        let (scratch, ember, leer) = (find("Scratch"), find("Ember"), find("Leer"));
        assert!((d.move_mult(4, ember) - 1.6).abs() < 1e-9 && d.same_type(4, ember), "Charmander is Fire");
        assert!((d.move_mult(4, scratch) - 1.4).abs() < 1e-9 && !d.same_type(4, scratch));
        assert!((d.move_mult(7, ember) - 1.4).abs() < 1e-9, "Squirtle is not");
        assert!(d.move_mult(19, leer) == 1.0 && !d.same_type(19, leer), "only attacks");
        // Moves from earlier forms count with the types it has now
        let mut h = Hero::new(&d, 6);
        h.refresh(&d);
        let all: f64 = d.dex[5].inherited.iter().map(|&m| d.move_mult(6, m)).product();
        assert!((h.mult / all - 1.0).abs() < 1e-9);
    }

    /// A game in zone `highest` with a legendary waiting.
    fn with_roamer(d: &Data, number: u32) -> Game {
        let mut g = after(d, number);
        g.heroes.iter_mut().for_each(|h| h.level = 100);
        g.auto_advance = false;
        g.roam_wait = 5.0;
        let ev = run(&mut g, d, |g| g.roamer_near().is_some());
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::RoamerNear(_))).count(), 1);
        g
    }

    #[test]
    fn roaming_legendaries_come_near_and_wait() {
        let d = data();
        // Not before zone 100
        let mut g = after(&d, 5);
        g.auto_advance = false;
        let until = 3.0 * ROAM_FIRST;
        run(&mut g, &d, |g| g.stats.seconds > until);
        assert!(g.roamer.is_none() && g.roam_wait == ROAM_FIRST && !g.fight_roamer(&d, &mut vec![]));
        let mut g = with_roamer(&d, 30);
        let near = g.roamer_near().unwrap();
        assert!([144, 145, 146, 150, 151].contains(&near.number), "one from Kanto: {near:?}");
        // It waits as long as it takes, also while the game is closed, and others line up behind it
        g.come_back(&d, 30.0 * 86400.0);
        assert!(g.roamer_near() == Some(near) && g.roamers_behind == ROAMERS - 1);
        let mut line = g.clone();
        line.heroes.iter_mut().for_each(|h| h.level = 500);
        for behind in [1, 0] {
            assert!(line.fight_roamer(&d, &mut vec![]));
            line.monster.as_mut().unwrap().hp = 1.0;
            run(&mut line, &d, |g| !g.roaming && g.roamer_near().is_some());
            assert_eq!(line.roamers_behind, behind);
        }
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().roamer_near(), Some(near));
        // The clock also runs while the game is closed
        let mut g = after(&d, 30);
        (g.auto_advance, g.roam_wait) = (false, 40_000.0);
        g.come_back(&d, 39_000.0);
        assert!(g.roamer.is_none() && (g.roam_wait - 1000.0).abs() < 1.0);
        g.come_back(&d, 2000.0);
        assert!(g.roamer_near().is_some());
        // Later on they can be from any region so far
        let mut seen: Vec<usize> = (0..200)
            .map(|k| {
                let mut g = Game { highest: 9000, random: 7919 * (k + 1), roam_wait: 1.0, ..Game::default() };
                assert!(g.pass_roam_time(&d, 2.0));
                d.region_of(g.roamer.unwrap().number * PER)
            })
            .collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen, (0..8).collect::<Vec<_>>());
    }

    #[test]
    fn a_roaming_legendary_that_gets_away_stays_hurt() {
        let d = data();
        let mut g = with_roamer(&d, 30);
        let (zone, kills, highest) = (g.zone, g.kills, g.highest);
        let mut ev = vec![];
        assert!(g.fight_roamer(&d, &mut ev) && ev.contains(&Event::RoamerFight(g.roamer.unwrap().number)));
        assert!(g.busy() && g.roamer_near().is_none() && !g.fight_roamer(&d, &mut vec![]));
        assert!(!g.toggle_party(1) && !g.ascend(&d) && !g.can_challenge(&d, 0, 0));
        let number = g.roamer.unwrap().number;
        assert_eq!(g.monster.as_ref().unwrap().sp as u32 + 1, number);
        g.go_zone(&d, 5, &mut vec![]);
        assert_eq!(g.zone, zone);
        // Saved in the middle of the fight
        run(&mut g, &d, |g| g.monster.as_ref().unwrap().timer < 30.0);
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert!(back.roaming && (back.monster.as_ref().unwrap().hp / g.monster.as_ref().unwrap().hp - 1.0).abs() < 1e-9);
        let ev = run(&mut g, &d, |g| !g.roaming);
        let left = g.roamer.unwrap().left;
        assert!(ev.contains(&Event::RoamerFled { number, left }) && (0.05..0.95).contains(&left), "{left}");
        assert!(g.monster.as_ref().unwrap().sp == d.dex_of(zone) && (g.zone, g.kills, g.highest) == (zone, kills, highest));
        assert!(g.roamer_near().is_none());
        // Back after a while: the same one, as hurt as it was, with the same full HP although you are stronger now
        let max = g.roamer.unwrap().max;
        run(&mut g, &d, |g| g.roamer_near().is_some());
        g.heroes.iter_mut().for_each(|h| h.level = 400);
        assert!(g.fight_roamer(&d, &mut vec![]));
        let m = g.monster.as_ref().unwrap();
        assert!(m.max == max && (m.hp / m.max - left).abs() < 1e-6 && g.roamer.unwrap().number == number);
        // Beating it pays gold and points, and the next one takes an hour or two
        let (gold, points) = (g.gold, g.bp_found);
        let ev = run(&mut g, &d, |g| !g.roaming);
        let paid = ev.iter().find_map(|e| if let Event::RoamerBeaten { number: n, points } = e { Some((*n, *points)) } else { None }).unwrap();
        assert!(paid.0 == number && paid.1 >= 1.0 && g.bp_found == points + paid.1 && g.gold > gold);
        assert!(g.roamer.is_none() && (ROAM_WAIT * 0.999..=2.0 * ROAM_WAIT).contains(&g.roam_wait));
        assert!(!g.heroes.iter().any(|h| h.number == number), "it does not join; its Big version does");
        // Leaving counts as getting away
        let mut g = with_roamer(&d, 30);
        g.fight_roamer(&d, &mut vec![]);
        g.leave_battle(&d, &mut vec![]);
        assert!(!g.roaming && g.roamer.unwrap().left == 1.0 && g.roam_wait == ROAM_BACK);
    }

    /// The party alone just misses; with the right one a second try or good types make it.
    #[test]
    fn a_roaming_legendary_needs_the_right_party() {
        let d = data();
        let fight = |party: bool, types: bool| {
            let mut g = with_roamer(&d, 120);
            g.roamer.as_mut().unwrap().number = 150;
            g.heroes.iter_mut().skip(1).for_each(|h| h.level = 1); // the newest ones do nearly everything
            if party {
                let n = g.heroes.len();
                (n - PARTY..n).for_each(|i| assert!(g.toggle_party(i)));
            }
            g.fight_roamer(&d, &mut vec![]);
            run(&mut g, &d, |g| g.monster.as_ref().unwrap().intro <= 0.0);
            if types {
                g.badges[0] = 0xff; // stands in for types that are good against it
            }
            run(&mut g, &d, |g| !g.roaming);
            g.roamer.map_or(0.0, |r| r.left)
        };
        let (nothing, party, both) = (fight(false, false), fight(true, false), fight(true, true));
        assert!(nothing > 0.6 && (0.05..0.6).contains(&party) && both == 0.0, "{nothing} {party} {both}");
    }

    #[test]
    fn shinies_from_before_the_last_ascension_can_be_hunted_again() {
        let d = data();
        let mut g = after(&d, 30);
        assert!(g.catch_shiny(&d, 3) && !g.catch_shiny(&d, 3));
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().found, g.found, "still found");
        // The first version of the rule wrongly counted every one ever found
        let mut old: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
        old.as_object_mut().unwrap().remove("found_right");
        let mut back = Game::from_json(&d, &old.to_string()).unwrap();
        assert!(back.found.is_empty() && back.shinies == g.shinies && back.catch_shiny(&d, 3));
        assert_eq!(back.times_shiny(d.dex[2].family), 2);
        assert_eq!(Game::from_json(&d, &back.to_json()).unwrap().found, back.found, "only once");
        assert!(g.ascend(&d) && g.found.is_empty() && g.catch_shiny(&d, 3));
    }

    #[test]
    fn a_party_of_six_hits_harder() {
        let d = data();
        let mut g = after(&d, 40);
        g.heroes.iter_mut().for_each(|h| h.level = 10);
        let before: Vec<f64> = (0..g.heroes.len()).map(|i| g.hero_dps(&d, i)).collect();
        assert!(!g.toggle_party(0), "not the Trainer");
        assert!((1..=PARTY).all(|i| g.toggle_party(i)) && !g.toggle_party(PARTY + 1), "six at most");
        assert!((g.hero_dps(&d, 1) / before[1] - PARTY_BOOST).abs() < 1e-9);
        assert_eq!(g.hero_dps(&d, PARTY + 1), before[PARTY + 1]);
        assert!(g.toggle_party(1) && g.hero_dps(&d, 1) == before[1] && g.toggle_party(PARTY + 1));
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((&back.party, &back.heroes), (&g.party, &g.heroes));
        // Not during a trainer battle, and evolving keeps the place
        g.highest = 500;
        assert!(g.challenge(&d, 0, 0, &mut vec![]) && !g.toggle_party(2));
        let mut g = after(&d, 1);
        g.toggle_party(1);
        g.recruit(&d, 2, &mut vec![]);
        assert!(g.heroes[1].in_party && g.heroes[1].number == 2);
        (g.highest, g.zone) = (200, 200);
        assert!(g.ascend(&d) && g.party.is_empty());
    }

    #[test]
    fn legendaries_are_walls_and_power_spikes() {
        let d = data();
        let g = Game::default();
        assert!((g.zone_hp(&d, 1500) / d.hp_base(1500) - 25.0).abs() < 1e-6, "Mewtwo");
        assert!((g.zone_hp(&d, 1490) / d.hp_base(1490) - 10.0).abs() < 1e-6, "Dragonite");
        let (mewtwo, dragonite) = (Hero::new(&d, 150), Hero::new(&d, 149));
        assert!(mewtwo.damage / dragonite.damage > 4.5);
    }

    #[test]
    fn more_held_items_do_what_they_say() {
        let d = data();
        let mut g = after(&d, 30);
        g.bp = 1e9;
        let (hp, price, team) = (g.zone_hp(&d, 100), g.bulk(1, Qty::N(1)).1, g.team_hp(&d, 0, 0)[0]);
        assert!(g.buy_item(EXPERT_BELT, Qty::Max) && (g.zone_hp(&d, 100) / hp - 0.5).abs() < 0.01 && (g.team_hp(&d, 0, 0)[0] / team - 0.5).abs() < 0.01);
        assert!(g.buy_item(LUCKY_EGG, Qty::Max) && (g.bulk(1, Qty::N(1)).1 / price - 0.5).abs() < 0.01);
        assert!(g.buy_item(QUICK_CLAW, Qty::Max) && g.kills_needed() == 2);
        assert!(g.buy_item(LUCK_INCENSE, Qty::Max));
        g.bp = 0.0; // unspent points would do all the damage
        g.heroes[0].level = 1;
        g.heroes[0].damage = d.hp_base(301);
        g.zone = g.highest;
        run(&mut g, &d, |g| g.kills == 1);
        run(&mut g, &d, |g| g.highest == 302);
        // A quarter of the wins pay ten times as much
        let mut g = Game { items: g.items.clone(), medals: MEDALS.iter().map(|m| m.2.len() as u32).collect(), ..with_dps(&d, 25, 60, d.hp_base(25).ceil()) };
        let (gold, time) = g.farm(&d, 25);
        while g.stats.seconds < 50_000.0 {
            g.step(&d, g.next_moment(&d), &mut vec![]);
        }
        assert!((g.stats.gold_earned / g.stats.seconds / (gold / time) - 1.0).abs() < 0.03);
    }

    #[test]
    fn a_shiny_has_no_time_limit() {
        let d = data();
        let hp = (d.hp_base(30) * BOSS_HP).ceil();
        let mut g = with_dps(&d, 30, 30, (hp / 50.0).ceil()); // 50 seconds, too slow for a normal Big one
        g.next = Some(Next { zone: 30, shiny: true, carry: 0.0 });
        let mut ev = vec![];
        while g.highest == 30 {
            g.step(&d, g.next_moment(&d), &mut ev);
        }
        assert!(!ev.iter().any(|e| matches!(e, Event::BossFailed { .. })) && g.is_shiny(&d, 1));
    }

    #[test]
    fn a_shiny_stops_overkill_so_you_always_see_it() {
        let d = data();
        let mut g = with_dps(&d, 30, 60, (d.hp_base(30) * 1e6).round());
        g.random = 1 << 31;
        g.spawn(&d, &mut vec![]);
        // Find a seed whose third roll is a shiny
        let seed = (1..).find(|&s| {
            let mut t = Game { random: s, ..Game::default() };
            !t.roll_shiny(1.0) && !t.roll_shiny(1.0) && t.roll_shiny(1.0)
        });
        g.random = seed.unwrap();
        assert!(next_kill(&mut g, &d).0 > 1e4);
        let mut ev = vec![];
        g.step(&d, g.next_moment(&d), &mut ev);
        let m = g.monster.as_ref().unwrap();
        assert!(ev.contains(&Event::ShinyAppeared(3)) && m.hp == m.max);
    }

    #[test]
    fn hunting_goes_to_the_big_final_evolution_and_stays() {
        let d = data();
        let mut g = after(&d, 20);
        g.hunt(&d, 16, &mut vec![]);
        assert_eq!((g.zone, g.auto_advance, g.monster.as_ref().unwrap().boss), (180, false, true));
    }

    #[test]
    fn the_game_goes_on_while_closed() {
        let d = data();
        // A strong team with auto advance on: closed for 10 minutes, or open for 10 minutes, ends the same
        let mut open = strong(&d, 5);
        open.heroes[0].damage = 1e20;
        open.auto_advance = true;
        open.spawn(&d, &mut vec![]);
        let mut closed = open.clone();
        let mut t = 0.0;
        while t < 600.0 {
            let dt = open.next_moment(&d).min(600.0 - t);
            open.step(&d, dt, &mut vec![]);
            t += dt;
        }
        let away = closed.come_back(&d, 600.0);
        let state = |g: &Game| (g.zone, g.highest, g.kills, g.gold, g.stats.kills, numbers(g), g.random);
        assert_eq!(state(&open), state(&closed));
        let (a, b) = (open.monster.unwrap(), closed.monster.as_ref().unwrap());
        assert!((a.hp - b.hp).abs() < 1e-6 * a.max);
        assert!(away.zones > 20 && away.gold > 0.0 && closed.highest == 51 + away.zones, "{away:?}");
        assert!(away.joined.contains(&6) || away.joined.contains(&7), "{away:?}");
        // It stops at the first Big creature it can't beat, just like when open, and farms the zone before it
        let away = closed.come_back(&d, 48.0 * 3600.0);
        assert!(!closed.auto_advance && is_boss(closed.zone + 1) && closed.zone + 1 == closed.highest);
        let (gold, time) = closed.farm(&d, closed.zone);
        assert!((away.gold / (gold * 48.0 * 3600.0 / time) - 1.0).abs() < 0.05, "two full days of gold");
        // The part worked out in one go is worth the same as playing it
        let mut quick = closed.clone();
        quick.stats.gold_earned = 0.0;
        let mut slow = quick.clone();
        quick.farm_for(&d, 20_000.0, &mut Away::default());
        let slow = slow.come_back(&d, 20_000.0).gold;
        assert!((quick.stats.gold_earned / slow - 1.0).abs() < 0.01, "{} {slow}", quick.stats.gold_earned);
        assert_eq!(closed.clone().come_back(&d, -5.0), Away::default(), "a clock set back does nothing");
    }

    #[test]
    fn shinies_turn_up_while_closed() {
        let d = data();
        let hp = (d.hp_base(30) * BOSS_HP).ceil();
        let mut g = with_dps(&d, 30, 60, hp * 100.0);
        assert_eq!(g.come_back(&d, 24.0 * 3600.0).shinies, [3]);
        assert!(g.come_back(&d, 24.0 * 3600.0).shinies.is_empty(), "already shiny");
        // Two minutes hardly ever find one, whether played out or worked out in one go
        for quick in [false, true] {
            let found = (1..2000).filter(|&s| {
                let mut g = with_dps(&d, 30, 60, hp);
                g.random = s * 7919;
                g.random();
                let mut away = Away::default();
                if quick { g.farm_for(&d, 100.0, &mut away) } else { away = g.come_back(&d, 100.0) }
                !away.shinies.is_empty()
            });
            assert!((20..80).contains(&found.count()), "100 kills: about 2.4%");
        }
        // Nothing for a Big creature that is too strong
        let mut g = with_dps(&d, 20, 60, ((d.hp_base(20) * BOSS_HP).ceil() / 32.0).floor());
        assert_eq!(g.come_back(&d, 72.0 * 3600.0), Away::default());
    }

    #[test]
    fn new_types_come_with_their_generation() {
        let d = data();
        for (i, c) in d.dex.iter().enumerate() {
            let region = d.region_of(i as u32 * PER + 1);
            assert!(c.types.iter().all(|&t| TYPE_REGION[t] <= region), "{} has a type from a later generation", c.name);
        }
        let has = |n: usize, t: usize| d.dex[n - 1].types.contains(&t);
        assert!(!has(81, 16) && has(208, 16) && has(198, 15)); // Magnemite, Steelix, Murkrow
        assert!(!has(35, 17) && has(700, 17)); // Clefairy, Sylveon
        assert_eq!(d.chart[17][14], 2.0); // Fairy beats Dragon
    }

    // ----- ascension and held items -----

    #[test]
    fn ascending_starts_again_and_keeps_what_is_for_good() {
        let d = data();
        let mut g = after(&d, 9);
        assert!(g.bp_waiting() == 0.0 && g.bp_next_zone() == 100 && !g.ascend(&d));
        let mut g = after(&d, 10);
        assert!(g.bp_waiting() == 1.0 && g.bp_mult() == 1.0, "waiting points do nothing yet");
        assert!(g.ascend(&d) && g.bp == 1.0 && g.bp_mult() == 1.0 + BP_HELD);
        let mut g = after(&d, 151);
        (g.gold, g.badges[0], g.shinies) = (1e50, 0xff, vec![1]);
        let gain = g.bp_waiting();
        assert!((30.0..500.0).contains(&gain), "{gain}");
        assert!(g.ascend(&d));
        assert_eq!((g.highest, g.zone, g.gold, numbers(&g), g.kills), (1, 1, 0.0, vec![0], 0));
        assert_eq!((g.bp, g.bp_earned, g.ascensions, g.badges[0], g.shinies.clone()), (gain, gain, 1, 0xff, vec![1]));
        assert_eq!(g.gyms_done, [0; REGIONS]);
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((back.bp, back.items, back.badges), (g.bp, g.items.clone(), g.badges));
        // More zones, more points
        let at = |z: u32| Game { highest: z, ..Game::default() }.bp_waiting();
        assert!(at(401) == 8.0 && at(1601) == 64.0);
        for z in [1, 101, 500, 1511, 9000] {
            let next = Game { highest: z, ..Game::default() }.bp_next_zone();
            assert!(at(next + 1) == at(z) + 1.0 && at(next) == at(z));
        }
        // A save from before there were items
        let mut old: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
        for k in ["bp", "bp_earned", "items", "plate", "ascensions"] {
            old.as_object_mut().unwrap().remove(k);
        }
        assert_eq!(Game::from_json(&d, &old.to_string()).unwrap().items, vec![0.0; ITEMS]);
    }

    #[test]
    fn a_max_repel_starts_further_on() {
        let d = data();
        let mut g = after(&d, 60); // zone 601
        (g.bp, g.badges[0]) = (1e4, 0xff);
        assert_eq!((g.item_max(MAX_REPEL), g.start_zone()), (6.0, 1), "half of the best zone");
        assert!(g.buy_item(MAX_REPEL, Qty::N(100)) && g.bp == 1e4 - 21.0 && !g.buy_item(MAX_REPEL, Qty::N(1)) && g.start_zone() == 301);
        assert!(g.ascend(&d));
        assert_eq!((g.highest, g.zone, g.skipped, g.kills), (301, 301, 300, 0));
        assert_eq!(numbers(&g), numbers(&after(&d, 30)));
        assert!(g.heroes.iter().all(|h| h.level == 0) && g.gold > 0.0);
        // The skipped zones count again once twice as many are beaten, so it can't be done over and over
        assert!(g.bp_waiting() == 5.0 && !g.can_ascend() && !g.ascend(&d));
        (g.highest, g.zone) = (601, 601);
        assert!(g.can_ascend());
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((back.skipped, back.items.clone(), back.gold), (300, g.items.clone(), g.gold));
        // Ascending, saving and loading right away does not change the gold
        assert!(g.ascend(&d));
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().gold, g.gold);
        // The points of the item that was here before come back
        let mut old: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
        old["plate"] = 2.into();
        old["items"][MAX_REPEL] = 10.0.into();
        let back = Game::from_json(&d, &old.to_string()).unwrap();
        assert_eq!((back.items[MAX_REPEL], back.bp), (0.0, g.bp + 55.0));
        assert!(!back.to_json().contains("plate"));
    }

    #[test]
    fn beaten_leagues_stay_open_after_ascending() {
        let d = data();
        let mut g = strong(&d, 150);
        g.badges[0] = 0x1fff;
        (g.highest, g.zone, g.auto_advance) = (1510, 1510, true);
        g.spawn(&d, &mut vec![]);
        let ev = run(&mut g, &d, |g| g.highest == 1511);
        assert!(ev.contains(&Event::RegionOpened(1)) && !ev.iter().any(|e| matches!(e, Event::LeagueReached(_))));
        assert!(g.heroes.iter().any(|h| h.number == 151), "Mew joins again");
    }

    /// The owner's rule: spending all Battle Points is always better than holding on to them.
    #[test]
    fn spending_always_beats_holding() {
        for bp in [1.0, 7.0, 250.0, 1e6, 1e15] {
            for spent in [0.0, 3.0, 1e4, 1e12] {
                let mut g = Game { bp, ..Game::default() };
                g.items[LIFE_ORB] = spent;
                let mut last = g.bp_mult();
                for part in [0.25, 0.5, 0.75, 1.0] {
                    let mut h = g.clone();
                    let n = (bp * part).ceil();
                    (h.bp, h.items[LIFE_ORB]) = (bp - n, spent + n);
                    assert!(h.bp_mult() > last || n == (bp * (part - 0.25)).ceil() || bp < 1e-6 * spent);
                    last = h.bp_mult();
                }
                assert!(g.buy_item(LIFE_ORB, Qty::Max) && g.bp < 1.0);
            }
        }
    }

    #[test]
    fn held_items_do_what_they_say() {
        let d = data();
        let mut g = after(&d, 30);
        g.heroes.iter_mut().for_each(|h| h.level = 50);
        g.bp = 1e6;
        let (dps, gold) = (g.neutral_dps(&d, &g.boosts(&d)), g.gold_mult());
        assert!((g.bp_mult() - 50_001.0).abs() < 1e-6);
        assert_eq!(g.item_bulk(AMULET_COIN, Qty::N(3)), (3.0, 6.0));
        assert!(g.buy_item(AMULET_COIN, Qty::N(10)) && (g.gold_mult() / gold - 2.0).abs() < 1e-9);
        assert_eq!(g.bp, 1e6 - 55.0);
        assert!(g.neutral_dps(&d, &g.boosts(&d)) < dps, "points in hand count, too");
        assert!(g.buy_item(SCOPE_LENS, Qty::N(5)) && (g.critical_mult() - 2.5).abs() < 1e-9);
        assert!(g.buy_item(FOCUS_BAND, Qty::Max) && g.boss_time() > 40.0 && g.boss_time() <= 60.0);
        g.bp = 1e9;
        assert!(g.buy_item(FOCUS_BAND, Qty::Max) && g.boss_time() == 60.0 && !g.buy_item(FOCUS_BAND, Qty::Max), "up to 30 levels");
        assert!(g.buy_item(POWER_HERB, Qty::Max) && (g.berry_time() - 0.4).abs() < 1e-9 && g.plant(0, 0) && (g.patch[0].left - 0.4 * 4.0 * 3600.0).abs() < 1e-6);
        assert!(g.buy_item(SHINY_CHARM, Qty::Max) && g.shiny_luck() == 6.0);
        let found = (0..4096 * 200).filter(|_| g.roll_shiny(1.0)).count();
        assert!((1050..1350).contains(&found), "{found}");
        // Max never costs more than there is, however large the numbers
        for bp in [1.0, 2.0, 3.0, 1e3, 1e9, 1e15, 1e19] {
            for i in 0..ITEMS {
                let mut g = Game { bp, best_ever: 9000, ..Game::default() };
                let (n, price) = g.item_bulk(i, Qty::Max);
                assert!(n >= 1.0 && (price <= bp || n == 1.0));
                assert_eq!(g.buy_item(i, Qty::Max), price <= bp);
                assert!(g.bp >= 0.0);
            }
        }
    }

    // ----- gyms and leagues -----

    #[test]
    fn regions_and_teams_make_sense() {
        let d = data();
        assert_eq!(d.regions.len(), REGIONS);
        for (r, reg) in d.regions.iter().enumerate() {
            assert_eq!(reg.trainers.len(), TRAINERS);
            for (w, t) in reg.trainers.iter().enumerate() {
                assert!((1..=6).contains(&t.team.len()) && t.team.iter().all(|m| m.0 >= 1 && m.0 <= d.region_ends[r]), "{}", t.name);
                assert_eq!(t.kind < 0, w == CHAMPION, "{}", t.name);
                assert!(t.kind < 0 || TYPE_REGION[t.kind as usize] <= r);
                assert!(d.team_hp(r, w).iter().all(|hp| hp.fract() == 0.0 && *hp > 0.0));
            }
            // Evenly spread, inside the region, and all before the league
            let zones: Vec<u32> = (0..GYMS).map(|g| d.gym_zone(r, g)).collect();
            let gaps: Vec<u32> = zones.windows(2).map(|w| w[1] - w[0]).chain([d.region_ends[r] * PER - zones[7]]).collect();
            assert!(zones[0] > d.region_start(r) * PER && gaps.iter().max().unwrap() - gaps.iter().min().unwrap() <= PER, "{gaps:?}");
        }
        assert_eq!((0..GYMS).map(|g| d.gym_zone(0, g)).collect::<Vec<_>>(), vec![170, 340, 500, 670, 840, 1010, 1170, 1340]);
    }

    /// Strong enough to beat anything in one hit.
    fn strong(d: &Data, number: u32) -> Game {
        let mut g = after(d, number);
        g.heroes[0].level = 1;
        g.heroes[0].damage = 1e80;
        g
    }

    fn run(g: &mut Game, d: &Data, until: impl Fn(&Game) -> bool) -> Vec<Event> {
        let mut ev = vec![];
        for _ in 0..100_000 {
            g.step(d, g.next_moment(d), &mut ev);
            if until(g) {
                return ev;
            }
        }
        panic!("it never happened");
    }

    #[test]
    fn a_gym_opens_at_its_zone_and_its_badge_boosts_type_and_team() {
        let d = data();
        let mut g = strong(&d, 15);
        (g.highest, g.zone, g.kills) = (169, 169, 9);
        assert!(!g.can_challenge(&d, 0, 0));
        let ev = run(&mut g, &d, |g| g.highest == 170);
        assert!(ev.contains(&Event::GymOpened { region: 0, who: 0 }));
        assert!(g.can_challenge(&d, 0, 0) && !g.can_challenge(&d, 0, 1) && !g.can_challenge(&d, 1, 0) && !g.can_challenge(&d, 0, GYMS));

        g.auto_advance = false;
        g.medals = MEDALS.iter().map(|m| m.2.len() as u32).collect(); // no new ones on the way
        let (gold, zone, before) = (g.gold, g.zone, g.clone());
        let mut ev = vec![];
        assert!(g.challenge(&d, 0, 0, &mut ev));
        assert_eq!(g.monster.as_ref().unwrap().sp, 73); // Geodude first
        assert!(!g.challenge(&d, 0, 0, &mut ev), "one battle at a time");
        g.go_zone(&d, 5, &mut ev);
        assert_eq!(g.zone, zone, "no walking off during a battle");
        g.step(&d, 1.0, &mut ev);
        assert!(g.monster.as_ref().is_some_and(|m| m.hp == m.max), "nothing happens before it starts");
        let ev = run(&mut g, &d, |g| g.battle.is_none());
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Killed { .. })).count(), 2, "Geodude and Onix");
        let team = &d.regions[0].trainers[0].team;
        let paid: f64 = d.team_hp(0, 0).iter().zip(team).map(|(&hp, m)| (d.gold_for(1510, hp) * before.matchup_gold(&d, m.0 as usize - 1, &before.boosts(&d))).round()).sum();
        assert!(((g.gold - gold) / paid / before.gold_mult() - 1.0).abs() < 1e-6, "gold for each of them");
        assert!(ev.contains(&Event::BattleWon { region: 0, who: 0, first: true }));
        assert!(g.has_badge(0, 0) && !g.can_challenge(&d, 0, 0));
        assert_eq!((g.zone, g.highest, g.monster.as_ref().unwrap().sp), (zone, 170, 16), "back in the zone");
        let b = g.badge_boosts(&d);
        assert_eq!((b.all, b.by_type[12], b.by_type[0]), (1.25, 2.0, 1.0));
    }

    #[test]
    fn the_whole_team_shares_one_timer() {
        let d = data();
        let mut g = strong(&d, 17);
        g.heroes[0].level = 0;
        g.auto_advance = false;
        // Just enough damage to beat Geodude but not Onix as well
        let hp = d.team_hp(0, 0);
        g.heroes[0].level = 1;
        g.heroes[0].damage = (hp[0] / 40.0 / g.dex_mult(&d)).ceil();
        g.challenge(&d, 0, 0, &mut vec![]);
        let mut fought = vec![];
        let ev = {
            let mut ev = vec![];
            while g.battle.is_some() {
                g.step(&d, 1.0 / 60.0, &mut ev);
                if let (Some(b), Some(m)) = (g.battle, &g.monster) {
                    fought.push((b.mon, m.timer));
                }
            }
            ev
        };
        let onix = fought.iter().find(|f| f.0 == 1).unwrap().1;
        assert!(onix < 22.0, "Onix starts with what Geodude left: {onix}");
        assert!(ev.contains(&Event::BattleLost { region: 0, who: 0 }) && !g.has_badge(0, 0));
        assert!(g.can_challenge(&d, 0, 0), "try again as often as you like");
    }

    #[test]
    fn the_league_ends_a_region_and_the_champion_opens_the_next() {
        let d = data();
        let mut g = strong(&d, 150);
        (g.highest, g.zone) = (1510, 1510);
        let ev = run(&mut g, &d, |g| g.kills == 1);
        assert!(ev.contains(&Event::HeroJoined(151)) && ev.contains(&Event::LeagueReached(0)));
        // Mew can be fought again, but there is no way past
        run(&mut g, &d, |g| g.stats.kills > 5.0);
        assert_eq!((g.zone, g.highest, g.at_league(&d)), (1510, 1510, Some(0)));
        assert_eq!(g.heroes.iter().filter(|h| h.number == 151).count(), 1);

        assert!(!g.can_challenge(&d, 0, GYMS), "all 8 badges first");
        g.badges[0] = 0xff;
        assert!(g.can_challenge(&d, 0, GYMS) && !g.can_challenge(&d, 0, GYMS + 1) && !g.can_challenge(&d, 0, CHAMPION));
        g.challenge(&d, 0, GYMS, &mut vec![]);
        let ev = run(&mut g, &d, |g| g.battle.is_none());
        let won: Vec<usize> = ev.iter().filter_map(|e| if let Event::BattleWon { who, .. } = e { Some(*who) } else { None }).collect();
        assert_eq!(won, vec![8, 9, 10, 11, 12]);
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Killed { .. })).count(), 26, "5 + 5 + 5 + 5 + 6");
        assert!(ev.contains(&Event::RegionOpened(1)));
        assert_eq!((g.highest, g.zone, g.at_league(&d)), (1511, 1511, None));
        assert!(!g.can_challenge(&d, 0, GYMS));
        assert!((g.badge_boosts(&d).all / (BADGE_ALL.powi(12) * TROPHY_ALL) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn losing_in_the_league_starts_over_but_keeps_ribbons() {
        let d = data();
        let mut g = after(&d, 151);
        (g.highest, g.zone, g.kills, g.badges[0]) = (1510, 1500, 1, 0xff);
        g.auto_advance = false;
        g.heroes[0].level = 1;
        // Enough for Lorelei, not for Bruno, who has twice the HP
        g.heroes[0].damage = d.team_hp(0, GYMS).iter().sum::<f64>() / 75.0 / g.badge_boosts(&d).all / g.dex_mult(&d);
        g.challenge(&d, 0, GYMS, &mut vec![]);
        let ev = run(&mut g, &d, |g| g.battle.is_none());
        assert!(ev.contains(&Event::BattleLost { region: 0, who: GYMS + 1 }));
        assert!(g.has_badge(0, GYMS) && !g.has_badge(0, GYMS + 1), "Lorelei's Ribbon stays");
        assert!(g.can_challenge(&d, 0, GYMS) && !g.can_challenge(&d, 0, GYMS + 1), "but the run starts over");
        assert_eq!((g.zone, g.highest), (1500, 1510));
        // It gets tired as long as it is what keeps you from going on; other regions do not
        g.stuck = 0.0;
        let fresh = g.team_hp(&d, 0, CHAMPION)[0];
        g.come_back(&d, 86400.0);
        assert!((g.team_hp(&d, 0, CHAMPION)[0] / fresh - 0.98f64.powi(24)).abs() < 1e-3);
        assert!(g.team_hp(&d, 0, 0)[0] < d.team_hp(0, 0)[0] && g.team_hp(&d, 1, 0) == d.team_hp(1, 0));
    }

    #[test]
    fn a_gym_can_be_won_again_once_per_ascension() {
        let d = data();
        let mut g = strong(&d, 40);
        let win = |g: &mut Game| {
            assert!(g.challenge(&d, 0, 0, &mut vec![]));
            let mut ev = vec![];
            while g.battle.is_some() {
                g.step(&d, 0.5, &mut ev);
            }
            ev.iter().find_map(|e| if let Event::BattleWon { first, .. } = e { Some(*first) } else { None }).unwrap()
        };
        assert!(win(&mut g) && g.times_won(0, 0) == 1 && !g.can_challenge(&d, 0, 0), "once per journey");
        let one = g.badge_boosts(&d);
        assert_eq!((one.all, one.by_type[12]), (1.25, 2.0));
        assert!(g.ascend(&d) && g.has_badge(0, 0) && !g.can_challenge(&d, 0, 0), "not before its zone is reached again");
        let mut g = Game { badges: g.badges, again: g.again, ascensions: 1, ..strong(&d, 40) };
        assert!(!win(&mut g) && g.times_won(0, 0) == 2 && !g.can_challenge(&d, 0, 0));
        let two = g.badge_boosts(&d);
        assert_eq!((two.all, two.by_type[12]), (1.25, 3.0), "more for its type, the same for everyone");
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((back.again, back.gyms_done), (g.again, g.gyms_done));
        // Saves from before: closed on the first journey, open again on later ones
        let old = |journeys: u32| {
            let mut v: serde_json::Value = serde_json::from_str(&Game { ascensions: journeys, ..g.clone() }.to_json()).unwrap();
            ["again", "gyms_done", "gyms_again"].iter().for_each(|k| _ = v.as_object_mut().unwrap().remove(*k));
            Game::from_json(&d, &v.to_string()).unwrap()
        };
        assert!(!old(0).can_challenge(&d, 0, 0) && old(1).can_challenge(&d, 0, 0) && old(1).times_won(0, 0) == 1);
    }

    #[test]
    fn the_old_power_herb_gives_its_points_back() {
        let d = data();
        let mut g = after(&d, 40);
        (g.bp, g.items[POWER_HERB]) = (3.0, 3.0); // 5, 8 and 12 points
        let mut v: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
        v.as_object_mut().unwrap().remove("herb_refunded");
        let back = Game::from_json(&d, &v.to_string()).unwrap();
        assert_eq!((back.bp, back.items[POWER_HERB]), (28.0, 0.0));
        let again = Game::from_json(&d, &back.to_json()).unwrap();
        assert_eq!((again.bp, again.items[POWER_HERB]), (28.0, 0.0), "only once");
    }

    #[test]
    fn a_boss_fight_recruits_once() {
        let d = data();
        let mut g = Game::default();
        g.zone = 10;
        g.highest = 10;
        g.auto_advance = false;
        g.heroes[0].level = 100;
        let mut ev = vec![];
        for _ in 0..100 {
            g.step(&d, 0.1, &mut ev);
        }
        assert_eq!(ev.iter().filter(|e| **e == Event::HeroJoined(1)).count(), 1);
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
    fn later_heroes_cost_more() {
        let d = data();
        for n in 0..1025 {
            assert!(d.hero_cost(n + 1) > d.hero_cost(n) && d.hero_cost(n + 1).is_finite(), "hero {}", n + 1);
        }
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
        assert!((g.heroes[1].cost() / (d.hero_cost(1) * 1.07f64.powi(30)) - 1.0).abs() < 1e-9);
        assert!(ev.contains(&Event::Doubled(3)));
    }

    #[test]
    fn level_1000_is_a_big_step_for_every_monster_but_not_for_the_trainer() {
        let d = data();
        let mut g = after(&d, 4);
        g.gold = 1e200;
        let mut ev = vec![];
        for i in [0, 1] {
            let n = MASTER_LEVEL - 1 - g.heroes[i].level;
            assert!(g.buy(i, Qty::N(n), &mut ev));
        }
        ev.clear();
        let was = (g.heroes[0].raw(), g.heroes[1].raw());
        assert!(g.buy(0, Qty::N(1), &mut ev) && !ev.iter().any(|e| matches!(e, Event::Mastered(_))));
        assert!(g.buy(1, Qty::N(1), &mut ev) && ev.contains(&Event::Mastered(3)));
        let up = level_mult(MASTER_LEVEL) / level_mult(MASTER_LEVEL - 1) * 1000.0 / 999.0;
        assert!((g.heroes[1].raw() / was.1 / up - MASTER_BOOST).abs() < 1e-9 && (g.heroes[0].raw() / was.0 / up - 1.0).abs() < 1e-9);
        ev.clear();
        assert!(g.buy(1, Qty::N(100), &mut ev) && !ev.contains(&Event::Mastered(3)), "only once");
    }

    #[test]
    fn every_creature_has_a_page_in_the_pokedex() {
        let d = data();
        assert_eq!((d.about.len(), d.descriptions.len()), (d.dex.len(), d.dex.len()));
        assert!(d.descriptions.iter().all(|t| (20..=130).contains(&t.len())) && d.about.iter().all(|a| a.0.ends_with("Pokémon") && a.1 > 0.0 && a.2 > 0.0));
        assert!(d.descriptions[24].contains("cheeks") && d.descriptions[128].contains("splashes"), "in the right order");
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
    fn a_journey_starts_quickly() {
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
        assert_eq!(g.gold, 1.0);
        let needed: Vec<u32> = [2, 9, 10, 500].map(|zone| Game { zone, ..Game::default() }.kills_needed()).to_vec();
        assert_eq!(needed, [2, 9, 10, 10]);
    }

    #[test]
    fn a_new_game_takes_five_seconds_a_kill() {
        let d = data();
        let mut g = Game::default();
        let mut ev = vec![];
        g.heroes[0].level = 1; // 1 base + 1 from the Trainer, against 10 HP
        g.spawn(&d, &mut ev);
        g.step(&d, 2.5, &mut ev);
        assert!((g.monster.as_ref().unwrap().hp - 5.0).abs() < 1e-9);
        assert!(!ev.iter().any(|e| matches!(e, Event::Killed { .. })));
        g.step(&d, 2.6, &mut ev);
        assert!(ev.iter().any(|e| matches!(e, Event::Killed { .. })));
    }

    #[test]
    fn a_big_creature_takes_30_seconds_then_steps_back_and_stops_auto() {
        let d = data();
        let mut g = Game::default();
        g.zone = 10;
        g.highest = 10;
        let mut ev = vec![];
        g.spawn(&d, &mut ev);
        while !ev.iter().any(|e| matches!(e, Event::BossFailed { auto_was_on: true })) {
            g.step(&d, 1.0 / 60.0, &mut ev);
        }
        assert!((g.stats.seconds - 30.0).abs() < 0.02);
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
            assert_eq!(d.hero_cost(n).fract(), 0.0);
            assert!(g.heroes.iter().all(|h| h.move_price(70).fract() == 0.0));
        }
    }

    #[test]
    fn save_round_trip() {
        let d = data();
        let mut g = after(&d, 4);
        g.gold = 42.0;
        g.heroes[2].level = 7;
        g.heroes[2].known.push(3);
        g.heroes[2].refresh(&d);
        g.badges[0] = 0b101;
        g.battle = Some(Battle { region: 0, who: 1, mon: 1 });
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((back.gold, &back.heroes, back.zone, back.refunded), (42.0, &g.heroes, 41, false));
        assert_eq!((back.badges, back.battle), (g.badges, g.battle));
        // The first version wrote whole numbers as floats
        let floats = g.to_json().replace("\"highest\":41", "\"highest\":41.0");
        assert_eq!(Game::from_json(&d, &floats).unwrap().highest, 41);
        assert!(Game::from_json(&d, "nonsense").is_none());
    }

    #[test]
    fn gold_keeps_its_worth_when_the_balance_changes() {
        let mut d = data();
        let mut g = after(&d, 10);
        g.spawn(&d, &mut vec![]);
        g.gold = 1e12;
        let save = g.to_json();
        assert_eq!(Game::from_json(&d, &save).unwrap().gold, 1e12);
        d.balance.growth[0].1 *= 1.05;
        d.apply_balance();
        let back = Game::from_json(&d, &save).unwrap();
        assert!((back.gold / (1e12 * 1.05f64.powi(91)) - 1.0).abs() < 1e-6);
        assert!((back.gold / back.heroes.last().unwrap().first_cost) / (g.gold / g.heroes.last().unwrap().first_cost) > 0.9);
        assert_eq!(Game::from_json(&d, &back.to_json()).unwrap().gold, back.gold, "only once");
        // Saves from the first hours of version 4 have no note
        let mut bare: serde_json::Value = serde_json::from_str(&save).unwrap();
        assert!(bare.as_object_mut().unwrap().remove("hp_note").is_some());
        let bare = bare.to_string();
        let factor = data().gold_level(101) / first_balance_hp(101);
        assert!((Game::from_json(&data(), &bare).unwrap().gold / (1e12 * factor) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn old_saves_keep_their_zone_and_team() {
        let d = data();
        let v2 = r#"{"version":2,"zone":48,"highest":49,"kills":3,"gold":100.0,"levels":[300,280],"upgrades":[3,0],"auto_advance":true,"monster":null,"stats":{"taps":9,"kills":5,"bosses":4,"gold_earned":1.0,"seconds":2.0}}"#;
        let g = Game::from_json(&d, v2).unwrap();
        assert_eq!((numbers(&g), g.zone, g.highest, g.refunded, g.stats.kills), (vec![0, 3, 4], 48, 49, true, 5.0));
        assert!(g.gold > d.hp_base(48));
        // Version 3, with levels that would be far too strong now
        let v3 = r#"{"version":3.0,"zone":131.0,"highest":131.0,"kills":0.0,"gold":5e25,"heroes":[{"number":0,"level":300,"upgrades":0},{"number":3,"level":600,"upgrades":127}],"skills_unlocked":144,"skills":[{"on":0.0,"wait":3.0}],"auto_advance":false,"monster":null,"stats":{"kills":5,"bosses":4,"gold_earned":1.0,"seconds":2.0}}"#;
        let g = Game::from_json(&d, v3).unwrap();
        assert_eq!((g.zone, g.highest, g.auto_advance, g.heroes.len()), (131, 131, false, after(&d, 13).heroes.len()));
        assert!(g.gold < 10.0 * d.gold_level(131) && g.heroes.iter().all(|h| h.level == 0));
        // Only once
        let again = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((again.gold, again.refunded), (g.gold, false));
        // Beyond Kanto the league comes first
        let far = Game::from_json(&d, &v2.replace("49", "2000")).unwrap();
        assert_eq!((far.highest, far.at_league(&d)), (1510, Some(0)));
    }
}
