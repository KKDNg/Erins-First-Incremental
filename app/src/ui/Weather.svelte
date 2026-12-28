<script lang="ts">
  /** Rain, snow, sand, fog, wind and sunlight in front of the creature. `kind` is the number in the rules, 0 is clear. */
  let { kind }: { kind: number } = $props();
  let canvas: HTMLCanvasElement;
  const seeds = Array.from({ length: 60 }, (_, i) => [(i * 0.61803) % 1, (i * 0.75487) % 1, (i * 0.56984) % 1]);
  const wrap = (x: number, m: number) => ((x % m) + m) % m;
  $effect(() => {
    const k = kind;
    if (k < 1) return;
    const c = canvas.getContext('2d')!;
    const ratio = Math.min(2, devicePixelRatio);
    const [w, h] = [canvas.clientWidth, canvas.clientHeight];
    canvas.width = w * ratio;
    canvas.height = h * ratio;
    c.scale(ratio, ratio);
    c.lineCap = 'round';
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const line = (x: number, y: number, x2: number, y2: number, colour: string, width: number) => { c.strokeStyle = colour; c.lineWidth = width; c.beginPath(); c.moveTo(x, y); c.lineTo(x2, y2); c.stroke(); };
    let id = 0;
    let last = 0;
    const draw = (ms: number) => {
      if (!still) id = requestAnimationFrame(draw);
      if (ms - last < 30) return;
      last = ms;
      const t = ms / 1000;
      c.clearRect(0, 0, w, h);
      if (k === 1) {
        c.fillStyle = 'rgba(255,209,89,.08)'; c.fillRect(0, 0, w, h);
        for (let i = 0; i < 5; i++) {
          const a = 0.28 + i * 0.24 + 0.05 * Math.sin(t * 0.4 + i);
          c.fillStyle = `rgba(255,230,128,${0.09 + 0.03 * Math.sin(t * 0.8 + i * 1.7)})`;
          c.beginPath(); c.moveTo(-20, -12); c.lineTo(Math.cos(a) * 700, Math.sin(a) * 700); c.lineTo(Math.cos(a + 0.1) * 700, Math.sin(a + 0.1) * 700); c.fill();
        }
      } else if (k === 2) {
        c.fillStyle = 'rgba(51,89,153,.12)'; c.fillRect(0, 0, w, h);
        for (const [a, b, z] of seeds) { const y = wrap(b + t * (1.3 + z * 0.5), 1.1) * h; const x = wrap(a - (y / h) * 0.12, 1) * w; line(x, y, x - 3, y + 11 + 6 * z, `rgba(191,222,255,${0.28 + 0.25 * z})`, 1.3); }
      } else if (k === 3) {
        c.fillStyle = 'rgba(204,158,77,.15)'; c.fillRect(0, 0, w, h);
        for (const [a, b, z] of seeds) { const x = wrap(a + t * (0.5 + z * 0.7), 1.1) * w; const y = (b + 0.02 * Math.sin(t * 3 + a * 20)) * h; line(x, y, x - 10 - 18 * z, y + 1, `rgba(242,204,128,${0.18 + 0.3 * z})`, 1 + z); }
      } else if (k === 4) {
        for (const [a, b, z] of seeds) { c.fillStyle = `rgba(255,255,255,${0.45 + 0.4 * z})`; c.beginPath(); c.arc(wrap(a + 0.03 * Math.sin(t * (0.5 + z) + a * 30), 1) * w, wrap(b + t * (0.07 + z * 0.09), 1.05) * h, 1 + 1.8 * z, 0, 7); c.fill(); }
      } else if (k === 5) {
        for (const [a, b, z] of seeds.slice(0, 10)) { const x = (wrap(a + t * (0.012 + 0.02 * z), 1.5) - 0.25) * w; const y = (0.3 + 0.65 * b) * h; const r = 0.22 * w; const f = c.createRadialGradient(x, y, 0, x, y, r); f.addColorStop(0, 'rgba(209,209,235,.16)'); f.addColorStop(1, 'rgba(209,209,235,0)'); c.fillStyle = f; c.fillRect(x - r, y - r, 2 * r, 2 * r); }
      } else {
        for (const [a, b, z] of seeds.slice(0, 12)) { const x = wrap(a + t * (0.35 + 0.3 * z), 1.4) * w - 0.2 * w; const y = (0.12 + 0.75 * b) * h; c.strokeStyle = 'rgba(255,255,255,.24)'; c.lineWidth = 1.6; c.beginPath(); for (let i = 0; i < 14; i++) c.lineTo(x - i * 6, y + 6 * Math.sin(i * 0.35 + z * 9)); c.stroke(); }
      }
    };
    id = requestAnimationFrame(draw);
    return () => { cancelAnimationFrame(id); c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, canvas.width, canvas.height); };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }</style>
