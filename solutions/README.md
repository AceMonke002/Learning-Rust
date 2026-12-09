# Reference solutions

These mirror `lessons/` exactly, with every `todo!()` filled in and every
fix-the-compiler-error exercise fixed. They are a separate Cargo workspace and
are **excluded** from the main one, so they never build by accident.

Try the exercise yourself first. If you're stuck, ask Claude for a hint in this
folder (it's set up to give hints before answers). Only then come here.

```bash
cargo test --manifest-path solutions/Cargo.toml                                  # all main solutions
cargo test --manifest-path solutions/02_variables/fix_errors/Cargo.toml          # one fix_errors set
```

There is usually more than one good answer. Yours doesn't have to match.
