//! Erin's First Incremental game rules, with no Godot code in them, so they can be tested with `cargo test`.
//!
//! - Monster HP grows by a fixed factor per zone, set for each stretch of the Pokédex in `data/balance.json`.
//!   The Big creature on every 10th zone has 10x HP and a 30 second timer. Gold per kill is ceil(HP / 10).
//! - Heroes: you start with the Trainer, whose every level also gives the whole team 1%. Beating a Big creature for the first time makes it join you;
//!   if you already have the creature it evolves from, it takes that hero's place and keeps its level and price.
//! - A hero's price grows 7% with each of its own levels, and its damage doubles every 14 of its own levels.
//!   Later heroes cost more and hit harder. Damage also scales with the creature's better attack stat.
//! - Moves are learned (bought) at 10 times the level they have in the real games. Attacks raise that hero's
//!   damage by twice their power in percent; other moves give the whole team 5%.
//! - A hero hits with the better of its types against the creature in front of it.
//! - Type skills: having a hero of a type unlocks that type's skill, which doubles the damage of all
//!   heroes of the type for a while and then recharges. Dark and Steel come with Gen 2, Fairy with Gen 6, and
//!   the Stellar skill, which doubles everyone, with Gen 9.
//! - Each generation is a region with 8 gyms, spread evenly over its zones, and an Elite Four and Champion at
//!   the end. All are fights against a whole team on one timer. Every badge doubles its type and gives
//!   everyone 25%. The next region opens when the Champion is beaten.
//! - Overkill: damage left over after a kill goes on to the next creature of the zone, up to 10 per hit.
//!   It works on Big creatures too once they have been beaten before.
//! - Shinies: only the Big version of a family's final evolution can be shiny, 1 time in 4,096. It has no time
//!   limit. Beating it turns its whole evolution family shiny for good: heroes of the family hit twice as hard,
//!   and the whole team gets 2%.
//! - There is no clicking or tapping on monsters. All damage lands as one hit a second.

use serde::{Deserialize, Serialize};

pub const TYPES: usize = 18;
/// Type skills plus Stellar, which has no creatures and boosts everyone.
pub const SKILLS: usize = 19;
pub const STELLAR: usize = 18;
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
/// A Big creature has this many times the HP of its zone.
pub const BOSS_HP: f64 = 10.0;
/// Seconds to beat a Big creature.
pub const BOSS_TIME: f64 = 30.0;
/// Damage lands as one hit of your full DPS every this many seconds.
pub const HIT_EVERY: f64 = 1.0;
/// Seconds after a monster appears until the first hit (it has just popped in by then).
pub const FIRST_HIT: f64 = 0.25;
/// Seconds a defeated monster stays on screen before the next one appears.
pub const DEATH_TIME: f64 = 0.35;
/// Most creatures one hit can beat: a whole zone's worth.
pub const OVERKILL: u32 = 10;

/// One in this many Big final evolutions is shiny. Must be a power of two (see `roll_shiny`).
pub const SHINY_ODDS: u32 = 4096;
/// Damage of a shiny hero, and the whole team's bonus for every shiny family.
pub const SHINY_BOOST: f64 = 2.0;
pub const SHINY_TEAM: f64 = 1.02;
/// A shiny drops this many times the usual gold.
pub const SHINY_GOLD: f64 = 100.0;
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
/// A hero's first level costs this many kills' worth of gold from the zone where it joins.
pub const HERO_COST_KILLS: f64 = 5.0;
/// A hero's damage per level is DAMAGE_SCALE * cost^DAMAGE_POWER * its attack stat / AVERAGE_ATTACK.
/// The power is below 1 so progress slows down over time. At 0.8 the numbers outgrow f64 before the end of the year.
pub const DAMAGE_SCALE: f64 = 0.6;
pub const DAMAGE_POWER: f64 = 0.75;
pub const AVERAGE_ATTACK: f64 = 84.0;

/// Moves are learned at this many times their level in the real games.
pub const MOVE_LEVELS: u32 = 10;
/// A move costs the hero's level price at that level times this.
pub const MOVE_PRICE: f64 = 10.0;
/// An attack of power P adds P / this to the damage multiplier: power 90 is +180%.
pub const POWER_DIV: f64 = 50.0;
/// Every other move multiplies the whole team's damage by this.
pub const TEAM_MOVE: f64 = 1.05;
/// Pay Day and friends raise gold instead.
pub const GOLD_MOVE: f64 = 1.25;
const GOLD_MOVES: [&str; 3] = ["Pay Day", "Make It Rain", "Happy Hour"];

/// Type skills: how long the boost lasts, how strong it is, and seconds from one use to the next.
pub const SKILL_TIME: f64 = 30.0;
pub const SKILL_BOOST: f64 = 2.0;
pub const SKILL_RECHARGE: f64 = 300.0;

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
/// A badge or ribbon multiplies its type's damage and everyone's damage; a Champion's trophy only everyone's.
pub const BADGE_TYPE: f64 = 2.0;
pub const BADGE_ALL: f64 = 1.25;
pub const TROPHY_ALL: f64 = 2.0;

/// 1: types were the heroes, each with its own price. 2: types with one shared price. 3: creatures as heroes.
/// 4: moves, base stats, gyms and leagues.
pub const SAVE_VERSION: u32 = 4;

