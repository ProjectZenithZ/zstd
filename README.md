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
_Last updated: 2026-12-11 21:21 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.04 ms | 5.52 ms | — | 33.26 ms | 23.97 ms | 20.56 ms | 103.17 ms |
| **math_ops** | 5.11 ms | 5.84 ms | — | 33.92 ms | 54.27 ms | 5.34 ms | 93.83 ms |
| **string_ops** | 5.40 ms | 5.68 ms | — | 32.67 ms | 23.35 ms | 25.43 ms | 129.58 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.10× slower | — | 6.60× slower | 4.76× slower | 4.08× slower | 20.47× slower |
| **math_ops** | 1.00× (baseline) | 1.14× slower | — | 6.64× slower | 10.63× slower | 1.05× (~same) | 18.38× slower |
| **string_ops** | 1.00× (baseline) | 1.05× slower | — | 6.05× slower | 4.33× slower | 4.71× slower | 24.02× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | — | 36.0 MB | 13.6 MB | 2.7 MB | 8.3 MB |
| **math_ops** | 1.4 MB | 1.5 MB | — | 38.6 MB | 13.5 MB | 1.4 MB | 3.6 MB |
| **string_ops** | 1.4 MB | 1.7 MB | — | 40.2 MB | 13.5 MB | 1.7 MB | 6.4 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
