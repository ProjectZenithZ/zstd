# zstd

**zstd** (`z:zstd`) is the standard library for the **Z** programming language.

## Modules
- `std.math` — Numeric helpers (`clamp`, `min`, `max`, `abs`, interpolation, vector utilities)
- `std.collections` — Pure functional collection utilities
- `std.string` — String manipulation and formatting helpers

## Usage
Add `"z:zstd": "0.1.0"` to `dependencies` in `z-package.json` and import symbols directly:
```z
import std.math.clamp;
```

---

## Benchmarks

Run `python3 benchmarks/harness.py` (powered by [`zbench`](https://github.com/ProjectZenithZ/zbench)) to refresh the table below automatically.

<!-- BENCHMARKS:START -->
_Last updated: 2026-12-12 00:22 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.03 ms | 5.01 ms | 40.45 ms | 32.54 ms | 21.64 ms | 11.50 ms | 29.33 ms |
| **math_ops** | 4.87 ms | 5.10 ms | 44.22 ms | 32.00 ms | 50.48 ms | 5.35 ms | 9.54 ms |
| **string_ops** | 5.02 ms | 5.63 ms | 41.76 ms | 32.34 ms | 22.47 ms | 15.98 ms | 37.42 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.00× (~same) | 8.05× slower | 6.47× slower | 4.31× slower | 2.29× slower | 5.84× slower |
| **math_ops** | 1.00× (baseline) | 1.05× (~same) | 9.08× slower | 6.57× slower | 10.36× slower | 1.10× slower | 1.96× slower |
| **string_ops** | 1.00× (baseline) | 1.12× slower | 8.32× slower | 6.44× slower | 4.48× slower | 3.18× slower | 7.46× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 42.9 MB | 36.0 MB | 13.6 MB | 9.0 MB | 7.5 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.7 MB | 13.5 MB | 1.4 MB | 6.2 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.1 MB | 40.2 MB | 13.5 MB | 13.8 MB | 6.8 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
