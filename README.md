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
_Last updated: 2026-12-11 21:10 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 3.29 ms | 3.37 ms | — | 30.54 ms | 21.20 ms | 23.46 ms | 101.27 ms |
| **math_ops** | 3.23 ms | 3.25 ms | — | 31.07 ms | 52.39 ms | 3.17 ms | 91.04 ms |
| **string_ops** | 3.12 ms | 3.77 ms | — | 30.92 ms | 20.02 ms | 29.07 ms | 127.19 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.02× (~same) | — | 9.27× slower | 6.44× slower | 7.12× slower | 30.75× slower |
| **math_ops** | 1.00× (baseline) | 1.01× (~same) | — | 9.61× slower | 16.21× slower | 0.98× (~same) | 28.17× slower |
| **string_ops** | 1.00× (baseline) | 1.21× slower | — | 9.91× slower | 6.41× slower | 9.31× slower | 40.75× slower |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
