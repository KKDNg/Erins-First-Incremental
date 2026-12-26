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
//! - Pokédex: every creature whose Big version you ever beat gives the whole team 1% more damage, for good.
//! - Pokérus: one win in 21,845 (as in the games) gives a party member 50% more damage until you ascend.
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
    /// Twice the damage while the skill of one of its types is on.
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
    MaxElixir,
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
    /// Which name it has (the screens choose the words).
    pub name: u32,
    /// Who is on it (places in the list of heroes), and how much they are worth, from 0 to 1. Nobody: it is on offer.
    pub team: Vec<usize>,
    pub worth: f64,
    /// Seconds until they are back.
    pub left: f64,
}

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
/// The first floor is as hard as a gym in this zone, and each floor is this many zones further.
pub const TOWER_ZONE: u32 = 1510;
pub const TOWER_STEP: u32 = 40;
/// Every tenth floor has a Tower Tycoon: three legendaries with twice the HP, for three times the points.
pub const TYCOON: u32 = 10;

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

    /// Badges, skills, weather and its ability: what multiplies its damage, except for what boosts everyone.
    pub fn boost_factor(&self, d: &Data, b: &Boosts) -> f64 {
        let Some(c) = d.creature(self.number) else { return 1.0 };
        let mut m: f64 = c.types.iter().map(|&t| b.by_type[t]).product();
        match self.ability {
            Some(AbilityKind::In(w)) if b.weather == w => m *= 2.0,
            Some(AbilityKind::Big) if b.big => m *= BIG_ABILITY,
            Some(AbilityKind::Pinch) if c.types.iter().any(|&t| b.skills_on >> t & 1 == 1) => m *= 2.0,
            _ => {}
        }
        m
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
        self.pass_skill_time(dt);
        self.x_attack = (self.x_attack - dt).max(0.0);
        self.weather_left -= dt; // it changes with the next creature, see `turn_weather`
        self.virus_left = (self.virus_left - dt).max(0.0);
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
                    self.gift_wait = GIFT_WAIT * (1.0 + share(self.random()));
                    ev.push(Event::GiftArrived);
                }
            }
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
        for s in self.skills.iter().filter(|s| s.on > 0.0) {
            t = t.min(s.on);
        }
        if self.x_attack > 0.0 {
            t = t.min(self.x_attack);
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

    /// Mega Evolve this hero (and nobody else), or turn it back. Not during a battle.
    pub fn toggle_mega(&mut self, data: &Data, i: usize) -> bool {
        if self.busy() || !self.can_mega(data, i) || self.heroes[i].away {
            return false;
        }
        self.mega = if self.mega == Some(i) { None } else { Some(i) };
        self.show_party();
        true
    }

    // ----- mystery gifts -----

    /// Open one of the gifts that are waiting.
    pub fn open_gift(&mut self, data: &Data, ev: &mut Vec<Event>) -> Option<Gift> {
        if self.gifts == 0 {
            return None;
        }
        self.gifts -= 1;
        let luck = self.random() % 100;
        let gift = match luck {
            0..=2 if self.highest > BP_ZONE as u32 => Gift::Points(self.find_points(1.0)),
            0..=49 => {
                let gold = self.treasure(data, NUGGET).max(1.0);
                self.gold += gold;
                self.stats.gold_earned += gold;
                Gift::Nugget(gold)
            }
            50..=77 => {
                self.x_attack += X_ATTACK_TIME;
                Gift::XAttack
            }
            _ => {
                self.skills.iter_mut().for_each(|s| s.wait = 0.0);
                Gift::MaxElixir
            }
        };
        ev.push(Event::GiftOpened(gift));
        Some(gift)
    }

    // ----- Poké Jobs -----

    pub fn has_jobs(&self) -> bool {
        self.highest > JOB_ZONE || self.ascensions > 0
    }

    /// Fill the board.
    fn offer_jobs(&mut self, data: &Data) {
        if !self.has_jobs() || self.jobs.len() >= JOBS {
            return;
        }
        while self.jobs.len() < JOBS {
            let job = self.new_job(data);
            self.jobs.push(job);
        }
    }

    fn new_job(&mut self, data: &Data) -> Job {
        // A type someone on your team has
        let types: Vec<usize> = self.heroes.iter().filter_map(|h| data.creature(h.number)).flat_map(|c| c.types.iter().copied()).collect();
        let wants = if types.is_empty() { 0 } else { types[self.random() as usize % types.len()] };
        let length = self.random() as usize % JOB_HOURS.len();
        let points = self.highest > BP_ZONE as u32 && length > 0 && self.random() % 2 == 0;
        Job { wants, length, points, name: self.random() % 1000, team: vec![], worth: 0.0, left: 0.0 }
    }

    /// Who would go: the ones with the right type first, and of those the ones you miss least. Nobody from the party.
    pub fn job_team(&self, data: &Data, k: usize) -> Vec<usize> {
        let Some(j) = self.jobs.get(k).filter(|j| j.team.is_empty()) else { return vec![] };
        let right = |i: usize| data.creature(self.heroes[i].number).is_some_and(|c| c.types.contains(&j.wants));
        let mut all: Vec<usize> = (1..self.heroes.len())
            .filter(|&i| self.heroes[i].level > 0 && !self.heroes[i].in_party && !self.heroes[i].away && self.mega != Some(i))
            .collect();
        all.sort_by(|&a, &b| right(b).cmp(&right(a)).then(self.heroes[a].raw().total_cmp(&self.heroes[b].raw())));
        all.truncate(JOB_TEAM);
        all
    }

    /// How good this team is for the job, from 0 to 1. The right type counts double.
    pub fn job_worth(&self, data: &Data, k: usize, team: &[usize]) -> f64 {
        let wants = self.jobs[k].wants;
        let points: usize = team.iter().map(|&i| if data.creature(self.heroes[i].number).is_some_and(|c| c.types.contains(&wants)) { 2 } else { 1 }).sum();
        points as f64 / (2 * JOB_TEAM) as f64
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

    pub fn send_job(&mut self, data: &Data, k: usize) -> bool {
        let team = self.job_team(data, k);
        if team.is_empty() {
            return false;
        }
        let worth = self.job_worth(data, k, &team);
        let j = &mut self.jobs[k];
        (j.team, j.worth, j.left) = (team, worth, JOB_HOURS[j.length] as f64 * 3600.0);
        self.show_party();
        true
    }

    /// They are back: take what they brought, and a new job takes its place. Returns the gold and the points.
    pub fn finish_job(&mut self, data: &Data, k: usize) -> Option<(f64, f64)> {
        let j = self.jobs.get(k).filter(|j| !j.team.is_empty() && j.left <= 0.0)?;
        let (points, worth) = (j.points, j.worth);
        let pay = self.job_pay(data, k, worth);
        let got = if points {
            (0.0, self.find_points(pay.max(1.0)))
        } else {
            let gold = pay.max(1.0);
            self.gold += gold;
            self.stats.gold_earned += gold;
            (gold, 0.0)
        };
        let new = self.new_job(data);
        self.jobs[k] = new;
        self.show_party();
        Some(got)
    }

    // ----- Pokédex -----

    /// How many creatures are registered: every one whose Big version was ever beaten.
    pub fn registered(&self, data: &Data) -> u32 {
        ((self.best_ever.max(self.highest) - 1) / PER).min(data.dex.len() as u32)
    }

    pub fn dex_mult(&self, data: &Data) -> f64 {
        1.0 + DEX_BONUS * self.registered(data) as f64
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
        let calm = Boosts { all: 1.0, by_type: [1.0; TYPES], weather: NO_WEATHER, big: false, skills_on: 0 };
        let factor = |n: u32, b: &Boosts| Hero::new(&d, n).boost_factor(&d, b);
        let swift = find(AbilityKind::In(2));
        assert!(factor(swift, &calm) == 1.0 && factor(swift, &Boosts { weather: 2, ..calm }) == 2.0);
        let big = find(AbilityKind::Big);
        assert!(factor(big, &calm) == 1.0 && factor(big, &calm.against_big()) == BIG_ABILITY);
        let pinch = find(AbilityKind::Pinch);
        assert!(factor(pinch, &calm) == 1.0 && factor(pinch, &Boosts { skills_on: 1 << d.dex[pinch as usize - 1].types[0], ..calm }) == 2.0);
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
        assert!(back.mega == Some(venusaur) && back.heroes == g.heroes);
        assert!(g.toggle_mega(&d, charizard) && g.hero_dps(&d, venusaur) == was && g.mega == Some(charizard));
        assert!(g.toggle_mega(&d, charizard) && g.mega.is_none());
        assert!(!g.can_mega(&d, 0) && !d.dex[24].mega && d.dex[149].mega);
    }

    #[test]
    fn three_gifts_wait_at_most() {
        let d = Data::load();
        let mut g = after(&d, 20);
        let ev = run(&mut g, &d, 4.0 * 3600.0);
        assert!(g.gifts == GIFTS && ev.iter().filter(|e| **e == Event::GiftArrived).count() == 3);
        let (mut nuggets, mut attacks, mut elixirs, mut points) = (0, 0, 0, 0);
        for _ in 0..1000 {
            g.gifts = 1;
            let (gold, found) = (g.gold, g.bp_found);
            g.x_attack = 0.0;
            g.skills[4].wait = 100.0;
            match g.open_gift(&d, &mut vec![]).unwrap() {
                Gift::Nugget(x) => { nuggets += 1; assert!(g.gold == gold + x && x > 0.0) }
                Gift::XAttack => {
                    attacks += 1;
                    assert_eq!(g.x_attack, X_ATTACK_TIME);
                    let twice = g.boosts(&d).all;
                    g.x_attack = 0.0;
                    assert!((twice / g.boosts(&d).all - 2.0).abs() < 1e-9);
                }
                Gift::MaxElixir => { elixirs += 1; assert_eq!(g.skills[4].wait, 0.0) }
                Gift::Points(n) => { points += 1; assert!(g.bp_found == found + n && n >= 1.0) }
            }
            assert!(g.open_gift(&d, &mut vec![]).is_none());
        }
        assert!((400..540).contains(&nuggets) && (200..360).contains(&attacks) && (150..290).contains(&elixirs) && (10..60).contains(&points));
        // The same while the game is closed
        let mut g = after(&d, 20);
        g.come_back(&d, 40.0 * 3600.0);
        assert_eq!(g.gifts, GIFTS);
    }

    #[test]
    fn jobs_send_the_ones_you_miss_least_and_pay_when_they_are_back() {
        let d = Data::load();
        let mut g = after(&d, 40);
        run(&mut g, &d, 1.0);
        assert_eq!(g.jobs.len(), JOBS);
        g.toggle_party(1);
        g.jobs[0] = Job { wants: 1, length: 2, points: false, name: 0, team: vec![], worth: 0.0, left: 0.0 };
        let team = g.job_team(&d, 0);
        let fire = |i: usize| d.dex[g.heroes[i].number as usize - 1].types.contains(&1);
        assert!(team.len() == 3 && !team.contains(&1) && !team.contains(&0));
        let all_fire = g.heroes.iter().skip(1).filter(|h| d.dex[h.number as usize - 1].types.contains(&1)).count();
        assert_eq!(team.iter().filter(|&&i| fire(i)).count(), all_fire.min(3));
        assert!(!after(&d, 3).send_job(&d, 0), "no jobs before zone {JOB_ZONE}");
        let dps = g.neutral_dps(&d, &g.boosts(&d));
        assert!(g.send_job(&d, 0) && !g.send_job(&d, 0));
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
        g.jobs[1] = Job { wants: 1, length: 2, points: true, name: 0, team: vec![2], worth: 1.0, left: 0.0 };
        let waiting = g.bp_waiting();
        assert!(g.ascend() && g.bp >= waiting + 1.0 && g.jobs.is_empty() && g.mega.is_none());
    }

    #[test]
    fn the_pokedex_stays_for_good() {
        let d = Data::load();
        let mut g = after(&d, 40);
        assert!(g.registered(&d) == 40 && (g.dex_mult(&d) - 1.4).abs() < 1e-9);
        g.ascend();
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
        g.ascend();
        assert_eq!(g.tower, 1, "for good");
    }
}
