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
_Last updated: 2026-12-11 21:37 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.18 ms | 6.09 ms | — | 32.09 ms | 22.91 ms | 18.85 ms | 99.11 ms |
| **math_ops** | 5.31 ms | 5.54 ms | — | 34.07 ms | 55.23 ms | 5.36 ms | 89.91 ms |
| **string_ops** | 5.37 ms | 6.07 ms | — | 33.08 ms | 24.45 ms | 23.28 ms | 126.38 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.18× slower | — | 6.20× slower | 4.42× slower | 3.64× slower | 19.14× slower |
| **math_ops** | 1.00× (baseline) | 1.04× (~same) | — | 6.42× slower | 10.40× slower | 1.01× (~same) | 16.93× slower |
| **string_ops** | 1.00× (baseline) | 1.13× slower | — | 6.16× slower | 4.55× slower | 4.34× slower | 23.53× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | — | 35.9 MB | 13.6 MB | 2.7 MB | 8.5 MB |
| **math_ops** | 1.4 MB | 1.5 MB | — | 38.6 MB | 13.5 MB | 1.4 MB | 3.5 MB |
| **string_ops** | 1.4 MB | 1.7 MB | — | 40.2 MB | 13.5 MB | 1.8 MB | 6.5 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
