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
_Last updated: 2026-12-11 20:25 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 3.03 ms | 3.52 ms | — | 30.75 ms | 21.23 ms | 30.17 ms | 97.55 ms |
| **math_ops** | 3.07 ms | 3.35 ms | — | 31.41 ms | 52.18 ms | 8.42 ms | 89.56 ms |
| **string_ops** | 2.85 ms | 3.69 ms | — | 31.38 ms | 21.30 ms | 37.65 ms | 122.84 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.16× slower | — | 10.14× slower | 7.00× slower | 9.95× slower | 32.16× slower |
| **math_ops** | 1.00× (baseline) | 1.09× slower | — | 10.23× slower | 16.99× slower | 2.74× slower | 29.17× slower |
| **string_ops** | 1.00× (baseline) | 1.29× slower | — | 11.00× slower | 7.46× slower | 13.20× slower | 43.05× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
