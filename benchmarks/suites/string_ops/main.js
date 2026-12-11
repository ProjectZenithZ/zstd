const labels = [
  "item_a", "item_bb", "item_ccc", "item_dddd",
  "node_a", "node_bb", "node_ccc", "node_dddd",
  "tile_a", "tile_bb", "tile_ccc", "tile_dddd",
];

let total = 0;
for (let round = 0; round < 50; round++) {
  const table = new Map();
  for (let i = 0; i < 200; i++) {
    table.set(i, labels[(i + round) % 12]);
  }
  let hits = 0;
  for (let j = 0; j < 200; j++) {
    const val = table.get(j) ?? "miss";
    if (val === "item_a" || val === "node_bb" || val === "tile_ccc") {
      hits++;
    }
  }
  total += hits + table.size;
}
console.log(total);
