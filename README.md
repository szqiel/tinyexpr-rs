# tinyexpr-rs

`tinyexpr-rs` is a Rust port of [codeplea/tinyexpr](https://github.com/codeplea/tinyexpr), a small recursive-descent parser and evaluator for mathematical expressions. The original C source used as ground truth is vendored, unmodified, in [`reference/`](reference/).

## Build and test

From a clean clone, this single command builds the crate and runs its unit, ported-reference, and differential tests:

```bash
cargo test
```

The differential suite compiles `reference/tinyexpr.c` with GCC and compares each tested expression against the resulting C executable. It therefore requires a working `gcc` on `PATH` (the Windows test harness also tries `C:\\msys64\\ucrt64\\bin\\gcc.exe`).

For the release build, lint, formatting, or Criterion benchmarks:

```bash
cargo build --release
cargo clippy --all-targets --benches --tests -- -D warnings
cargo fmt --check
cargo bench
```

## Compatibility and safety

The default C configuration is preserved: exponentiation is left-associative and `log` is base-10. The public `TeBinding::RawPtr` escape hatch requires the caller to provide a valid, aligned `f64` pointer for every evaluation; all other public bindings are safe Rust values, references, functions, or `Arc` closures.

See [SPEC.md](SPEC.md) for the C behavior, [DECISIONS.md](DECISIONS.md) for intentional design choices, and [VERIFICATION.md](VERIFICATION.md) for the reproducible verification record.
For measured optimization work, current bottlenecks, and benchmark methodology,
see [PERFORMANCE_ANALYSIS.md](PERFORMANCE_ANALYSIS.md).
The final fair-comparison results and exact compiler commands are in
[benchmark/benchmark_report.md](benchmark/benchmark_report.md); a concise
recording shot list is in [DEMO_SCRIPT.md](DEMO_SCRIPT.md).

## License

This project is licensed under the Zlib License, preserving the original license. See [`reference/LICENSE`](reference/LICENSE).
