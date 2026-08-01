# tinyexpr-rs

`tinyexpr-rs` is a pure, safe Rust port of [codeplea/tinyexpr](https://github.com/codeplea/tinyexpr), a lightweight C recursive descent parser and evaluation engine for mathematical expressions. Designed for speed, correctness, and zero external runtime dependencies, `tinyexpr-rs` supports standard arithmetic operators, built-in trigonometric and math functions, AST constant folding optimizations, custom variable bindings, and safe multi-argument closures, while maintaining complete behavioral equivalence with the original C implementation.

## Documented Build & Test Command

From a clean clone:

```bash
cargo build --release
cargo test
```

## Running Differential Tests & Benchmarks

To run the differential test suite against the reference C implementation (via `proptest` generative fuzzing and direct C binary execution):

```bash
cargo test --test differential
```

To run performance benchmarks using Criterion:

```bash
cargo bench
```

## License

This project is licensed under the **Zlib License**, preserving the original license of `codeplea/tinyexpr`. See `reference/LICENSE` for the complete license text.
