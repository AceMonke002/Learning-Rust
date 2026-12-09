# 04 · Functions

📖 Book: [ch. 3.3 Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)

## The idea
```rust
fn area(w: u32, h: u32) -> u32 {   // parameter types are mandatory
    w * h                           // no semicolon: this is the return value
}

fn check(x: i32) -> Option<i32> {
    if x < 0 {
        return None;                // `return` is for early exits
    }
    Some(x)
}

fn log(msg: &str) {                 // no `->` means it returns `()`
    println!("{msg}");
}
```
- **Statements** do something and end with `;`. **Expressions** produce a value.
- A block `{ ... }` is an expression whose value is its last expression.
- Adding `;` to the last line turns it into a statement, so the block returns `()`.
- Functions can be defined in any order (no forward declarations).
- Return several values with a tuple: `fn div_rem(a: i32, b: i32) -> (i32, i32)`.

## Coming from C/C++
| C/C++ | Rust |
|---|---|
| `void f()` | `fn f()` (returns `()`, the unit type) |
| forward declarations / headers | not needed |
| out-parameters `int *rem` | return a tuple |
| `x = cond ? a : b;` | `let x = if cond { a } else { b };` |
| function overloading | doesn't exist: use different names, or traits/generics (lesson 15–16) |
| default arguments | don't exist: use `Option` params or a builder |
| `auto f() -> int` | the return type always goes after `->` |

Forgetting `return` in a non-void C function is UB, and you may only get a warning.
In Rust a missing return value is a type error, and the compiler suggests removing the `;`.

## Exercises
- `ex01_parameters`
- `ex02_expressions`
- `ex03_multiple_returns`
- `ex04_early_return`
- `ex05_recursion`

**Fix the compiler error** (in `fix_errors/`):
- `fix01_semicolon`
- `fix02_param_types`
- `fix03_return_type`

Run: `./x 04 ex01` · `./x 04 fix01`
