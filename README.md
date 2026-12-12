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
_Last updated: 2026-12-12 01:53 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.13 ms | 5.84 ms | 41.34 ms | 32.45 ms | 22.50 ms | 10.08 ms | 31.11 ms |
| **math_ops** | 5.39 ms | 5.23 ms | 43.80 ms | 33.07 ms | 52.93 ms | 5.46 ms | 9.52 ms |
| **string_ops** | 5.33 ms | 5.82 ms | 41.03 ms | 33.89 ms | 23.24 ms | 11.53 ms | 40.51 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.14× slower | 8.07× slower | 6.33× slower | 4.39× slower | 1.97× slower | 6.07× slower |
| **math_ops** | 1.00× (baseline) | 0.97× (~same) | 8.13× slower | 6.14× slower | 9.83× slower | 1.01× (~same) | 1.77× slower |
| **string_ops** | 1.00× (baseline) | 1.09× slower | 7.69× slower | 6.36× slower | 4.36× slower | 2.16× slower | 7.60× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 35.9 MB | 13.7 MB | 2.2 MB | 7.8 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.5 MB | 13.6 MB | 1.4 MB | 6.3 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.2 MB | 40.1 MB | 13.6 MB | 1.7 MB | 6.9 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
