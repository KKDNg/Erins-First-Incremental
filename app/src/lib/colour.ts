type Rgb = [number, number, number];
const read = (c: string): Rgb => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)) as Rgb;
const write = (c: number[]) => '#' + c.map((x) => Math.round(Math.min(255, Math.max(0, x))).toString(16).padStart(2, '0')).join('');

export const mix = (a: string, b: string, t: number) => write(read(a).map((x, i) => x + (read(b)[i] - x) * t));
export const darken = (c: string, by: number) => write(read(c).map((x) => x * (1 - by)));
export const lighten = (c: string, by: number) => write(read(c).map((x) => x + (255 - x) * by));
export const alpha = (c: string, a: number) => `rgba(${read(c).join(',')},${a})`;
