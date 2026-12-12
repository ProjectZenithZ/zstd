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
_Last updated: 2026-12-12 01:30 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.38 ms | 5.67 ms | 41.57 ms | 33.14 ms | 23.41 ms | 25.33 ms | 31.90 ms |
| **math_ops** | 5.26 ms | 5.61 ms | 43.67 ms | 33.79 ms | 54.39 ms | 10.81 ms | 9.44 ms |
| **string_ops** | 5.15 ms | 6.05 ms | 41.18 ms | 33.98 ms | 23.60 ms | 31.42 ms | 42.16 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.05× slower | 7.72× slower | 6.16× slower | 4.35× slower | 4.71× slower | 5.93× slower |
| **math_ops** | 1.00× (baseline) | 1.07× slower | 8.31× slower | 6.43× slower | 10.35× slower | 2.06× slower | 1.80× slower |
| **string_ops** | 1.00× (baseline) | 1.17× slower | 8.00× slower | 6.60× slower | 4.58× slower | 6.10× slower | 8.18× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 42.9 MB | 36.0 MB | 13.8 MB | 7.3 MB | 8.0 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.5 MB | 13.6 MB | 4.1 MB | 6.3 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.4 MB | 40.1 MB | 13.6 MB | 6.7 MB | 7.1 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
