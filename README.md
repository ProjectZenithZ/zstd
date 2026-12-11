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
_Last updated: 2026-12-11 20:29 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 3.09 ms | 3.36 ms | — | 30.12 ms | 21.38 ms | 30.21 ms | 97.61 ms |
| **math_ops** | 3.17 ms | 3.16 ms | — | 30.72 ms | 51.84 ms | 8.63 ms | 90.71 ms |
| **string_ops** | 3.20 ms | 3.57 ms | — | 31.35 ms | 21.52 ms | 36.59 ms | 123.61 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.09× slower | — | 9.76× slower | 6.93× slower | 9.79× slower | 31.63× slower |
| **math_ops** | 1.00× (baseline) | 1.00× (~same) | — | 9.69× slower | 16.36× slower | 2.72× slower | 28.62× slower |
| **string_ops** | 1.00× (baseline) | 1.12× slower | — | 9.81× slower | 6.73× slower | 11.44× slower | 38.66× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
