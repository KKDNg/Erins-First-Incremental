//! Godot side of the Rust code: a `IncrementalGame` node that the Godot scenes talk to.
//! The rules live in `rules.rs`; this file only translates between them and Godot.

pub mod bot;
pub mod rules;

use godot::prelude::*;
use rules::{Data, Event, Game, Qty, TYPES};

struct IncrementalExtension;

#[gdextension]
unsafe impl ExtensionLibrary for IncrementalExtension {}

/// Holds the game state. Add one to the scene tree and call `tick` every frame.
///
/// Events (kills, new zones, boss failures) are queued rather than emitted as signals,
/// so a script reacting to one can safely call back into this node. Read them with `take_events`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct IncrementalGame {
    base: Base<Node>,
    data: Data,
    game: Game,
    events: Vec<Event>,
}

#[godot_api]
impl INode for IncrementalGame {
    fn init(base: Base<Node>) -> Self {
        IncrementalGame { base, data: Data::load(), game: Game::default(), events: Vec::new() }
    }
}

fn qty(q: i64) -> Qty {
    if q <= 0 {
        Qty::Max
    } else {
        Qty::N(q as u32)
    }
}

fn ok_type(i: i64) -> Option<usize> {
    (0..TYPES as i64).contains(&i).then_some(i as usize)
}

#[godot_api]
impl IncrementalGame {
    // ----- time and actions -----

