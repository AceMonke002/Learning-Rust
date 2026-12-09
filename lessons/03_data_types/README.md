# 03 · Data Types

📖 Book: [ch. 3.2 Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)

## The idea
| Kind | Types |
|---|---|
| signed ints | `i8 i16 i32 i64 i128 isize` |
| unsigned ints | `u8 u16 u32 u64 u128 usize` (`usize` = pointer-sized, used for indexing) |
| floats | `f32 f64` (default `f64`) |
| other | `bool`, `char` (a 4-byte Unicode scalar value, **not** a byte) |
| compound | tuples `(i32, char)`, arrays `[u8; 4]` (fixed length, part of the type) |

```rust
let t = (1, 'a', true);   let (a, b, c) = t;   let first = t.0;
let arr = [0u8; 16];      let x = arr[3];     let len = arr.len();
let big = 1_000_000;      let hex = 0xff;     let byte = b'A';  // u8
let y = 300_i32 as u8;    // 44: `as` truncates, explicitly
```

**Overflow:** in debug builds `u8::MAX + 1` panics, and in release builds it wraps.
If overflow can happen, pick the behaviour explicitly: `checked_add` (Option),
`wrapping_add`, `saturating_add`, `overflowing_add`.

**Indexing** is bounds-checked: an out-of-range index panics instead of reading memory.

## Coming from C/C++
- No implicit conversions at all: `i32 + i64` is a compile error. Use `i64::from(x)`
  (lossless) or `x as i64` (C-style cast, may truncate).
- `int` has no fixed size in C, but `i32` is always 32 bits. `usize` ≈ `size_t`.
- Signed overflow is UB in C. In Rust it's defined (panic in debug, wrap in release).
- Float→int `as` saturates and NaN becomes 0. That's UB in C.
- `char` ≠ `char`: Rust's `char` is 4 bytes; the C `char` equivalent is `u8`.
- Arrays don't decay to pointers. `[i32; 3]` is passed by value (copied), and its
  length is part of the type, like `std::array<int, 3>`.

## Exercises
- `ex01_integers`
- `ex02_overflow`
- `ex03_tuples_arrays`
- `ex04_casting`

**Fix the compiler error** (in `fix_errors/`):
- `fix01_mixed_ints`
- `fix02_array_index`
- `fix03_int_float`

Run: `./x 03 ex01` · `./x 03 fix01`
