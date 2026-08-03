# Architecture and Compatibility Decisions

## Ground truth

The repository preserves the upstream C files under `reference/`; they are never edited by the Rust port. `reference/smoke.c` is the canonical test program. `reference/test.c` has identical content, so it is not a second independent suite.

## Rust API

- `interp` mirrors `te_interp`: it returns `NaN` on parse failure and can write the one-based error position.
- `compile` returns `Result<Expr, ParseError>` instead of a nullable pointer and out-parameter.
- `eval` evaluates a compiled AST, while Rust ownership reclaims the AST automatically in place of `te_free`.
- Closures replace C `void *context` callbacks with typed, thread-safe `Arc<dyn Fn...>` bindings.

## Compatibility choices

- The default upstream configuration is retained: `^` is left-associative and `log` means base-10 logarithm. There are no Cargo feature flags for the alternate C compile-time modes.
- Identifier scanning exactly follows the relevant C rule: an identifier must begin with an ASCII letter; an underscore is only valid after that first character. Thus `_a+5` reports position 1 in both implementations.
- The parser retains C-compatible one-based byte offsets. The port is intentionally ASCII-oriented at this boundary because C `tinyexpr` uses `isalpha`/`isdigit` on byte strings.

## Unsafe code inventory

There is one `unsafe` expression in `src/eval.rs`: dereferencing `TeBinding::RawPtr`. It first rejects null and documents the remaining caller obligations (validity, alignment, and lifetime). No `unsafe impl` blocks remain. Callers that do not need C-style pointers should use `Value` or `Ref`.

## Test-suite mapping

`tests/ported_test_c.rs` has one Rust test for each of the 11 upstream groups: results, syntax, NaN, infinity, variables, functions, dynamic bindings, closures, optimization, power, and combinatorics. Its input tables match the default-configuration `smoke.c` tables: 79 result cases, 14 syntax cases, 11 NaN cases, 10 infinity cases, 22 dynamic cases, 7 closure cases, 4 optimization cases, 14 power equivalences, and 20 combinatorics cases. Variables and functions are loop-driven in both implementations.

`tests/differential.rs` compiles `reference/tinyexpr.c` into a small executable and calls it for every hand-picked and generated comparison. Its expected values are returned by that live executable; the only literals are test input expressions and comparison tolerances. The property test is configured for 250 cases.
