//! Pokémon mechanics on top of the basic rules in `rules.rs`: weather, abilities, Mega Evolution, mystery gifts,
//! Poké Jobs, the Pokédex bonus, Pokérus and the Battle Tower.
//!
//! All clocks run in `Game::pass_time`, whether the game is open or closed. What needs the player waits for them.
//! - Weather: changes every ten minutes, always with the next creature, never in the middle of a fight. It gives its
//!   types 50% more damage. A party member whose ability brings a weather replaces it for as long as it is there.
//! - Abilities: every creature has its real one, and does one thing with it (`AbilityKind`).
//! - Mega Evolution: from the first Champion on, one monster at a time does 3 times the damage. Only the ones that
//!   can in the games.
//! - Mystery gifts: one every 5 to 10 minutes; at most three wait for you.
//! - Poké Jobs: three on offer. Up to three monsters go away for some hours and bring back gold or Battle Points.
//! - Eggs: some long jobs bring one instead. It hatches into the family of a creature you know, which does 25% more
//!   damage for good.
//! - Who's That Pokémon: every now and then a shadow to name. Right answers pay gold, more the longer the streak.
//! - Tired walls: a Big creature you are stuck at loses 2% of its HP every hour, and so do a region's gym leaders and
//!   Elite Four while the way on is through them. The one at your best zone ever stays tired when you ascend.
//! - Pokédex: every creature whose Big version you ever beat gives the whole team 1% more damage, for good.
//! - Pokérus: one win in 21,845 (as in the games) gives a party member 50% more damage until you ascend.
//! - Partner: a starter you choose for every journey. All monsters of its type do 50% more damage until you ascend.
//! - Key items: every Champion gives one, for good, with something from the games of that region (`KEY_ITEMS`).
//! - Natures: every monster has one of the 25 real ones from the moment it joins. Each helps with one thing and likes one
//!   flavour, as in the games; five do nothing.
//! - Berries: a patch with three plots, open or closed. Five berries make every monster that likes the flavour do 50% more
//!   damage for half an hour; one brings a gift, one doubles the gold. A ripe one waits until you eat it.
//! - Medals: goals in seventeen kinds, for good; each adds 2% gold. Hall of Fame: who was in the party at every Champion.
//! - Battle Tower: from the first Champion on. Every floor is beaten once, for good, and pays Battle Points.

use crate::rules::*;
use serde::{Deserialize, Serialize};

pub const WEATHERS: usize = 7;
/// No weather yet: it starts after WEATHER_ZONE, so the first minutes stay simple.
pub const NO_WEATHER: usize = WEATHERS;
pub const WEATHER_NAMES: [&str; WEATHERS] = ["Clear Skies", "Harsh Sunlight", "Rain", "Sandstorm", "Snow", "Fog", "Strong Winds"];
/// Every type has exactly one weather.
pub const WEATHER_TYPES: [&[usize]; WEATHERS] = [&[0, 6], &[1, 4], &[2, 3, 11], &[8, 12, 16], &[5, 17], &[7, 13, 15], &[9, 10, 14]];
pub const WEATHER_BOOST: f64 = 1.5;
pub const WEATHER_TIME: f64 = 600.0;
pub const WEATHER_ZONE: u32 = 30;

/// What an ability does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AbilityKind {
    /// Its own damage times this.
    Power(f64),
    /// Its moves of the same type have twice the power instead of one and a half times.
    Adapt,
    /// Twice the chance of a critical hit.
    Crit,
    /// Hits every type at least normally.
    Wide,
    /// Twice the damage in this weather.
    In(usize),
    /// Brings this weather while it is in the party.
    Brings(usize),
    /// The whole team does TEAM_ABILITY times the damage.
    Team,
    /// GOLD_ABILITY times the gold.
    Gold,
    /// BIG_ABILITY times the damage against Big ones, trainers and roaming legendaries.
    Big,
    /// Twice the damage in the last LATE seconds against Big ones, trainers and roaming legendaries.
    Pinch,
}

#[derive(Clone, Debug)]
pub struct Ability {
    pub name: String,
    pub kind: AbilityKind,
}

pub const TEAM_ABILITY: f64 = 1.05;
pub const GOLD_ABILITY: f64 = 1.05;
pub const BIG_ABILITY: f64 = 1.5;
pub const ADAPT_POWER: f64 = 2.0;
pub const LATE: f64 = 10.0;

pub fn read_ability(name: String, kind: &str, x: u32) -> Ability {
    let kind = match kind {
        "power" => AbilityKind::Power(x as f64 / 100.0),
        "adapt" => AbilityKind::Adapt,
        "crit" => AbilityKind::Crit,
        "wide" => AbilityKind::Wide,
        "in" => AbilityKind::In(x as usize),
        "brings" => AbilityKind::Brings(x as usize),
        "team" => AbilityKind::Team,
        "gold" => AbilityKind::Gold,
        "big" => AbilityKind::Big,
        "pinch" => AbilityKind::Pinch,
        _ => panic!("unknown kind of ability: {kind}"),
    };
    Ability { name, kind }
}

/// The Mega Evolved monster's damage.
pub const MEGA_BOOST: f64 = 3.0;

/// Gifts: seconds until the next one (up to twice as many), how many can wait, and from which zone on they come.
pub const GIFT_WAIT: f64 = 300.0;
pub const GIFTS: u32 = 3;
pub const GIFT_ZONE: u32 = 10;
/// A Nugget: seconds of gold in the best zone. An X Attack: double damage for this long.
pub const NUGGET: f64 = 120.0;
pub const X_ATTACK_TIME: f64 = 60.0;
pub const X_ATTACK: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gift {
    Nugget(f64),
    XAttack,
    Points(f64),
}

/// Poké Jobs.
pub const JOBS: usize = 3;
pub const JOB_TEAM: usize = 3;
pub const JOB_ZONE: u32 = 60;
pub const JOB_HOURS: [u32; 3] = [1, 4, 8];
/// The most a job can bring: seconds of gold in the best zone, or this many times what a Big one there carries.
pub const JOB_GOLD: [f64; 3] = [300.0, 900.0, 1500.0];
pub const JOB_POINTS: [f64; 3] = [0.3, 0.6, 1.2];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    /// The type it asks for.
    pub wants: usize,
    /// Position in JOB_HOURS.
    pub length: usize,
    /// Pays Battle Points instead of gold.
    pub points: bool,
    /// Pays an Egg instead.
    #[serde(default)]
    pub egg: bool,
    /// Which name it has (the screens choose the words).
    pub name: u32,
    /// Who is on it (places in the list of heroes), and how much they are worth, from 0 to 1. Nobody: it is on offer.
    pub team: Vec<usize>,
    pub worth: f64,
    /// Seconds until they are back.
    pub left: f64,
}

/// One in this many long jobs (the last length) is at the Day Care and brings an Egg. What an Egg adds to its family's
/// damage.
pub const EGG_ODDS: u32 = 3;
pub const EGG_BOOST: f64 = 0.25;

/// Who's That Pokémon: seconds until the next one (up to twice as many), and seconds of gold for a right answer. Every
/// right answer in a row adds QUIZ_STREAK of that, up to QUIZ_MOST times.
pub const QUIZ_WAIT: f64 = 600.0;
pub const QUIZ_GOLD: f64 = 120.0;
pub const QUIZ_STREAK: f64 = 0.1;
pub const QUIZ_MOST: u32 = 10;
/// It starts once this many are registered: there have to be some to choose from.
pub const QUIZ_FROM: u32 = 8;

/// The real natures: four that like each flavour, then the five that like none. In the games the first group raises
/// Attack, then Defense, Special Attack, Special Defense and Speed.
pub const NATURES: [&str; 25] = [
    "Lonely", "Brave", "Adamant", "Naughty", "Bold", "Relaxed", "Impish", "Lax", "Modest", "Mild", "Quiet", "Rash", "Calm", "Gentle", "Sassy", "Careful",
    "Timid", "Hasty", "Jolly", "Naive", "Hardy", "Docile", "Serious", "Bashful", "Quirky",
];
pub const NO_NATURE: u8 = 255;
pub const FLAVOURS: [&str; 5] = ["Spicy", "Sour", "Dry", "Bitter", "Sweet"];
pub const SPICY: usize = 0;
pub const SOUR: usize = 1;
pub const DRY: usize = 2;
pub const BITTER: usize = 3;
pub const SWEET: usize = 4;
/// Spicy natures: damage. Sour ones: damage against Big ones and trainers. Dry ones: damage while the weather
/// is good for its type. Bitter ones: gold, for each in the party. Sweet ones: chance of a critical hit.
pub const NATURE_POWER: f64 = 1.2;
pub const NATURE_BIG: f64 = 1.3;
pub const NATURE_WEATHER: f64 = 1.3;
pub const NATURE_GOLD: f64 = 0.1;
pub const NATURE_CRIT: (u32, u32) = (3, 2);

/// Berries: name, and hours until ripe. The first five have the flavours in order.
pub const BERRIES: [(&str, f64); 7] = [("Figy Berry", 4.0), ("Iapapa Berry", 4.0), ("Wiki Berry", 4.0), ("Aguav Berry", 4.0), ("Mago Berry", 4.0), ("Leppa Berry", 1.0), ("Pinap Berry", 2.0)];
pub const LEPPA: usize = 5;
pub const PINAP: usize = 6;
pub const PLOTS: usize = 3;
pub const BERRY_ZONE: u32 = 80;
/// What a flavour does to those who like it, a Pinap to gold, and for how long.
/// (x2 made a year of perfect play three times shorter, so skipping berries would have cost too much.)
pub const TREAT: f64 = 1.5;
pub const TREAT_TIME: f64 = 1800.0;
pub const PINAP_GOLD: f64 = 2.0;
pub const PINAP_TIME: f64 = 600.0;

/// One plot of the berry patch: what grows there, and the seconds until it is ripe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plot {
    pub berry: Option<usize>,
    pub left: f64,
}

/// How much of the HP it still has a wall loses per hour you are stuck at it. There is no limit, so nothing stands in
/// anybody's way for months, however seldom they look.
pub const TIRED: f64 = 0.02;

/// Every registered creature adds this to the whole team's damage. They add up.
pub const DEX_BONUS: f64 = 0.01;

/// Pokérus: one win in this many, as in the games (3 in 65,536). A monster that just caught it can give it to others in
/// the party for a while.
pub const VIRUS_ODDS: f64 = 65_536.0 / 3.0;
pub const VIRUS_BOOST: f64 = 1.5;
pub const VIRUS_TIME: f64 = 4.0 * 3600.0;
pub const VIRUS_SPREAD: f64 = 1.0 / 300.0;

/// The Battle Tower counts as one more region with one trainer.
pub const TOWER: usize = REGIONS;
/// And a roaming legendary as one more, where the screens ask about battles.
pub const ROAMER: usize = REGIONS + 1;
/// The first floor is as hard as a gym in this zone, and each floor is this many zones further.
pub const TOWER_ZONE: u32 = 1510;
pub const TOWER_STEP: u32 = 40;
/// Every tenth floor has a Tower Tycoon: three legendaries with twice the HP, for three times the points.
pub const TYCOON: u32 = 10;

