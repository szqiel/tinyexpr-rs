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

The C comparison must be rebuilt with `gcc -O3` before final comparative
numbers are published. Earlier reports used `gcc -O2`; those numbers are
historical context only, not a final apples-to-apples claim.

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

## Next checkpoint

Replace evaluator-local argument vectors with direct, arity-specific child
evaluation. The change must preserve left-to-right argument evaluation,
including for user closures, and pass the full verification loop before its
Criterion result is recorded here.
