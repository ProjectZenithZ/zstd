# zstd

**zstd** (`z:zstd`, package `std`) is the standard library for the **Z** programming language.

## Modules
- `std.control` — Auto-imported hygienic control-flow constructs (`unless ... else`, `when`, `repeat`, `until`) built on Z's `control` + `loop` primitives
- `std.math` — Numeric helpers (`clamp`, `min`, `max`, `abs`, interpolation, trig, `@NoHeap @FixedLayout` `Vec2`, `Vec2i`, `Vec3`, `Vec4`, `Mat4`)
- `std.buffers` — Zero-copy native FFI buffers (`ByteBuffer`, `ByteSlice`, `Float32Buffer`, `Uint32Buffer`, FP16/endian helpers)
- `std.collections` — Pure functional collection utilities (`Map`, `MapEntry`, `Set`, `Iterable<T>`)
- `std.arrays` — Array utility helpers
- `std.strings` — String manipulation, splitting, trimming, UTF-8 conversion, and number parsing helpers
- `std.result` — Typed error/optional containers (`Result<T, E>`, `Option<T>`, `Error`)
- `std.prelude` — Core lifecycle interfaces (`Releasable`, `Closeable`, `Prelude`)
- `std.json` & `std.properties` — `RawJson`, `Properties`, plus compile-time asset loaders (`.json`, `.properties`)
- `std.compress` — Base64 / data-URL encoding & decoding and Brotli compression/decompression
- `std.io` — Standard output/error printing (`print`, `println`, `eprintln`) with immediate flush
- `std.fs`, `std.env`, `std.process`, `std.time`, `std.random`, `std.parallel`, `std.profile`, `std.zpak` — Filesystem, environment variables, subprocesses, clocks, PRNG, thread spawning/channels, profiling, and `.zpak` archive helpers

## Usage
Add `"z:zstd": "0.1.0"` to `dependencies` in `z-package.json` and import symbols directly:
```z
import std.math.clamp;
```

## Commands

```bash
cargo build --release --manifest-path native/Cargo.toml   # Build z-std-native (libz_std)
z parse src                                               # Parse all std Zenith sources
z test z-package.json                                     # Run std tests
```

---

## Benchmarks

Run `python3 benchmarks/harness.py` (powered by [`zbench`](https://github.com/ProjectZenithZ/zbench)) to refresh the table below automatically.

<!-- BENCHMARKS:START -->
_Last updated: 2026-12-12 04:32 UTC · Host: Darwin (arm64) · Median wall time (lower is better)_

#### Median Wall Time

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 4.50 ms | 4.35 ms | 39.59 ms | 30.79 ms | 21.18 ms | 8.38 ms | 31.19 ms |
| **math_ops** | 5.68 ms | 6.26 ms | 43.58 ms | 32.31 ms | 53.75 ms | 6.51 ms | 7.59 ms |
| **string_ops** | 4.07 ms | 5.80 ms | 37.67 ms | 28.58 ms | 19.51 ms | 9.51 ms | 69.72 ms |

#### Speed Relative to C (`-O3`)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.00× (baseline) | 0.97× (~same) | 8.80× slower | 6.84× slower | 4.71× slower | 1.86× slower | 6.93× slower |
| **math_ops** | 1.00× (baseline) | 1.10× slower | 7.67× slower | 5.69× slower | 9.46× slower | 1.15× slower | 1.33× slower |
| **string_ops** | 1.00× (baseline) | 1.43× slower | 9.26× slower | 7.03× slower | 4.80× slower | 2.34× slower | 17.14× slower |

#### Peak Memory (RSS)

| Suite | c | rust | java | js | python | z-native | z-interp |
|---|---:|---:|---:|---:|---:|---:|---:|
| **map_ops** | 1.5 MB | 1.8 MB | 43.0 MB | 35.8 MB | 13.5 MB | 9.5 MB | 10.8 MB |
| **math_ops** | 1.4 MB | 1.5 MB | 41.9 MB | 38.5 MB | 13.5 MB | 1.4 MB | 6.2 MB |
| **string_ops** | 1.4 MB | 1.7 MB | 43.1 MB | 40.0 MB | 13.4 MB | 1.7 MB | 29.8 MB |

![Benchmark History](benchmarks/history.svg)
<!-- BENCHMARKS:END -->
