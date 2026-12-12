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
_Last updated: 2026-12-12 03:25 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.78 ms | 5.29 ms | 40.38 ms | 29.93 ms | 22.47 ms | 10.08 ms | 28.50 ms |
| **math_ops** | 6.05 ms | 5.53 ms | 40.93 ms | 28.05 ms | 49.64 ms | 5.37 ms | 10.33 ms |
| **string_ops** | 4.71 ms | 6.00 ms | 41.63 ms | 32.44 ms | 23.76 ms | 11.93 ms | 38.23 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.11× slower | 8.45× slower | 6.27× slower | 4.70× slower | 2.11× slower | 5.97× slower |
| **math_ops** | 1.00× (baseline) | 1.09× faster | 6.76× slower | 4.64× slower | 8.20× slower | 1.13× faster | 1.71× slower |
| **string_ops** | 1.00× (baseline) | 1.27× slower | 8.83× slower | 6.88× slower | 5.04× slower | 2.53× slower | 8.11× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.1 MB | 36.0 MB | 13.8 MB | 10.0 MB | 7.8 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.3 MB | 13.5 MB | 1.4 MB | 6.3 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.2 MB | 40.0 MB | 13.6 MB | 1.8 MB | 6.9 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
