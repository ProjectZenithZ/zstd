const m = new Map();

for (let i = 0; i < 2000; i++) {
  m.set(i, i * 3 + 1);
}

let lookupSum = 0;
for (let j = 0; j < 10000; j++) {
  const key = (j * 13) % 2500;
  const v = m.get(key);
  if (v !== undefined) lookupSum += v;
}

for (let k = 0; k < 2000; k++) {
  m.set(k, k * 5 + 2);
}

for (let r = 0; r < 500; r++) {
  m.delete(r * 4);
}

let remSum = 0;
for (const v of m.values()) {
  remSum += v;
}
console.log(lookupSum + remSum);
