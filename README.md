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
_Last updated: 2026-12-11 20:13 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

| Suite | c | rust | java | js | python | z-native | z-interp | Z-Native vs C |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 3.03 ms | 3.29 ms | — | 30.72 ms | 20.55 ms | 31.06 ms | 93.81 ms | 10.26× |
| **math_ops** | 3.27 ms | 3.59 ms | — | 30.53 ms | 50.72 ms | 11.78 ms | 87.06 ms | 3.60× |
| **string_ops** | 3.39 ms | 4.06 ms | — | 31.73 ms | 21.61 ms | 38.43 ms | 119.61 ms | 11.32× |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
