import { g, list, num } from './state.svelte';
import { TRAINER_BOOSTS } from './text';

/** The small pictures on a monster's row. `id` is a move's number, or one of these: */
const EVOLUTION = -1;
const ABILITY = -2;
const MASTER = -3; // the boost at level 1000
const NATURE = -4;

export type Look = 'attack' | 'team' | 'gold' | 'evolved' | 'same' | 'ability' | 'master' | 'nature';
export type State = 'locked' | 'saving' | 'ready' | 'learned' | 'plain';
export type Upgrade = { id: number; look: Look; state: State; flavour?: number };

const KINDS: Look[] = ['attack', 'team', 'gold'];

/** The Trainer has his own: every one bought so far and the next, numbered from 0. */
export function upgradesOf(i: number): Upgrade[] {
  if (g.hero_number(i) === 0) {
    const have = g.trainer_boosts();
    return Array.from({ length: have + 1 }, (_, k) => ({ id: k, look: 'team',
      state: k < have ? 'learned' : g.can_buy_trainer_boost() ? 'ready' : g.hero_level(i) >= g.trainer_boost_level(k) ? 'saving' : 'locked' }));
  }
  const f = g.flavour_of(i);
  const level = g.hero_level(i);
  const all: Upgrade[] = [
    { id: ABILITY, look: 'ability', state: g.ability_works(i) ? 'learned' : 'saving' },
    { id: NATURE, look: 'nature', flavour: f, state: f < 5 && g.treat_left(f) > 0 ? 'ready' : 'plain' }, // it glows while a berry works
  ];
  if (g.inherited_moves(i) > 0) all.push({ id: EVOLUTION, look: 'evolved', state: 'learned' });
  for (const m of list(g.hero_moves(i))) {
    all.push({ id: m, look: g.move_same_type(i, m) ? 'same' : KINDS[g.move_kind(m)],
      state: g.knows_move(i, m) ? 'learned' : g.can_learn(i, m) ? 'ready' : level >= g.move_level(i, m) ? 'saving' : 'locked' });
  }
  all.push({ id: MASTER, look: 'master', state: level >= g.master_level() ? 'learned' : 'locked' });
  return all;
}

export function buyUpgrade(i: number, u: Upgrade): boolean {
  if (g.hero_number(i) === 0) return u.id === g.trainer_boosts() && g.buy_trainer_boost();
  return u.id >= 0 && g.learn(i, u.id);
}

/** What it is, as a phone has no mouse to point with. */
export function upgradeText(i: number, u: Upgrade): string {
  const n = g.hero_number(i);
  if (n === 0) {
    const state = u.id < g.trainer_boosts() ? 'Learned' : g.hero_level(i) >= g.trainer_boost_level(u.id) ? `Price ${g.format_price(g.trainer_boost_price(u.id))}` : `Needs Level ${num(g.trainer_boost_level(u.id))}`;
    return `${TRAINER_BOOSTS[u.id] ?? `Training ${u.id + 1}`}\n${g.trainer_boost_text()}\n${state}`;
  }
  switch (u.id) {
    case ABILITY: return `${g.ability_name(n)} (Ability)\n${g.ability_text(n)}\n${g.ability_works(i) ? 'Working Now' : 'Not Working Right Now'}`;
    case NATURE: return `${g.nature_name(i)} Nature\n${g.nature_text(i)}\n${g.flavour_of(i) < 5 ? `Likes ${g.flavour_name(g.flavour_of(i))} Berries` : 'Likes No Berries'}`;
    case MASTER: return `Level ${num(g.master_level())}\nx${g.master_boost()} Damage\n${g.hero_level(i) >= g.master_level() ? 'Reached' : 'Comes By Itself At That Level'}`;
    case EVOLUTION: {
      const k = g.inherited_moves(i);
      return `Evolution\nKnows ${k === 1 ? 'The 1 Move' : `All ${k} Moves`} Its Earlier Forms Could Learn`;
    }
  }
  const state = g.knows_move(i, u.id) ? 'Learned' : g.hero_level(i) >= g.move_level(i, u.id) ? `Price ${g.format_price(g.move_price(i, u.id))}` : `Needs Level ${num(g.move_level(i, u.id))}`;
  return `${g.move_name(u.id)}\n${g.move_text(i, u.id)}\n${state}`;
}