/// The starters of every region. A partner evolves for the looks of it at these zones: ten times the usual levels.
pub const STARTERS: [[u32; 3]; REGIONS] =
    [[1, 4, 7], [152, 155, 158], [252, 255, 258], [387, 390, 393], [495, 498, 501], [650, 653, 656], [722, 725, 728], [810, 813, 816], [906, 909, 912]];
/// It can be your partner in every region, and likes itself the way it is: it never evolves.
pub const PIKACHU: u32 = 25;
pub const PARTNER_BOOST: f64 = 1.5;
pub const PARTNER_EVOLVES: [u32; 2] = [160, 360];

/// Balls (owner's idea, 2026-12-28): shinies without the luck. Name, who gives one in every region (a gym, or the Champion),
/// and what it does for the damage of the one monster you give it to. They come back when you ascend.
pub const BALLS: [(&str, usize, f64); 4] = [("Poké Ball", 0, 1.25), ("Great Ball", 3, 1.5), ("Ultra Ball", 7, 2.0), ("Master Ball", CHAMPION, 3.0)];

/// What each region's Champion gives you: a name, and what it does.
pub const KEY_ITEMS: [(&str, &str); REGIONS] = [
    ("Key Stone", "One of your monsters can Mega Evolve and do x3 damage. Press the M on its picture; you can switch at any time."),
    ("GS Ball", "Roaming legendaries come by twice as often."),
    ("Blue Orb", "Weather gives its types +100% damage instead of +50%."),
    ("Poké Radar", "Shiny Pokémon turn up twice as often."),
    ("Dream Mist", "Mystery gifts come twice as often."),
    ("Mega Ring", "Two monsters can be Mega Evolved at the same time instead of one."),
    ("Z-Power Ring", "Your whole team does x2 damage against gym leaders, the Elite Four and Champions."),
    ("Dynamax Band", "The first monster in your party does x3 damage, on top of what the party gives it."),
    ("Tera Orb", "Everyone in your party does x5 damage instead of x3."),
];
pub const RADAR_WEATHER: f64 = 2.0;
pub const Z_BATTLE: f64 = 2.0;
pub const DYNAMAX: f64 = 3.0;
pub const TERA_PARTY: f64 = 5.0;

/// Medals: what they are for, and the goals.
pub const MEDALS: [(&str, &str, &[f64]); 17] = [
    ("Explorer", "Best Zone", &[100.0, 500.0, 1510.0, 2510.0, 3860.0, 4930.0, 6490.0, 7210.0, 8090.0, 9050.0, 10250.0]),
    ("Fighter", "Wins", &[1e3, 1e4, 1e5, 1e6, 1e8, 1e10, 1e12]),
    ("Collector", "Badges, Ribbons And Trophies", &[1.0, 8.0, 13.0, 26.0, 52.0, 78.0, 117.0]),
    ("Shiny Hunter", "Shiny Families", &[1.0, 10.0, 50.0, 100.0, 250.0, 500.0]),
    ("Shiny Fan", "Finds Of The Same Shiny Family", &[2.0, 4.0, 7.0, 10.0]),
    ("Traveller", "Ascensions", &[1.0, 3.0, 6.0, 10.0, 20.0]),
    ("Climber", "Battle Tower Floors", &[1.0, 10.0, 25.0, 50.0, 100.0, 200.0]),
    ("Legend Chaser", "Roaming Legendaries Beaten", &[1.0, 10.0, 50.0, 150.0, 500.0]),
    ("Good Friend", "Mystery Gifts Opened", &[5.0, 50.0, 500.0, 5000.0]),
    ("Employer", "Jobs Done", &[1.0, 25.0, 100.0, 500.0]),
    ("Banker", "Gold Earned", &[1e6, 1e20, 1e50, 1e100, 1e150, 1e200, 1e250]),
    ("Old Hand", "Hours Played", &[1.0, 10.0, 100.0, 1000.0, 5000.0]),
    ("Team Player", "Monsters On Your Team", &[10.0, 50.0, 100.0, 250.0, 500.0]),
    ("Breeder", "Eggs Hatched", &[1.0, 10.0, 50.0, 200.0]),
    ("Professor", "Shadows Named", &[1.0, 10.0, 50.0, 250.0, 1000.0]),
    ("Genius", "Shadows Named In A Row", &[3.0, 10.0, 25.0]),
    ("Gardener", "Berries Eaten", &[1.0, 25.0, 100.0, 500.0]),
];
pub const MEDAL_GOLD: f64 = 0.02;

/// A Champion beaten for the first time, and who was there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fame {
    pub region: usize,
    /// Seconds played, and which journey it was (1 = the first).
    pub seconds: f64,
    pub journey: u32,
    pub party: Vec<u32>,
}

fn share(x: u32) -> f64 {
    x as f64 / (u32::MAX as f64 + 1.0)
}

impl Hero {
    /// What its types do against a creature: the better one. `eff` has how well every type hits it.
    pub fn type_factor(&self, d: &Data, eff: &[f64; TYPES]) -> f64 {
        let Some(c) = d.creature(self.number) else { return 1.0 };
        let e = c.types.iter().map(|&t| eff[t]).fold(0.0, f64::max);
        if self.ability == Some(AbilityKind::Wide) { e.max(1.0) } else { e }
    }

    /// Badges, weather and its ability: what multiplies its damage, except for what boosts everyone.
    pub fn boost_factor(&self, d: &Data, b: &Boosts) -> f64 {
        let Some(c) = d.creature(self.number) else { return 1.0 };
        let mut m: f64 = c.types.iter().map(|&t| b.by_type[t]).product();
        match self.ability {
            Some(AbilityKind::In(w)) if b.weather == w => m *= 2.0,
            Some(AbilityKind::Big) if b.big => m *= BIG_ABILITY,
            Some(AbilityKind::Pinch) if b.late => m *= 2.0,
            _ => {}
        }
        if let Some(f) = self.flavour() {
            match f {
                SOUR if b.big => m *= NATURE_BIG,
                DRY if b.weather < WEATHERS && c.types.iter().any(|t| WEATHER_TYPES[b.weather].contains(t)) => m *= NATURE_WEATHER,
                _ => {}
            }
            if b.treats >> f & 1 == 1 {
                m *= TREAT;
            }
        }
        m
    }

    /// The flavour its nature likes, if any.
    pub fn flavour(&self) -> Option<usize> {
        (self.nature < 20).then(|| self.nature as usize / 4)
    }

    /// Its chance of a critical hit, out of CRITICAL_ODDS.
    pub fn critical_points(&self, d: &Data) -> u32 {
        let p = d.critical_points(self.number);
        if self.flavour() == Some(SWEET) { (p * NATURE_CRIT.0 / NATURE_CRIT.1).min(CRITICAL_ODDS) } else { p }
    }

    pub fn critical_chance(&self, d: &Data) -> f64 {
        self.critical_points(d) as f64 / CRITICAL_ODDS as f64
    }
}

impl Data {
    pub fn ability(&self, number: u32) -> Option<&Ability> {
        self.creature(number).map(|c| &self.abilities[c.ability])
    }

    /// Who fights on a floor of the Battle Tower (counted from 1), with the HP of each. Always the same for a floor.
    pub fn tower_team(&self, floor: u32) -> Vec<(u32, f64)> {
        let mut luck = floor.wrapping_mul(0x9e37_79b9) | 1;
        for _ in 0..4 {
            next_random(&mut luck);
        }
        let tycoon = floor % TYCOON == 0;
        let last = (151 + 8 * floor).min(self.dex.len() as u32);
        let all: Vec<u32> = (1..=last).filter(|&n| self.dex[n as usize - 1].legendary == tycoon && self.is_final(n)).collect();
        let zone = (TOWER_ZONE + TOWER_STEP * (floor - 1)).min(self.dex.len() as u32 * PER * 2);
        let total = self.balance.gym_hp * self.hp_base(zone) * if tycoon { 2.0 } else { 1.0 };
        let mut out: Vec<(u32, f64)> = vec![];
        while out.len() < 3 {
            let n = all[next_random(&mut luck) as usize % all.len()];
            if out.iter().all(|x| x.0 != n) {
                out.push((n, (total * [0.3, 0.3, 0.4][out.len()]).ceil()));
            }
        }
        out
    }

    pub fn tower_points(&self, floor: u32) -> f64 {
        (1 + floor / 10) as f64 * if floor % TYCOON == 0 { 3.0 } else { 1.0 }
    }
}

impl Game {
    // ----- clocks -----

    /// Let every clock but the fight's own run for `dt` seconds.
    pub fn pass_time(&mut self, data: &Data, dt: f64, ev: &mut Vec<Event>) {
        self.x_attack = (self.x_attack - dt).max(0.0);
        self.weather_left -= dt; // it changes with the next creature, see `turn_weather`
        self.virus_left = (self.virus_left - dt).max(0.0);
        for (f, t) in self.treats.iter_mut().enumerate().filter(|(_, t)| **t > 0.0) {
            *t = (*t - dt).max(0.0);
            if *t <= 1e-9 {
                *t = 0.0;
                ev.push(Event::TreatOver(f));
            }
        }
        for (k, p) in self.patch.iter_mut().enumerate().filter(|(_, p)| p.berry.is_some() && p.left > 0.0) {
            p.left -= dt;
            if p.left <= 1e-9 {
                p.left = 0.0;
                ev.push(Event::BerryRipe(k));
            }
        }
        self.pass_time_behind(dt);
        if self.pass_roam_time(data, dt) {
            ev.push(Event::RoamerNear(self.roamer.unwrap().number));
        }
        if self.highest > GIFT_ZONE {
            let mut left = dt;
            while self.gifts < GIFTS && left > 0.0 {
                self.gift_wait -= left;
                left = 0.0;
                if self.gift_wait <= 1e-9 {
                    left = -self.gift_wait;
                    self.gifts += 1;
                    self.gift_wait = GIFT_WAIT * (1.0 + share(self.random())) * if self.has_key_item(4) { 0.5 } else { 1.0 };
                    ev.push(Event::GiftArrived);
                }
            }
        }
        if self.registered(data) >= QUIZ_FROM && self.quiz_wait > 0.0 {
            self.quiz_wait -= dt;
            if self.quiz_wait <= 1e-9 {
                self.quiz_wait = 0.0;
                ev.push(Event::QuizNear);
            }
        }
        self.stuck_at_best += dt;
        if is_boss(self.highest) {
            self.stuck += dt;
        }
        self.offer_jobs(data);
        for k in 0..self.jobs.len() {
            let j = &mut self.jobs[k];
            if !j.team.is_empty() && j.left > 0.0 {
                j.left -= dt;
                if j.left <= 1e-9 {
                    j.left = 0.0;
                    ev.push(Event::JobDone(k));
                    self.show_party();
                }
            }
        }
    }

