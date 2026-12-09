# 02 · Variables & Mutability

📖 Book: [ch. 3.1 Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html) · Reference: [static items](https://doc.rust-lang.org/reference/items/static-items.html)

## The idea
```rust
let x = 5;            // immutable by default
let mut y = 5;        // opt in to mutation
y += 1;

let n: u64 = 10;      // optional type annotation

let s = "  42 ";      // shadowing: a NEW variable that reuses the name,
let s: i32 = s.trim().parse().unwrap();  // and it may have a different type

const MAX: u32 = 100_000;      // compile-time constant, inlined, type required
static GREETING: &str = "hi";  // one fixed memory location for the whole program
```
- Variables must be initialized before use. The compiler tracks this.
- `const` items need an explicit type and a constant expression.
- `static mut` exists but needs `unsafe` (lesson 28). You almost never want it.

## Coming from C/C++
| C/C++ | Rust |
|---|---|
| `int x = 5;` (mutable) | `let mut x = 5;` |
| `const int x = 5;` | `let x = 5;` (the default!) |
| `constexpr` / `#define MAX 100` | `const MAX: u32 = 100;` |
| global / `static` variable | `static`: immutable unless you use `unsafe` |
| `auto` | inference is the default; annotate when it's ambiguous |
| reading an uninitialized local: UB | compile error (E0381) |

Shadowing isn't mutation: the old variable still exists, it just can't be named
any more. In C++ redeclaring in the same scope is an error. In Rust it's idiomatic
for "same value, new form" (e.g. text → parsed number).

## Exercises
- `ex01_mutability`
- `ex02_shadowing`
- `ex03_const_static`
- `ex04_type_inference`

**Fix the compiler error** (in `fix_errors/`):
- `fix01_immutable`
- `fix02_shadow_type`
- `fix03_uninitialized`

Run: `./x 02 ex01` · `./x 02 fix01`
