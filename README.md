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
_Last updated: 2026-12-11 23:10 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.32 ms | 5.54 ms | — | 33.24 ms | 23.22 ms | 12.24 ms | 30.74 ms |
| **math_ops** | 6.29 ms | 5.98 ms | — | 34.48 ms | 56.35 ms | 5.47 ms | 24.19 ms |
| **string_ops** | 5.68 ms | 5.65 ms | — | 32.67 ms | 22.92 ms | 17.86 ms | 41.52 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.04× (~same) | — | 6.25× slower | 4.37× slower | 2.30× slower | 5.78× slower |
| **math_ops** | 1.00× (baseline) | 0.95× (~same) | — | 5.48× slower | 8.96× slower | 1.15× faster | 3.85× slower |
| **string_ops** | 1.00× (baseline) | 0.99× (~same) | — | 5.75× slower | 4.03× slower | 3.14× slower | 7.31× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | — | 35.9 MB | 13.6 MB | 9.0 MB | 6.9 MB |
| **math_ops** | 1.4 MB | 1.5 MB | — | 38.6 MB | 13.5 MB | 1.4 MB | 3.6 MB |
| **string_ops** | 1.4 MB | 1.7 MB | — | 40.2 MB | 13.5 MB | 13.8 MB | 6.5 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