    /// Seconds until one of these clocks does something that changes the damage or uses luck.
    pub fn next_clock(&self) -> f64 {
        let mut t = f64::INFINITY;
        if self.x_attack > 0.0 {
            t = t.min(self.x_attack);
        }
        for &x in self.treats.iter().filter(|&&x| x > 0.0) {
            t = t.min(x);
        }
        for p in self.patch.iter().filter(|p| p.berry.is_some() && p.left > 0.0) {
            t = t.min(p.left);
        }
        if self.roam_clock_runs() {
            t = t.min(self.roam_wait);
        }
        if self.highest > GIFT_ZONE && self.gifts < GIFTS {
            t = t.min(self.gift_wait);
        }
        for j in self.jobs.iter().filter(|j| !j.team.is_empty() && j.left > 0.0) {
            t = t.min(j.left);
        }
        if self.quiz_wait > 0.0 {
            t = t.min(self.quiz_wait);
        }
        t
    }

    // ----- weather -----

    pub fn has_weather(&self) -> bool {
        self.highest > WEATHER_ZONE || self.ascensions > 0
    }

    /// The weather that counts now: a party member's, or the one outside.
    pub fn weather_now(&self) -> usize {
        self.weather_from().map_or(if self.has_weather() { self.weather } else { NO_WEATHER }, |x| x.1)
    }

    /// The first party member that brings its own weather (its place in the list), and which.
    pub fn weather_from(&self) -> Option<(usize, usize)> {
        self.party.iter().find_map(|&i| match self.heroes.get(i) {
            Some(Hero { ability: Some(AbilityKind::Brings(w)), level: 1.., .. }) => Some((i, *w)),
            _ => None,
        })
    }

    /// Time for other weather? Called when a creature appears, so it never changes in the middle of a fight.
    pub fn turn_weather(&mut self) {
        if self.weather_left <= 0.0 && self.has_weather() {
            // Any of the others
            self.weather = (self.weather + 1 + self.random() as usize % (WEATHERS - 1)) % WEATHERS;
            self.weather_left = WEATHER_TIME;
        }
    }

    // ----- Mega Evolution -----

    /// The first Champion's trophy comes with a Key Stone.
    pub fn has_key_stone(&self) -> bool {
        self.has_badge(0, CHAMPION)
    }

    pub fn can_mega(&self, data: &Data, i: usize) -> bool {
        self.has_key_stone() && self.heroes.get(i).is_some_and(|h| data.creature(h.number).is_some_and(|c| c.mega))
    }

    /// How many can be Mega Evolved at once.
    pub fn megas_at_once(&self) -> usize {
        if self.has_key_item(5) { 2 } else { self.has_key_stone() as usize }
    }

    /// Mega Evolve this hero, or turn it back. The one that was Mega Evolved for longest turns back if there are too
    /// many. Not during a battle.
    pub fn toggle_mega(&mut self, data: &Data, i: usize) -> bool {
        if self.busy() || !self.can_mega(data, i) || self.heroes[i].away {
            return false;
        }
        match self.megas.iter().position(|&m| m == i) {
            Some(k) => {
                self.megas.remove(k);
            }
            None => {
                self.megas.push(i);
                if self.megas.len() > self.megas_at_once() {
                    self.megas.remove(0);
                }
            }
        }
        self.show_party();
        true
    }

    // ----- balls -----

    /// Balls of this kind you have, on a monster or not: one for every region where you beat that trainer.
    pub fn balls(&self, kind: usize) -> usize {
        (0..REGIONS).filter(|&r| self.has_badge(r, BALLS[kind].1)).count()
    }

    pub fn balls_free(&self, kind: usize) -> usize {
        self.balls(kind).saturating_sub(self.heroes.iter().filter(|h| h.ball as usize == kind + 1).count())
    }

    /// Give this monster a ball. It stays, also when it evolves, until you ascend. Only a better one can take its place,
    /// and then the old one comes back.
    pub fn can_give_ball(&self, i: usize, kind: usize) -> bool {
        i > 0 && i < self.heroes.len() && kind < BALLS.len() && !self.busy() && self.balls_free(kind) > 0 && self.heroes[i].level > 0 && (self.heroes[i].ball as usize) < kind + 1
    }

    pub fn give_ball(&mut self, i: usize, kind: usize) -> bool {
        let ok = self.can_give_ball(i, kind);
        if ok {
            self.heroes[i].ball = kind as u8 + 1;
        }
        ok
    }

    /// Never more on the team than there are.
    pub(crate) fn check_balls(&mut self) {
        let mut left = [0, 1, 2, 3].map(|k| self.balls(k));
        for h in &mut self.heroes {
            match left.get_mut((h.ball as usize).wrapping_sub(1)) {
                Some(n) if *n > 0 && h.number != TRAINER => *n -= 1,
                _ => h.ball = 0,
            }
        }
    }

    // ----- mystery gifts -----

    /// Open one of the gifts that are waiting.
    pub fn open_gift(&mut self, data: &Data, ev: &mut Vec<Event>) -> Option<Gift> {
        if self.gifts == 0 {
            return None;
        }
        self.gifts -= 1;
        self.stats.gifts += 1;
        let luck = self.random() % 100;
        let gift = match luck {
            0..=2 if self.highest > BP_ZONE as u32 => Gift::Points(self.find_points(1.0)),
            0..=62 => {
                let gold = self.treasure(data, NUGGET).max(1.0);
                self.gold += gold;
                self.stats.gold_earned += gold;
                Gift::Nugget(gold)
            }
            _ => {
                self.x_attack += X_ATTACK_TIME;
                Gift::XAttack
            }
        };
        ev.push(Event::GiftOpened(gift));
        Some(gift)
    }

    // ----- Poké Jobs -----

    pub fn has_jobs(&self) -> bool {
        self.highest > JOB_ZONE || self.ascensions > 0
    }

    /// How many jobs there are at a time.
    pub fn job_slots(&self) -> usize {
        JOBS + self.item(EXP_SHARE) as usize
    }

    fn fits_job(&self, data: &Data, i: usize, wants: usize) -> bool {
        self.heroes.get(i).and_then(|h| data.creature(h.number)).is_some_and(|c| c.types.contains(&wants))
    }

    /// Fill the board.
    fn offer_jobs(&mut self, data: &Data) {
        if !self.has_jobs() {
            return;
        }
        while self.jobs.len() < self.job_slots() {
            let job = self.new_job(data);
            self.jobs.push(job);
        }
    }

    fn new_job(&mut self, data: &Data) -> Job {
        // A type someone outside the party has, as only those can go
        let of = |all: bool| -> Vec<usize> {
            self.heroes.iter().filter(|h| all || (h.level > 0 && !h.in_party && !h.mega)).filter_map(|h| data.creature(h.number)).flat_map(|c| c.types.iter().copied()).collect()
        };
        let types = Some(of(false)).filter(|t| !t.is_empty()).unwrap_or_else(|| of(true));
        let wants = if types.is_empty() { 0 } else { types[self.random() as usize % types.len()] };
        let length = self.random() as usize % JOB_HOURS.len();
        let egg = length + 1 == JOB_HOURS.len() && self.random() % EGG_ODDS == 0;
        let points = !egg && self.highest > BP_ZONE as u32 && length > 0 && self.random() % 2 == 0;
        Job { wants, length, points, egg, name: self.random() % 1000, team: vec![], worth: 0.0, left: 0.0 }
    }

    /// Can go on a job: has a level, and is not in the party, Mega Evolved or at work already.
    pub fn is_free(&self, i: usize) -> bool {
        i > 0 && self.heroes.get(i).is_some_and(|h| h.level > 0 && !h.in_party && !h.away && !h.mega) && !self.jobs.iter().any(|j| j.team.contains(&i))
    }

    /// Everyone who can go: only monsters of the right type (owner's wish, 2026-12-28), the ones you miss least first.
    pub fn job_candidates(&self, data: &Data, k: usize) -> Vec<usize> {
        let Some(j) = self.jobs.get(k).filter(|j| j.team.is_empty()) else { return vec![] };
        let mut all: Vec<usize> = (1..self.heroes.len()).filter(|&i| self.is_free(i) && self.fits_job(data, i, j.wants)).collect();
        all.sort_by(|&a, &b| self.heroes[a].raw().total_cmp(&self.heroes[b].raw()));
        all
    }

    /// The first three of them: what the game suggests.
    pub fn job_team(&self, data: &Data, k: usize) -> Vec<usize> {
        let mut all = self.job_candidates(data, k);
        all.truncate(JOB_TEAM);
        all
    }

    /// How good this team is for the job: a third for each.
    pub fn job_worth(&self, team: &[usize]) -> f64 {
        team.len() as f64 / JOB_TEAM as f64
    }

    /// What a job brings with a team worth this much: gold or Battle Points (on average).
    pub fn job_pay(&self, data: &Data, k: usize, worth: f64) -> f64 {
        let j = &self.jobs[k];
        if j.points {
            bp_ahead(self.highest) * JOB_POINTS[j.length] * worth
        } else {
            self.treasure(data, JOB_GOLD[j.length] * worth)
        }
    }

    /// Send these monsters (places in the list), one to three of them.
    pub fn send_job(&mut self, data: &Data, k: usize, team: &[usize]) -> bool {
        let twice = team.iter().enumerate().any(|(a, i)| team[..a].contains(i));
        if self.jobs.get(k).is_none_or(|j| !j.team.is_empty()) || team.is_empty() || team.len() > JOB_TEAM || twice || !team.iter().all(|&i| self.is_free(i) && self.fits_job(data, i, self.jobs[k].wants)) {
            return false;
        }
        let worth = self.job_worth(team);
        let j = &mut self.jobs[k];
        (j.team, j.worth, j.left) = (team.to_vec(), worth, JOB_HOURS[j.length] as f64 * 3600.0);
        self.show_party();
        true
    }

    /// An Egg hatches: a family with this type does more damage for good. Only creatures up to your best zone since the last
    /// ascension can come out, so it always helps someone you have (owner's wish, 2026-12-28). Returns the creature: the
    /// family's earliest form within that range, so not a baby from a later region.
    pub fn hatch(&mut self, data: &Data, type_: usize) -> u32 {
        let reached = (((self.highest - 1) / PER) as usize).clamp(1, data.dex.len()) as u32;
        let of = |n: u32| &data.dex[n as usize - 1];
        let mut all: Vec<u32> = (1..=reached).filter(|&n| of(n).types.contains(&type_)).collect();
        if all.is_empty() {
            all = (1..=reached).collect();
        }
        let family = of(all[self.random() as usize % all.len()]).family;
        self.eggs.push(family);
        for h in self.heroes.iter_mut().filter(|h| data.creature(h.number).is_some_and(|c| c.family == family)) {
            h.eggs += 1;
        }
        let first = |n: &u32| of(*n).family == family && !(1..=reached).contains(&of(*n).evolves_from);
        (1..=reached).find(first).unwrap_or(all[0])
    }

    pub fn eggs_of(&self, family: u32) -> u32 {
        self.eggs.iter().filter(|&&f| f == family).count() as u32
    }

