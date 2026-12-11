fn abs_int(x: i64) -> i64 { if x < 0 { -x } else { x } }
fn min_int(a: i64, b: i64) -> i64 { if a < b { a } else { b } }
fn max_int(a: i64, b: i64) -> i64 { if a > b { a } else { b } }
fn clamp_int(x: i64, lo: i64, hi: i64) -> i64 {
    if x < lo { lo } else if x > hi { hi } else { x }
}

fn main() {
    let mut acc: i64 = 0;
    let mut i: i64 = 0;
    while i < 100000 {
        let v = (i * 17) % 1000 - 500;
        let a = abs_int(v);
        let c = clamp_int(a, 50, 400);
        let m = min_int(c, max_int(100, i % 500));
        acc += m;
        i += 1;
    }
    println!("{}", acc);
}
