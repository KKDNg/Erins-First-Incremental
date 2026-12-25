//! Godot side of the Rust code: a `IncrementalGame` node that the Godot scenes talk to.
//! The rules live in `rules.rs`; this file only translates between them and Godot.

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

    /// Buy levels of a type. `q` is how many; 0 or less means as many as you can afford.
    #[func]
    fn buy(&mut self, i: i64, q: i64) -> bool {
        match ok_type(i) {
            Some(i) => self.game.buy(i, qty(q), &mut self.events),
            None => false,
        }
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
    /// spawned, hit (damage), killed (gold, boss), zone_opened (zone), type_opened (type), boss_failed (auto_was_on), doubled.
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
                Event::TypeOpened(i) => {
                    d.set("kind", "type_opened");
                    d.set("type", i as i64);
                }
                Event::BossFailed { auto_was_on } => {
                    d.set("kind", "boss_failed");
                    d.set("auto_was_on", auto_was_on);
                }
                Event::Doubled => {
                    d.set("kind", "doubled");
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

    // ----- types (the "heroes") -----

    #[func]
    fn type_count(&self) -> i64 {
        TYPES as i64
    }
    #[func]
    fn type_name(&self, i: i64) -> GString {
        GString::from(ok_type(i).map_or("", |i| rules::TYPE_NAMES[i]))
    }
    #[func]
    fn type_colour(&self, i: i64) -> Color {
        Color::from_html(ok_type(i).map_or("#888888", |i| rules::TYPE_COLOURS[i])).unwrap_or(Color::GRAY)
    }
    #[func]
    fn type_level(&self, i: i64) -> i64 {
        ok_type(i).map_or(0, |i| self.game.levels[i] as i64)
    }
    #[func]
    fn type_is_open(&self, i: i64) -> bool {
        ok_type(i).is_some_and(|i| self.game.is_open(i))
    }
    #[func]
    fn type_unlock_zone(&self, i: i64) -> i64 {
        ok_type(i).map_or(0, |i| rules::unlock_zone(i) as i64)
    }
    /// Damage per second before effectiveness.
    #[func]
    fn type_dps(&self, i: i64) -> f64 {
        ok_type(i).map_or(0.0, |i| self.game.type_dps(i))
    }
    /// Damage a level adds, before effectiveness (for "+N per second" labels).
    #[func]
    fn type_next_level_gain(&self, i: i64) -> f64 {
        ok_type(i).map_or(0.0, |i| self.game.next_level_gain(i))
    }
    /// How well the type hits the current monster: 2, 4, 1, 0.5, 0.25...
    #[func]
    fn type_effectiveness(&self, i: i64) -> f64 {
        ok_type(i).map_or(1.0, |i| self.data.effectiveness(i, self.sp()))
    }
    /// Levels of all types added up. Prices and damage doubling both follow this.
    #[func]
    fn total_level(&self) -> i64 {
        self.game.total_level() as i64
    }
    /// Price of buying `q` levels of any one type (0 or less: as many as affordable).
    #[func]
    fn level_price(&self, q: i64) -> f64 {
        self.game.bulk(qty(q)).1
    }
    /// Number of levels `q` would buy (useful for Max).
    #[func]
    fn levels_for(&self, q: i64) -> i64 {
        self.game.bulk(qty(q)).0 as i64
    }
    /// True once after loading a save from before the shared price, whose levels were refunded.
    #[func]
    fn take_refunded(&mut self) -> bool {
        std::mem::take(&mut self.game.refunded)
    }

    // ----- upgrades: 7 per type -----

    #[func]
    fn upgrade_count(&self) -> i64 {
        7
    }
    #[func]
    fn upgrade_level(&self, k: i64) -> i64 {
        rules::UPGRADE_LEVELS.get(k as usize).map_or(0, |&l| l as i64)
    }
    #[func]
    fn upgrade_price(&self, k: i64) -> f64 {
        if (0..7).contains(&k) { self.game.upgrade_price(k as usize) } else { 0.0 }
    }
    #[func]
    fn upgrade_text(&self, i: i64, k: i64) -> GString {
        match (ok_type(i), (0..7).contains(&k)) {
            (Some(i), true) => GString::from(rules::upgrade_text(i, k as usize).as_str()),
            _ => GString::new(),
        }
    }
    #[func]
    fn upgrade_owned(&self, i: i64, k: i64) -> bool {
        ok_type(i).is_some_and(|i| (0..7).contains(&k) && self.game.owns(i, k as usize))
    }
    #[func]
    fn upgrade_affordable(&self, i: i64, k: i64) -> bool {
        ok_type(i).is_some_and(|i| (0..7).contains(&k) && self.game.can_buy_upgrade(i, k as usize))
    }
    #[func]
    fn buy_upgrade(&mut self, i: i64, k: i64) -> bool {
        ok_type(i).is_some_and(|i| (0..7).contains(&k) && self.game.buy_upgrade(i, k as usize))
    }

    // ----- saving -----

    #[func]
    fn save_json(&self) -> GString {
        GString::from(self.game.to_json().as_str())
    }
    /// Load a save. Returns false (and keeps the current game) if the text is not a valid save.
    #[func]
    fn load_json(&mut self, s: GString) -> bool {
        match Game::from_json(&s.to_string()) {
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
