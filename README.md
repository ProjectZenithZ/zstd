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
_Last updated: 2026-12-11 22:38 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | z-native |
|---|---:|---:|---:|
| **map_ops** | 5.35 ms | 5.66 ms | 16.29 ms |
| **math_ops** | 5.16 ms | 5.30 ms | 5.14 ms |
| **string_ops** | 5.52 ms | 5.75 ms | 21.33 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | z-native |
|---|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 1.06× slower | 3.04× slower |
| **math_ops** | 1.00× (baseline) | 1.03× (~same) | 1.00× (~same) |
| **string_ops** | 1.00× (baseline) | 1.04× (~same) | 3.87× slower |

#### Peak Memory (RSS)

| Suite | c | rust | z-native |
|---|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 9.1 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 1.4 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 13.9 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
