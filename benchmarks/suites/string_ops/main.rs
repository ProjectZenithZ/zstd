use std::collections::HashMap;

fn main() {
    let labels = [
        "item_a", "item_bb", "item_ccc", "item_dddd",
        "node_a", "node_bb", "node_ccc", "node_dddd",
        "tile_a", "tile_bb", "tile_ccc", "tile_dddd",
    ];

    let mut total: i64 = 0;
    for round in 0..50 {
        let mut table: HashMap<i64, &str> = HashMap::new();
        for i in 0..200_i64 {
            table.insert(i, labels[((i + round) % 12) as usize]);
        }
        let mut hits: i64 = 0;
        for j in 0..200_i64 {
            let val = *table.get(&j).unwrap_or(&"miss");
            if val == "item_a" || val == "node_bb" || val == "tile_ccc" {
                hits += 1;
            }
        }
        total += hits + table.len() as i64;
    }
    println!("{}", total);
}
