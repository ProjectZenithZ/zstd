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
_Last updated: 2026-12-11 21:49 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.46 ms | 5.54 ms | — | 33.66 ms | 23.85 ms | 16.86 ms | 100.54 ms |
| **math_ops** | 5.36 ms | 5.54 ms | — | 33.33 ms | 54.38 ms | 5.33 ms | 91.73 ms |
| **string_ops** | 5.55 ms | 5.87 ms | — | 34.70 ms | 24.08 ms | 20.67 ms | 124.68 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.02× (~same) | — | 6.17× slower | 4.37× slower | 3.09× slower | 18.42× slower |
| **math_ops** | 1.00× (baseline) | 1.03× (~same) | — | 6.22× slower | 10.14× slower | 0.99× (~same) | 17.10× slower |
| **string_ops** | 1.00× (baseline) | 1.06× slower | — | 6.25× slower | 4.34× slower | 3.73× slower | 22.47× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | — | 35.9 MB | 13.6 MB | 2.7 MB | 8.4 MB |
| **math_ops** | 1.4 MB | 1.5 MB | — | 38.4 MB | 13.5 MB | 1.4 MB | 3.5 MB |
| **string_ops** | 1.4 MB | 1.7 MB | — | 40.1 MB | 13.5 MB | 1.7 MB | 6.4 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
