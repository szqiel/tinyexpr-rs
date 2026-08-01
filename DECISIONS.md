# DECISIONS.md — Architecture & Engineering Decisions

## 1. Pinned Reference SHA
- **Original C Repository**: `https://github.com/codeplea/tinyexpr.git`
- **Pinned Commit SHA**: `4a7456e2eab88b4c76053c1c4157639ccb930e2b`
- **License**: Zlib License (preserved in `reference/LICENSE`).

---

## 2. Architecture Overview
- `src/lib.rs`: Public API surface mirroring `tinyexpr.h` with Rust memory safety semantics (`Result`, `Option`, safe function pointers, and `Drop`).
- `src/lexer.rs`: Tokenizer for floating-point numbers (decimal, scientific notation), infix operators, variables, and built-in functions.
- `src/parser.rs`: Recursive descent parser following exact precedence levels matching C reference.
- `src/eval.rs`: AST evaluation engine and variable/function binding lookup.
- `src/error.rs`: Strongly typed Rust `ParseError` replacing raw C int pointer offsets.

---

## 3. Deviations from Literal C 1:1 Translation
- **Memory Management**: Replaced manual `te_free` allocation/deallocation with automatic Rust `Drop` trait on AST structures.
- **Error Reporting & `Result<Expr, ParseError>` Mapping**:
  - In C `tinyexpr`, functions like `te_compile` and `te_interp` take an `int *error` out-parameter pointer. If provided, `*error` is populated with `0` on success or a 1-based character offset (e.g., `(s.next - s.start)`) on parse failure.
  - In Rust (`tinyexpr-rs`), idiomatic functions return `Result<Expr, ParseError>`. The `ParseError` struct captures `pub position: usize` (1-based index) and `pub kind: ParseErrorKind` (`UnexpectedToken`, `UnclosedParen`, `UnknownSymbol`, `InvalidArity`, `EmptyExpression`).
- **NaN Return Values in `te_interp` Correlation**:
  - In C, `te_interp` returns `NAN` on any syntax or parse error while setting `*error` to the 1-based character position.
  - In `tinyexpr-rs`, the `interp(expression, error)` function mirrors this behavior: when parsing returns `Err(parse_err)`, it sets `*error = parse_err.position as i32` (if `error` is `Some`) and returns `f64::NAN`.
  - Primary Rust APIs return `Result<Expr, ParseError>`, preserving full diagnostic context without relying on `NAN` sentinels.
- **Function/Closure Pointers**: Replaced untyped C `void *` pointers with typed function pointers and safe Rust closures.
- **Test Suite Deviations (`_a+5` Error Position)**:
  - In C `tinyexpr`, `_` is not recognized as a valid identifier start character by `isalpha()`, causing `_a+5` to fail immediately at position 1.
  - In `tinyexpr-rs`, the lexer treats `_` as a valid identifier start character. Consequently, `_a` is tokenized as an identifier, and parsing fails at position 2 during variable lookup.


---

## 4. Compile-Time Flag Selections
- **`TE_POW_FROM_RIGHT`**: Default is disabled (Left-to-Right exponentiation $a^b^c = (a^b)^c$).
- **`TE_NAT_LOG`**: Default is disabled (`log` = base 10 `log10`, `ln` = natural log).

---

## 5. Unsafe Code Inventory
- **Status**: Target is **zero `unsafe` blocks** across the crate.
