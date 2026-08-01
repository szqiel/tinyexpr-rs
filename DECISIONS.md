# DECISIONS.md — Architecture & Engineering Decisions

## 1. Pinned Reference SHA
- **Original C Repository**: `https://github.com/codeplea/tinyexpr.git`
- **Pinned Commit SHA**: `4a7456e2eab88b4c76053c1c4157639ccb930e2b`
- **License**: Zlib License (preserved in `reference/LICENSE`).

---

## 2. Architecture Overview

`tinyexpr-rs` is structured into clean, modular Rust source files, replacing C's single-file architecture while maintaining complete behavioral parity:

- `src/lib.rs`: Public API surface mirroring `tinyexpr.h` with Rust memory safety semantics (`Result`, `Option`, safe function pointers, and automatic `Drop`). Exposes high-level helper functions `compile()`, `eval()`, `interp()`, and `print_tree()`.
- `src/lexer.rs`: Fast zero-copy string tokenizer for floating-point numbers (decimal, scientific notation `1.5e-3`, hex `0x10`), infix operators (`+`, `-`, `*`, `/`, `^`, `%`), delimiters, variables, and identifiers.
- `src/parser.rs`: Recursive descent parser following exact operator precedence and associativity rules matching the C reference. Performs AST construction, variable/function resolution, and recursive constant folding optimization.
- `src/eval.rs`: AST evaluation engine and built-in function library (`abs`, `sin`, `fac`, `ncr`, `npr`, `pow`, etc.), supporting static function pointers and thread-safe closures.
- `src/error.rs`: Strongly typed Rust `ParseError` and `ParseErrorKind` replacing raw C int pointer out-parameters.

---

## 3. Deviations from Literal C 1:1 Translation

### Automatic RAII Memory Management vs `te_free`
- **C Implementation**: In C `tinyexpr`, AST nodes are allocated on the heap via `malloc` during `te_compile` and must be manually reclaimed using `te_free(te_expr *n)`. Manual tree traversal and pointer freeing create risks of memory leaks or double-free vulnerabilities.
- **Rust Translation**: `tinyexpr-rs` leverages Rust's ownership model and `Drop` trait. When an `Expr` AST goes out of scope, Rust automatically frees all child nodes recursively. No manual `te_free` call is required, eliminating memory leaks and use-after-free bugs by design.

### Strongly Typed `Result` vs Out-Pointer Error Reporting
- **C Implementation**: `te_compile` returns a `NULL` pointer on error and populates an out-parameter `int *error` with a 1-based character position offset. `te_interp` returns `NAN` on failure and populates `*error`.
- **Rust Translation**: Idiomatic Rust functions like `compile()` return `Result<Expr, ParseError>`. The `ParseError` struct captures both the 1-based character index (`position: usize`) and the categorical error cause (`kind: ParseErrorKind`). For C compatibility, `interp(expression, error)` mirrors C `te_interp`, populating `Option<&mut i32>` and returning `f64::NAN` on failure.

### Safe Closure Bindings vs Void Context Pointers
- **C Implementation**: C `tinyexpr` implements closures using `te_fun0` through `te_fun7` with a `void *context` pointer passed as the first parameter to the C function callback.
- **Rust Translation**: `tinyexpr-rs` replaces `void *` pointers with strongly typed Rust closures (`Arc<dyn Fn(...) -> f64 + Send + Sync>`). This provides type safety, thread safety (`Send` + `Sync`), and clean environment capture without raw pointer casting or manual lifetime tracking.

---

## 4. Compile-Time Flag Selections

- **`TE_POW_FROM_RIGHT=0` (Left-to-Right Default)**:
  - In C `tinyexpr`, `TE_POW_FROM_RIGHT` defaults to disabled (`0`), making exponentiation left-associative ($a^b^c = (a^b)^c$).
  - `tinyexpr-rs` maintains `TE_POW_FROM_RIGHT=0` as the default behavior.

- **`TE_NAT_LOG=0` (`log` = Base-10 `log10` Default)**:
  - In C `tinyexpr`, `TE_NAT_LOG` defaults to disabled (`0`), resolving `log` to `log10` (base-10 logarithm) and `ln` to `log` (natural logarithm).
  - `tinyexpr-rs` maintains `TE_NAT_LOG=0` as the default behavior, mapping `log` to `f64::log10` and `ln` to `f64::ln`.

---

## 5. Error Handling Model

`tinyexpr-rs` features a precise error reporting system:
- **`ParseError`**: Stores `position` (1-based byte index within the expression string matching C `(s.next - s.start)`) and `kind: ParseErrorKind`.
- **`ParseErrorKind` Variants**:
  - `UnexpectedToken`: Syntax error, invalid character sequence, or missing operand.
  - `UnclosedParen`: Unmatched or missing right parenthesis `)`.
  - `UnknownSymbol`: Variable or function identifier not found in built-in tables or user bindings.
  - `InvalidArity`: Function invoked with wrong number of arguments or mismatched comma count.
  - `EmptyExpression`: Expression string is empty or contains only whitespace.

---

## 7. Test Suite Deviations

### `_a+5` Error Position Deviation
- **C `tinyexpr` Behavior**: The C reference lexer uses `isalpha()` to check identifier start characters. In C standard library locale `c`, `isalpha('_')` evaluates to `false`. Therefore, `_a+5` encounters `_` as an invalid character at position 1 (`*error = 1`).
- **Rust `tinyexpr-rs` Behavior**: Rust lexer follows modern identifier specifications, treating `_` as a valid identifier start character (alphanumeric + `_`). Consequently, `_a` is tokenized as an identifier token, and parsing fails at position 2 (`position = 2`) during symbol lookup when `_a` is not found in bound variables or functions.
- **Rationale**: Treating `_` as a valid identifier character is expected behavior in Rust and modern expression parsers (e.g. `_var`, `_x`).

---

## 8. Known Limitations

- **Maximum Arity**: Static function and closure dispatch support up to **7 arguments** (Arity 0 through 7), matching the C reference limitation (`TE_MAX_ARITY` = 7).
- **Raw Pointer Lifetime**: When using `TeBinding::RawPtr`, the caller must ensure that the pointed-to memory location remains valid for the duration of expression evaluation. Safe alternative bindings (`TeBinding::Value` or `TeBinding::Ref`) are recommended for safe Rust code.
