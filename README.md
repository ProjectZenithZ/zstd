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
_Last updated: 2026-12-12 03:16 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.57 ms | 5.13 ms | 40.92 ms | 30.38 ms | 21.70 ms | 9.56 ms | 28.84 ms |
| **math_ops** | 8.33 ms | 5.38 ms | 42.97 ms | 31.52 ms | 48.57 ms | 7.89 ms | 9.76 ms |
| **string_ops** | 5.42 ms | 6.09 ms | 39.80 ms | 30.92 ms | 21.97 ms | 9.64 ms | 37.47 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.12× slower | 8.96× slower | 6.65× slower | 4.75× slower | 2.09× slower | 6.31× slower |
| **math_ops** | 1.00× (baseline) | 1.55× faster | 5.16× slower | 3.79× slower | 5.83× slower | 1.05× faster | 1.17× slower |
| **string_ops** | 1.00× (baseline) | 1.12× slower | 7.34× slower | 5.70× slower | 4.05× slower | 1.78× slower | 6.91× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 36.1 MB | 13.6 MB | 10.0 MB | 7.9 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.6 MB | 13.5 MB | 1.4 MB | 6.2 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.2 MB | 40.1 MB | 13.6 MB | 1.8 MB | 7.0 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
