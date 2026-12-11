use std::collections::HashMap;

fn main() {
    let mut m: HashMap<i64, i64> = HashMap::new();

    for i in 0..2000_i64 {
        m.insert(i, i * 3 + 1);
    }

    let mut lookup_sum: i64 = 0;
    for j in 0..10000_i64 {
        let key = (j * 13) % 2500;
        lookup_sum += *m.get(&key).unwrap_or(&0);
    }

    for k in 0..2000_i64 {
        m.insert(k, k * 5 + 2);
    }

    for r in 0..500_i64 {
        m.remove(&(r * 4));
    }

    let rem_sum: i64 = m.values().sum();
    println!("{}", lookup_sum + rem_sum);
}
