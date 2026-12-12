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
_Last updated: 2026-12-12 02:11 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.36 ms | 4.63 ms | 36.78 ms | 27.16 ms | 18.01 ms | 8.62 ms | 27.66 ms |
| **math_ops** | 4.91 ms | 5.07 ms | 37.66 ms | 28.68 ms | 46.56 ms | 6.30 ms | 8.92 ms |
| **string_ops** | 4.33 ms | 7.25 ms | 42.21 ms | 29.98 ms | 19.72 ms | 11.73 ms | 36.49 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.06× slower | 8.43× slower | 6.23× slower | 4.13× slower | 1.98× slower | 6.34× slower |
| **math_ops** | 1.00× (baseline) | 1.03× (~same) | 7.67× slower | 5.84× slower | 9.48× slower | 1.28× slower | 1.82× slower |
| **string_ops** | 1.00× (baseline) | 1.67× slower | 9.74× slower | 6.92× slower | 4.55× slower | 2.71× slower | 8.42× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 42.9 MB | 38.6 MB | 13.6 MB | 9.8 MB | 7.6 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.8 MB | 38.4 MB | 13.5 MB | 1.4 MB | 6.2 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.3 MB | 39.8 MB | 13.5 MB | 14.3 MB | 6.9 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
