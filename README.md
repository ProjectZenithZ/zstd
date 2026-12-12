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
_Last updated: 2026-12-12 00:18 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.40 ms | 5.47 ms | 39.81 ms | 32.95 ms | 22.02 ms | 11.27 ms | 28.41 ms |
| **math_ops** | 4.91 ms | 5.20 ms | 44.26 ms | 32.16 ms | 50.00 ms | 4.99 ms | 9.37 ms |
| **string_ops** | 4.78 ms | 5.77 ms | 44.58 ms | 34.50 ms | 23.07 ms | 17.78 ms | 41.32 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.01× (~same) | 7.37× slower | 6.10× slower | 4.07× slower | 2.08× slower | 5.26× slower |
| **math_ops** | 1.00× (baseline) | 1.06× slower | 9.01× slower | 6.54× slower | 10.17× slower | 1.02× (~same) | 1.91× slower |
| **string_ops** | 1.00× (baseline) | 1.21× slower | 9.33× slower | 7.22× slower | 4.83× slower | 3.72× slower | 8.65× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 42.9 MB | 36.0 MB | 13.7 MB | 9.0 MB | 7.5 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.7 MB | 13.5 MB | 1.4 MB | 6.4 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.3 MB | 39.9 MB | 13.6 MB | 13.8 MB | 6.8 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
