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
_Last updated: 2026-12-11 20:56 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 2.88 ms | 3.47 ms | — | 30.63 ms | 20.00 ms | 22.57 ms | 97.41 ms |
| **math_ops** | 2.85 ms | 3.36 ms | — | 30.06 ms | 49.84 ms | 2.74 ms | 88.72 ms |
| **string_ops** | 3.07 ms | 3.32 ms | — | 30.59 ms | 20.04 ms | 27.27 ms | 120.43 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.20× slower | — | 10.62× slower | 6.93× slower | 7.82× slower | 33.77× slower |
| **math_ops** | 1.00× (baseline) | 1.18× slower | — | 10.54× slower | 17.48× slower | 0.96× (~same) | 31.11× slower |
| **string_ops** | 1.00× (baseline) | 1.08× slower | — | 9.96× slower | 6.52× slower | 8.88× slower | 39.20× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
