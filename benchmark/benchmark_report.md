# Benchmark Report

## Status and scope

This report records a reproducible Rust benchmark checkpoint from 2026-08-03.
It does **not** claim a final end-to-end win over C: the current C benchmark
uses a different timing harness and its historical numbers were collected with
`gcc -O2`. A final comparative table will be published only after both sides
are measured with a shared workload protocol and `gcc -O3` for C.

## Reproduce the Rust measurement

Run from the repository root:

```bash
cargo bench --bench bench
```

The release profile is intentionally explicit:

```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
```

Criterion 0.5 used its default three-second warm-up, five-second measurement,
and 100 samples. Results below are 95% confidence intervals from the Windows
x86_64 development host with the stable GNU Rust toolchain. Gnuplot was absent,
so Criterion used its Plotters backend; that affects chart generation, not
timing.

## Before/after: direct evaluator arguments

The original evaluator allocated a `Vec<f64>` for every evaluated AST call.
The current evaluator dispatches on arity and evaluates child expressions
directly, preserving left-to-right order and retaining the former malformed-AST
behavior. The complete verification record is in
[`../PERFORMANCE_ANALYSIS.md`](../PERFORMANCE_ANALYSIS.md).

| Workload | Before | After | Measured change |
| --- | ---: | ---: | ---: |
| `interp("5+10")` | 546.75-554.24 ns | 477.21-491.19 ns | 7.8-11.6% faster |
| `interp` pythagoras | 1.6390-1.6613 us | 1.3870-1.4087 us | 14.6-17.1% faster |
| `interp` rational | 3.7274-3.8048 us | 3.1518-3.2112 us | 14.6-17.9% faster |
| compiled `eval("a+5")` | 67.989-69.436 ns | 19.832-20.309 ns | 70.5-71.2% faster |
| compiled `eval("5+a+5")` | 133.20-136.56 ns | 33.141-33.689 ns | 74.1-74.9% faster |
| compiled `eval("abs(a+5)")` | 130.34-134.80 ns | 28.361-28.833 ns | 77.2-78.0% faster |
| compiled `eval` power/sqrt | 328.66-334.87 ns | 146.06-147.70 ns | 55.1-56.3% faster |
| compiled `eval` rational | 551.80-565.53 ns | 114.47-116.54 ns | 78.9-79.5% faster |

The values above are comparisons of consecutive Criterion runs on the same
host, not portable performance guarantees. Criterion reported each listed
improvement as statistically significant (`p < 0.05`).

## C comparison requirements

The vendored reference stays read-only. To build its benchmark without
modifying it, write the binary outside `reference/`:

```bash
gcc -O3 reference/tinyexpr.c reference/benchmark.c -I reference -o target/c_benchmark
./target/c_benchmark
```

The C program measures repeated `te_eval` of a precompiled expression, while
the Rust suite separately reports `eval` and parse-plus-evaluate (`interp`).
A final comparison must retain this distinction and record compiler versions,
CPU/OS details, exact commands, iteration counts, and all raw outputs.