    /// They are back: take what they brought, and a new job takes its place. Returns the gold, the points, and who
    /// hatched (or 0).
    pub fn finish_job(&mut self, data: &Data, k: usize) -> Option<(f64, f64, u32)> {
        let j = self.jobs.get(k).filter(|j| !j.team.is_empty() && j.left <= 0.0)?;
        let (points, worth, egg, wants) = (j.points, j.worth, j.egg, j.wants);
        self.stats.jobs += 1;
        let pay = self.job_pay(data, k, worth);
        let got = if egg {
            (0.0, 0.0, self.hatch(data, wants))
        } else if points {
            (0.0, self.find_points(pay.max(1.0)), 0)
        } else {
            let gold = pay.max(1.0);
            self.gold += gold;
            self.stats.gold_earned += gold;
            (gold, 0.0, 0)
        };
        let new = self.new_job(data);
        self.jobs[k] = new;
        self.show_party();
        Some(got)
    }

    // ----- berries -----

    pub fn has_patch(&self) -> bool {
        self.highest > BERRY_ZONE || self.ascensions > 0
    }

    pub fn plant(&mut self, k: usize, berry: usize) -> bool {
        let ok = self.has_patch() && berry < BERRIES.len() && self.patch.get(k).is_some_and(|p| p.berry.is_none());
        if ok {
            self.patch[k] = Plot { berry: Some(berry), left: BERRIES[berry].1 * 3600.0 * self.berry_time() };
        }
        ok
    }

    /// Eat the ripe berry of this plot. Returns which one it was.
    pub fn eat(&mut self, k: usize) -> Option<usize> {
        let berry = self.patch.get(k).filter(|p| p.left <= 0.0)?.berry?;
        self.patch[k] = Plot::default();
        self.stats.berries += 1;
        match berry {
            LEPPA => self.gifts += 1, // even if three are waiting
            PINAP => self.treats[SWEET + 1] += PINAP_TIME,
            f => self.treats[f] += TREAT_TIME,
        }
        Some(berry)
    }

    /// One bit for every flavour that is working now.
    pub fn treat_bits(&self) -> u32 {
        (0..=SWEET).filter(|&f| self.treats[f] > 0.0).map(|f| 1 << f).sum()
    }

    pub fn nature_gold(&self) -> f64 {
        1.0 + NATURE_GOLD * self.heroes.iter().filter(|h| h.in_party && h.flavour() == Some(BITTER)).count() as f64
    }

    pub fn roll_nature(&mut self) -> u8 {
        (self.random() % NATURES.len() as u32) as u8
    }

    // ----- Who's That Pokémon -----

    /// The one to guess and three wrong ones, in a random order, or None if it is not time yet. Asking again gives the
    /// same question.
    pub fn quiz(&self, data: &Data) -> Option<(u32, [u32; 4])> {
        let known = self.registered(data);
        if known < QUIZ_FROM || self.quiz_wait > 0.0 {
            return None;
        }
        let mut luck = (self.stats.answers + self.stats.wrong + 1).wrapping_mul(0x9e37_79b9) ^ known | 1;
        for _ in 0..3 {
            next_random(&mut luck);
        }
        let mut all: Vec<u32> = vec![];
        while all.len() < 4 {
            let n = 1 + next_random(&mut luck) % known;
            if !all.contains(&n) {
                all.push(n);
            }
        }
        let right = all[next_random(&mut luck) as usize % 4];
        Some((right, [all[0], all[1], all[2], all[3]]))
    }

    /// Answer it. Returns whether it was right and the gold it pays.
    pub fn answer_quiz(&mut self, data: &Data, number: u32) -> Option<(bool, f64)> {
        let (right, _) = self.quiz(data)?;
        self.quiz_wait = QUIZ_WAIT * (1.0 + share(self.random()));
        if number != right {
            self.stats.wrong += 1;
            self.stats.streak = 0;
            return Some((false, 0.0));
        }
        let gold = self.treasure(data, QUIZ_GOLD * (1.0 + QUIZ_STREAK * self.stats.streak.min(QUIZ_MOST) as f64)).max(1.0);
        self.stats.answers += 1;
        self.stats.streak += 1;
        self.gold += gold;
        self.stats.gold_earned += gold;
        Some((true, gold))
    }

    // ----- tired walls -----

    fn tired_now(&self) -> f64 {
        let seconds = if self.highest >= self.best_ever { self.stuck_at_best.max(self.stuck) } else { self.stuck };
        1.0 - (1.0 - TIRED).powf(seconds / 3600.0)
    }

    /// How much of its HP the Big creature you have not beaten yet has lost, from 0 to nearly 1.
    pub fn tired(&self) -> f64 {
        if is_boss(self.highest) && self.kills == 0 { self.tired_now() } else { 0.0 }
    }

    /// The same for the trainers of region `r`, while its league is what keeps you from going on.
    pub fn tired_trainers(&self, data: &Data, r: usize) -> f64 {
        if self.at_league(data) == Some(r) { self.tired_now() } else { 0.0 }
    }

    // ----- Pokédex -----

    /// How many creatures are registered: every one whose Big version was ever beaten.
    pub fn registered(&self, data: &Data) -> u32 {
        ((self.best_ever.max(self.highest) - 1) / PER).min(data.dex.len() as u32)
    }

    pub fn dex_mult(&self, data: &Data) -> f64 {
        1.0 + DEX_BONUS * self.registered(data) as f64
    }

    // ----- the partner -----

    /// Who you can choose from: the starters of the furthest region you have ever been to, after Pikachu, who is always first (owner's wish).
    pub fn starters(&self, data: &Data) -> [u32; 4] {
        let [a, b, c] = STARTERS[data.region_of(self.best_ever.max(self.highest))];
        [PIKACHU, a, b, c]
    }

    /// Choose one for this journey. It stays until you ascend.
    pub fn choose_partner(&mut self, data: &Data, number: u32) -> bool {
        let ok = self.partner.is_none() && self.starters(data).contains(&number);
        if ok {
            self.partner = Some(number);
        }
        ok
    }

    /// What it looks like now: starters have their evolutions right after them.
    pub fn partner_now(&self) -> Option<u32> {
        self.partner.map(|n| if n == PIKACHU { n } else { n + PARTNER_EVOLVES.iter().filter(|&&z| self.highest > z).count() as u32 })
    }

    pub fn partner_type(&self, data: &Data) -> Option<usize> {
        self.partner.map(|n| data.dex[n as usize - 1].types[0])
    }

    // ----- key items -----

    pub fn has_key_item(&self, region: usize) -> bool {
        self.has_badge(region, CHAMPION)
    }

    pub fn weather_boost(&self) -> f64 {
        if self.has_key_item(2) { RADAR_WEATHER } else { WEATHER_BOOST }
    }

    /// What the Z-Power Ring does in a region's gyms and league.
    pub fn battle_boost(&self, region: usize) -> f64 {
        if region < REGIONS && self.has_key_item(6) { Z_BATTLE } else { 1.0 }
    }

    pub fn party_boost(&self) -> f64 {
        if self.has_key_item(8) { TERA_PARTY } else { PARTY_BOOST }
    }

    // ----- the party -----

    /// Fill the party with the strongest monsters against the creature in front of you.
    pub fn best_party(&mut self, data: &Data) -> bool {
        let sp = self.monster.as_ref().map_or_else(|| data.dex_of(self.zone), |m| m.sp);
        let big = self.monster.as_ref().is_some_and(|m| m.boss);
        self.best_party_against(data, &[(sp as u32 + 1, 1.0)], big)
    }

