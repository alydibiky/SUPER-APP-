// 10,000 generated margins for notes_layout.js (+ held-out seeds). Checks every rule on every page.
//   node test_notes_layout.mjs <from_seed> <n>
import { layOut } from "./notes_layout.js";
function rng(seed) { let s = seed >>> 0 || 1; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296); }
const pick = (r, a) => a[Math.floor(r() * a.length)];
function make(seed) {
  const r = rng(seed * 7919 + 17), flags = new Set();
  const H = pick(r, [595, 792, 842, 1191, 300, 612, 1008, 420, 2000]);
  const n = Math.floor(r() * 41);
  const gap = pick(r, [0, 2, 4, 6, 8, 10, 12]);
  const cards = [];
  const spot = r() * H;
  for (let i = 0; i < n; i++) {
    const k = r();
    let want = k < 0.2 ? (flags.add("crowd"), spot + r() * 20) : k < 0.3 ? (flags.add("bottom"), H - r() * 30) : k < 0.35 ? (flags.add("past"), H + r() * 100) : k < 0.4 ? (flags.add("neg"), -r() * 20) : r() * H;
    let height = r() < 0.05 ? (flags.add("zero"), 0) : r() < 0.1 ? (flags.add("tall"), 100 + r() * 300) : 20 + r() * 60;
    if (r() < 0.03) { flags.add("text"); want = String(want); }
    cards.push({ id: "n" + i, want, height });
  }
  return { H, gap, cards, flags };
}
function check(c, out) {
  const errs = [];
  const want = new Map(c.cards.map((x, i) => [x.id, { w: Math.max(0, Number(x.want) || 0), i, h: x.height }]));
  const cs = out.cards;
  if (cs.length !== c.cards.length) errs.push("count");
  for (let k = 1; k < cs.length; k++) {
    const a = want.get(cs[k - 1].id), b = want.get(cs[k].id);
    if (a.w > b.w || (a.w === b.w && a.i > b.i)) errs.push("order");
    if (cs[k].top < cs[k - 1].top + cs[k - 1].height + c.gap - 1e-9) errs.push("overlap");
  }
  for (const x of cs) if (x.top < -1e-9) errs.push("above");
  const total = c.cards.reduce((s, x) => s + x.height, 0) + c.gap * Math.max(0, c.cards.length - 1);
  if (total <= c.H + 1e-9) {
    if (out.extra > 1e-9) errs.push("extra_when_fits");
    for (const x of cs) if (x.top + x.height > c.H + 1e-6) errs.push("past_bottom");
  } else if (out.extra < total - c.H - 1e-6) errs.push("extra_too_small");
  // a card is never moved UP above its sentence unless something below needs the room (rule 4), and never moved
  // DOWN more than the cards above force (rule 2): check against an independent push-down-only placement
  let bottom = -Infinity; const push = new Map();
  for (const x of [...c.cards.map((x, i) => ({ id: x.id, w: Math.max(0, Number(x.want) || 0), i, h: x.height }))].sort((a, b) => a.w - b.w || a.i - b.i)) {
    const t = Math.max(x.w, bottom + c.gap, 0); push.set(x.id, t); bottom = t + x.h;
  }
  for (const x of cs) if (x.top > push.get(x.id) + 1e-6) errs.push("pushed_too_far");
  if (total <= c.H && bottom <= c.H + 1e-9) for (const x of cs) if (Math.abs(x.top - push.get(x.id)) > 1e-6) errs.push("moved_without_need");
  return [...new Set(errs)];
}
const [from, n] = [Number(process.argv[2] || 1), Number(process.argv[3] || 10000)];
let ok = 0; const fails = []; const shapes = new Set();
for (let s = from; s < from + n; s++) {
  const c = make(s); const out = layOut(c.cards, c.H, c.gap); const e = check(c, out);
  if (!e.length) ok++; else if (fails.length < 5) fails.push({ seed: s, e });
  shapes.add([c.H, c.cards.length, c.gap, [...c.flags].sort().join("+"), out.extra > 0].join("|"));
}
console.log(JSON.stringify({ cases: n, pass: ok, shapes: +(100 * shapes.size / n).toFixed(1), fails }));
