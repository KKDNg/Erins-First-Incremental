/** 4:05 or 38 */
export function clock(seconds: number): string {
  const t = Math.ceil(seconds);
  return t >= 60 ? `${Math.floor(t / 60)}:${String(t % 60).padStart(2, '0')}` : String(t);
}

/** 3:04:05 */
export function clockLong(seconds: number): string {
  const t = Math.ceil(seconds);
  const two = (n: number) => String(n).padStart(2, '0');
  return `${Math.floor(t / 3600)}:${two(Math.floor(t / 60) % 60)}:${two(t % 60)}`;
}

export function longTime(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  if (minutes < 1) return 'a moment';
  if (minutes < 120) return `${minutes} minute${minutes === 1 ? '' : 's'}`;
  return minutes < 48 * 60 ? `${Math.floor(minutes / 60)} hours` : `${Math.floor(minutes / 1440)} days`;
}

export const capital = (t: string) => t.replace(/(^|\s)\S/g, (c) => c.toUpperCase());
export const s_ = (n: number) => (n === 1 ? '' : 's');
export const names = (all: string[]) => (all.length < 2 ? all.join('') : `${all.slice(0, -1).join(', ')} And ${all.at(-1)}`);
/** 0.7 stays 0.7, 90.0 becomes 90. */
export const size = (x: number) => (Number.isInteger(Math.round(x * 10) / 10) ? String(Math.round(x)) : x.toFixed(1));

export const LEVELS = ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI', 'XII'];
/** Place names for the scenery, by the creature's main type. */
export const PLACES = ['Meadow Road', 'Cinder Flats', 'Brine Shore', 'Thunder Ridge', 'Greenmeadow', 'Frost Hollow', 'Dojo Steps', 'Murk Bog', 'Dune Sea',
  'Sky Ledge', 'Dream Garden', 'Hive Woods', 'Grumble Caves', 'Hushwood', 'Wyrm Peak', 'Shadow Alley', 'Iron Works', 'Fairy Glade'];
/** The Trainer's upgrades, one every 1,000 levels. */
export const TRAINER_BOOSTS = ['Running Shoes', 'Town Map', 'Old Rod', 'Bicycle', 'Good Rod', 'Exp. Share', 'Super Rod', 'Itemfinder', 'Vs. Seeker', 'Poké Flute', 'Silph Scope',
  'Coin Case', 'S.S. Ticket'];
/** What a Poké Job is, by the type it asks for. */
export const JOBS = [
  ['Delivery Round', 'Shop Helpers'], ['Glassworks Furnace', 'Bakery Ovens'], ['Harbour Clean-Up', 'Fire Brigade'], ['Power Plant Shift', 'Lighthouse Repair'],
  ['Berry Orchard', 'Garden Show'], ['Ice Sculptures', 'Cold Storage'], ['Moving Day', 'Dojo Training'], ['Medicine Lab', 'Pest Control'], ['Tunnel Digging', 'Pottery Clay'],
  ['Air Mail', 'Mountain Rescue'], ['Lost And Found', 'Puzzle Testing'], ['Silk Weaving', 'Honey Harvest'], ['Quarry Work', 'Wall Building'], ['Haunted House', 'Night Watch'],
  ['Treasure Guard', 'Stunt Show'], ['Night Market', 'Detective Work'], ['Railway Repair', 'Bridge Building'], ['Birthday Party', 'Flower Parade']];
