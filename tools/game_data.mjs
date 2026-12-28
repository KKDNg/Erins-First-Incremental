// Asks the finished game about itself, for tools/game_data.py. Usage: node tools/game_data.mjs > /tmp/game.json
import { execSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
const root = new URL('..', import.meta.url);
const { default: init, Bridge } = await import(new URL('app/src/wasm/erin_web.js', root));
await init({ module_or_path: readFileSync(new URL('app/src/wasm/erin_web_bg.wasm', root)) });
const g = new Bridge();
const range = (n) => Array.from({ length: n }, (_, i) => i);
const T = (t) => g.type_name(t);
const out = JSON.parse(execSync('cargo run -q --release --example sheet', { cwd: new URL('rust', root), maxBuffer: 1e9 }));
out.creatures.forEach((c, i) => {
  const n = i + 1;
  const a = g.about(n);
  Object.assign(c, { n, name: g.name_of(n), types: [...g.types_of(n)].map(T), attack: g.base_stats(n)[0], speed: g.base_stats(n)[1], crit: g.critical_chance(n), after: a.from ? g.name_of(a.from) : '', category: a.category, text: a.text,
    ability: g.ability_name(n), does: g.ability_text(n), legendary: g.is_legendary(n), mega: g.has_mega(n) });
});
out.regions = range(9).map((r) => ({ name: g.region_name(r), first: g.first_number(r), last: g.region_last_zone(r), key: g.key_item_name(r), keyText: g.key_item_text(r),
  trainers: range(13).map((w) => ({ name: g.trainer_name(r, w), place: g.trainer_place(r, w), prize: g.trainer_prize(r, w), gives: g.prize_text(r, w), type: g.trainer_type(r, w) < 0 ? '' : T(g.trainer_type(r, w)), zone: w < 8 ? g.gym_zone(r, w) : g.region_last_zone(r), team: [...g.trainer_team(r, w)].map((n) => g.name_of(n)), ball: g.ball_from(w) < 0 ? '' : g.ball_name(g.ball_from(w)) })) }));
out.balls = range(4).map((k) => [g.ball_name(k), g.ball_boost(k)]);
out.berries = range(g.berry_kinds()).map((b) => [g.berry_name(b), g.berry_hours(b), g.berry_text(b)]);
out.weather = range(7).map((w) => [g.weather_name(w), [...g.weather_types(w)].map(T).join(', '), g.weather_percent()]);
out.types = range(18).map((t) => ({ name: T(t), colour: g.type_colour(t), region: g.region_name(g.type_region(t)) }));
const save = JSON.parse(readFileSync(new URL('app/tests/saves/z900.json', root)));
save.bp = 1e9; save.best_ever = 10250; save.items = save.items.map(() => 0);
g.load_json(JSON.stringify(save));
out.items = range(g.item_count()).map((i) => {
  const [name, each, first] = [g.item_name(i), g.item_text(i, true), g.item_price(i, 1)];
  g.buy_item(i, 1);
  const second = g.item_price(i, 1);
  let max = 1;
  while (max < 200 && !g.item_is_done(i)) { const s = JSON.parse(g.save_json()); s.bp = 1e12; g.load_json(JSON.stringify(s)); if (!g.buy_item(i, 1)) break; max++; }
  return { name, each, first, second, max: max >= 200 ? 'No end' : max, full: max >= 200 ? '' : g.item_text(i, false) };
});
out.natures = range(25).map((k) => {
  save.heroes[1].nature = k;
  g.load_json(JSON.stringify(save));
  const f = g.flavour_of(1);
  return [g.nature_name(1), g.nature_text(1), f < 5 ? g.flavour_name(f) : 'None'];
});
console.log(JSON.stringify(out));
