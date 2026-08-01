# tinyexpr-rs

A pure, safe Rust port of [codeplea/tinyexpr](https://github.com/codeplea/tinyexpr), a lightweight C recursive descent parser and evaluation engine for math expressions.

## Documented Build & Test Command

From a clean clone:

```bash
cargo build --release
cargo test
```

## Running Differential Tests & Benchmarks

```bash
cargo test --test differential
cargo bench
```

## License

This project is licensed under the Zlib License, matching the original `codeplea/tinyexpr` license. See `reference/LICENSE` for details.
