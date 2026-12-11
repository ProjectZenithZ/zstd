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
_Last updated: 2026-12-11 23:37 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.26 ms | 5.49 ms | 41.65 ms | 33.55 ms | 23.45 ms | 11.91 ms | 29.66 ms |
| **math_ops** | 5.18 ms | 5.70 ms | 44.46 ms | 33.49 ms | 55.68 ms | 5.04 ms | 12.67 ms |
| **string_ops** | 5.13 ms | 5.44 ms | 40.99 ms | 34.11 ms | 24.19 ms | 18.07 ms | 44.24 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.04× (~same) | 7.92× slower | 6.37× slower | 4.46× slower | 2.26× slower | 5.64× slower |
| **math_ops** | 1.00× (baseline) | 1.10× slower | 8.58× slower | 6.46× slower | 10.75× slower | 0.97× (~same) | 2.45× slower |
| **string_ops** | 1.00× (baseline) | 1.06× slower | 8.00× slower | 6.66× slower | 4.72× slower | 3.52× slower | 8.63× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 35.9 MB | 13.7 MB | 9.0 MB | 9.8 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.7 MB | 13.5 MB | 1.4 MB | 7.1 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.3 MB | 40.1 MB | 13.6 MB | 13.8 MB | 9.0 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
