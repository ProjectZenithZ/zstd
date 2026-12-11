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
_Last updated: 2026-12-11 21:17 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.15 ms | 5.31 ms | — | 31.11 ms | 22.26 ms | 25.06 ms | 97.60 ms |
| **math_ops** | 5.41 ms | 5.47 ms | — | 32.81 ms | 52.03 ms | 11.79 ms | 87.48 ms |
| **string_ops** | 5.91 ms | 6.08 ms | — | 31.77 ms | 24.47 ms | 30.66 ms | 125.83 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.03× (~same) | — | 6.04× slower | 4.32× slower | 4.87× slower | 18.95× slower |
| **math_ops** | 1.00× (baseline) | 1.01× (~same) | — | 6.06× slower | 9.61× slower | 2.18× slower | 16.16× slower |
| **string_ops** | 1.00× (baseline) | 1.03× (~same) | — | 5.38× slower | 4.14× slower | 5.19× slower | 21.30× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | — | 35.8 MB | 13.5 MB | 2.6 MB | 8.4 MB |
| **math_ops** | 1.4 MB | 1.5 MB | — | 38.5 MB | 13.5 MB | 1.4 MB | 3.6 MB |
| **string_ops** | 1.4 MB | 1.7 MB | — | 40.0 MB | 13.5 MB | 1.6 MB | 6.4 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
