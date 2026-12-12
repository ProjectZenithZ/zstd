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
_Last updated: 2026-12-12 00:30 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.84 ms | 5.73 ms | 41.05 ms | 33.39 ms | 23.17 ms | 12.32 ms | 30.97 ms |
| **math_ops** | 5.25 ms | 4.98 ms | 44.31 ms | 34.39 ms | 52.12 ms | 4.89 ms | 9.34 ms |
| **string_ops** | 5.21 ms | 5.74 ms | 41.54 ms | 33.41 ms | 24.80 ms | 17.87 ms | 40.66 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.18× slower | 8.48× slower | 6.90× slower | 4.79× slower | 2.55× slower | 6.40× slower |
| **math_ops** | 1.00× (baseline) | 1.05× faster | 8.45× slower | 6.55× slower | 9.93× slower | 1.07× faster | 1.78× slower |
| **string_ops** | 1.00× (baseline) | 1.10× slower | 7.98× slower | 6.42× slower | 4.76× slower | 3.43× slower | 7.81× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 36.0 MB | 13.7 MB | 9.0 MB | 8.1 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.7 MB | 13.5 MB | 1.4 MB | 6.1 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.2 MB | 40.0 MB | 13.5 MB | 13.8 MB | 6.9 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