    /// The same against several (Pokédex number, and how much each one matters).
    pub fn best_party_against(&mut self, data: &Data, foes: &[(u32, f64)], big: bool) -> bool {
        if self.busy() {
            return false;
        }
        self.party.clear();
        self.show_party();
        let b = Boosts { big, late: false, ..self.boosts(data) };
        let effs: Vec<([f64; TYPES], f64)> = foes.iter().map(|&(n, w)| (std::array::from_fn(|t| data.effectiveness(t, n as usize - 1)), w)).collect();
        let mut all: Vec<(f64, usize)> = (1..self.heroes.len())
            .filter(|&i| self.heroes[i].level > 0 && !self.heroes[i].away)
            .map(|i| {
                let h = &self.heroes[i];
                (h.raw() * h.boost_factor(data, &b) * effs.iter().map(|(e, w)| h.type_factor(data, e) * w).sum::<f64>(), i)
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.party = all.iter().take(PARTY).map(|x| x.1).collect();
        self.show_party();
        !self.party.is_empty()
    }

    /// Everyone in a battle you could start: a trainer's team, the next floor of the tower (region TOWER), or the roaming
    /// legendary (region ROAMER). With the HP of each.
    pub fn foes(&self, data: &Data, r: usize, who: usize) -> Vec<(u32, f64)> {
        if r == ROAMER {
            let full = self.plain_dps(data) * ROAM_HP * self.big_mult();
            return self.roamer.iter().map(|x| (x.number, x.left * if x.max > 0.0 { x.max } else { full })).collect();
        }
        self.opponents(data, r, who)
    }

    /// About how many seconds your party needs for them in region `r` (as for `foes`), without berries and X Attacks.
    pub fn seconds_for(&self, data: &Data, r: usize, foes: &[(u32, f64)]) -> f64 {
        let mut calm = self.clone();
        calm.x_attack = 0.0;
        calm.treats = Default::default();
        let mut b = calm.boosts(data).against_big();
        if calm.battle.is_none() {
            b.all *= calm.battle_boost(r);
        }
        foes.iter().map(|&(n, hp)| (hp / calm.average_dps(data, n as usize - 1, &b)).max(APPEAR)).sum()
    }

    // ----- upgrades all at once -----

    /// The cheapest upgrade that can be bought now: its price, the hero, and the move (None: the Trainer's own).
    fn cheapest_upgrade(&self, data: &Data) -> Option<(f64, usize, Option<u16>)> {
        let own = self.can_buy_trainer_boost().then(|| (self.trainer_boost(self.trainer_boosts).1, 0, None));
        let moves = self.heroes.iter().enumerate().flat_map(|(i, h)| {
            h.learns(data)
                .iter()
                .filter(move |l| h.level >= l.0 && !h.knows(l.1))
                .map(move |l| (self.upgrade_price(i, l.0), i, Some(l.1)))
        });
        own.into_iter().chain(moves).filter(|u| u.0 <= self.gold).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// How many upgrades there are that you could buy one of now.
    pub fn upgrades_ready(&self, data: &Data) -> usize {
        let moves = |i: usize| self.heroes[i].learns(data).iter().filter(|l| self.can_learn(data, i, l.1)).count();
        self.can_buy_trainer_boost() as usize + (0..self.heroes.len()).map(moves).sum::<usize>()
    }

    /// Buy upgrades, the cheapest first, until the gold runs out. Returns how many.
    pub fn learn_all(&mut self, data: &Data) -> usize {
        let mut n = 0;
        while let Some((_, i, m)) = self.cheapest_upgrade(data) {
            let ok = match m {
                Some(m) => self.learn(data, i, m),
                None => self.buy_trainer_boost(),
            };
            if !ok {
                break;
            }
            n += 1;
        }
        n
    }

    // ----- medals and the Hall of Fame -----

    /// How far you are in one kind of medal.
    pub fn medal_progress(&self, kind: usize) -> f64 {
        let s = &self.stats;
        match kind {
            0 => self.best_ever.max(self.highest) as f64 - 1.0,
            1 => s.kills,
            2 => self.badges.iter().map(|b| b.count_ones()).sum::<u32>() as f64,
            3 => self.shiny_families() as f64,
            4 => {
                let mut all = self.shinies.clone();
                all.sort_unstable();
                all.chunk_by(|a, b| a == b).map(|c| c.len()).max().unwrap_or(0) as f64
            }
            5 => self.ascensions as f64,
            6 => self.tower as f64,
            7 => s.roamers as f64,
            8 => s.gifts as f64,
            9 => s.jobs as f64,
            10 => s.gold_earned,
            11 => s.seconds / 3600.0,
            12 => self.heroes.len() as f64 - 1.0,
            13 => self.eggs.len() as f64,
            14 => s.answers as f64,
            15 => s.streak as f64,
            _ => s.berries as f64,
        }
    }

    /// Medals of one kind you have. They stay, also when the number goes down again (the team after ascending).
    pub fn medals_of(&self, kind: usize) -> u32 {
        let now = MEDALS[kind].2.iter().filter(|&&x| self.medal_progress(kind) >= x).count() as u32;
        now.max(self.medals.get(kind).copied().unwrap_or(0))
    }

    pub fn medal_count(&self) -> u32 {
        self.medals.iter().sum()
    }

    pub fn look_for_medals(&mut self, ev: &mut Vec<Event>) {
        self.medals.resize(MEDALS.len(), 0);
        for k in 0..MEDALS.len() {
            let n = self.medals_of(k);
            if n > self.medals[k] {
                self.medals[k] = n;
                ev.push(Event::Medal { kind: k, level: n });
            }
        }
    }

    pub fn enter_hall(&mut self, region: usize) {
        let party = self.party.iter().filter_map(|&i| self.heroes.get(i)).map(|h| h.number).collect();
        self.hall.push(Fame { region, seconds: self.stats.seconds, journey: self.ascensions + 1, party });
    }

    // ----- Pokérus -----

    /// After `wins` fights: maybe a party member catches it, or passes it on.
    pub fn look_for_virus(&mut self, wins: f64, ev: &mut Vec<Event>) {
        if self.party.is_empty() {
            return;
        }
        let well: Vec<usize> = self.party.iter().copied().filter(|&i| !self.heroes[i].virus && self.heroes[i].level > 0).collect();
        if well.is_empty() {
            return;
        }
        let luck = share(self.random());
        let spreads = self.virus_left > 0.0 && well.len() < self.party.len();
        let chance = 1.0 / VIRUS_ODDS + if spreads { VIRUS_SPREAD } else { 0.0 };
        if luck >= (1.0 - chance).powf(wins) {
            let i = well[self.random() as usize % well.len()];
            self.heroes[i].virus = true;
            self.virus_left = VIRUS_TIME;
            ev.push(Event::Virus(self.heroes[i].number));
        }
    }

    // ----- Battle Tower -----

    pub fn has_tower(&self) -> bool {
        self.has_badge(0, CHAMPION)
    }

    /// Everyone you fight in a battle, with their HP.
    pub fn opponents(&self, data: &Data, r: usize, who: usize) -> Vec<(u32, f64)> {
        let m = self.big_mult();
        if r == TOWER {
            data.tower_team(self.tower + 1).into_iter().map(|(n, hp)| (n, (hp * m).ceil())).collect()
        } else {
            data.regions[r].trainers[who].team.iter().map(|t| t.0).zip(self.team_hp(data, r, who)).collect()
        }
    }

    pub fn fight_tower(&mut self, data: &Data, ev: &mut Vec<Event>) -> bool {
        if self.busy() || !self.has_tower() {
            return false;
        }
        self.start_battle(data, TOWER, 0, ev);
        true
    }

    /// The whole team of a floor is beaten.
    pub fn win_tower(&mut self, data: &Data, ev: &mut Vec<Event>) {
        self.tower += 1;
        let points = data.tower_points(self.tower);
        self.bp_found += points;
        ev.push(Event::TowerWon { floor: self.tower, points });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game right after beating the Big creature of `number`, with everyone on level 10.
    fn after(d: &Data, number: u32) -> Game {
        let mut g = Game::default();
        for n in 1..=number {
            g.recruit(d, n, &mut vec![]);
        }
        g.highest = number * PER + 1;
        (g.zone, g.auto_advance, g.weather_left) = (g.highest, false, 1e12);
        g.heroes.iter_mut().for_each(|h| h.level = 10);
        g
    }

    fn who(g: &Game, number: u32) -> usize {
        g.heroes.iter().position(|h| h.number == number).unwrap()
    }

    fn run(g: &mut Game, d: &Data, seconds: f64) -> Vec<Event> {
        let mut ev = vec![];
        let until = g.stats.seconds + seconds;
        while g.stats.seconds < until - 1e-9 {
            g.step(d, g.next_moment(d).min(until - g.stats.seconds), &mut ev);
        }
        ev
    }

    #[test]
    fn every_creature_has_an_ability_and_every_type_a_weather() {
        let d = Data::load();
        let name = |n: u32| d.ability(n).unwrap().name.as_str();
        assert_eq!((name(3), name(130), name(186), name(248), name(184)), ("Overgrow", "Intimidate", "Drizzle", "Sand Stream", "Huge Power"));
        for t in 0..TYPES {
            assert_eq!(WEATHER_TYPES.iter().filter(|w| w.contains(&t)).count(), 1, "{}", TYPE_NAMES[t]);
        }
        for a in &d.abilities {
            if let AbilityKind::In(w) | AbilityKind::Brings(w) = a.kind {
                assert!(w < WEATHERS, "{}", a.name);
            }
        }
        for w in 1..WEATHERS {
            assert!(d.dex.iter().any(|c| d.abilities[c.ability].kind == AbilityKind::Brings(w)), "someone brings {}", WEATHER_NAMES[w]);
        }
    }

    #[test]
    fn weather_boosts_its_types_and_changes_only_between_fights() {
        let d = Data::load();
        let mut g = after(&d, 9);
        let squirtle = who(&g, 9);
        let dry = { g.weather = 0; g.hero_dps(&d, squirtle) };
        g.weather = 2;
        assert!((g.hero_dps(&d, squirtle) / dry - WEATHER_BOOST).abs() < 1e-9);
        // Time is up, but it waits for the next creature
        g.weather_left = 1.0;
        g.spawn(&d, &mut vec![]);
        (g.monster.as_mut().unwrap().hp, g.monster.as_mut().unwrap().max) = (1e300, 1e300);
        run(&mut g, &d, 100.0);
        assert!(g.weather == 2 && g.weather_left < 0.0);
        g.spawn(&d, &mut vec![]);
        assert!(g.weather != 2 && g.weather_left == WEATHER_TIME);
        // All of them turn up
        let mut seen = [false; WEATHERS];
        for _ in 0..200 {
            g.weather_left = 0.0;
            let was = g.weather;
            g.turn_weather();
            assert!(g.weather != was);
            seen[g.weather] = true;
        }
        assert!(seen.iter().all(|s| *s));
        assert!(!after(&d, 2).has_weather() && Game { ascensions: 1, ..Game::default() }.has_weather());
    }

    #[test]
    fn a_party_member_can_bring_its_weather() {
        let d = Data::load();
        let mut g = after(&d, 40);
        g.weather = 4;
        let ninetales = who(&g, 38);
        assert_eq!(g.weather_now(), 4);
        assert!(g.toggle_party(ninetales));
        assert_eq!((g.weather_now(), g.weather_from()), (1, Some((ninetales, 1))));
        assert!(g.toggle_party(ninetales) && g.weather_now() == 4);
        g.toggle_party(ninetales);
        g.heroes[ninetales].level = 0;
        assert_eq!(g.weather_now(), 4, "it has to have a level");
    }

    #[test]
    fn abilities_do_what_they_say() {
        let d = Data::load();
        let find = |k: AbilityKind| (1..=1025).find(|&n| d.ability(n).unwrap().kind == k).unwrap();
        let normal = [1.0; TYPES];
        let calm = Boosts { all: 1.0, by_type: [1.0; TYPES], weather: NO_WEATHER, big: false, late: false, treats: 0 };
        let factor = |n: u32, b: &Boosts| Hero::new(&d, n).boost_factor(&d, b);
        let swift = find(AbilityKind::In(2));
        assert!(factor(swift, &calm) == 1.0 && factor(swift, &Boosts { weather: 2, ..calm }) == 2.0);
        let big = find(AbilityKind::Big);
        assert!(factor(big, &calm) == 1.0 && factor(big, &calm.against_big()) == BIG_ABILITY);
        let pinch = find(AbilityKind::Pinch);
        assert!(factor(pinch, &calm) == 1.0 && factor(pinch, &calm.against_big()) == 1.0 && factor(pinch, &calm.at_the_end()) == 2.0);
        let wide = Hero::new(&d, find(AbilityKind::Wide));
        assert!(wide.type_factor(&d, &[0.25; TYPES]) == 1.0 && wide.type_factor(&d, &[2.0; TYPES]) == 2.0);
        assert!(Hero::new(&d, 25).type_factor(&d, &[0.25; TYPES]) == 0.25 && Hero::new(&d, 25).type_factor(&d, &normal) == 1.0);
        let strong = Hero::new(&d, 184);
        assert!((strong.mult / d.dex[183].inherited.iter().map(|&m| d.move_mult(184, m)).product::<f64>() - 2.0).abs() < 1e-9, "Azumarill's Huge Power");
        let crit = find(AbilityKind::Crit);
        assert_eq!(d.critical_chance(crit), (2.0 * d.dex[crit as usize - 1].speed as f64 / CRITICAL_ODDS as f64).min(1.0));
        let adapt = find(AbilityKind::Adapt);
        assert!(d.same_type_power(adapt) == 2.0 && d.same_type_power(25) == 1.5);
        // Team and gold count from the first level on
        let mut g = after(&d, 151);
        for (k, i) in [(AbilityKind::Team, true), (AbilityKind::Gold, false)] {
            let one = g.heroes.iter().position(|h| h.ability == Some(k)).unwrap();
            let moves = if i { TEAM_MOVE.powi(g.heroes[one].team_moves) } else { GOLD_MOVE.powi(g.heroes[one].gold_moves) };
            let with = (g.boosts(&d).all, g.gold_mult());
            g.heroes[one].level = 0;
            let without = (g.boosts(&d).all, g.gold_mult());
            let (a, b) = if i { (with.0, without.0) } else { (with.1, without.1) };
            assert!((a / b / moves - 1.05).abs() < 1e-9, "{k:?}");
        }
    }

    /// The owner's rule: the highest normal zone pays best. What only helps against Big ones must not change that.
    #[test]
    fn big_ones_never_pay_better_than_the_zone_before_them() {
        let d = Data::load();
        let mut g = after(&d, 60);
        for h in &mut g.heroes {
            h.level = if h.ability == Some(AbilityKind::Big) { 200 } else { 0 };
        }
        for zone in [590, 600] {
            let (gold, time) = g.farm(&d, zone);
            let (gold2, time2) = g.farm(&d, zone - 1);
            assert!(gold / time < gold2 / time2, "zone {zone}");
        }
    }

    #[test]
    fn one_monster_at_a_time_mega_evolves() {
        let d = Data::load();
        let mut g = after(&d, 9);
        let (venusaur, charizard) = (who(&g, 3), who(&g, 6));
        assert!(!g.toggle_mega(&d, venusaur), "needs the first Champion's Key Stone");
        g.badges[0] = 1 << CHAMPION;
        let was = g.hero_dps(&d, venusaur);
        assert!(g.toggle_mega(&d, venusaur) && (g.hero_dps(&d, venusaur) / was - MEGA_BOOST).abs() < 1e-9);
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert!(back.megas == [venusaur] && back.heroes == g.heroes);
        assert!(g.toggle_mega(&d, charizard) && g.hero_dps(&d, venusaur) == was && g.megas == [charizard]);
        // The Champion of Kalos lets two do it at once
        g.badges[5] = 1 << CHAMPION;
        let blastoise = who(&g, 9);
        assert!(g.toggle_mega(&d, venusaur) && g.megas == [charizard, venusaur]);
        assert!(g.toggle_mega(&d, blastoise) && g.megas == [venusaur, blastoise] && !g.heroes[charizard].mega);
        assert!(g.toggle_mega(&d, venusaur) && g.toggle_mega(&d, blastoise) && g.megas.is_empty());
        assert!(!g.can_mega(&d, 0) && !d.dex[24].mega && d.dex[149].mega);
    }

    #[test]
    fn three_gifts_wait_at_most() {
        let d = Data::load();
        let mut g = after(&d, 20);
        let ev = run(&mut g, &d, 4.0 * 3600.0);
        assert!(g.gifts == GIFTS && ev.iter().filter(|e| **e == Event::GiftArrived).count() == 3);
        let (mut nuggets, mut attacks, mut points) = (0, 0, 0);
        for _ in 0..1000 {
            g.gifts = 1;
            let (gold, found) = (g.gold, g.bp_found);
            g.x_attack = 0.0;
            match g.open_gift(&d, &mut vec![]).unwrap() {
                Gift::Nugget(x) => { nuggets += 1; assert!(g.gold == gold + x && x > 0.0) }
                Gift::XAttack => {
                    attacks += 1;
                    assert_eq!(g.x_attack, X_ATTACK_TIME);
                    let twice = g.boosts(&d).all;
                    g.x_attack = 0.0;
                    assert!((twice / g.boosts(&d).all - 2.0).abs() < 1e-9);
                }
                Gift::Points(n) => { points += 1; assert!(g.bp_found == found + n && n >= 1.0) }
            }
            assert!(g.open_gift(&d, &mut vec![]).is_none());
        }
        assert!((520..680).contains(&nuggets) && (300..450).contains(&attacks) && (10..60).contains(&points));
        // The same while the game is closed
        let mut g = after(&d, 20);
        g.come_back(&d, 40.0 * 3600.0);
        assert_eq!(g.gifts, GIFTS);
    }

    #[test]
    fn jobs_send_the_ones_you_miss_least_and_pay_when_they_are_back() {
        let d = Data::load();
        let mut g = after(&d, 60);
        run(&mut g, &d, 1.0);
        assert_eq!(g.jobs.len(), JOBS);
        g.toggle_party(1);
        g.jobs[0] = Job { wants: 1, length: 2, points: false, egg: false, name: 0, team: vec![], worth: 0.0, left: 0.0 };
        let team = g.job_team(&d, 0);
        let fire = |i: usize| d.dex[g.heroes[i].number as usize - 1].types.contains(&1);
        assert!(team.len() == 3 && !team.contains(&1) && !team.contains(&0));
        let all_fire = g.heroes.iter().skip(1).filter(|h| d.dex[h.number as usize - 1].types.contains(&1)).count();
        assert_eq!(team.iter().filter(|&&i| fire(i)).count(), all_fire.min(3));
        assert!(!after(&d, 3).send_job(&d, 0, &[1]), "no jobs before zone {JOB_ZONE}");
        let dps = g.neutral_dps(&d, &g.boosts(&d));
        for wrong in [vec![], vec![0], vec![1], vec![team[0], team[0]], vec![9999], (1..g.heroes.len()).filter(|&i| g.is_free(i) && !fire(i)).take(1).collect()] {
            assert!(!g.send_job(&d, 0, &wrong), "{wrong:?}: nobody, the Trainer, someone from the party, twice the same, not there, the wrong type");
        }
        assert!(g.send_job(&d, 0, &team) && !g.send_job(&d, 0, &team) && !g.send_job(&d, 1, &team), "nobody is at two places");
        // Your own choice counts, also just one
        g.jobs[1].wants = 11;
        let mine: Vec<usize> = g.job_candidates(&d, 1).into_iter().rev().take(1).collect();
        assert!(g.send_job(&d, 1, &mine) && g.jobs[1].team == mine && (g.jobs[1].worth - 1.0 / 3.0).abs() < 1e-9);
        // An Exp. Share brings one more job at once
        g.bp = 124.0;
        assert!(g.buy_item(EXP_SHARE, Qty::N(1)) && g.bp == 99.0 && !g.buy_item(EXP_SHARE, Qty::N(1)));
        run(&mut g, &d, 1.0);
        assert_eq!((g.jobs.len(), Game::from_json(&d, &g.to_json()).unwrap().jobs.len()), (JOBS + 1, JOBS + 1));
        g.bp = 0.0; // points in hand raise the damage
        assert!(g.heroes[team[0]].away && g.hero_dps(&d, team[0]) == 0.0 && g.neutral_dps(&d, &g.boosts(&d)) < dps);
        assert!(!g.toggle_party(team[0]), "busy");
        assert!(g.finish_job(&d, 0).is_none());
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert!(back.jobs == g.jobs && back.heroes == g.heroes);
        // Closed for a night: they are back and wait
        g.come_back(&d, 9.0 * 3600.0);
        assert!(!g.heroes[team[0]].away && g.jobs[0].left == 0.0);
        let gold = g.gold;
        let got = g.finish_job(&d, 0).unwrap();
        assert!(got.0 > 0.0 && g.gold == gold + got.0 && g.jobs[0].team.is_empty());
        // Points that wait are not lost by ascending
        g.highest = 401;
        g.jobs[1] = Job { wants: 1, length: 2, points: true, egg: false, name: 0, team: vec![2], worth: 1.0, left: 0.0 };
        let waiting = g.bp_waiting();
        assert!(g.ascend(&d) && g.bp >= waiting + 1.0 && g.jobs.is_empty() && g.megas.is_empty());
    }

    #[test]
    fn the_quiz_only_asks_about_creatures_you_have_met() {
        let d = Data::load();
        // (zone now, best zone of an earlier journey)
        for (now, before) in [(81, 1), (95, 1), (300, 1), (1511, 1), (31, 700), (900, 700)] {
            let mut g = Game { highest: now, best_ever: before, ..after(&d, 8) };
            let met = ((now.max(before) - 1) / PER).min(1025);
            for k in 0..2000 {
                g.quiz_wait = 0.0;
                g.stats.answers = k;
                let (right, all) = g.quiz(&d).unwrap();
                assert!(all.contains(&right) && all.iter().all(|&n| (1..=met).contains(&n)), "{all:?} at zone {now}");
            }
        }
    }

    #[test]
    fn eggs_only_hatch_what_you_have_reached() {
        let d = Data::load();
        let mut g = after(&d, 30); // Pikachu's family is in, its baby is from Johto
        g.best_ever = 5000; // from before ascending: does not count
        let reached = (g.highest - 1) / PER;
        let mut seen = std::collections::BTreeSet::new();
        for k in 0..400 {
            let n = g.hatch(&d, [3, 0, 1, 16][k % 4]);
            assert!(n <= reached, "{n} is beyond zone {}", g.highest);
            let family = d.dex[n as usize - 1].family;
            assert!(g.heroes.iter().any(|h| d.creature(h.number).is_some_and(|c| c.family == family)), "{n} helps someone on the team");
            seen.insert(n);
        }
        assert!(seen.contains(&25) && seen.len() > 5, "{seen:?}");
    }

    #[test]
    fn natures_come_with_the_monster_and_help_with_one_thing() {
        let d = Data::load();
        let mut g = after(&d, 60);
        assert!(g.heroes.iter().all(|h| (h.nature == NO_NATURE) == (h.number == TRAINER)));
        assert!((0..5).all(|f| g.heroes.iter().any(|h| h.flavour() == Some(f))), "a bit of everything");
        // Saved with the monster, and still there after evolving
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().heroes, g.heroes);
        // Saves from before get one for everybody, and it lasts
        let old = without_natures(&g.to_json());
        let new = Game::from_json(&d, &old).unwrap();
        assert!(new.heroes.iter().all(|h| (h.nature == NO_NATURE) == (h.number == TRAINER)) && new.heroes.iter().any(|h| h.nature != new.heroes[1].nature && h.number != TRAINER));
        let i = who(&g, 6);
        let mut with = |n: u8, big: bool, sunny: bool| {
            g.heroes[i].nature = n;
            let mut b = g.boosts(&d);
            b.big = big;
            b.weather = if sunny { 1 } else { 2 }; // good for Fire, or not
            let h = &g.heroes[i];
            (h.raw() * h.boost_factor(&d, &b), h.critical_chance(&d))
        };
        let plain = |big, sunny, w: &mut dyn FnMut(u8, bool, bool) -> (f64, f64)| w(24, big, sunny);
        for (n, big, sunny, times) in [(0u8, false, false, NATURE_POWER), (4, true, false, NATURE_BIG), (4, false, false, 1.0), (8, false, true, NATURE_WEATHER), (8, true, false, 1.0), (12, true, true, 1.0)] {
            let base = plain(big, sunny, &mut with).0;
            assert!((with(n, big, sunny).0 / base - times).abs() < 1e-9, "{} {big} {sunny}", NATURES[n as usize]);
        }
        let base = plain(false, false, &mut with).1;
        assert!((with(16, false, false).1 / base - 1.5).abs() < 0.02);
        // Bitter ones: gold, but only in the party
        g.heroes.iter_mut().for_each(|h| h.nature = 24);
        let gold = g.gold_mult();
        g.heroes[i].nature = 13;
        assert_eq!(g.gold_mult(), gold);
        assert!(g.toggle_party(i) && (g.gold_mult() / gold - 1.0 - NATURE_GOLD).abs() < 1e-9);
    }

    /// The save without natures, as it was before 2026-12-27.
    fn without_natures(save: &str) -> String {
        let mut v: serde_json::Value = serde_json::from_str(save).unwrap();
        v["heroes"].as_array_mut().unwrap().iter_mut().for_each(|h| {
            h.as_object_mut().unwrap().remove("nature");
        });
        v.to_string()
    }

    #[test]
    fn berries_grow_wait_and_work_for_those_who_like_them() {
        let d = Data::load();
        assert!(!after(&d, 5).plant(0, 0), "no patch before zone {BERRY_ZONE}");
        let mut g = after(&d, 60);
        g.zone = 5;
        g.auto_advance = false;
        assert!(g.plant(0, SPICY) && !g.plant(0, SOUR) && !g.plant(9, 0) && !g.plant(1, 99) && g.eat(0).is_none(), "one at a time, and not before it is ripe");
        assert!(g.plant(1, LEPPA) && g.plant(2, PINAP));
        let saved = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!((saved.patch, saved.treats), (g.patch, g.treats));
        // They ripen while the game is closed, and wait
        g.come_back(&d, 3.0 * 3600.0);
        assert_eq!(g.patch.map(|p| p.left <= 0.0), [false, true, true]);
        g.come_back(&d, 30.0 * 3600.0);
        assert!(g.patch.iter().all(|p| p.berry.is_some() && p.left == 0.0));
        let (likes, other) = (g.heroes.iter().position(|h| h.flavour() == Some(SPICY)).unwrap(), g.heroes.iter().position(|h| h.flavour() == Some(DRY)).unwrap());
        g.weather_left = 1e9;
        let was = (g.hero_dps(&d, likes), g.hero_dps(&d, other), g.gold_mult());
        assert_eq!(g.eat(0), Some(SPICY));
        assert!((g.hero_dps(&d, likes) / was.0 - TREAT).abs() < 1e-9 && g.hero_dps(&d, other) == was.1 && g.patch[0] == Plot::default());
        assert_eq!(g.eat(2), Some(PINAP));
        assert!((g.gold_mult() / was.2 - PINAP_GOLD).abs() < 1e-9);
        g.gifts = GIFTS;
        assert!(g.eat(1) == Some(LEPPA) && g.gifts == GIFTS + 1, "even if three are waiting");
        // Worn off after exactly this long
        let mut ev = vec![];
        run_for(&mut g, &d, PINAP_TIME + 1.0, &mut ev);
        assert!(ev.contains(&Event::TreatOver(SWEET + 1)) && g.treats[SWEET + 1] == 0.0 && g.treat_bits() == 1);
        run_for(&mut g, &d, TREAT_TIME - PINAP_TIME, &mut ev);
        assert!(ev.contains(&Event::TreatOver(SPICY)) && g.treat_bits() == 0 && g.stats.berries == 3);
        // The patch goes on growing after ascending
        g.plant(1, DRY);
        g.highest = 401;
        assert!(g.ascend(&d) && g.patch[1].berry == Some(DRY) && g.has_patch());
    }

    fn run_for(g: &mut Game, d: &Data, seconds: f64, ev: &mut Vec<Event>) {
        let mut left = seconds;
        while left > 0.0 {
            let dt = g.next_moment(d).min(left);
            g.step(d, dt, ev);
            left -= dt;
        }
    }

    #[test]
    fn a_partner_boosts_its_type_until_you_ascend() {
        let d = Data::load();
        let mut g = after(&d, 20);
        let (venusaur, charizard) = (who(&g, 3), who(&g, 6));
        let was = (g.hero_dps(&d, venusaur), g.hero_dps(&d, charizard));
        assert!(!g.choose_partner(&d, 26) && !g.choose_partner(&d, 155), "a starter, from the region you are in");
        // Further on it is that region's starters, also after ascending, and always Pikachu
        let mut far = Game { best_ever: 1511, ..g.clone() };
        assert_eq!((g.starters(&d), far.starters(&d)), ([PIKACHU, 1, 4, 7], [PIKACHU, 152, 155, 158]));
        assert!(!far.choose_partner(&d, 4) && far.choose_partner(&d, PIKACHU));
        assert_eq!((far.partner_type(&d), Game { highest: 400, ..far.clone() }.partner_now()), (Some(3), Some(PIKACHU)));
        assert_eq!(Game::from_json(&d, &far.to_json()).unwrap().partner, Some(PIKACHU));
        let before = far.to_json().replace("\"pikachu_came\":true", "\"pikachu_came\":false");
        assert_eq!(Game::from_json(&d, &before).unwrap().partner, None, "older saves choose once more");
        assert!(g.choose_partner(&d, 4) && !g.choose_partner(&d, 1), "only once");
        assert!(g.hero_dps(&d, venusaur) == was.0 && (g.hero_dps(&d, charizard) / was.1 - PARTNER_BOOST).abs() < 1e-9);
        assert_eq!((g.partner_now(), Game { highest: 161, ..g.clone() }.partner_now(), Game { highest: 361, ..g.clone() }.partner_now()), (Some(5), Some(5), Some(6)));
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().partner, Some(4));
        g.ascend(&d);
        assert!(g.partner.is_none());
        for s in STARTERS.iter().flatten() {
            assert!(d.dex[*s as usize].evolves_from == *s && d.dex[*s as usize + 1].evolves_from == s + 1, "{s}");
        }
    }

    #[test]
    fn every_champion_gives_a_key_item() {
        let d = Data::load();
        let mut g = after(&d, 40);
        (1..=6).for_each(|i| assert!(g.toggle_party(i)));
        g.weather = 1;
        let first = g.hero_dps(&d, 1); // Venusaur: Grass, in the sun
        let other = g.hero_dps(&d, 2);
        let all = |g: &Game| g.badge_boosts(&d).all;
        let mut with = |r: usize| {
            g.badges = [0; REGIONS];
            g.badges[r] = 1 << CHAMPION;
            g.show_party();
            (g.hero_dps(&d, 1) / first / all(&g), g.hero_dps(&d, 2) / other / all(&g), g.shiny_luck())
        };
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(with(2).0, 2.0 / 1.5), "weather");
        assert!(near(with(3).2, 2.0), "shinies");
        with(6);
        assert!(near(with(7).0, 3.0) && near(with(7).1, 1.0), "the first of the party");
        assert!(near(with(8).0, 5.0 / 3.0) && near(with(8).1, 5.0 / 3.0), "the whole party");
        // The Z-Power Ring: only against gyms and the league
        g.badges = [0; REGIONS];
        g.badges[6] = 1 << CHAMPION;
        g.show_party();
        let calm = g.boosts(&d).all;
        assert!(g.challenge(&d, 0, 0, &mut vec![]) && near(g.boosts(&d).all / calm, Z_BATTLE));
        assert!(g.battle_boost(TOWER) == 1.0 && g.battle_boost(ROAMER) == 1.0);
    }

    #[test]
    fn overgrow_wakes_up_in_the_last_seconds() {
        let d = Data::load();
        let mut g = after(&d, 2); // Ivysaur has Overgrow
        g.heroes.iter_mut().for_each(|h| h.level = 1);
        (g.zone, g.auto_advance, g.weather, g.weather_left) = (30, false, 1, 1e9);
        (g.highest, g.kills) = (30, 0);
        g.spawn(&d, &mut vec![]);
        let i = g.heroes.iter().position(|h| h.number == 2).unwrap();
        let was = g.hero_dps(&d, i);
        let mut whole = g.clone();
        for _ in 0..200 {
            g.step(&d, 0.099, &mut vec![]);
        }
        assert!(g.monster.as_ref().unwrap().timer > LATE && g.hero_dps(&d, i) == was);
        g.step(&d, 0.5, &mut vec![]);
        assert!(g.monster.as_ref().unwrap().timer < LATE && (g.hero_dps(&d, i) / was - 2.0).abs() < 1e-9);
        // However the time is cut up
        whole.step(&d, 200.0 * 0.099 + 0.5, &mut vec![]);
        let (a, b) = (whole.monster.unwrap(), g.monster.unwrap());
        assert!((a.hp / b.hp - 1.0).abs() < 1e-9 && a.hp < a.max);
    }

    #[test]
    fn the_estimate_is_close_to_the_real_fight() {
        let d = Data::load();
        let mut g = after(&d, 30);
        g.heroes.iter_mut().for_each(|h| h.level = 100);
        let foes = g.foes(&d, 0, 1); // Misty
        assert_eq!(foes.iter().map(|f| f.0).collect::<Vec<_>>(), [120, 121]);
        let alone = g.seconds_for(&d, 0, &foes);
        assert!(g.best_party_against(&d, &foes, true) && g.party.len() == PARTY);
        let best = g.seconds_for(&d, 0, &foes);
        assert!(best < alone / 2.0);
        // Make it a fight of about 30 seconds, and fight it
        let level = |g: &mut Game, x: f64| g.heroes.iter_mut().for_each(|h| h.damage *= x);
        level(&mut g, best / 30.0);
        g.highest = 341;
        let about = g.seconds_for(&d, 0, &foes);
        assert!(g.challenge(&d, 0, 1, &mut vec![]));
        let start = g.stats.seconds;
        while g.battle.is_some() {
            g.step(&d, g.next_moment(&d), &mut vec![]);
        }
        let took = g.stats.seconds - start - BATTLE_INTRO;
        assert!(g.has_badge(0, 1) && (took / about - 1.0).abs() < 0.15, "{took} against {about}");
        assert_eq!(g.foes(&d, TOWER, 0), d.tower_team(1));
        g.roamer = Some(Roamer { number: 150, left: 0.5, max: 1000.0 });
        assert_eq!(g.foes(&d, ROAMER, 0), [(150, 500.0)]);
    }

    #[test]
    fn learn_all_buys_the_cheapest_first() {
        let d = Data::load();
        let mut g = after(&d, 12);
        assert!(g.upgrades_ready(&d) == 0 && g.learn_all(&d) == 0);
        g.heroes.iter_mut().for_each(|h| h.level = 200);
        g.gold = 1e60;
        let ready = g.upgrades_ready(&d);
        assert!(ready > 10);
        assert_eq!(g.learn_all(&d), ready);
        assert!(g.upgrades_ready(&d) == 0 && g.gold > 0.0 && g.trainer_boosts == 1);
        // With little gold only the cheap ones
        let mut g = after(&d, 12);
        g.heroes.iter_mut().for_each(|h| h.level = 200);
        let cheapest = { g.gold = 1e60; g.cheapest_upgrade(&d).unwrap().0 };
        g.gold = cheapest;
        assert!(g.learn_all(&d) == 1 && g.gold < 1.0);
    }

    #[test]
    fn medals_stay_and_add_gold() {
        let d = Data::load();
        let mut g = after(&d, 60);
        let mut ev = vec![];
        let plain = g.gold_mult();
        g.look_for_medals(&mut ev);
        assert!(ev.contains(&Event::Medal { kind: 0, level: 2 }) && ev.contains(&Event::Medal { kind: 12, level: 1 }), "{ev:?}");
        assert!((g.gold_mult() / plain - 1.0 - MEDAL_GOLD * g.medal_count() as f64).abs() < 1e-9);
        let n = g.medal_count();
        g.ascend(&d);
        ev.clear();
        g.look_for_medals(&mut ev);
        assert!(g.medals[12] == 1 && g.medal_count() == n + 1 && ev == [Event::Medal { kind: 5, level: 1 }], "the first ascension");
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().medals, g.medals);
    }

