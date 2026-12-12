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
_Last updated: 2026-12-12 03:47 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.97 ms | 7.03 ms | 36.46 ms | 26.46 ms | 18.18 ms | 10.08 ms | 29.01 ms |
| **math_ops** | 5.31 ms | 4.70 ms | 38.39 ms | 28.36 ms | 46.73 ms | 4.49 ms | 6.87 ms |
| **string_ops** | 4.12 ms | 4.77 ms | 37.65 ms | 29.15 ms | 19.89 ms | 9.42 ms | 66.45 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.41× slower | 7.34× slower | 5.32× slower | 3.66× slower | 2.03× slower | 5.84× slower |
| **math_ops** | 1.00× (baseline) | 1.13× faster | 7.23× slower | 5.34× slower | 8.80× slower | 1.18× faster | 1.29× slower |
| **string_ops** | 1.00× (baseline) | 1.16× slower | 9.13× slower | 7.07× slower | 4.82× slower | 2.29× slower | 16.12× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 42.9 MB | 38.7 MB | 13.6 MB | 9.9 MB | 10.6 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.8 MB | 38.3 MB | 13.5 MB | 1.4 MB | 6.2 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.4 MB | 40.0 MB | 13.5 MB | 1.8 MB | 28.5 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
