labels = (
    "item_a", "item_bb", "item_ccc", "item_dddd",
    "node_a", "node_bb", "node_ccc", "node_dddd",
    "tile_a", "tile_bb", "tile_ccc", "tile_dddd",
)

total = 0
for r in range(50):
    table = {}
    for i in range(200):
        table[i] = labels[(i + r) % 12]
    hits = 0
    for j in range(200):
        val = table.get(j, "miss")
        if val == "item_a" or val == "node_bb" or val == "tile_ccc":
            hits += 1
    total += hits + len(table)
print(total)
