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
_Last updated: 2026-12-11 21:40 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 8.12 ms | 7.10 ms | — | 33.14 ms | 24.07 ms | 18.01 ms | 100.38 ms |
| **math_ops** | 5.57 ms | 6.20 ms | — | 33.54 ms | 56.49 ms | 6.06 ms | 88.85 ms |
| **string_ops** | 6.03 ms | 5.86 ms | — | 33.93 ms | 24.95 ms | 21.83 ms | 123.86 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.14× faster | — | 4.08× slower | 2.96× slower | 2.22× slower | 12.36× slower |
| **math_ops** | 1.00× (baseline) | 1.11× slower | — | 6.02× slower | 10.15× slower | 1.09× slower | 15.96× slower |
| **string_ops** | 1.00× (baseline) | 0.97× (~same) | — | 5.63× slower | 4.14× slower | 3.62× slower | 20.55× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | — | 36.0 MB | 13.8 MB | 2.6 MB | 8.4 MB |
| **math_ops** | 1.4 MB | 1.5 MB | — | 38.5 MB | 13.5 MB | 1.4 MB | 3.5 MB |
| **string_ops** | 1.4 MB | 1.7 MB | — | 40.2 MB | 13.5 MB | 1.8 MB | 6.4 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
