function absInt(x) { return x < 0 ? -x : x; }
function minInt(a, b) { return a < b ? a : b; }
function maxInt(a, b) { return a > b ? a : b; }
function clampInt(x, lo, hi) {
  if (x < lo) return lo;
  if (x > hi) return hi;
  return x;
}

let acc = 0;
for (let i = 0; i < 100000; i++) {
  const v = ((i * 17) % 1000) - 500;
  const a = absInt(v);
  const c = clampInt(a, 50, 400);
  const m = minInt(c, maxInt(100, i % 500));
  acc += m;
}
console.log(acc);
