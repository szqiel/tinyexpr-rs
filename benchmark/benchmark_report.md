# Benchmark Report

## Final measurement status

This is the final benchmark record collected on 2026-08-03.  It replaces the
previous provisional report.  Rust was measured with Criterion's normal
settings (3 s warm-up, 5 s measurement, 100 samples), and the vendored C
reference was rebuilt with `-O3`.  The source under `reference/` was not
modified; the C executable was written to `target/c_benchmark.exe`.

The results are deliberately not presented as a blanket Rust win.  On every
directly comparable precompiled-expression workload below, this C harness is
faster.  Rust's compiled-expression numbers are still useful as a stable,
statistically measured baseline, while the separate cold `interp` measurements
show the cost of parsing and evaluating in one call.

## Reproduction environment

| Item | Value recorded during this run |
| --- | --- |
| Date | 2026-08-03 |
| OS | Microsoft Windows NT 10.0.26200.0, AMD64 |
| Processor reported by the host | `AMD64 Family 25 Model 68 Stepping 1, AuthenticAMD` (16 logical processors) |
| Rust | `rustc 1.97.1 (8bab26f4f 2026-07-14)`, `x86_64-pc-windows-gnu`, LLVM 22.1.6 |
| Cargo | `cargo 1.97.1 (c980f4866 2026-06-30)` |
| C compiler | `gcc.exe (Rev2, Built by MSYS2 project) 14.2.0` |
| Rust release profile | `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"` |
| Criterion | 0.5; 3 s warm-up, 5 s measurement, 100 samples; Plotters backend (Gnuplot absent) |
| C command | `gcc -O3 reference/tinyexpr.c reference/benchmark.c -I reference -lm -o target/c_benchmark.exe` |
| C run command | `./target/c_benchmark.exe` |

Run the Rust suite in three normal-default groups if a command runner has a
short per-command time limit:

```bash
cargo bench --bench bench -- interp_unparsed
cargo bench --bench bench -- eval_compiled
cargo bench --bench bench -- interp_complex
```

No abbreviated Criterion flags were used for the data in this report.

## Rust results: full-default Criterion run

Each interval is Criterion's 95% confidence interval for time per evaluation.
`interp` means parse plus evaluate; `eval` means evaluate an expression compiled
once before the timed loop.

| Workload | Mode | 95% confidence interval |
| --- | --- | ---: |
| `5+10` | `interp` | 494.90-508.56 ns |
| `sqrt(3^2 + 4^2)` | `interp` | 1.5094-1.5481 us |
| rational multi-term | `interp` | 3.2074-3.3105 us |
| `a+5` | compiled `eval` | 20.606-21.441 ns |
| `5+a+5` | compiled `eval` | 34.295-35.624 ns |
| `abs(a+5)` | compiled `eval` | 29.713-30.889 ns |
| `sqrt(a^1.5+a^2.5)` | compiled `eval` | 144.94-146.61 ns |
| `a+(5*2)` | compiled `eval` | 19.970-20.486 ns |
| `(a+5)*2` | compiled `eval` | 33.036-33.777 ns |
| rational multi-term | compiled `eval` | 113.22-115.85 ns |
| `sin(a)^2 + cos(a)^2` | compiled `eval` | 152.29-159.03 ns |
| `ln(a+1) + log10(a+2) + exp(a/10)` | compiled `eval` | 137.66-140.75 ns |
| rational multi-term | compiled `eval` (second group) | 114.83-116.75 ns |
| `sin(1.5)^2 + cos(1.5)^2` | `interp` | 1.8433-1.8823 us |
| `ln(2.5+1) + log10(2.5+2) + exp(2.5/10)` | `interp` | 2.8445-2.8807 us |

The rational expression appears in two Criterion groups and was intentionally
measured twice; the overlapping intervals are a useful repeatability check,
not two different implementations.

## Fair C reference comparison

