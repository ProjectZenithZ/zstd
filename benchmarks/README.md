# zstd Benchmarks

Cross-language benchmarks for `z:zstd` powered by [`ProjectZenithZ/zbench`](https://github.com/ProjectZenithZ/zbench).

## Running Benchmarks

```bash
python3 benchmarks/harness.py
# Or directly via zbench:
../zbench/bin/zbench --root .
```

## Adding a Suite

Create `benchmarks/suites/<name>/` with `benchmark.json`, `z-package.json` + `src/Main.z` (or `main.z`), and any of `main.c`, `main.rs`, `Main.java`.
