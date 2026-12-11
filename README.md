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
_Last updated: 2026-12-11 20:44 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.36 ms | 3.88 ms | — | 30.24 ms | 23.60 ms | 22.85 ms | 93.86 ms |
| **math_ops** | 3.28 ms | 3.60 ms | — | 30.50 ms | 50.47 ms | 3.38 ms | 86.69 ms |
| **string_ops** | 2.98 ms | 3.62 ms | — | 30.40 ms | 20.94 ms | 28.40 ms | 118.35 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.12× faster | — | 6.94× slower | 5.41× slower | 5.24× slower | 21.53× slower |
| **math_ops** | 1.00× (baseline) | 1.10× slower | — | 9.30× slower | 15.40× slower | 1.03× (~same) | 26.45× slower |
| **string_ops** | 1.00× (baseline) | 1.22× slower | — | 10.20× slower | 7.02× slower | 9.53× slower | 39.71× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
