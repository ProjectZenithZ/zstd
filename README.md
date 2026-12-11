# zstd

The standard library (`std`) for **Z by Project Zenith**, including its zero-dependency native FFI crate (`native/`).

## Build & Check

```bash
# Build native FFI library
cargo build --release --manifest-path native/Cargo.toml

# Check Z sources
z check z-package.json
```
