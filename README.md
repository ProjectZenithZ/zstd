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
_Last updated: 2026-12-12 00:34 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 5.40 ms | 5.47 ms | 41.08 ms | 32.31 ms | 22.40 ms | 11.12 ms | 27.37 ms |
| **math_ops** | 4.43 ms | 5.82 ms | 43.67 ms | 32.92 ms | 53.64 ms | 5.19 ms | 9.54 ms |
| **string_ops** | 5.26 ms | 5.77 ms | 41.08 ms | 33.39 ms | 22.95 ms | 17.59 ms | 41.02 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.01× (~same) | 7.60× slower | 5.98× slower | 4.14× slower | 2.06× slower | 5.06× slower |
| **math_ops** | 1.00× (baseline) | 1.31× slower | 9.86× slower | 7.43× slower | 12.11× slower | 1.17× slower | 2.15× slower |
| **string_ops** | 1.00× (baseline) | 1.10× slower | 7.81× slower | 6.35× slower | 4.36× slower | 3.34× slower | 7.80× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 36.0 MB | 13.7 MB | 9.0 MB | 7.7 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.7 MB | 13.5 MB | 1.4 MB | 6.1 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.6 MB | 40.1 MB | 13.4 MB | 13.8 MB | 6.8 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
