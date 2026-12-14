# Learning Rust

A hands-on Rust workspace in the style of Rustlings and Exercism: a short
explanation per lesson, then lots of small exercises you solve yourself. It's
aimed at someone who already knows C and C++, so every lesson has a
"Coming from C/C++" section.

Based on [The Rust Programming Language](https://doc.rust-lang.org/book/) (the Book),
[Rust by Example](https://doc.rust-lang.org/rust-by-example/),
[Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) and
[the Rustonomicon](https://doc.rust-lang.org/nomicon/). All exercises are original.

## Environment
Ubuntu 24.04 with Rust installed via [rustup](https://rustup.rs). Install a C linker
first (`sudo apt install build-essential`), since rustc needs `cc` to link. Open the repo
in VS Code with the **rust-analyzer** extension.

## How it works
```
lessons/NN_topic/
├── README.md              concept + "Coming from C/C++" + Book link
├── src/bin/exNN_*.rs      exercises: compile, but tests fail until solved
└── fix_errors/            (some lessons) code that doesn't compile until you fix it
    └── src/bin/fixNN_*.rs
solutions/                 reference solutions (separate workspace, not built by default)
PROGRESS.md                your checklist
```

For each exercise:
1. Read the lesson `README.md`.
2. Open the exercise file and read the header comment.
3. Replace the `todo!()`s / fix the `// TODO`s.
4. Run the tests until they pass, then run clippy.
5. Tick it off in `PROGRESS.md`.

## Commands
The `./x` helper finds the exercise for you:

```bash
./x 00 ex01            # run the tests for lessons/00_*/src/bin/ex01_*.rs
./x 00 ex01 run        # run the program
./x 02 fix01           # a fix-the-compiler-error exercise
./x 05 ex03 clippy     # lint one exercise
./x 05 ex03 fmt        # check formatting of one exercise
```

The same thing with plain cargo:

```bash
cargo test -p l00_setup_hello --bin ex01_hello
cargo run  -p l00_setup_hello --bin ex01_hello
cargo test --manifest-path lessons/02_variables/fix_errors/Cargo.toml --bin fix01_immutable
cargo build --workspace     # builds every (unsolved) exercise: should always succeed
```

Notes:
- `unused variable` warnings on unsolved exercises are expected. They go away as
  you fill in the `todo!()`s.
- `fix_errors/` packages are separate Cargo workspaces on purpose, so their broken
  code doesn't stop `cargo build --workspace`.
- `scripts/check.sh` is the maintainer self-check (unsolved tests all fail, solutions
  all pass). Once you start solving exercises it will report them as "passing", which is expected.

## Lessons

### Part A: Basics
| # | Lesson | Book |
|---|---|---|
| 00 | [setup_hello](lessons/00_setup_hello) | [ch. 1](https://doc.rust-lang.org/book/ch01-00-getting-started.html) |
| 01 | [printing_formatting](lessons/01_printing_formatting) | [ch. 1.2](https://doc.rust-lang.org/book/ch01-02-hello-world.html), [std::fmt](https://doc.rust-lang.org/std/fmt/) |
| 02 | [variables](lessons/02_variables) | [ch. 3.1](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html) |
| 03 | [data_types](lessons/03_data_types) | [ch. 3.2](https://doc.rust-lang.org/book/ch03-02-data-types.html) |
| 04 | [functions](lessons/04_functions) | [ch. 3.3](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html) |
| 05 | [control_flow](lessons/05_control_flow) | [ch. 3.5](https://doc.rust-lang.org/book/ch03-05-control-flow.html) |
| 06 | [user_input](lessons/06_user_input) | [ch. 2](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html) |

### Part B: Core concepts (coming next)
07 ownership · 08 borrowing · 09 slices_strings · 10 structs · 11 enums_match ·
12 modules · 13 collections · 14 error_handling · 15 generics · 16 traits ·
17 lifetimes · 18 testing · 19 project_minigrep

### Part C: Idiomatic Rust
20 closures · 21 iterators · 22 smart_pointers · 23 concurrency · 24 error_crates ·
25 project_threadpool

### Part D: Under the hood
26 trait_objects · 27 linked_lists · 28 unsafe · 29 ffi_c · 30 workspaces_crates ·
31 capstone_port
