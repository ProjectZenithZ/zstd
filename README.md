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
_Last updated: 2026-12-12 00:14 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.18 ms | 5.44 ms | 39.71 ms | 30.44 ms | 21.25 ms | 12.50 ms | 55.38 ms |
| **math_ops** | 4.79 ms | 7.01 ms | 43.54 ms | 31.07 ms | 51.07 ms | 4.84 ms | 9.41 ms |
| **string_ops** | 5.30 ms | 7.58 ms | 42.38 ms | 32.89 ms | 23.10 ms | 17.33 ms | 58.70 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.05× (~same) | 7.67× slower | 5.88× slower | 4.10× slower | 2.41× slower | 10.69× slower |
| **math_ops** | 1.00× (baseline) | 1.46× slower | 9.09× slower | 6.48× slower | 10.66× slower | 1.01× (~same) | 1.96× slower |
| **string_ops** | 1.00× (baseline) | 1.43× slower | 8.00× slower | 6.21× slower | 4.36× slower | 3.27× slower | 11.08× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 36.0 MB | 13.6 MB | 9.1 MB | 30.9 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.8 MB | 38.7 MB | 13.5 MB | 1.4 MB | 6.5 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.3 MB | 40.0 MB | 13.5 MB | 13.8 MB | 36.7 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