    /// Advance the game by `dt` seconds.
    #[func]
    fn tick(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 1.0);
        self.game.step(&self.data, dt, &mut self.events);
    }

    /// Buy levels of hero `i`. `q` is how many; 0 or less means as many as you can afford.
    #[func]
    fn buy(&mut self, i: i64, q: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.buy(i, qty(q), &mut self.events))
    }

    #[func]
    fn go_zone(&mut self, z: i64) {
        self.game.go_zone(&self.data, z.max(1) as u32, &mut self.events);
    }

    #[func]
    fn set_auto_advance(&mut self, on: bool) {
        self.game.auto_advance = on;
    }

    #[func]
    fn add_gold(&mut self, v: f64) {
        if v.is_finite() && v > 0.0 {
            self.game.gold += v;
            self.game.stats.gold_earned += v;
        }
    }

    /// Start over from zone 1.
    #[func]
    fn reset(&mut self) {
        self.game = Game::default();
        self.events.clear();
    }

    /// Events since the last call, oldest first. Each is a dictionary with a "kind" key:
    /// spawned, hit (damage), killed (gold, boss), zone_opened (zone), hero_joined (number),
    /// hero_evolved (from, number), skill_unlocked (type), boss_failed (auto_was_on), doubled (number).
    #[func]
    fn take_events(&mut self) -> Array<VarDictionary> {
        let mut out = Array::new();
        for e in self.events.drain(..) {
            let mut d = VarDictionary::new();
            match e {
                Event::Spawned => {
                    d.set("kind", "spawned");
                }
                Event::Hit(damage) => {
                    d.set("kind", "hit");
                    d.set("damage", damage);
                }
                Event::Killed { gold, boss } => {
                    d.set("kind", "killed");
                    d.set("gold", gold);
                    d.set("boss", boss);
                }
                Event::ZoneOpened(z) => {
                    d.set("kind", "zone_opened");
                    d.set("zone", z as i64);
                }
                Event::BossFailed { auto_was_on } => {
                    d.set("kind", "boss_failed");
                    d.set("auto_was_on", auto_was_on);
                }
                Event::Doubled(number) => {
                    d.set("kind", "doubled");
                    d.set("number", number as i64);
                }
                Event::HeroJoined(number) => {
                    d.set("kind", "hero_joined");
                    d.set("number", number as i64);
                }
                Event::HeroEvolved { from, to } => {
                    d.set("kind", "hero_evolved");
                    d.set("from", from as i64);
                    d.set("number", to as i64);
                }
                Event::SkillUnlocked(t) => {
                    d.set("kind", "skill_unlocked");
                    d.set("type", t as i64);
                }
            }
            out.push(&d);
        }
        out
    }

    // ----- player -----

    #[func]
    fn gold(&self) -> f64 {
        self.game.gold
    }
    #[func]
    fn zone(&self) -> i64 {
        self.game.zone as i64
    }
    #[func]
    fn highest_zone(&self) -> i64 {
        self.game.highest as i64
    }
    #[func]
    fn kills(&self) -> i64 {
        self.game.kills as i64
    }
    #[func]
    fn kills_needed(&self) -> i64 {
        rules::KILLS_NEEDED as i64
    }
    #[func]
    fn auto_advance(&self) -> bool {
        self.game.auto_advance
    }
    #[func]
    fn dps(&self) -> f64 {
        self.game.dps(&self.data)
    }

    // ----- the monster in front of you -----

    #[func]
    fn monster_hp(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.hp)
    }
    #[func]
    fn monster_max_hp(&self) -> f64 {
        self.game.monster.as_ref().map_or(1.0, |m| m.max)
    }
    #[func]
    fn monster_is_boss(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.boss)
    }
    #[func]
    fn monster_is_dead(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.dead > 0.0)
    }
    #[func]
    fn boss_time_left(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.timer.max(0.0))
    }
    #[func]
    fn boss_time_total(&self) -> f64 {
        rules::BOSS_TIME
    }
    /// Pokédex number (1 to 1025) of the monster.
    #[func]
    fn monster_dex_number(&self) -> i64 {
        self.sp() as i64 + 1
    }
    #[func]
    fn monster_name(&self) -> GString {
        GString::from(self.data.display_name(self.game.zone).as_str())
    }
    #[func]
    fn monster_types(&self) -> PackedInt32Array {
        self.data.dex[self.sp()].types.iter().map(|&t| t as i32).collect()
    }
    #[func]
    fn monster_stage(&self) -> i64 {
        self.data.dex[self.sp()].stage as i64
    }
    #[func]
    fn monster_family(&self) -> i64 {
        self.data.dex[self.sp()].family as i64
    }
    #[func]
    fn monster_legendary(&self) -> bool {
        self.data.dex[self.sp()].legendary
    }

    // ----- zones -----

    #[func]
    fn is_boss_zone(&self, z: i64) -> bool {
        rules::is_boss(z.max(1) as u32)
    }
    /// Main type of the creature on zone `z`, for colouring the zone strip.
    #[func]
    fn zone_main_type(&self, z: i64) -> i64 {
        self.data.dex[self.data.dex_of(z.max(1) as u32)].types[0] as i64
    }

    // ----- types -----

    #[func]
    fn type_count(&self) -> i64 {
        TYPES as i64
    }
    #[func]
    fn type_name(&self, t: i64) -> GString {
        GString::from(ok_type(t).map_or("", |t| rules::TYPE_NAMES[t]))
    }
    #[func]
    fn type_colour(&self, t: i64) -> Color {
        Color::from_html(ok_type(t).map_or("#888888", |t| rules::TYPE_COLOURS[t])).unwrap_or(Color::GRAY)
    }

    // ----- type skills -----

    #[func]
    fn skill_unlocked(&self, t: i64) -> bool {
        ok_type(t).is_some_and(|t| self.game.skill_unlocked(t))
    }
    /// Start a type's boost. False if it is locked or recharging.
    #[func]
    fn use_skill(&mut self, t: i64) -> bool {
        ok_type(t).is_some_and(|t| self.game.use_skill(t))
    }
    /// Seconds of boost left (0 when it is not running).
    #[func]
    fn skill_time_left(&self, t: i64) -> f64 {
        ok_type(t).map_or(0.0, |t| self.game.skills[t].on)
    }
    /// Seconds until it can be used again (0 when it is ready).
    #[func]
    fn skill_wait(&self, t: i64) -> f64 {
        ok_type(t).map_or(0.0, |t| self.game.skills[t].wait)
    }
    #[func]
    fn skill_duration(&self) -> f64 {
        rules::SKILL_TIME
    }
    /// Let skills recharge for time spent away.
    #[func]
    fn pass_skill_time(&mut self, seconds: f64) {
        self.game.pass_skill_time(seconds.max(0.0));
    }

    // ----- heroes, by position 0 (the Trainer) to hero_count() - 1 -----

    #[func]
    fn hero_count(&self) -> i64 {
        self.game.heroes.len() as i64
    }
    /// Positions in the order to list them: highest Pokédex number first, the Trainer last.
    #[func]
    fn hero_order(&self) -> PackedInt32Array {
        let mut order: Vec<i32> = (0..self.game.heroes.len() as i32).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(self.game.heroes[i as usize].number));
        order.into_iter().collect()
    }
    /// Pokédex number, 0 for the Trainer.
    #[func]
    fn hero_number(&self, i: i64) -> i64 {
        self.ok_hero(i).map_or(0, |i| self.game.heroes[i].number as i64)
    }
    /// Name for a Pokédex number (0: the Trainer).
    #[func]
    fn name_of(&self, number: i64) -> GString {
        let c = u32::try_from(number).ok().filter(|&n| n as usize <= self.data.dex.len()).and_then(|n| self.data.creature(n));
        GString::from(c.map_or(rules::TRAINER_NAME, |c| c.name.as_str()))
    }
    #[func]
    fn hero_types(&self, i: i64) -> PackedInt32Array {
        self.ok_hero(i)
            .and_then(|i| self.data.creature(self.game.heroes[i].number))
            .map_or_else(PackedInt32Array::new, |c| c.types.iter().map(|&t| t as i32).collect())
    }
    #[func]
    fn hero_level(&self, i: i64) -> i64 {
        self.ok_hero(i).map_or(0, |i| self.game.heroes[i].level as i64)
    }
    /// Damage per second before effectiveness, with upgrades and running skills.
    #[func]
    fn hero_dps(&self, i: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.hero_dps(&self.data, i))
    }
    /// Damage a level adds, before effectiveness.
    #[func]
    fn hero_next_level_gain(&self, i: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.next_level_gain(&self.data, i))
    }
    /// How well the hero hits the current monster: 2, 4, 1, 0.5, 0.25...
    #[func]
    fn hero_effectiveness(&self, i: i64) -> f64 {
        self.ok_hero(i).map_or(1.0, |i| self.data.hero_effectiveness(self.game.heroes[i].number, self.sp()))
    }
    /// Price of buying `q` levels (0 or less: as many as affordable).
    #[func]
    fn hero_price(&self, i: i64, q: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.bulk(i, qty(q)).1)
    }
    /// Number of levels `q` would buy (useful for Max).
    #[func]
    fn hero_levels_for(&self, i: i64, q: i64) -> i64 {
        self.ok_hero(i).map_or(0, |i| self.game.bulk(i, qty(q)).0 as i64)
    }
    /// True once after loading a save from before creatures were heroes, whose gold was given back.
    #[func]
    fn take_refunded(&mut self) -> bool {
        std::mem::take(&mut self.game.refunded)
    }

    // ----- upgrades: 7 per hero, none for the Trainer -----

    #[func]
    fn upgrade_count(&self) -> i64 {
        7
    }
    #[func]
    fn upgrade_level(&self, k: i64) -> i64 {
        rules::UPGRADE_LEVELS.get(k as usize).map_or(0, |&l| l as i64)
    }
    #[func]
    fn hero_has_upgrades(&self, i: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.heroes[i].has_upgrades())
    }
    #[func]
    fn upgrade_price(&self, i: i64, k: i64) -> f64 {
        self.ok_upgrade(i, k).map_or(0.0, |(i, k)| self.game.heroes[i].upgrade_price(k))
    }
    #[func]
    fn upgrade_text(&self, i: i64, k: i64) -> GString {
        let Some((i, k)) = self.ok_upgrade(i, k) else { return GString::new() };
        let c = self.data.creature(self.game.heroes[i].number);
        let text = match rules::upgrade(c.map_or(0, |c| c.family), k) {
            rules::Upgrade::Own(x) => format!("{} hits {x} times as hard", c.map_or(rules::TRAINER_NAME, |c| &c.name)),
            rules::Upgrade::All(x) => format!("every hero does {:.0}% more damage", x * 100.0),
            rules::Upgrade::Gold(x) => format!("{:.0}% more gold", x * 100.0),
        };
        GString::from(text.as_str())
    }
    #[func]
    fn upgrade_owned(&self, i: i64, k: i64) -> bool {
        self.ok_upgrade(i, k).is_some_and(|(i, k)| self.game.heroes[i].owns(k))
    }
    #[func]
    fn upgrade_affordable(&self, i: i64, k: i64) -> bool {
        self.ok_upgrade(i, k).is_some_and(|(i, k)| self.game.can_buy_upgrade(i, k))
    }
    #[func]
    fn buy_upgrade(&mut self, i: i64, k: i64) -> bool {
        self.ok_upgrade(i, k).is_some_and(|(i, k)| self.game.buy_upgrade(i, k))
    }

    // ----- saving -----

    #[func]
    fn save_json(&self) -> GString {
        GString::from(self.game.to_json().as_str())
    }
    /// Load a save. Returns false (and keeps the current game) if the text is not a valid save.
    #[func]
    fn load_json(&mut self, s: GString) -> bool {
        match Game::from_json(&self.data, &s.to_string()) {
            Some(g) => {
                self.game = g;
                self.events.clear();
                true
            }
            None => false,
        }
    }
    /// Gold earned while away for `seconds` (capped at 24 hours). Does not add it; call add_gold.
    #[func]
    fn offline_gold(&self, seconds: f64) -> f64 {
        self.game.offline_gold(&self.data, seconds)
    }

    // ----- helpers -----

    /// Whole number for display, Clicker Heroes style: 33,840 / 146M / 10,191M (rounded down).
    #[func]
    fn format_number(&self, n: f64) -> GString {
        GString::from(format_number(n).as_str())
    }

    /// Same as format_number but rounded up, for prices (so "5" never hides a price of 5.35).
    #[func]
    fn format_price(&self, n: f64) -> GString {
        GString::from(format_whole(n, true).as_str())
    }
}

