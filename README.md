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
_Last updated: 2026-12-11 23:25 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.06 ms | 5.39 ms | 41.36 ms | 33.42 ms | 23.35 ms | 12.89 ms | 30.91 ms |
| **math_ops** | 5.20 ms | 5.51 ms | 41.96 ms | 33.05 ms | 54.72 ms | 5.15 ms | 13.01 ms |
| **string_ops** | 5.29 ms | 5.64 ms | 40.82 ms | 33.53 ms | 23.64 ms | 18.25 ms | 41.63 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.07× slower | 8.18× slower | 6.61× slower | 4.62× slower | 2.55× slower | 6.11× slower |
| **math_ops** | 1.00× (baseline) | 1.06× slower | 8.07× slower | 6.36× slower | 10.53× slower | 0.99× (~same) | 2.50× slower |
| **string_ops** | 1.00× (baseline) | 1.07× slower | 7.72× slower | 6.34× slower | 4.47× slower | 3.45× slower | 7.87× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 38.6 MB | 13.7 MB | 9.0 MB | 7.7 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.5 MB | 13.5 MB | 1.4 MB | 6.5 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.3 MB | 40.1 MB | 13.6 MB | 13.8 MB | 7.1 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
