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
_Last updated: 2026-12-11 20:38 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 3.28 ms | 4.05 ms | — | 31.08 ms | 20.60 ms | 24.16 ms | 101.00 ms |
| **math_ops** | 3.50 ms | 3.50 ms | — | 31.33 ms | 52.16 ms | 4.41 ms | 90.30 ms |
| **string_ops** | 3.33 ms | 3.72 ms | — | 31.34 ms | 22.27 ms | 29.69 ms | 124.03 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.23× slower | — | 9.48× slower | 6.28× slower | 7.37× slower | 30.79× slower |
| **math_ops** | 1.00× (baseline) | 1.00× (~same) | — | 8.95× slower | 14.91× slower | 1.26× slower | 25.81× slower |
| **string_ops** | 1.00× (baseline) | 1.12× slower | — | 9.42× slower | 6.69× slower | 8.93× slower | 37.29× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
