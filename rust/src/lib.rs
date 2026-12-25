//! Godot side of the Rust code: a `ThumpGame` node that the Godot scenes talk to.
//! The rules live in `rules.rs`; this file only translates between them and Godot.

pub mod rules;

use godot::prelude::*;
use rules::{Data, Event, Game, Qty, TYPES};

struct ErinsFirstIncrementalExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ErinsFirstIncrementalExtension {}

/// Holds the game state. Add one to the scene tree and call `tick` every frame.
///
/// Events (kills, new zones, boss failures) are queued rather than emitted as signals,
/// so a script reacting to one can safely call back into this node. Read them with `take_events`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct ThumpGame {
    base: Base<Node>,
    data: Data,
    game: Game,
    events: Vec<Event>,
}

#[godot_api]
impl INode for ThumpGame {
    fn init(base: Base<Node>) -> Self {
        ThumpGame { base, data: Data::load(), game: Game::default(), events: Vec::new() }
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
impl ThumpGame {
    // ----- time and actions -----

    /// Advance the game by `dt` seconds.
    #[func]
    fn tick(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 1.0);
        self.game.step(&self.data, dt, &mut self.events);
    }

    /// Tap the monster. Returns the damage dealt.
    #[func]
    fn tap(&mut self) -> f64 {
        self.game.tap(&self.data, &mut self.events)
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
    /// spawned, killed (gold, boss), zone_opened (zone), type_opened (type), boss_failed (auto_was_on), doubled (type).
    #[func]
    fn take_events(&mut self) -> Array<VarDictionary> {
        let mut out = Array::new();
        for e in self.events.drain(..) {
            let mut d = VarDictionary::new();
            match e {
                Event::Spawned => {
                    d.set("kind", "spawned");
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
                Event::Doubled(i) => {
                    d.set("kind", "doubled");
                    d.set("type", i as i64);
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
    #[func]
    fn tap_damage(&self) -> f64 {
        self.game.tap_damage_with(self.game.dps(&self.data))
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
        ok_type(i).map_or(0.0, |i| {
            let l = self.game.levels[i] + 1;
            rules::BASE_DMG * l as f64 * rules::level_mult(l) - self.game.type_dps(i)
        })
    }
    /// How well the type hits the current monster: 2, 4, 1, 0.5, 0.25...
    #[func]
    fn type_effectiveness(&self, i: i64) -> f64 {
        ok_type(i).map_or(1.0, |i| self.data.effectiveness(i, self.sp()))
    }
    /// Price of buying `q` levels (0 or less: as many as affordable).
    #[func]
    fn type_price(&self, i: i64, q: i64) -> f64 {
        ok_type(i).map_or(0.0, |i| self.game.bulk(i, qty(q)).1)
    }
    /// Number of levels `q` would buy (useful for Max).
    #[func]
    fn type_levels_for(&self, i: i64, q: i64) -> i64 {
        ok_type(i).map_or(0, |i| self.game.bulk(i, qty(q)).0 as i64)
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

    /// Short number for display: 950, 12.3K, 4.56M ... then 1.23e45.
    #[func]
    fn format_number(&self, n: f64) -> GString {
        GString::from(format_number(n).as_str())
    }
}

impl ThumpGame {
    fn sp(&self) -> usize {
        self.game.monster.as_ref().map_or_else(|| self.data.dex_of(self.game.zone), |m| m.sp)
    }
}

pub fn format_number(n: f64) -> String {
    if !n.is_finite() {
        return "∞".into();
    }
    if n < 1000.0 {
        return if n < 10.0 && n.fract() != 0.0 { format!("{n:.1}") } else { format!("{}", n.floor()) };
    }
    const U: [&str; 11] = ["K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc"];
    let e = (n.log10() / 3.0 + 1e-9).floor() as usize;
    if e <= U.len() {
        let v = n / 10f64.powi((e * 3) as i32);
        if v < 100.0 {
            format!("{v:.2}{}", U[e - 1])
        } else {
            format!("{v:.0}{}", U[e - 1])
        }
    } else {
        format!("{n:.2e}")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn numbers() {
        assert_eq!(super::format_number(5.0), "5");
        assert_eq!(super::format_number(2.5), "2.5");
        assert_eq!(super::format_number(12345.0), "12.35K");
        assert_eq!(super::format_number(4.5e6), "4.50M");
    }
}
