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
_Last updated: 2026-12-12 02:41 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.68 ms | 5.15 ms | 41.36 ms | 28.46 ms | 19.22 ms | 10.52 ms | 30.03 ms |
| **math_ops** | 6.04 ms | 5.92 ms | 41.01 ms | 31.71 ms | 51.92 ms | 5.84 ms | 9.72 ms |
| **string_ops** | 5.25 ms | 6.59 ms | 42.82 ms | 31.94 ms | 22.62 ms | 11.63 ms | 39.06 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.10× slower | 8.84× slower | 6.08× slower | 4.11× slower | 2.25× slower | 6.42× slower |
| **math_ops** | 1.00× (baseline) | 0.98× (~same) | 6.79× slower | 5.25× slower | 8.60× slower | 0.97× (~same) | 1.61× slower |
| **string_ops** | 1.00× (baseline) | 1.26× slower | 8.16× slower | 6.09× slower | 4.31× slower | 2.22× slower | 7.44× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.2 MB | 35.8 MB | 13.6 MB | 9.8 MB | 7.8 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.6 MB | 13.5 MB | 1.4 MB | 6.2 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.2 MB | 40.1 MB | 13.5 MB | 14.3 MB | 7.0 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
