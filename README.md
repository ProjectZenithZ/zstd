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
_Last updated: 2026-12-12 00:26 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.24 ms | 5.71 ms | 40.13 ms | 31.57 ms | 22.08 ms | 17.61 ms | 29.53 ms |
| **math_ops** | 5.40 ms | 6.06 ms | 47.76 ms | 33.30 ms | 52.20 ms | 5.03 ms | 9.59 ms |
| **string_ops** | 5.05 ms | 5.22 ms | 40.11 ms | 32.34 ms | 21.66 ms | 17.07 ms | 39.15 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.09× slower | 7.66× slower | 6.02× slower | 4.21× slower | 3.36× slower | 5.63× slower |
| **math_ops** | 1.00× (baseline) | 1.12× slower | 8.84× slower | 6.16× slower | 9.66× slower | 1.07× faster | 1.78× slower |
| **string_ops** | 1.00× (baseline) | 1.03× (~same) | 7.94× slower | 6.41× slower | 4.29× slower | 3.38× slower | 7.75× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 42.9 MB | 35.9 MB | 13.6 MB | 9.1 MB | 7.8 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 42.0 MB | 38.7 MB | 13.7 MB | 1.4 MB | 6.2 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.2 MB | 40.2 MB | 13.5 MB | 13.8 MB | 6.9 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