impl IncrementalGame {
    fn ok_hero(&self, i: i64) -> Option<usize> {
        usize::try_from(i).ok().filter(|&i| i < self.game.heroes.len())
    }

    fn ok_upgrade(&self, i: i64, k: i64) -> Option<(usize, usize)> {
        self.ok_hero(i).filter(|_| (0..7).contains(&k)).map(|i| (i, k as usize))
    }

    fn sp(&self) -> usize {
        self.game.monster.as_ref().map_or_else(|| self.data.dex_of(self.game.zone), |m| m.sp)
    }
}

/// Whole number for display, rounded down.
pub fn format_number(n: f64) -> String {
    format_whole(n, false)
}

/// Whole numbers only, like Clicker Heroes: use the smallest suffix that leaves at most 5 digits,
/// with commas. 950, 33,840, 146M, 10,191M, 37,586Qa. Past the suffixes: 12,345e36.
pub fn format_whole(n: f64, round_up: bool) -> String {
    if !n.is_finite() {
        return "Infinity".into();
    }
    let n = n.max(0.0);
    const U: [&str; 12] = ["", "K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc"];
    let whole = |v: f64| if round_up { (v - 1e-9).ceil().max(0.0) } else { (v + 1e-9).floor() };
    let mut tier = 0usize;
    loop {
        let v = whole(n / 1000f64.powi(tier as i32));
        if v < 100_000.0 {
            let s = commas(v as u64);
            return if tier < U.len() { format!("{s}{}", U[tier]) } else { format!("{s}e{}", tier * 3) };
        }
        tier += 1;
        if tier > 400 {
            return "Infinity".into();
        }
    }
}

fn commas(v: u64) -> String {
    let s = v.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn numbers() {
        use super::{format_number as f, format_whole};
        assert_eq!(f(5.0), "5");
        assert_eq!(f(2.5), "2");
        assert_eq!(f(950.0), "950");
        assert_eq!(f(33_840.0), "33,840");
        assert_eq!(f(146_700_000.0), "146M");
        assert_eq!(f(10_191_000_000.0), "10,191M");
        assert_eq!(f(509e9), "509B");
        assert_eq!(f(37_586e15), "37,586Qa");
        assert_eq!(f(1.6e3), "1,600");
        assert_eq!(format_whole(5.35, true), "6");
        assert_eq!(format_whole(5.0, true), "5");
        assert!(f(1e40).ends_with("e36"));
    }
}
