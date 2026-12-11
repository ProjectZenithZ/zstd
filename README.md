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
_Last updated: 2026-12-11 22:58 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.61 ms | 9.82 ms | — | 35.11 ms | 22.76 ms | 12.53 ms | 31.18 ms |
| **math_ops** | 5.15 ms | 5.86 ms | — | 34.13 ms | 54.96 ms | 6.15 ms | 27.25 ms |
| **string_ops** | 5.91 ms | 5.74 ms | — | 33.04 ms | 23.37 ms | 16.87 ms | 40.68 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.75× slower | — | 6.26× slower | 4.06× slower | 2.23× slower | 5.56× slower |
| **math_ops** | 1.00× (baseline) | 1.14× slower | — | 6.63× slower | 10.68× slower | 1.19× slower | 5.29× slower |
| **string_ops** | 1.00× (baseline) | 0.97× (~same) | — | 5.59× slower | 3.95× slower | 2.85× slower | 6.88× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | — | 36.0 MB | 13.7 MB | 9.1 MB | 7.3 MB |
| **math_ops** | 1.4 MB | 1.5 MB | — | 38.5 MB | 13.5 MB | 1.4 MB | 3.6 MB |
| **string_ops** | 1.4 MB | 1.7 MB | — | 40.3 MB | 13.5 MB | 13.9 MB | 6.4 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
