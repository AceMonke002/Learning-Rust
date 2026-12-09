# 00 · Setup & Hello, Cargo

📖 Book: [ch. 1 Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html) ([Hello, World!](https://doc.rust-lang.org/book/ch01-02-hello-world.html) · [Hello, Cargo!](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html))

## The idea
`rustc` is the compiler, but you'll almost always drive it through **Cargo**, which is
build system, package manager, test runner and project generator in one.

```bash
cargo new hello      # creates hello/Cargo.toml and hello/src/main.rs
cd hello
cargo check          # type-check only (fast, no binary)
cargo build          # debug build -> target/debug/hello
cargo run            # build if needed, then run
cargo build --release   # optimized -> target/release/hello
```

```rust
fn main() {                 // entry point: no args, no return value needed
    println!("Hello!");     // println! is a macro (note the `!`)
}
```

Every `.rs` file in `src/bin/` becomes its own binary, which is how each exercise in
this workspace is a separate program: `cargo run --bin ex01_hello`.

## Try it first (scratch project, outside this repo)
```bash
cd ~ && cargo new hello_scratch && cd hello_scratch
cargo run
ls target/debug
cat Cargo.toml
cd ~ && rm -rf hello_scratch
```

## Coming from C/C++
| C/C++ | Rust |
|---|---|
| `gcc main.c -o main`, Make/CMake | `cargo build` (no build file to write for most projects) |
| vcpkg / conan / system packages | `[dependencies]` in Cargo.toml, fetched from crates.io |
| `-O2` | `--release` |
| `int main(int argc, char **argv)` | `fn main()`; args come from `std::env::args()` |
| `printf("%d\n", x)` | `println!("{x}")`: format string checked **at compile time** |

`println!` is a macro, not a variadic function, which is why a mismatched format
argument is a compile error instead of a crash.

## Exercises
- `ex01_hello`: return a greeting
- `ex02_cargo_commands`: which cargo command does what
- `ex03_project_layout`: where things live in a project
- `ex04_first_function`: write and call a function

Run: `./x 00 ex01` (tests) · `./x 00 ex01 run` (run)
