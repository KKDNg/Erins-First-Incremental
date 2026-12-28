import have from '../pictures.json';

/** Where the creature pictures are: next to the app, or one folder up while it lives beside the old game. */
const AT = import.meta.env.VITE_PICTURES ?? './';
const pad = (n: number) => String(n).padStart(4, '0');

export const creature = (n: number, shiny = false) => {
  const marks = shiny ? have.shiny : have.pics;
  return `${AT}${shiny ? 'shiny' : 'pics'}/${pad(n)}.webp?v=${marks.slice(n * 4 - 4, n * 4)}`;
};

/** "Lt. Surge" is ltsurge.webp, and "Boulder Badge" is boulder.webp. */
const key = (name: string) => name.toLowerCase().replaceAll('é', 'e').replace('badge', '').replace(/[^a-z0-9]/g, '');
const find = (kind: 'types' | 'badges' | 'trainers' | 'items', ...names: string[]) => {
  const k = names.map(key).find((x) => (have[kind] as string[]).includes(x));
  return k ? `./img/${kind}/${k}.webp` : null;
};
export const type = (name: string) => find('types', name);
export const badge = (region: string, prize: string) => find('badges', region + prize, prize);
export const trainer = (name: string) => find('trainers', name);
export const item = (name: string) => find('items', name);
export const you = have.trainer ? './img/trainer.webp' : null;

const all = Array.from({ length: 1025 }, (_, i) => i + 1);
export const everyPicture = () => [...all.map((n) => creature(n)), ...all.map((n) => creature(n, true))];

/** Fetch it now, so it is there when its creature appears. */
export const prefetch = (n: number) => void (new Image().src = creature(((n - 1) % 1025) + 1));
