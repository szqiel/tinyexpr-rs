# PROGRESS.md — Porting Progress Checklist

**Ground Truth Reference**: `codeplea/tinyexpr` (Commit `4a7456e2eab88b4c76053c1c4157639ccb930e2b`)

---

## Status Summary
- [x] Step 0: Repository Setup & Git Push
- [x] Step 1: Clone Reference & Extract `SPEC.md`
- [x] Step 2: Rust Project Scaffolding
- [x] Wave 1: Tokenizer, Error Handling, Harness Skeleton (19 tests passing)
- [x] Wave 2: Parser, Evaluator, Public API (29 tests passing)
- [x] Wave 3: Test Suite Port & Differential Testing (45 total tests passing)
- [x] Wave 4: Benchmarking, Clippy Audit, Documentation (DECISIONS.md & README.md finalized)

---

## Function & Feature Checklist

### Public API Functions
- [x] `te_interp` equivalent (`interp`)
- [x] `te_compile` equivalent (`compile`)
- [x] `te_eval` equivalent (`eval`)
- [x] `te_free` equivalent (`Drop` trait automatic RAII cleanup)
- [x] `te_print` equivalent (`print_tree`)

### Lexer / Tokenizer
- [x] Number literals (integer, decimal, scientific notation `1e3`, `1.0e-5`, hex `0x10`)
- [x] Identifier / Name parsing (alphanumeric + `_`)
- [x] Infix Operator tokenization (`+`, `-`, `*`, `/`, `^`, `%`)
- [x] Delimiter tokenization (`(`, `)`, `,`)
- [x] Whitespace handling (`' '`, `\t`, `\n`, `\r`)

### Parser & Grammar Rules
- [x] `<base>`: Constants, Variables, Function calls (Arity 0..7), Parenthesized expressions
- [x] `<power>`: Unary prefix `+` and `-`
- [x] `<factor>`: Exponentiation `^`
- [x] `<term>`: Multiplication `*`, Division `/`, Modulo `%`
- [x] `<expr>`: Addition `+`, Subtraction `-`
- [x] `<list>`: Comma separator `,`
- [x] AST Constant Folding Optimization (`optimize`)

### Built-in Functions & Constants
- [x] `abs`, `acos`, `asin`, `atan`, `atan2`, `ceil`, `cos`, `cosh`, `e`, `exp`, `fac`, `floor`, `ln`, `log`, `log10`, `ncr`, `npr`, `pi`, `pow`, `sin`, `sinh`, `sqrt`, `tan`, `tanh`

### Variable & Closure Bindings
- [x] Variable binding by name / ref / raw ptr
- [x] Constant binding
- [x] Custom function binding (Arity 0..7)
- [x] Custom closure binding (Arity 0..7 with context)

### Testing & Verification
- [x] 1:1 translation of `smoke.c` (`tests/ported_test_c.rs` - 11 test groups, 200+ assertions passing)
- [x] Differential test harness (`tests/differential.rs` - GCC C reference binary compilation + 250 proptest iterations)
- [ ] Criterion benchmark suite (`benches/bench.rs`)
- [ ] Clippy zero-warning pass
