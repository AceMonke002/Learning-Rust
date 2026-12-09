# 01 · Printing & Formatting

📖 Book: [ch. 1.2 Hello, World!](https://doc.rust-lang.org/book/ch01-02-hello-world.html) · [ch. 3.4 Comments](https://doc.rust-lang.org/book/ch03-04-comments.html) · Reference: [`std::fmt`](https://doc.rust-lang.org/std/fmt/) · RBE: [Formatted print](https://doc.rust-lang.org/rust-by-example/hello/print.html)

## The idea
| Macro | Output |
|---|---|
| `print!` / `println!` | stdout (no newline / newline) |
| `eprint!` / `eprintln!` | stderr |
| `format!` | returns a `String` |

`{}` uses the **Display** trait (for users). `{:?}` uses **Debug** (for developers:
quotes strings, prints collections). `{:#?}` is pretty-printed Debug.

```rust
let name = "Ferris"; let pi = 3.14159; let v = vec![1, 2];
println!("{name} {:?}", v);   // inline variable names + positional args
println!("{0}-{0}", name);    // reuse an argument by index
println!("[{:>8.2}]", pi);    // right-align, width 8, 2 decimals -> [    3.14]
println!("{{literal}}");      // escaped braces
```

| Spec | Meaning | Spec | Meaning |
|---|---|---|---|
| `{:5}` | width 5 | `{:<5}` `{:^5}` `{:>5}` | left / center / right |
| `{:05}` | zero-pad | `{:.3}` | 3 decimals |
| `{:w$}` | width from variable `w` | `{:x}` `{:#x}` `{:#b}` | hex, `0x` hex, `0b` binary |

Comments: `//` line, `/* */` block, `///` doc comment for the next item (shows up in docs/IDE).

## Coming from C/C++
- `printf("%-12s%8.2f", s, x)` becomes `format!("{s:<12}{x:>8.2}")`. Format strings are
  checked at compile time, so a wrong argument count or a type with no formatting
  is a compile error, not UB.
- No `%d` vs `%ld` vs `%zu`: the type is known, so `{}` works for all of them.
- Display/Debug are like overloading `operator<<` for `std::ostream`, except
  you usually just `#[derive(Debug)]`.
- `std::format` (C++20) was partly inspired by the same syntax family, so it'll feel familiar.

## Exercises
- `ex01_display_vs_debug`
- `ex02_width_precision`
- `ex03_inline_args`
- `ex04_pretty_debug`
- `ex05_stdout_stderr`

Run: `./x 01 ex01`
