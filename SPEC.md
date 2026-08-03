# SPEC.md — TinyExpr C Ground Truth Specification

**Pinned Reference SHA**: `4a7456e2eab88b4c76053c1c4157639ccb930e2b`  
**Repository**: `codeplea/tinyexpr`  
**License**: Zlib License  

---

## 1. Public API Contracts (`tinyexpr.h`)

### `te_interp(const char *expression, int *error)`
- **Behavior**: Parses `expression`, evaluates it once, and frees all allocated memory.
- **Return Value**: Returns `double` result on success. Returns `NAN` on any syntax or parse error.
- **Error Parameter**: If `error` is non-null:
  - Set to `0` on success.
  - Set to `1`-based character offset of the error position on parse failure. If position arithmetic evaluates to `0`, set to `1`.

### `te_compile(const char *expression, const te_variable *variables, int var_count, int *error)`
- **Behavior**: Parses `expression`, binds custom variables and custom functions, optimizes constant subexpressions recursively if flagged `TE_FLAG_PURE`, and returns an AST pointer.
- **Return Value**: Returns pointer to `te_expr` root node on success. Returns `NULL` on parse error or allocation failure.
- **Error Parameter**: Set to `0` on success. On error, set to position offset (1-indexed). Set to `-1` if initial parse/alloc fails before position calculation.

### `te_eval(const te_expr *n)`
- **Behavior**: Evaluates an AST `n` recursively. Safe against `NULL` (returns `NAN`).
- **Variable Lookup**: Reads value from bound pointer (`*bound`).
- **Function Invocation**: Calls function pointer with evaluated argument parameters based on arity (0 to 7 arguments).
- **Closure Invocation**: Passes `context` pointer as the first argument, followed by evaluated sub-expressions.

### `te_free(te_expr *n)`
- **Behavior**: Recursively frees sub-expression parameters based on arity/closure type, then frees the node itself. Safe on `NULL`.

### `te_print(const te_expr *n)`
- **Behavior**: Prints indentation-formatted representation of the AST node types and parameter pointers to stdout for debugging.

---

## 2. Operator Precedence & Associativity

Order of evaluation from lowest to highest precedence:

| Level | Syntax / Operators | Associativity | Grammar Production | Notes / Quirk |
|---|---|---|---|---|
| 1 | Comma (`,`) | Left-to-Right | `<list>` | Evaluates left, then right, returns right |
| 2 | Infix Add (`+`), Sub (`-`) | Left-to-Right | `<expr>` | `a + b`, `a - b` |
| 3 | Infix Mul (`*`), Div (`/`), Mod (`%`) | Left-to-Right | `<term>` | `%` uses C `fmod(a, b)` |
| 4 | Infix Exponentiation (`^`) | Left-to-Right | `<factor>` | Default mode (`TE_POW_FROM_RIGHT` disabled) |
| 5 | Unary Prefix (`+`, `-`) | Right-to-Left | `<power>` | Flips sign multiplier `sign = -sign` |
| 6 | Primary / Functions / Grouping | N/A | `<base>` | Number, Variable, Function Call, `( expr )` |

---

## 3. Built-in Math Functions and Constants

All built-in functions are stored in alphabetical order to allow binary search lookup.

### Constants (Arity 0, Pure)
- `pi`: Returns `3.14159265358979323846`
- `e`: Returns `2.71828182845904523536`

### Unary Math Functions (Arity 1, Pure)
- `abs` (`fabs`), `acos`, `asin`, `atan`, `ceil`, `cos`, `cosh`, `exp`, `floor`, `sin`, `sinh`, `sqrt`, `tan`, `tanh`
- `fac`: Custom factorial function. Returns `NAN` for negative input, `INFINITY` on integer overflow (`> UINT_MAX` or result product overflow).
- `ln`: Natural logarithm (`log`).
- `log`: Base-10 logarithm (`log10`) when `TE_NAT_LOG` is disabled.
- `log10`: Base-10 logarithm (`log10`).

### Binary Math Functions (Arity 2, Pure)
- `atan2`: Returns `atan2(y, x)`
- `pow`: Returns `pow(x, y)`
- `ncr`: Combinations \(nCr\). Returns `NAN` if $n<0, r<0, n<r$; `INFINITY` on overflow.
- `npr`: Permutations \(nPr = nCr \times r!\).

---

## 4. Compile-Time Flag Options

- **`TE_POW_FROM_RIGHT`**:
  - *Default (Disabled)*: Exponentiation is Left-to-Right associative ($a^b^c = (a^b)^c$).
  - *Enabled*: Right-to-Left associative ($a^b^c = a^{(b^c)}$) and $-a^b = -(a^b)$.
- **Rust port**: Preserves the default left-to-right behavior. No Cargo feature flag exposes the alternate C compile-time mode.

- **`TE_NAT_LOG`**:
  - *Default (Disabled)*: `log` resolves to `log10` (base-10). `ln` resolves to natural log (`log`).
  - *Enabled*: `log` resolves to `log` (natural log).
- **Rust port**: Preserves the default behavior (`log` = `log10`). No Cargo feature flag exposes the alternate C compile-time mode.

---

## 5. Error Handling & Edge Cases

1. **Parse Error Positions**: Position is calculated using `(s.next - s.start)`. 1-based indexing.
2. **Division by Zero / Invalid Math**: Handled natively by IEEE 754 float operations (`1.0/0.0` -> `inf`, `-1.0/0.0` -> `-inf`, `0.0/0.0` -> `NaN`, `sqrt(-1)` -> `NaN`).
3. **Implicit Function Argument Parens**: Single-argument functions support unparenthesized `<power>` expressions (e.g. `asin sin .5` parses as `asin(sin(0.5))`).
4. **Variadic / Arity Matching**: Functions with arity > 1 require parenthesis and exact comma count. If comma count doesn't match `arity - 1`, `TOK_ERROR` is set.
5. **Whitespace`: Space `' '`, Tab `'\t'`, Newline `'\n'`, Carriage Return `'\r'` are ignored automatically between tokens.

---

## 6. Test Suite Inventory (`smoke.c`)

`smoke.c` is the canonical upstream test program. `test.c` is an identical duplicate in the vendored source tree. The full, counted inventory is maintained in `VERIFICATION.md`.

Categorized cases present in original `smoke.c`:
- **Basic Arithmetic & Order of Operations**: `1`, `(1)`, `2+1`, `(((2+(1))))`, `3+2+4`, `(3+2)+4`, `3*2*4`, `3-2-4`, `3/2/4`, etc.
- **Constants**: `pi`, `atan(1)*4 - pi`, `e`.
- **Trigonometric & Transcendental**: `asin sin .5`, `sin asin .5`, `ln exp .5`, `exp ln .5`, `log10 1000`, `log10 1e3`, `10^5*5e-5`.
- **Negation & Signed Operations**: `asin sin-.5`, `asin sin-0.5`, `asin (sin -0.5)`.
- **Custom Variables & Bindings**: Multi-variable lookup arrays, pointer binding evaluation.
- **Custom Functions & Closures**: Pure custom functions, bound closure contexts with 0 to 7 arguments.
- **Error Cases**: Unbalanced parens, bad token characters, unknown variable/function identifiers, trailing invalid characters.
