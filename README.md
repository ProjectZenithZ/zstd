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
_Last updated: 2026-12-11 19:52 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

| Suite | c | rust | js | python | z-native | z-interp | Z-Native vs C |
|---|---:|---:|---:|---:|---:|---:|---:|
| **math_ops** | 3.10 ms | 3.59 ms | 32.20 ms | 52.84 ms | 12.16 ms | 90.65 ms | 3.92× |
<!-- BENCHMARKS:END -->
