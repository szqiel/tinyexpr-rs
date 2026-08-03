# Benchmark Sanity Check — 2026-08-03

These are fresh local measurements, not portability guarantees. They were collected on the Windows x86_64 host available to this repository, using GCC 14.2.0 and the Rust stable GNU toolchain.

- C: `reference/benchmark.c` plus `reference/tinyexpr.c`, compiled with `gcc -O2`; each workload uses its built-in 100,000,000 iterations.
- Rust: `cargo bench --bench bench -- --warm-up-time 0.1 --measurement-time 0.1 --sample-size 10`. The abbreviated Criterion configuration is a sanity check chosen to fit the execution limit; use the normal `cargo bench` command for stable comparison work.
- Criterion used its Plotters fallback because Gnuplot was unavailable. Short samples showed outliers, so ranges—not a single pseudo-precise number—are reported.

## C reference

| Expression | Native arithmetic | `te_interp` |
| --- | ---: | ---: |
| `a+5` | 5.02 ns/eval | 11.53 ns/eval |
| `5+a+5` | 5.07 ns/eval | 20.77 ns/eval |
| `abs(a+5)` | 5.01 ns/eval | 18.64 ns/eval |
| `sqrt(a^1.5+a^2.5)` | 56.42 ns/eval | 102.00 ns/eval |
| `a+(5*2)` | 5.00 ns/eval | 11.94 ns/eval |
| `(a+5)*2` | 5.07 ns/eval | 21.53 ns/eval |
| `1/(a+1)+2/(a+2)+3/(a+3)` | 5.57 ns/eval | 73.70 ns/eval |

## Rust Criterion ranges

| Workload | Fresh range |
| --- | ---: |
| `interp("5+10")` | 533–551 ns/eval |
| `interp("sqrt(3^2 + 4^2)")` | 1.64–1.82 µs/eval |
| `interp` rational expression | 3.39–3.58 µs/eval |
| compiled `eval("a+5")` | 74–78 ns/eval |
| compiled `eval("5+a+5")` | 154–170 ns/eval |
| compiled `eval("abs(a+5)")` | 132–146 ns/eval |
| compiled `eval("sqrt(a^1.5+a^2.5)")` | 345–437 ns/eval |
| compiled `eval` rational expression | 630–735 ns/eval |

## Interpretation

The Rust AST evaluator is materially slower than the C implementation on this host, chiefly because it uses enum dispatch, `Vec` argument evaluation, and safe closure-capable abstractions. Compile once and call `eval` repeatedly for hot paths; use `interp` when parsing each input is required. The numbers above document the current run only and should not be compared directly to the superseded August 2 report.
