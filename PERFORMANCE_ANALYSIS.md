# Performance Analysis

This document is the evidence trail for performance work on `tinyexpr-rs`.
It distinguishes measured facts from hypotheses and does not claim parity with
the C reference where no directly comparable measurement has been collected.

## Reproduction environment

- Date: 2026-08-03
- Host: Windows x86_64 (the repository development host)
- Rust: stable GNU toolchain
- Benchmark command: `cargo bench --bench bench`
- Rust release settings: `opt-level = 3`, `lto = "fat"`,
  `codegen-units = 1`, and `panic = "abort"`
- Criterion configuration: default three-second warm-up, five-second
  measurement, and 100 samples per workload.

The final C comparison was rebuilt with `gcc -O3`; its exact command, compiler
version, workload alignment, and results are recorded in
[`benchmark/benchmark_report.md`](benchmark/benchmark_report.md). Earlier
reports used `gcc -O2`; those numbers are historical context only, not the
final comparison.

## Checkpoint 1: release profile tuning

The repository previously had no explicit `[profile.release]`. The profile
above was added on 2026-08-03, along with a correction to the package
description: the crate has one documented `unsafe` raw-pointer boundary, so it
must not be described as a "pure, safe" port.

Verification after the change:

```text
cargo build --release             PASS
cargo test                         PASS (45 tests)
cargo test --test differential     PASS (9 tests against live C)
cargo clippy --all-targets -- -D warnings
                                  PASS
```

The full Criterion run completed successfully. Its 95% confidence intervals
are below; Criterion compared these to an earlier abbreviated local run, so
only the present intervals are used as the checkpoint record.

| Workload | Time per evaluation (95% CI) |
| --- | ---: |
| `interp("5+10")` | 546.75-554.24 ns |
| `interp("sqrt(3^2 + 4^2)")` | 1.6390-1.6613 us |
| `interp` rational expression | 3.7274-3.8048 us |
| compiled `eval("a+5")` | 67.989-69.436 ns |
| compiled `eval("5+a+5")` | 133.20-136.56 ns |
| compiled `eval("abs(a+5)")` | 130.34-134.80 ns |
| compiled `eval("sqrt(a^1.5+a^2.5)")` | 328.66-334.87 ns |
| compiled `eval` rational expression | 551.80-565.53 ns |
| compiled trigonometric identity | 423.27-435.66 ns |
| compiled log/exp expression | 526.31-535.70 ns |

## Diagnosis and ordered backlog

1. **Per-node temporary argument allocation — confirmed, highest impact.**
   `eval` builds `Vec<f64>` with `args.iter().map(eval).collect()` for every
   `FunctionCall` and `ClosureCall`, including binary operators. This makes
   `a+5` allocate on each evaluation and is the first safe, targeted
   optimization.
2. **Function dispatch — confirmed, follow-up.** Built-ins are represented as
   typed function-pointer enum variants, which avoids trait-object dispatch;
   however, dispatch still happens after the temporary argument vector has
   been built. Closures intentionally retain `Arc<dyn Fn + Send + Sync>` to
   preserve the public API and should remain a cold fallback path.
3. **Parser allocation — plausible for `interp`, not yet profiled.** AST nodes
   own `String` names and argument `Vec`s. This is likely relevant to cold
   parse-and-evaluate workloads, but it is not the first bottleneck in
   compiled evaluation.
4. **AST layout — lower priority than the confirmed allocation.** The port
   stores child expressions inline in `Vec<Expr>`; it does not use one
   `Box<Expr>` per child. An arena rewrite is therefore deferred until simpler
   allocation removal is measured.
5. **Lexer allocation — ruled out for normal tokens.** Identifiers are
   borrowed `&str` slices and numbers are parsed from input slices. No token
   `String` allocation occurs.

## Checkpoint 2: remove evaluator-local argument vectors

Normal function and closure calls now evaluate children directly from their
arity-specific slice pattern. This removes the per-node `Vec<f64>` allocation
while preserving left-to-right child evaluation. The malformed-AST fallback
still evaluates every child in order before returning `NaN`, matching the old
observable behavior for public `Expr` values that do not match their function
arity.

Verification after the change:

```text
cargo fmt --check                 PASS
cargo build --release             PASS
cargo test                         PASS (45 tests)
cargo test --test differential     PASS (9 tests against live C)
cargo clippy --all-targets -- -D warnings
                                  PASS
```

| Workload | Before (95% CI) | After (95% CI) | Criterion result |
| --- | ---: | ---: | --- |
| `interp("5+10")` | 546.75-554.24 ns | 477.21-491.19 ns | 7.8-11.6% faster |
| `interp` pythagoras | 1.6390-1.6613 us | 1.3870-1.4087 us | 14.6-17.1% faster |
| `interp` rational | 3.7274-3.8048 us | 3.1518-3.2112 us | 14.6-17.9% faster |
| compiled `eval("a+5")` | 67.989-69.436 ns | 19.832-20.309 ns | 70.5-71.2% faster |
| compiled `eval("5+a+5")` | 133.20-136.56 ns | 33.141-33.689 ns | 74.1-74.9% faster |
| compiled `eval("abs(a+5)")` | 130.34-134.80 ns | 28.361-28.833 ns | 77.2-78.0% faster |
| compiled `eval` power/sqrt | 328.66-334.87 ns | 146.06-147.70 ns | 55.1-56.3% faster |
| compiled `eval` rational | 551.80-565.53 ns | 114.47-116.54 ns | 78.9-79.5% faster |
| compiled trigonometric identity | 423.27-435.66 ns | 156.54-160.70 ns | 62.4-63.6% faster |
| compiled log/exp expression | 526.31-535.70 ns | 140.06-142.39 ns | 72.9-73.8% faster |

This confirms allocation, rather than AST boxing or lexer allocation, was the
dominant compiled-evaluation bottleneck. The next investigation should measure
parser allocations separately before considering an intrusive AST redesign.
