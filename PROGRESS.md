# Porting Progress

Ground truth is the unmodified C implementation in `reference/`. The canonical upstream test suite is `reference/smoke.c`; `reference/test.c` is an identical copy retained by the upstream source tree.

## Completed work

- [x] Tokenizer, parser, evaluator, AST constant folding, built-ins, bindings, and C-compatible error positions.
- [x] Ported all 11 `smoke.c` test groups to `tests/ported_test_c.rs`.
- [x] Compiled-C differential tests, including 250 generated expressions per run.
- [x] Criterion benchmark suite and a benchmark report.
- [x] Release build, full test suite, strict Clippy, and formatting verification.
- [x] Verification and documentation audit recorded in `VERIFICATION.md`.

## Intentional API differences

`compile` returns `Result<Expr, ParseError>` and ASTs are automatically freed by Rust ownership. Closure bindings use `Arc<dyn Fn... + Send + Sync>` instead of C context pointers. `RawPtr` remains available only as an explicitly documented C-interoperability escape hatch.

Detailed, evidence-derived counts and command results belong in `VERIFICATION.md`; this file intentionally tracks status rather than duplicating volatile benchmark or test totals.