    #[test]
    fn the_best_party_is_the_strongest_against_what_is_there() {
        let d = Data::load();
        let mut g = after(&d, 60);
        g.zone = 45; // Charmeleon
        g.spawn(&d, &mut vec![]);
        let sum = |g: &Game| g.dps(&d);
        assert!(g.best_party(&d) && g.party.len() == PARTY);
        let best = sum(&g);
        // Swapping anyone for anyone else never helps
        for k in 0..PARTY {
            for i in (1..g.heroes.len()).filter(|i| !g.party.contains(i)) {
                let mut t = g.clone();
                t.party[k] = i;
                t.show_party();
                assert!(sum(&t) <= best * (1.0 + 1e-9) || t.weather_from().is_some());
            }
        }
    }

    #[test]
    fn eggs_make_a_family_stronger_for_good() {
        let d = Data::load();
        let mut g = after(&d, 40);
        run(&mut g, &d, 1.0);
        for k in 0..200 {
            let mut t = g.clone();
            t.random = 7919 * (k + 1);
            let baby = t.hatch(&d, 1);
            let c = &d.dex[baby as usize - 1];
            assert!(c.evolves_from == 0 && c.family == t.eggs[0]);
            assert!(d.dex[..40].iter().any(|x| x.family == c.family && x.types.contains(&1)), "a Fire family: {}", c.name);
        }
        g.jobs[0] = Job { wants: 1, length: 2, points: false, egg: true, name: 0, team: vec![1], worth: 1.0, left: 0.0 };
        let was: Vec<f64> = (0..g.heroes.len()).map(|i| g.hero_dps(&d, i)).collect();
        let got = g.finish_job(&d, 0).unwrap();
        assert!(got.2 > 0 && got.0 == 0.0 && g.eggs.len() == 1);
        for i in 1..g.heroes.len() {
            let same = d.dex[g.heroes[i].number as usize - 1].family == g.eggs[0];
            assert!((g.hero_dps(&d, i) / was[i] - if same { 1.25 } else { 1.0 }).abs() < 1e-9);
        }
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().heroes, g.heroes);
        g.ascend(&d);
        assert_eq!(g.eggs.len(), 1, "for good");
        for n in 1..=9 {
            g.recruit(&d, n, &mut vec![]);
        }
        g.show_party();
        assert!(g.heroes.iter().all(|h| (h.eggs == 1) == d.creature(h.number).is_some_and(|c| c.family == g.eggs[0])));
    }

    #[test]
    fn whos_that_pokemon() {
        let d = Data::load();
        let mut g = after(&d, 5);
        run(&mut g, &d, 3.0 * QUIZ_WAIT);
        assert!(g.quiz(&d).is_none(), "too few to choose from");
        let mut g = after(&d, 60);
        let ev = run(&mut g, &d, 3.0 * QUIZ_WAIT);
        assert_eq!(ev.iter().filter(|e| **e == Event::QuizNear).count(), 1, "it waits for you");
        let (mut last, mut seen) = (0.0, std::collections::BTreeSet::new());
        for k in 0..12 {
            g.quiz_wait = 0.0;
            let (right, all) = g.quiz(&d).unwrap();
            assert!(all.contains(&right) && g.quiz(&d) == Some((right, all)) && all.iter().all(|&n| n <= 60));
            seen.insert(right);
            let gold = g.gold;
            let (ok, pay) = g.answer_quiz(&d, right).unwrap();
            assert!(ok && g.gold == gold + pay && (pay > last || k > QUIZ_MOST) && g.answer_quiz(&d, right).is_none());
            last = pay;
        }
        assert!(seen.len() > 6 && g.stats.streak == 12 && g.stats.answers == 12);
        g.quiz_wait = 0.0;
        let (right, all) = g.quiz(&d).unwrap();
        let wrong = *all.iter().find(|&&n| n != right).unwrap();
        assert!(g.answer_quiz(&d, wrong) == Some((false, 0.0)) && g.stats.streak == 0);
    }

    #[test]
    fn a_big_one_gets_tired_when_you_are_stuck() {
        let d = Data::load();
        let mut g = after(&d, 9);
        g.heroes.iter_mut().for_each(|h| h.level = 0);
        (g.highest, g.zone, g.kills) = (100, 99, 0);
        let full = g.zone_hp(&d, 100);
        run(&mut g, &d, 10.0 * 3600.0);
        let left = 0.98f64.powi(10);
        assert!((1.0 - g.tired() - left).abs() < 1e-6 && (g.zone_hp(&d, 100) / full - left).abs() < 1e-3);
        g.come_back(&d, 4.0 * 86400.0);
        assert!((g.zone_hp(&d, 100) / full - 0.98f64.powi(106)).abs() < 1e-3);
        assert_eq!(g.zone_hp(&d, 90), (d.hp_base(90) * BOSS_HP).ceil(), "only that one");
        // It stays tired when you ascend, the ones before it do not
        let far = Game { highest: 100, best_ever: 100, stuck_at_best: 36000.0, ..Game::default() };
        let near = Game { highest: 90, ..far.clone() };
        assert!((1.0 - far.tired() - left).abs() < 1e-6 && near.tired() == 0.0);
        // The next one is fresh
        g.heroes[0].level = 1;
        g.heroes[0].damage = 1e30;
        g.zone = 100;
        g.spawn(&d, &mut vec![]);
        run(&mut g, &d, 5.0);
        assert!(g.highest == 101 && g.stuck == 0.0 && g.zone_hp(&d, 100) == full);
    }

    #[test]
    fn the_pokedex_stays_for_good() {
        let d = Data::load();
        let mut g = after(&d, 40);
        assert!(g.registered(&d) == 40 && (g.dex_mult(&d) - 1.4).abs() < 1e-9);
        g.ascend(&d);
        assert!(g.highest == 1 && g.registered(&d) == 40);
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().registered(&d), 40);
        // Saves from before: the badges say how far you have been
        let mut old: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
        old.as_object_mut().unwrap().remove("best_ever");
        old["badges"][0] = (1u32 << CHAMPION).into();
        assert_eq!(Game::from_json(&d, &old.to_string()).unwrap().registered(&d), 151);
    }

    #[test]
    fn pokerus_is_rare_and_spreads_in_the_party() {
        let d = Data::load();
        let mut g = after(&d, 30);
        for _ in 0..1000 {
            g.look_for_virus(1e6, &mut vec![]);
        }
        assert!(g.heroes.iter().all(|h| !h.virus), "only in a party");
        (1..=6).for_each(|i| assert!(g.toggle_party(i)));
        let caught = (0..20_000).filter(|_| { let mut t = g.clone(); t.random = g.random(); t.look_for_virus(218.0, &mut vec![]); t.heroes.iter().any(|h| h.virus) }).count();
        assert!((140..260).contains(&caught), "about 1% after 218 wins: {caught}");
        let was = g.hero_dps(&d, 1);
        g.heroes[1].virus = true;
        assert!((g.hero_dps(&d, 1) / was - VIRUS_BOOST).abs() < 1e-9);
        g.virus_left = VIRUS_TIME;
        for _ in 0..20 {
            g.look_for_virus(1000.0, &mut vec![]);
        }
        assert_eq!(g.heroes.iter().filter(|h| h.virus).count(), 6, "the whole party, and nobody else");
        assert_eq!(Game::from_json(&d, &g.to_json()).unwrap().heroes, g.heroes);
    }

    #[test]
    fn balls_boost_one_monster_until_you_ascend() {
        let d = Data::load();
        let mut g = after(&d, 40);
        g.heroes.iter_mut().for_each(|h| h.level = 20);
        assert!(!g.give_ball(1, 0), "none yet");
        (g.badges[0], g.badges[1]) = (0x1fff, 0b1001);
        assert_eq!([0, 1, 2, 3].map(|k| g.balls(k)), [2, 2, 1, 1]);
        // The badges boost everyone, so compare from here
        let was = [g.hero_dps(&d, 1), g.hero_dps(&d, 2)];
        assert!(g.give_ball(1, 0) && !g.give_ball(1, 0) && (g.hero_dps(&d, 1) / was[0] - 1.25).abs() < 1e-9 && g.hero_dps(&d, 2) == was[1]);
        assert!(g.give_ball(1, 3) && g.balls_free(0) == 2 && g.balls_free(3) == 0, "a better one takes its place");
        assert!((g.hero_dps(&d, 1) / was[0] - 3.0).abs() < 1e-9 && !g.give_ball(2, 3) && !g.give_ball(1, 2) && !g.give_ball(0, 0));
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert!(back.heroes[1].ball == 4 && back.balls_free(3) == 0);
        // It stays when the monster evolves
        let i = g.heroes.iter().position(|h| h.number == 40).unwrap();
        assert!(g.give_ball(i, 2));
        let mut young = after(&d, 1);
        (young.badges[0], young.heroes[1].level) = (1, 5);
        assert!(young.give_ball(1, 0));
        young.recruit(&d, 2, &mut vec![]);
        assert!(young.heroes[1].number == 2 && young.heroes[1].ball == 1);
        // Ascending gives them back
        assert!(g.ascend(&d) && g.balls_free(3) == 1 && g.balls_free(2) == 1 && g.heroes.iter().all(|h| h.ball == 0));
        // A save can't have more than were earned
        g.recruit(&d, 1, &mut vec![]);
        g.recruit(&d, 4, &mut vec![]);
        g.heroes.iter_mut().for_each(|h| h.ball = 4);
        let back = Game::from_json(&d, &g.to_json()).unwrap();
        assert_eq!([0, 1, 2].map(|i| back.heroes[i].ball), [0, 4, 0]);
    }

    #[test]
    fn the_battle_tower_goes_up_and_up() {
        let d = Data::load();
        let hp = |f: u32| d.tower_team(f).iter().map(|x| x.1).sum::<f64>();
        for f in 1..=250 {
            let team = d.tower_team(f);
            assert!(team.len() == 3 && team == d.tower_team(f));
            assert!(team.iter().all(|x| d.dex[x.0 as usize - 1].legendary == (f % TYCOON == 0)), "floor {f}");
            assert!(hp(f).is_finite() && (f % TYCOON == 0 || hp(f + 1) > hp(f)));
        }
        let mut g = after(&d, 151);
        assert!(!g.fight_tower(&d, &mut vec![]), "needs the first Champion");
        g.badges[0] = 0x1fff;
        g.highest = 1511;
        g.heroes[0].level = 1;
        g.heroes[0].damage = hp(1);
        let points = g.bp_waiting();
        let mut ev = vec![];
        assert!(g.fight_tower(&d, &mut ev) && g.busy() && !g.fight_tower(&d, &mut vec![]));
        let save = Game::from_json(&d, &g.to_json()).unwrap();
        assert!(save.battle == g.battle && save.monster.is_some());
        while g.battle.is_some() {
            g.step(&d, g.next_moment(&d), &mut ev);
        }
        assert!(ev.contains(&Event::TowerWon { floor: 1, points: 1.0 }) && g.tower == 1 && g.bp_waiting() == points + 1.0);
        // Losing changes nothing
        g.heroes.iter_mut().for_each(|h| h.level = 0);
        g.fight_tower(&d, &mut vec![]);
        while g.battle.is_some() {
            g.step(&d, g.next_moment(&d), &mut ev);
        }
        assert!(g.tower == 1 && ev.contains(&Event::BattleLost { region: TOWER, who: 0 }));
        g.ascend(&d);
        assert_eq!(g.tower, 1, "for good");
    }
}
