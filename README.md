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
_Last updated: 2026-12-11 20:40 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 3.24 ms | 3.44 ms | — | 30.80 ms | 20.87 ms | 23.84 ms | 98.58 ms |
| **math_ops** | 3.08 ms | 3.38 ms | — | 31.08 ms | 51.70 ms | 3.17 ms | 88.52 ms |
| **string_ops** | 3.08 ms | 3.91 ms | — | 31.49 ms | 21.76 ms | 30.10 ms | 124.47 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.06× slower | — | 9.50× slower | 6.44× slower | 7.35× slower | 30.39× slower |
| **math_ops** | 1.00× (baseline) | 1.10× slower | — | 10.10× slower | 16.80× slower | 1.03× (~same) | 28.77× slower |
| **string_ops** | 1.00× (baseline) | 1.27× slower | — | 10.24× slower | 7.07× slower | 9.79× slower | 40.46× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
