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
_Last updated: 2026-12-11 20:18 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 2.98 ms | 3.72 ms | — | 30.60 ms | 20.84 ms | 29.65 ms | 95.90 ms |
| **math_ops** | 3.12 ms | 3.12 ms | — | 29.93 ms | 49.60 ms | 8.93 ms | 82.97 ms |
| **string_ops** | 2.79 ms | 3.39 ms | — | 30.13 ms | 20.83 ms | 36.92 ms | 118.68 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.25× slower | — | 10.28× slower | 7.00× slower | 9.96× slower | 32.21× slower |
| **math_ops** | 1.00× (baseline) | 1.00× (~same) | — | 9.61× slower | 15.92× slower | 2.87× slower | 26.63× slower |
| **string_ops** | 1.00× (baseline) | 1.22× slower | — | 10.79× slower | 7.46× slower | 13.23× slower | 42.52× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