`reference/benchmark.c` compiles each expression once, then calls `te_eval`
100,000,000 times while updating the variable.  Its `clock()`-based output is
one aggregate timing per expression, not a sampled statistical harness, so it
does **not** provide a confidence interval.  The table converts its recorded
milliseconds to ns/evaluation (`milliseconds * 0.01`) only to make scale
comparison convenient.  It is aligned with Rust's compiled `eval` mode, not
with cold Rust `interp`.

| Expression | C `te_eval` (100M calls) | C ns/eval | Rust compiled `eval` (95% CI) | Result on this host |
| --- | ---: | ---: | ---: | --- |
| `a+5` | 1,318 ms | 13.18 ns | 20.606-21.441 ns | C faster |
| `5+a+5` | 2,096 ms | 20.96 ns | 34.295-35.624 ns | C faster |
| `abs(a+5)` | 2,033 ms | 20.33 ns | 29.713-30.889 ns | C faster |
| `sqrt(a^1.5+a^2.5)` | 10,660 ms | 106.60 ns | 144.94-146.61 ns | C faster |
| `a+(5*2)` | 1,280 ms | 12.80 ns | 19.970-20.486 ns | C faster |
| `(a+5)*2` | 2,329 ms | 23.29 ns | 33.036-33.777 ns | C faster |
| `(1/(a+1)+2/(a+2)+3/(a+3))` | 7,925 ms | 79.25 ns | 113.22-115.85 ns | C faster |

The C driver also reports native-function timings, but those are not a Rust
port comparison and are intentionally omitted from the table.  Its complete
`-O3` output was: `te_eval` 1,318, 2,096, 2,033, 10,660, 1,280, 2,329, and
7,925 ms respectively in the table's order.  Re-running the C driver is the
authoritative raw-data reproduction path.

Why the distinction matters:

- Reusing a compiled expression avoids Rust parse time, but it does not make
  Rust faster than the C `te_eval` loop in this measurement.
- Cold `interp` includes parsing and AST allocation; it is much slower than
  the C driver's already-compiled loop and must not be compared to it.
- The next unprofiled performance question is parser allocation.  It remains
  documented as backlog, rather than being changed late without evidence.

## Confirmed evaluator optimization

The current evaluator no longer allocates a temporary `Vec<f64>` at every
binary operation/function/closure call.  It dispatches by arity and evaluates
children directly, preserving evaluation order and malformed-AST behavior.
The following prior, like-for-like Criterion checkpoint remains the evidence
for that code change; its full verification record is in
[`../PERFORMANCE_ANALYSIS.md`](../PERFORMANCE_ANALYSIS.md).

| Workload | Before (95% CI) | After (95% CI) | Measured improvement |
| --- | ---: | ---: | ---: |
| `interp("5+10")` | 546.75-554.24 ns | 477.21-491.19 ns | 7.8-11.6% |
| `interp` pythagoras | 1.6390-1.6613 us | 1.3870-1.4087 us | 14.6-17.1% |
| `interp` rational | 3.7274-3.8048 us | 3.1518-3.2112 us | 14.6-17.9% |
| compiled `eval("a+5")` | 67.989-69.436 ns | 19.832-20.309 ns | 70.5-71.2% |
| compiled `eval("5+a+5")` | 133.20-136.56 ns | 33.141-33.689 ns | 74.1-74.9% |
| compiled `eval("abs(a+5)")` | 130.34-134.80 ns | 28.361-28.833 ns | 77.2-78.0% |
| compiled `eval` power/sqrt | 328.66-334.87 ns | 146.06-147.70 ns | 55.1-56.3% |
| compiled `eval` rational | 551.80-565.53 ns | 114.47-116.54 ns | 78.9-79.5% |

These checkpoint figures and today's figures are separate Criterion runs, so
they should be used to establish the confirmed allocation-removal improvement,
not to claim a regression from ordinary run-to-run host variation.
