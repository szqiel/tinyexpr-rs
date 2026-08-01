# PROGRESS.md — Porting Progress Checklist

**Ground Truth Reference**: `codeplea/tinyexpr` (Commit `4a7456e2eab88b4c76053c1c4157639ccb930e2b`)

---

## Status Summary
- [x] Step 0: Repository Setup & Git Push
- [x] Step 1: Clone Reference & Extract `SPEC.md`
- [x] Step 2: Rust Project Scaffolding
- [x] Wave 1: Tokenizer, Error Handling, Harness Skeleton (19 tests passing)
- [ ] Wave 2: Parser, Evaluator, Public API
- [ ] Wave 3: Test Suite Port & Differential Testing
- [ ] Wave 4: Benchmarking, Clippy Audit, Documentation

---

## Function & Feature Checklist

### Public API Functions
- [ ] `te_interp` equivalent (`interp`)
- [ ] `te_compile` equivalent (`compile`)
- [ ] `te_eval` equivalent (`eval`)
- [ ] `te_free` equivalent (`Drop` trait implementation)
- [ ] `te_print` equivalent (`print_tree`)

### Lexer / Tokenizer
- [x] Number literals (integer, decimal, scientific notation `1e3`, `1.0e-5`, hex `0x10`)
- [x] Identifier / Name parsing (alphanumeric + `_`)
- [x] Infix Operator tokenization (`+`, `-`, `*`, `/`, `^`, `%`)
- [x] Delimiter tokenization (`(`, `)`, `,`)
- [x] Whitespace handling (`' '`, `\t`, `\n`, `\r`)

### Parser & Grammar Rules
- [ ] `<base>`: Constants, Variables, Function calls (Arity 0..7), Parenthesized expressions
- [ ] `<power>`: Unary prefix `+` and `-`
- [ ] `<factor>`: Exponentiation `^`
- [ ] `<term>`: Multiplication `*`, Division `/`, Modulo `%`
- [ ] `<expr>`: Addition `+`, Subtraction `-`
- [ ] `<list>`: Comma separator `,`
- [ ] AST Constant Folding Optimization (`optimize`)

### Built-in Functions & Constants
- [ ] `abs`, `acos`, `asin`, `atan`, `atan2`, `ceil`, `cos`, `cosh`, `e`, `exp`, `fac`, `floor`, `ln`, `log`, `log10`, `ncr`, `npr`, `pi`, `pow`, `sin`, `sinh`, `sqrt`, `tan`, `tanh`

### Variable & Closure Bindings
- [ ] Variable binding by name
- [ ] Constant binding
- [ ] Custom function binding (Arity 0..7)
- [ ] Custom closure binding (Arity 0..7 with context)

### Testing & Verification
- [ ] 1:1 translation of `smoke.c` (`tests/ported_test_c.rs`)
- [x] Differential test harness (`tests/differential.rs` with GCC C reference binary compilation)
- [ ] Criterion benchmark suite (`benches/bench.rs`)
- [ ] Clippy zero-warning pass
