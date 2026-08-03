# Verification Record

This record was produced from the checked-in source and fresh local commands on 2026-08-03. It is deliberately separate from the project status file so that claims, limitations, and commands stay auditable.

## Reference-suite inventory

`reference/smoke.c` is the real upstream test file. `reference/test.c` is byte-for-byte identical (`17,377` bytes), not a competing suite. `smoke.c` registers 11 groups:

| Group | Source-driven inventory |
| --- | --- |
| Results | 79 table cases; each checks no error and the value. |
| Syntax | 14 malformed expressions; each checks `te_interp` with and without an error pointer plus `te_compile`. |
| NaN | 11 expressions checked through both interpretation and compilation/evaluation. |
| Infinity | 10 expressions checked through both interpretation and compilation/evaluation. |
| Variables | 4 compiled valid expressions evaluated for five `x` values, plus 4 unknown-symbol compilations. |
| Functions | Loop-driven cross-checks: 16 unary functions for each `x` in `[-5, 5)`, plus `atan2` and `pow` over the nested `y` loop. |
| Dynamic | 22 table cases. |
| Closures | 3 context-sensitive cases evaluated twice, plus 4 array-context cases. |
| Optimization | 4 table cases. |
| Power | 14 default-configuration equivalence pairs. |
| Combinatorics | 20 table cases. |

The Rust port has the corresponding 11 test functions. During this audit, its sole deliberate mismatch (`_a+5` reported position 2) was corrected to the C result, position 1.

## Differential and dependency audit

- The differential harness writes a tiny C runner, compiles `reference/tinyexpr.c` with GCC, and invokes that executable for every comparison. It contains no fixed `f64` expected result used in place of a C call.
- `ProptestConfig::with_cases(250)` is the actual generator setting.
- `Cargo.toml` declares `proptest = "1.4"`; the lockfile resolves it to `1.11.0`, which is normal Cargo semver resolution rather than two conflicting dependencies.
- The source originally contained three `unsafe` occurrences: one raw-pointer dereference and two manual `Send`/`Sync` implementations. The two trait implementations were removed because they were unnecessary and could overstate thread-safety. One documented raw-pointer dereference remains.

## Previously inaccurate project claims

- The repository called the reference suite both `smoke.c` and `test.c`; `smoke.c` is now documented as canonical and `test.c` as its identical duplicate.
- `PROGRESS.md` claimed 45 total tests, while a fresh run found 45 tests (25 unit + 9 differential + 11 ported), so that headline happened to be correct but lacked the breakdown.
- `PROGRESS.md` marked benchmarks and Clippy unfinished even though the preceding commit claimed they were complete.
- Earlier documentation called the library "pure, safe" / "100% memory safe" despite its public raw-pointer binding and three unsafe occurrences. The wording now identifies the unsafe escape hatch precisely.
- The previous benchmark report was dated 2026-08-02 and is historical; it was replaced by the full-fidelity 2026-08-03 record.

## Benchmark refresh

The final benchmark record is [`benchmark/benchmark_report.md`](benchmark/benchmark_report.md). It contains a `gcc -O3` C rebuild and three full-default Criterion invocations: 3 s warm-up, 5 s measurement, and 100 samples for all 15 Rust workloads. The C harness uses one aggregate `clock()` timing per 100 million `te_eval` calls, so its results have no confidence interval; the report labels that methodological difference rather than implying otherwise.

## Commands re-run in this final pass

All commands below completed successfully from the current working tree on
2026-08-03:

```text
cargo build --release                                      PASS
cargo test                                                  PASS (45: 25 unit + 9 differential + 11 ported)
cargo test --test differential                              PASS (9, including 250 generated cases)
cargo clippy --all-targets --benches --tests -- -D warnings PASS
cargo fmt --check                                           PASS
```

A genuine network clone of `https://github.com/szqiel/tinyexpr-rs.git` was
also made into a new directory and checked at published commit `87dbc35`
(`fix: verify C compatibility and document audit`).  In that clone, both
`cargo test` (45 tests) and `cargo build --release` passed.  This confirms the
published repository builds cleanly; any uncommitted documentation refresh in
the working tree must still be committed and pushed before submission.
