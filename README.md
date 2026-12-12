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
_Last updated: 2026-12-12 00:05 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.82 ms | 5.58 ms | 40.44 ms | 32.93 ms | 22.79 ms | 12.46 ms | 65.37 ms |
| **math_ops** | 4.53 ms | 5.20 ms | 42.72 ms | 33.17 ms | 53.42 ms | 5.36 ms | 9.73 ms |
| **string_ops** | 5.30 ms | 5.56 ms | 40.62 ms | 33.89 ms | 23.64 ms | 18.06 ms | 62.57 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.16× slower | 8.40× slower | 6.84× slower | 4.73× slower | 2.59× slower | 13.57× slower |
| **math_ops** | 1.00× (baseline) | 1.15× slower | 9.44× slower | 7.33× slower | 11.80× slower | 1.18× slower | 2.15× slower |
| **string_ops** | 1.00× (baseline) | 1.05× (~same) | 7.66× slower | 6.39× slower | 4.46× slower | 3.41× slower | 11.80× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 35.8 MB | 13.6 MB | 9.0 MB | 32.6 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.8 MB | 13.6 MB | 1.4 MB | 6.5 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.2 MB | 40.1 MB | 13.5 MB | 13.8 MB | 37.8 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