pub const TYPE_NAMES: [&str; SKILLS] = [
    "Normal", "Fire", "Water", "Electric", "Grass", "Ice", "Fighting", "Poison", "Ground",
    "Flying", "Psychic", "Bug", "Rock", "Ghost", "Dragon", "Dark", "Steel", "Fairy", "Stellar",
];
pub const TYPE_COLOURS: [&str; SKILLS] = [
    "#828282", "#e4613e", "#3099e1", "#dfbc28", "#439837", "#47c8c8", "#e49021", "#9354cb",
    "#a4733c", "#74aad0", "#e96c8c", "#9f9f28", "#a9a481", "#6f4570", "#576fbc", "#4f4747",
    "#74b0cb", "#e18ce1", "#35ace7",
];
/// The region (0 = Kanto) in which each type first appears.
pub const TYPE_REGION: [usize; SKILLS] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 5, 8];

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
    /// Moves it can learn: hero level needed, and position in `Data::moves`.
    pub learns: Vec<(u32, u16)>,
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
    pub dex: Vec<Creature>,
    pub moves: Vec<Move>,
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
        #[derive(Deserialize)]
        struct RawMoves {
            moves: Vec<(String, f64)>,
            learn: Vec<Vec<(u32, u16)>>,
        }
        let moves: RawMoves = serde_json::from_str(include_str!("../../data/moves.json")).expect("data/moves.json");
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
                    learns: moves.learn[i].iter().map(|&(level, m)| (level * MOVE_LEVELS, m)).collect(),
                }
            })
            .collect();
        let moves = moves
            .moves
            .into_iter()
            .map(|(name, power)| {
                let kind = if GOLD_MOVES.contains(&name.as_str()) {
                    MoveKind::Gold
                } else if power > 0.0 {
                    MoveKind::Attack(1.0 + power / POWER_DIV)
                } else {
                    MoveKind::Team
                };
                Move { name, kind }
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
        let mut d = Data { dex, moves, chart, regions, balance, region_ends: [151, 251, 386, 493, 649, 721, 809, 905, 1025], curve: vec![], finals: vec![false], final_of_family: vec![0] };
        for n in 1..=d.dex.len() as u32 {
            d.finals.push(!d.dex.iter().any(|c| c.evolves_from == n));
        }
        for c in &d.dex {
            let last = (1..=d.dex.len()).find(|&n| d.finals[n] && d.dex[n - 1].family == c.family).unwrap();
            d.final_of_family.push(last as u32);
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

    /// Price of the first level of a hero that joined as creature `number`.
    pub fn hero_cost(&self, number: u32) -> f64 {
        if number == TRAINER {
            TRAINER_COST
        } else {
            (HERO_COST_KILLS * self.hp_base(number * PER) / GOLD_DIV).ceil()
        }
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

/// Zones 1 to 10 have their own curve, so the very start is quick.
fn first_zones_hp(zone: u32) -> f64 {
    let z = zone as f64;
    10.0 * (z - 1.0 + 1.4f64.powf(z - 1.0))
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
    #[serde(default)]
    pub shiny: bool,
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

impl Hero {
    pub fn new(d: &Data, number: u32) -> Hero {
        let mut h = Hero {
            number,
            joined_as: number,
            level: 0,
            known: vec![],
            shiny: false,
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
            Some(c) => (DAMAGE_SCALE * self.first_cost.powf(DAMAGE_POWER) * c.attack / AVERAGE_ATTACK).ceil(),
        };
        (self.mult, self.team_moves, self.gold_moves) = (1.0, 0, 0);
        for &m in &self.known {
            match d.moves[m as usize].kind {
                MoveKind::Attack(x) => self.mult *= x,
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

    /// The same at another level.
    pub fn raw_at(&self, level: u32) -> f64 {
        self.damage * level as f64 * level_mult(level) * self.mult * if self.shiny { SHINY_BOOST } else { 1.0 }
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
    /// On a timer: a Big creature or one of a trainer's team.
    pub boss: bool,
    pub sp: usize,
    /// Seconds left on the timer.
    pub timer: f64,
    /// Above 0 while the defeat animation plays.
    pub dead: f64,
    /// Seconds until the next hit lands.
    #[serde(default)]
    pub next_hit: f64,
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
    /// `count` is above 1 when overkill beat several at once; the gold is for all of them.
    Killed { gold: f64, boss: bool, count: u32 },
    ShinyAppeared(u32),
    /// `first` = its family was not shiny yet, and is now.
    ShinyBeaten { number: u32, first: bool },
    /// The player passed a zone for the first time; holds the new highest zone.
    ZoneOpened(u32),
    HeroJoined(u32),
    HeroEvolved { from: u32, to: u32 },
    SkillUnlocked(usize),
    BossFailed { auto_was_on: bool },
    /// This hero's damage doubled.
    Doubled(u32),
    GymOpened { region: usize, who: usize },
    /// The region's last Big creature is beaten; only the league stands in the way now.
    LeagueReached(usize),
    BattleStarted { region: usize, who: usize },
    /// `first` is false for Elite Four members beaten on an earlier try.
    BattleWon { region: usize, who: usize, first: bool },
    BattleLost { region: usize, who: usize },
    RegionOpened(usize),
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
    /// Bit t set = the skill of type t is unlocked.
    #[serde(default)]
    pub skills_unlocked: u32,
    #[serde(default)]
    pub skills: [Skill; SKILLS],
    /// For each region, bit w set = trainer w is beaten and their badge earned.
    #[serde(default)]
    pub badges: [u16; REGIONS],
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
    /// A zone and its HP when this was saved. If the balance has changed since, `from_json` changes the gold
    /// by the same factor, so it buys about as much as before.
    #[serde(default)]
    pub hp_note: Option<(u32, f64)>,
    /// Set when loading an old save turned its levels back into gold, so the screen can say so.
    #[serde(skip)]
    pub refunded: bool,
}

fn first_random() -> u32 {
    0x9e37_79b9
}

impl Default for Game {
    fn default() -> Self {
        let trainer = Hero {
            number: TRAINER,
            joined_as: TRAINER,
            level: 0,
            known: vec![],
            shiny: false,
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
            skills_unlocked: 0,
            skills: [Skill::default(); SKILLS],
            badges: [0; REGIONS],
            battle: None,
            shinies: vec![],
            random: first_random(),
            next: None,
            auto_advance: true,
            monster: None,
            stats: Stats::default(),
            hp_note: Some((1, first_zones_hp(1))),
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

/// Damage multipliers that come from the whole team: the Trainer, moves, badges and running skills.
#[derive(Clone, Copy, Debug)]
pub struct Boosts {
    pub all: f64,
    pub by_type: [f64; TYPES],
}

impl Boosts {
    pub fn of(&self, types: &[usize]) -> f64 {
        types.iter().map(|&t| self.by_type[t]).product::<f64>() * self.all
    }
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

    /// Hero level at which hero `i` can learn move `m`, if it can.
    pub fn move_level(&self, data: &Data, i: usize, m: u16) -> Option<u32> {
        self.heroes.get(i)?.learns(data).iter().find(|l| l.1 == m).map(|l| l.0)
    }

    pub fn can_learn(&self, data: &Data, i: usize, m: u16) -> bool {
        self.move_level(data, i, m).is_some_and(|level| {
            let h = &self.heroes[i];
            !h.knows(m) && h.level >= level && self.gold >= h.move_price(level)
        })
    }

    pub fn learn(&mut self, data: &Data, i: usize, m: u16) -> bool {
        if !self.can_learn(data, i, m) {
            return false;
        }
        let level = self.move_level(data, i, m).unwrap();
        self.gold -= self.heroes[i].move_price(level);
        self.heroes[i].known.push(m);
        self.heroes[i].refresh(data);
        true
    }

    /// Creature `number` joins after its Big version is beaten for the first time. It takes the place of the
    /// creature it evolves from, keeping the level, price and moves.
    fn recruit(&mut self, data: &Data, number: u32, ev: &mut Vec<Event>) {
        if self.heroes.iter().any(|h| h.number == number) {
            return;
        }
        let c = &data.dex[number as usize - 1];
        match self.heroes.iter_mut().find(|h| c.evolves_from != 0 && h.number == c.evolves_from) {
            Some(h) => {
                h.number = number;
                h.refresh(data);
                ev.push(Event::HeroEvolved { from: c.evolves_from, to: number });
            }
            None => {
                let mut h = Hero::new(data, number);
                h.shiny = self.shinies.contains(&c.family);
                self.heroes.push(h);
                ev.push(Event::HeroJoined(number));
            }
        }
        for &t in &c.types {
            self.unlock_skill(t, ev);
        }
    }

    // ----- type skills -----

    fn unlock_skill(&mut self, t: usize, ev: &mut Vec<Event>) {
        if self.skills_unlocked >> t & 1 == 0 {
            self.skills_unlocked |= 1 << t;
            ev.push(Event::SkillUnlocked(t));
        }
    }

    pub fn skill_unlocked(&self, t: usize) -> bool {
        t < SKILLS && self.skills_unlocked >> t & 1 == 1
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

    // ----- shinies -----

    fn random(&mut self) -> u32 {
        let mut x = self.random;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.random = x;
        x
    }

    /// Stir some outside luck in, so two games never see the same shinies.
    pub fn stir_random(&mut self, seed: u32) {
        self.random = (self.random ^ seed).max(1);
        self.random();
    }

    fn roll_shiny(&mut self) -> bool {
        self.random() >> (32 - SHINY_ODDS.trailing_zeros()) == 0
    }

    pub fn is_shiny(&self, data: &Data, number: u32) -> bool {
        data.creature(number).is_some_and(|c| self.shinies.contains(&c.family))
    }

    /// A shiny was beaten: its whole family turns shiny. False if it already was.
    pub fn catch_shiny(&mut self, data: &Data, number: u32) -> bool {
        let family = data.dex[number as usize - 1].family;
        if self.shinies.contains(&family) {
            return false;
        }
        self.shinies.push(family);
        for h in &mut self.heroes {
            h.shiny |= data.creature(h.number).is_some_and(|c| c.family == family);
        }
        true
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

    /// What all badges together do: everyone's multiplier and each type's.
    pub fn badge_boosts(&self, data: &Data) -> Boosts {
        let mut b = Boosts { all: 1.0, by_type: [1.0; TYPES] };
        for (r, region) in data.regions.iter().enumerate().filter(|(r, _)| self.badges[*r] != 0) {
            for (w, t) in region.trainers.iter().enumerate().filter(|(w, _)| self.has_badge(r, *w)) {
                if w == CHAMPION {
                    b.all *= TROPHY_ALL;
                } else {
                    b.all *= BADGE_ALL;
                    if t.kind >= 0 {
                        b.by_type[t.kind as usize] *= BADGE_TYPE;
                    }
                }
            }
        }
        b
    }

    /// True when the region's last Big creature is beaten and only its league is left. Holds the region.
    pub fn at_league(&self, data: &Data) -> Option<usize> {
        data.league_after(self.highest).filter(|_| self.kills >= 1)
    }

    /// Whether this trainer can be challenged now. The league always starts with its first member.
    pub fn can_challenge(&self, data: &Data, r: usize, who: usize) -> bool {
        if self.battle.is_some() || r >= REGIONS {
            return false;
        }
        if who < GYMS {
            !self.has_badge(r, who) && self.highest >= data.gym_zone(r, who)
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

    fn start_battle(&mut self, data: &Data, r: usize, who: usize, ev: &mut Vec<Event>) {
        self.battle = Some(Battle { region: r, who, mon: 0 });
        ev.push(Event::BattleStarted { region: r, who });
        self.spawn_opponent(data, battle_time(who), BATTLE_INTRO, ev);
    }

    /// Give up a trainer battle and go back to the zone.
    pub fn leave_battle(&mut self, data: &Data, ev: &mut Vec<Event>) {
        if let Some(b) = self.battle.take() {
            ev.push(Event::BattleLost { region: b.region, who: b.who });
            self.spawn(data, ev);
        }
    }

    fn spawn_opponent(&mut self, data: &Data, timer: f64, intro: f64, ev: &mut Vec<Event>) {
        let b = self.battle.unwrap();
        let hp = data.team_hp(b.region, b.who)[b.mon];
        self.monster = Some(Monster {
            hp,
            max: hp,
            gold: (hp / GOLD_DIV).ceil().max(1.0),
            boss: true,
            sp: data.regions[b.region].trainers[b.who].team[b.mon].0 as usize - 1,
            timer,
            dead: 0.0,
            next_hit: FIRST_HIT,
            intro,
            shiny: false,
        });
        ev.push(Event::Spawned);
    }

    /// One of the trainer's creatures is beaten: the next one, or the win.
    fn next_opponent(&mut self, data: &Data, ev: &mut Vec<Event>) {
        let Battle { region: r, who, mon } = self.battle.unwrap();
        if mon + 1 < data.regions[r].trainers[who].team.len() {
            self.battle.as_mut().unwrap().mon += 1;
            let timer = self.monster.as_ref().map_or(0.0, |m| m.timer);
            return self.spawn_opponent(data, timer, 0.0, ev);
        }
        let first = !self.has_badge(r, who);
        self.badges[r] |= 1 << who;
        ev.push(Event::BattleWon { region: r, who, first });
        if (GYMS..CHAMPION).contains(&who) {
            return self.start_battle(data, r, who + 1, ev);
        }
        self.battle = None;
        if who == CHAMPION {
            self.open_next_zone(data, ev);
            if r + 1 < REGIONS {
                ev.push(Event::RegionOpened(r + 1));
            }
            if r + 1 == TYPE_REGION[STELLAR] {
                self.unlock_skill(STELLAR, ev);
            }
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
        b.all *= self.trainer_mult();
        b.all *= SHINY_TEAM.powi(self.shinies.len() as i32);
        b.all *= TEAM_MOVE.powi(self.heroes.iter().map(|h| h.team_moves).sum());
        for t in 0..TYPES {
            if self.skills[t].on > 0.0 {
                b.by_type[t] *= SKILL_BOOST;
            }
        }
        if self.skills[STELLAR].on > 0.0 {
            b.all *= SKILL_BOOST;
        }
        b
    }

    pub fn gold_mult(&self) -> f64 {
        GOLD_MOVE.powi(self.heroes.iter().map(|h| h.gold_moves).sum())
    }

    /// Damage per second of hero `i` with every boost, before effectiveness.
    pub fn hero_dps(&self, data: &Data, i: usize) -> f64 {
        let h = &self.heroes[i];
        h.raw() * self.boosts(data).of(data.creature(h.number).map_or(&[], |c| &c.types))
    }

    /// Damage hero `i` would gain from one more level, before effectiveness.
    pub fn next_level_gain(&self, data: &Data, i: usize) -> f64 {
        let h = &self.heroes[i];
        let mut up = h.clone();
        up.level += 1;
        (up.raw() - h.raw()) * self.boosts(data).of(data.creature(h.number).map_or(&[], |c| &c.types))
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
        self.dps_with(data, sp, &self.boosts(data))
    }

    pub fn dps_with(&self, data: &Data, sp: usize, b: &Boosts) -> f64 {
        let eff: [f64; TYPES] = std::array::from_fn(|t| data.effectiveness(t, sp));
        let mut heroes = 0.0;
        for h in self.heroes.iter().filter(|h| h.level > 0) {
            heroes += h.raw()
                * match data.creature(h.number) {
                    None => 1.0,
                    Some(c) => {
                        let (mut e, mut m) = (0.0f64, 1.0);
                        for &t in &c.types {
                            e = e.max(eff[t]);
                            m *= b.by_type[t];
                        }
                        e * m
                    }
                };
        }
        BASE_DPS + heroes * b.all
    }

    // ----- fighting -----

    /// Put the zone's creature on screen.
    pub fn spawn(&mut self, data: &Data, ev: &mut Vec<Event>) {
        self.hp_note = Some((self.highest, data.hp_base(self.highest)));
        let z = self.zone;
        let boss = is_boss(z);
        let hp = (data.hp_base(z) * if boss { BOSS_HP } else { 1.0 }).ceil();
        let (shiny, carry) = match self.next.take().filter(|n| n.zone == z) {
            Some(n) => (n.shiny, n.carry),
            None => (data.can_be_shiny(z) && self.roll_shiny(), 0.0),
        };
        self.monster = Some(Monster {
            hp: hp - carry,
            max: hp,
            gold: (hp / GOLD_DIV).ceil().max(1.0),
            boss,
            sp: data.dex_of(z),
            timer: if boss { BOSS_TIME } else { 0.0 },
            dead: 0.0,
            next_hit: FIRST_HIT,
            intro: if shiny { SHINY_INTRO } else { 0.0 },
            shiny,
        });
        ev.push(Event::Spawned);
        if shiny {
            ev.push(Event::ShinyAppeared(data.dex_of(z) as u32 + 1));
        }
    }

    fn hit(&mut self, data: &Data, dmg: f64, ev: &mut Vec<Event>) {
        let gold_mult = self.gold_mult();
        let Some(m) = self.monster.as_mut() else { return };
        if m.dead > 0.0 {
            return;
        }
        let mut left = dmg - m.hp;
        m.hp -= dmg;
        ev.push(Event::Hit(dmg));
        if m.hp > 0.0 {
            return;
        }
        m.hp = 0.0;
        m.dead = DEATH_TIME;
        let (each, boss, number, shiny, max) = ((m.gold * gold_mult).round(), m.boss, m.sp as u32 + 1, m.shiny, m.max);
        let mut count = 1;
        if self.battle.is_none() {
            // Overkill: what is left of the hit goes on to the next ones, until it runs out, the zone is
            // cleared, or a shiny steps in (it always gets its own entrance).
            let most = match (self.zone == self.highest, boss) {
                (true, false) => OVERKILL.min(KILLS_NEEDED - self.kills),
                (true, true) if self.kills == 0 => 1, // a Big creature never beaten before
                _ => OVERKILL,
            };
            let can_be_shiny = data.can_be_shiny(self.zone);
            while count < most {
                let shiny = can_be_shiny && self.roll_shiny();
                if shiny || left < max {
                    self.next = Some(Next { zone: self.zone, shiny, carry: if shiny { 0.0 } else { left } });
                    break;
                }
                left -= max;
                count += 1;
            }
        }
        let gold = each * (count - 1) as f64 + if shiny { each * SHINY_GOLD } else { each };
        self.gold += gold;
        self.stats.gold_earned += gold;
        self.stats.kills += count as u64;
        ev.push(Event::Killed { gold, boss, count });
        if shiny {
            let first = self.catch_shiny(data, number);
            ev.push(Event::ShinyBeaten { number, first });
        }
        if self.battle.is_some() || self.zone != self.highest {
            return;
        }
        if !boss {
            self.kills += count;
            if self.kills >= KILLS_NEEDED {
                self.open_next_zone(data, ev);
            }
        } else if let Some(r) = data.league_after(self.zone) {
            // The end of a region: the creature joins, but the way on is through the league.
            if self.kills == 0 {
                self.kills = 1;
                self.stats.bosses += 1;
                self.recruit(data, number, ev);
                ev.push(Event::LeagueReached(r));
            }
        } else {
            self.stats.bosses += 1;
            self.open_next_zone(data, ev);
            self.recruit(data, number, ev);
        }
    }

    fn open_next_zone(&mut self, data: &Data, ev: &mut Vec<Event>) {
        self.highest += 1;
        self.kills = 0;
        ev.push(Event::ZoneOpened(self.highest));
        let r = data.region_of(self.highest);
        for who in (0..GYMS).filter(|&w| data.gym_zone(r, w) == self.highest) {
            ev.push(Event::GymOpened { region: r, who });
        }
    }

    /// Advance time by `dt` seconds.
    pub fn step(&mut self, data: &Data, dt: f64, ev: &mut Vec<Event>) {
        self.stats.seconds += dt;
        self.pass_skill_time(dt);
        if self.monster.is_none() {
            self.spawn(data, ev);
        }
        let m = self.monster.as_mut().unwrap();
        if m.intro > 0.0 {
            m.intro = (m.intro - dt).max(0.0);
            return;
        }
        if m.dead > 0.0 {
            m.dead -= dt;
            if m.dead <= 0.0 {
                m.dead = 0.0;
                if self.battle.is_some() {
                    return self.next_opponent(data, ev);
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
        m.next_hit -= dt;
        // The small margin keeps rounding errors in the countdown from delaying a hit by a frame.
        if m.next_hit <= 1e-9 {
            m.next_hit += HIT_EVERY;
            let dps = self.dps(data);
            self.hit(data, dps, ev);
        }
        let m = self.monster.as_mut().unwrap();
        if m.dead == 0.0 && m.boss {
            if m.timer <= 1e-9 {
                if self.battle.is_some() {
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
    }

    /// Seconds until the next thing happens (a hit, a spawn, a timer or skill running out).
    /// Stepping by exactly this much plays the game correctly and very fast; the bot uses it.
    pub fn next_moment(&self) -> f64 {
        let Some(m) = &self.monster else { return 0.0 };
        if m.intro > 0.0 {
            return m.intro;
        }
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
        if z != self.zone && self.battle.is_none() {
            self.zone = z;
            self.spawn(data, ev);
        }
    }

    /// Gold and seconds per kill when farming in `zone` with your current damage.
    pub fn farm(&self, data: &Data, zone: u32) -> (f64, f64) {
        self.farm_with(data, zone, self.dps_against(data, data.dex_of(zone)))
    }

    pub fn farm_with(&self, data: &Data, zone: u32, dps: f64) -> (f64, f64) {
        let mut hp = data.hp_base(zone).ceil();
        let big = (data.hp_base(zone) * BOSS_HP).ceil();
        if is_boss(zone) && dps * BOSS_TIME / HIT_EVERY >= big {
            hp = big; // one that cannot be beaten in time counts as the zone's normal creatures
        }
        let gold = ((hp / GOLD_DIV).ceil().max(1.0) * self.gold_mult()).round();
        // No damage is wasted until a hit beats OVERKILL creatures, so averages are exact in the long run.
        let kills = dps / hp;
        let first = FIRST_HIT + DEATH_TIME;
        (gold, if kills >= 1.0 { first / kills.min(OVERKILL as f64) } else { (1.0 / kills - 1.0) * HIT_EVERY + first })
    }

    /// Seconds to beat `need` creatures in a row in `zone`, played out hit by hit.
    fn clear_time(&self, data: &Data, zone: u32, dps: f64, need: u32) -> f64 {
        let hp = data.hp_base(zone).ceil();
        let (mut time, mut left, mut done) = (FIRST_HIT, hp, 0);
        loop {
            if dps < left {
                left -= dps;
                time += HIT_EVERY;
                continue;
            }
            let mut over = dps - left;
            let mut count = 1;
            while count < OVERKILL && done + count < need && over >= hp {
                over -= hp;
                count += 1;
            }
            done += count;
            time += DEATH_TIME;
            if done >= need {
                return time;
            }
            left = if count == OVERKILL { hp } else { hp - over };
            time += FIRST_HIT;
        }
    }

    /// Gold earned while away: current DPS against the creatures in this zone, capped at 24 hours.
    pub fn offline_gold(&self, data: &Data, seconds: f64) -> f64 {
        let (gold, _) = self.farm(data, self.zone);
        self.offline_kills(data, seconds) * gold
    }

    fn offline_kills(&self, data: &Data, seconds: f64) -> f64 {
        (seconds.clamp(0.0, 24.0 * 3600.0) / self.farm(data, self.zone).1).floor()
    }

    /// Time away: gold, and maybe a shiny if you were fighting a Big final evolution. Returns the gold, and the shiny's
    /// number if its family is newly shiny.
    pub fn come_back(&mut self, data: &Data, seconds: f64) -> (f64, Option<u32>) {
        self.pass_skill_time(seconds);
        let gold = self.offline_gold(data, seconds);
        let missed_all = (1.0 - 1.0 / SHINY_ODDS as f64).powf(self.offline_kills(data, seconds));
        self.gold += gold;
        self.stats.gold_earned += gold;
        let number = data.dex_of(self.zone) as u32 + 1;
        let met = self.random() as f64 / u32::MAX as f64 >= missed_all && data.can_be_shiny(self.zone);
        (gold, (met && self.catch_shiny(data, number)).then_some(number))
    }

    /// Clear the best zone (a normal one) in one go with the current damage, for the bot. Returns the seconds it takes.
    pub fn sweep_zone(&mut self, data: &Data, dps: f64, ev: &mut Vec<Event>) -> f64 {
        let gold = self.farm_with(data, self.highest, dps).0;
        let time = self.clear_time(data, self.highest, dps, KILLS_NEEDED - self.kills);
        self.earn(gold * (KILLS_NEEDED - self.kills) as f64, time);
        self.open_next_zone(data, ev);
        self.zone = self.highest;
        self.monster = None;
        time
    }

    /// Let time pass while farming, for the bot.
    pub fn earn(&mut self, gold: f64, seconds: f64) {
        self.gold += gold;
        self.stats.gold_earned += gold;
        self.stats.seconds += seconds;
        self.pass_skill_time(seconds);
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
        g.heroes.retain(|h| h.number as usize <= data.dex.len() && h.joined_as as usize <= data.dex.len());
        if !g.heroes.iter().any(|h| h.number == TRAINER) {
            g.heroes.insert(0, Hero::new(data, TRAINER));
        }
        g.random = g.random.max(1);
        for h in &mut g.heroes {
            h.shiny = data.creature(h.number).is_some_and(|c| g.shinies.contains(&c.family));
            h.known.retain(|&m| (m as usize) < data.moves.len());
            h.refresh(data);
        }
        g.highest = g.highest.max(1);
        g.zone = g.zone.clamp(1, g.highest);
        let (zone, was) = g.hp_note.unwrap_or((g.highest, first_balance_hp(g.highest)));
        let now = data.hp_base(zone.max(1));
        if (now / was - 1.0).abs() > 1e-6 {
            g.gold = (g.gold * now / was).round();
            if g.battle.is_none() {
                g.monster = None; // it still had the old HP
            }
        }
        g.hp_note = Some((g.highest, data.hp_base(g.highest)));
        let fits = |b: &Battle| b.region < REGIONS && b.who < TRAINERS && b.mon < data.regions[b.region].trainers[b.who].team.len();
        if g.battle.as_ref().is_some_and(|b| !fits(b)) || g.monster.as_ref().is_some_and(|m| m.sp >= data.dex.len()) {
            g.battle = None;
            g.monster = None;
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

/// HP in the first hours of version 4 (2026-12-26), whose saves have no `hp_note`.
fn first_balance_hp(zone: u32) -> f64 {
    let past = |from: u32, to: u32| (zone.clamp(from, to) - from) as i32;
    first_zones_hp(zone.min(PER)) * 1.2357f64.powi(past(10, 170)) * 1.0648f64.powi(past(170, 670)) * 1.0238f64.powi(past(670, 1510))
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
    fn evolving_keeps_level_price_and_moves_and_hits_harder() {
        let d = data();
        let mut g = after(&d, 1);
        g.heroes[1].level = 100;
        g.gold = 1e30;
        let vine_whip = g.heroes[1].learns(&d).iter().find(|l| d.moves[l.1 as usize].name == "Leech Seed").unwrap().1;
        assert!(g.learn(&d, 1, vine_whip));
        let (before, price) = (g.hero_dps(&d, 1), g.heroes[1].cost());
        g.recruit(&d, 2, &mut vec![]);
        let h = &g.heroes[1];
        assert_eq!((h.number, h.joined_as, h.level, h.known.clone(), h.cost()), (2, 1, 100, vec![vine_whip], price));
        // Ivysaur's best attack stat is 80 to Bulbasaur's 65
        assert!((g.hero_dps(&d, 1) / before - 80.0 / 65.0).abs() < 0.02);
    }

    #[test]
    fn a_late_evolution_does_not_break_the_balance() {
        // Golbat is number 42 and Crobat 169: keeping the level must not come with number 169's base damage.
        let d = data();
        let mut g = after(&d, 168);
        let i = g.heroes.iter().position(|h| h.number == 42).unwrap();
        g.heroes[i].level = 900;
        let before = g.hero_dps(&d, i);
        g.recruit(&d, 169, &mut vec![]);
        assert_eq!(g.heroes[i].number, 169);
        assert!(g.hero_dps(&d, i) / before < 2.0);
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
        // Power 40: +80% for Charmander only
        assert!((g.hero_dps(&d, 2) / own - 1.8).abs() < 1e-9 && g.hero_dps(&d, 1) == other);
        // Leer is not an attack: +5% for the whole team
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
        g.heroes[0].damage = (dps - BASE_DPS) / g.trainer_mult();
        assert_eq!(g.dps_against(d, d.dex_of(zone)), dps);
        g
    }

    /// Step until something was beaten; returns how many, and the gold.
    fn next_kill(g: &mut Game, d: &Data) -> (u32, f64) {
        loop {
            let mut ev = vec![];
            g.step(d, g.next_moment(), &mut ev);
            if let Some(Event::Killed { gold, count, .. }) = ev.iter().find(|e| matches!(e, Event::Killed { .. })) {
                return (*count, *gold);
            }
        }
    }

    #[test]
    fn overkill_damage_goes_on_to_the_next_creature() {
        let d = data();
        let hp = d.hp_base(3).ceil(); // 40
        let gold = (hp / 10.0).ceil();
        // Two and a half creatures a hit: 2, then the half carries over and makes it 3
        let mut g = with_dps(&d, 3, 20, hp * 2.5);
        assert_eq!(next_kill(&mut g, &d), (2, 2.0 * gold));
        g.step(&d, g.next_moment(), &mut vec![]);
        let m = g.monster.as_ref().unwrap();
        assert_eq!((m.hp, m.max), (hp / 2.0, hp), "the next one is already hurt");
        assert_eq!(next_kill(&mut g, &d), (3, 3.0 * gold));
        // Never more than 10 at once, however strong the hit
        let mut g = with_dps(&d, 3, 20, hp * 1e6);
        assert_eq!(next_kill(&mut g, &d), (10, 10.0 * gold));
        assert_eq!(g.stats.kills, 10);
    }

    #[test]
    fn overkill_stops_at_the_end_of_the_zone_and_spares_big_ones() {
        let d = data();
        let mut g = with_dps(&d, 9, 9, d.hp_base(9).ceil() * 1e3);
        g.auto_advance = true;
        g.kills = 7;
        assert_eq!(next_kill(&mut g, &d).0, 3, "only 3 were left in the zone");
        assert_eq!((g.highest, g.kills), (10, 0));
        g.step(&d, g.next_moment(), &mut vec![]);
        let m = g.monster.as_ref().unwrap();
        assert!(m.boss && m.hp == m.max, "the Big one starts at full health");
        assert_eq!(next_kill(&mut g, &d).0, 1, "a first win counts once");
        // Beaten before, Big ones can be farmed like any other
        g.auto_advance = false;
        g.go_zone(&d, 10, &mut vec![]);
        let hp = (d.hp_base(10) * BOSS_HP).ceil();
        g.heroes[0].damage = hp * 3.0 / g.trainer_mult();
        assert_eq!(next_kill(&mut g, &d), (3, 3.0 * (hp / 10.0).ceil()));
        assert_eq!(g.heroes.len(), 2, "Bulbasaur joined once");
    }

    #[test]
    fn farming_numbers_match_real_play() {
        // The bot, and gold while away, rely on `farm`: compare it with playing every hit.
        let d = data();
        for (zone, per_hit) in [25, 30].iter().flat_map(|&z| [0.13, 0.5, 0.9, 1.0, 1.7, 3.3, 9.9, 25.0].map(|x| (z, x))) {
            let hp = (d.hp_base(zone) * if is_boss(zone) { BOSS_HP } else { 1.0 }).ceil();
            let mut g = with_dps(&d, zone, 60, (hp * per_hit).round());
            let (gold, time) = g.farm(&d, zone);
            let mut t = 0.0;
            while g.stats.kills < 3000 {
                let dt = g.next_moment();
                g.random = 1 << 31; // no shinies in this test
                g.step(&d, dt, &mut vec![]);
                t += dt;
            }
            let (kills, earned) = (g.stats.kills as f64, g.stats.gold_earned);
            assert!((t / kills / time - 1.0).abs() < 0.05, "zone {zone}, {per_hit} a hit: {} s a kill, expected {time}", t / kills);
            assert!((earned / kills / gold - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn about_one_in_4096_is_shiny() {
        let mut g = Game::default();
        g.stir_random(12345);
        let n = 4_096_000;
        let found = (0..n).filter(|_| g.roll_shiny()).count();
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
        let one = ((d.hp_base(30) * BOSS_HP).ceil() / 10.0).ceil();
        let mut others = 0;
        while !ev.iter().any(|e| matches!(e, Event::ShinyBeaten { .. })) {
            g.step(&d, g.next_moment(), &mut ev);
        }
        if let Some(Event::Killed { count, .. }) = ev.iter().find(|e| matches!(e, Event::Killed { .. })) {
            others = count - 1;
        }
        assert!(ev.contains(&Event::ShinyBeaten { number: 3, first: true }));
        assert_eq!(g.gold, one * (SHINY_GOLD + others as f64), "a hundredfold, and ordinary gold for any overkill");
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
        assert!(g.heroes.last().unwrap().shiny && g.heroes.last().unwrap().number == 17);
        // Saved and loaded
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((&back.shinies, &back.heroes, back.random), (&g.shinies, &g.heroes, g.random));
    }

    #[test]
    fn only_big_final_evolutions_can_be_shiny() {
        let d = data();
        let zones: Vec<u32> = (1..=180).filter(|&z| d.can_be_shiny(z)).collect();
        // Venusaur, Charizard, Blastoise, Butterfree, Beedrill, Pidgeot
        assert_eq!(zones, vec![30, 60, 90, 120, 150, 180]);
        assert_eq!((d.hunt_zone(1), d.hunt_zone(18), d.hunt_zone(150)), (30, 180, 1500));
        // Golbat still evolves, in the next generation; Eevee's first evolution is Vaporeon
        assert_eq!((d.hunt_zone(41), d.hunt_zone(133)), (1690, 1340));
        // Every family can be found somewhere
        assert!((1..=1025).all(|n| d.can_be_shiny(d.hunt_zone(n)) && d.dex[d.family_final(n) as usize - 1].family == d.dex[n as usize - 1].family));
        // However many normal creatures or Big Ivysaurs you beat, none is shiny
        for zone in [5, 20] {
            let mut g = with_dps(&d, zone, 60, (d.hp_base(zone) * 1e6).round());
            let mut ev = vec![];
            while g.stats.kills < 100_000 {
                g.step(&d, g.next_moment(), &mut ev);
            }
            assert!(!ev.iter().any(|e| matches!(e, Event::ShinyAppeared(_))) && g.shinies.is_empty());
        }
        // Big Venusaur: about 1 in 4,096
        let mut g = with_dps(&d, 30, 60, (d.hp_base(30) * 1e6).round());
        let mut ev = vec![];
        while g.stats.kills < 200_000 {
            g.step(&d, g.next_moment(), &mut ev);
            ev.retain(|e| matches!(e, Event::ShinyAppeared(_)));
        }
        assert!((25..75).contains(&ev.len()), "{} in 200,000", ev.len());
    }

    #[test]
    fn a_shiny_has_no_time_limit() {
        let d = data();
        let hp = (d.hp_base(30) * BOSS_HP).ceil();
        let mut g = with_dps(&d, 30, 30, (hp / 50.0).ceil()); // 50 seconds, too slow for a normal Big one
        g.next = Some(Next { zone: 30, shiny: true, carry: 0.0 });
        let mut ev = vec![];
        while g.highest == 30 {
            g.step(&d, g.next_moment(), &mut ev);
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
            !t.roll_shiny() && !t.roll_shiny() && t.roll_shiny()
        });
        g.random = seed.unwrap();
        assert_eq!(next_kill(&mut g, &d).0, 3);
        let mut ev = vec![];
        g.step(&d, g.next_moment(), &mut ev);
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
    fn time_away_pays_gold_and_can_find_a_shiny() {
        let d = data();
        let hp = (d.hp_base(30) * BOSS_HP).ceil();
        let mut g = with_dps(&d, 30, 60, hp * 100.0);
        let (gold, shiny) = g.come_back(&d, 24.0 * 3600.0);
        // 10 kills every 0.6 seconds for a day is over a million kills
        assert_eq!((gold, shiny), (1_440_000.0 * (hp / 10.0).ceil(), Some(3)));
        assert_eq!(g.come_back(&d, 24.0 * 3600.0).1, None, "already shiny");
        // A few minutes hardly ever find one
        let found = (1..2000).filter(|&s| {
            let mut g = with_dps(&d, 30, 60, hp);
            g.random = s * 7919;
            g.random();
            g.come_back(&d, 60.0).1.is_some()
        });
        assert!((20..80).contains(&found.count()), "100 kills: about 2.4%");
        let mut g = with_dps(&d, 29, 60, hp * 100.0);
        assert_eq!(g.come_back(&d, 24.0 * 3600.0).1, None, "no shinies among normal creatures");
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
        g.heroes[0].damage = 1e60;
        g
    }

    fn run(g: &mut Game, d: &Data, until: impl Fn(&Game) -> bool) -> Vec<Event> {
        let mut ev = vec![];
        for _ in 0..100_000 {
            g.step(d, g.next_moment(), &mut ev);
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
        let (gold, zone) = (g.gold, g.zone);
        let mut ev = vec![];
        assert!(g.challenge(&d, 0, 0, &mut ev));
        assert_eq!(g.monster.as_ref().unwrap().sp, 73); // Geodude first
        assert!(!g.challenge(&d, 0, 0, &mut ev), "one battle at a time");
        g.go_zone(&d, 5, &mut ev);
        assert_eq!(g.zone, zone, "no walking off during a battle");
        g.step(&d, 1.0, &mut ev);
        assert!(!ev.iter().any(|e| matches!(e, Event::Hit(_))), "nothing happens before it starts");
        let ev = run(&mut g, &d, |g| g.battle.is_none());
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Killed { .. })).count(), 2, "Geodude and Onix");
        let paid: f64 = d.team_hp(0, 0).iter().map(|hp| (hp / 10.0).ceil()).sum();
        assert!(((g.gold - gold) / paid - 1.0).abs() < 1e-9, "gold for each of them");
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
        g.heroes[0].damage = (hp[0] / 40.0).ceil();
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
        run(&mut g, &d, |g| g.stats.kills > 5);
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
        g.heroes[0].damage = d.team_hp(0, GYMS).iter().sum::<f64>() / 75.0 / g.badge_boosts(&d).all;
        g.challenge(&d, 0, GYMS, &mut vec![]);
        let ev = run(&mut g, &d, |g| g.battle.is_none());
        assert!(ev.contains(&Event::BattleLost { region: 0, who: GYMS + 1 }));
        assert!(g.has_badge(0, GYMS) && !g.has_badge(0, GYMS + 1), "Lorelei's Ribbon stays");
        assert!(g.can_challenge(&d, 0, GYMS) && !g.can_challenge(&d, 0, GYMS + 1), "but the run starts over");
        assert_eq!((g.zone, g.highest), (1500, 1510));
    }

    #[test]
    fn the_stellar_skill_comes_with_the_last_region_and_boosts_everyone() {
        let d = data();
        let mut g = strong(&d, 905);
        (g.highest, g.zone, g.kills) = (9050, 9050, 1);
        g.badges = [0x1fff; REGIONS];
        (g.badges[7], g.badges[8]) = (0x0fff, 0);
        g.heroes[0].damage = 1e270;
        assert!(!g.skill_unlocked(STELLAR));
        g.challenge(&d, 7, GYMS, &mut vec![]);
        run(&mut g, &d, |g| g.highest == 9051);
        assert!(g.skill_unlocked(STELLAR));
        let before = g.hero_dps(&d, 0);
        assert!(g.use_skill(STELLAR));
        assert_eq!(g.hero_dps(&d, 0), before * 2.0);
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
    fn max_buy_never_overspends() {
        let mut g = Game::default();
        g.gold = 12345.0;
        let (n, price) = g.bulk(0, Qty::Max);
        assert!(price <= g.gold && n > 1);
        assert!(g.bulk(0, Qty::N(n + 1)).1 > g.gold);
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
        g.use_skill(1);
        g.heroes[2].known.push(3);
        g.heroes[2].refresh(&d);
        g.badges[0] = 0b101;
        g.battle = Some(Battle { region: 0, who: 1, mon: 1 });
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((back.gold, &back.heroes, back.zone, back.refunded), (42.0, &g.heroes, 41, false));
        assert_eq!((back.badges, back.battle), (g.badges, g.battle));
        assert_eq!(back.skills, g.skills);
        assert_eq!(back.skills_unlocked, g.skills_unlocked);
        // Godot writes whole numbers as floats
        let godot = g.to_json().replace("\"highest\":41", "\"highest\":41.0");
        assert_eq!(Game::from_json(&d, &godot).unwrap().highest, 41);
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
        let bare = save.replace(&format!("\"hp_note\":[101,{:?}]", data().hp_base(101)), "\"unused\":0");
        assert_ne!(bare, save);
        let factor = data().hp_base(101) / first_balance_hp(101);
        assert!((Game::from_json(&data(), &bare).unwrap().gold / (1e12 * factor) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn old_saves_keep_their_zone_and_team() {
        let d = data();
        let v2 = r#"{"version":2,"zone":48,"highest":49,"kills":3,"gold":100.0,"levels":[300,280],"upgrades":[3,0],"auto_advance":true,"monster":null,"stats":{"taps":9,"kills":5,"bosses":4,"gold_earned":1.0,"seconds":2.0}}"#;
        let g = Game::from_json(&d, v2).unwrap();
        assert_eq!((numbers(&g), g.zone, g.highest, g.refunded, g.stats.kills), (vec![0, 3, 4], 48, 49, true, 5));
        assert!(g.gold > d.hp_base(48));
        // Version 3, written by Godot, with levels that would be far too strong now
        let v3 = r#"{"version":3.0,"zone":131.0,"highest":131.0,"kills":0.0,"gold":5e25,"heroes":[{"number":0,"level":300,"upgrades":0},{"number":3,"level":600,"upgrades":127}],"skills_unlocked":144,"skills":[{"on":0.0,"wait":3.0}],"auto_advance":false,"monster":null,"stats":{"kills":5,"bosses":4,"gold_earned":1.0,"seconds":2.0}}"#;
        let g = Game::from_json(&d, v3).unwrap();
        assert_eq!((g.zone, g.highest, g.auto_advance, g.heroes.len()), (131, 131, false, after(&d, 13).heroes.len()));
        assert!(g.gold < 1e20 && g.heroes.iter().all(|h| h.level == 0) && g.skill_unlocked(4));
        // Only once
        let again = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((again.gold, again.refunded), (g.gold, false));
        // Beyond Kanto the league comes first
        let far = Game::from_json(&d, &v2.replace("49", "2000")).unwrap();
        assert_eq!((far.highest, far.at_league(&d)), (1510, Some(0)));
    }
}
