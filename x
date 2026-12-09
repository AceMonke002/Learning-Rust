#!/usr/bin/env bash
# Shortcut for running exercises.
#
#   ./x <lesson> <exercise> [test|run|check|clippy|fmt]   (default: test)
#
# Examples:
#   ./x 00 ex01          test lessons/00_*/src/bin/ex01_*.rs
#   ./x 00 ex01 run      run it
#   ./x 02 fix01         test a fix-the-compiler-error exercise
#   ./x 05 ex03 clippy   lint just that exercise
#   ./x 05 ex03 fmt      check formatting of just that exercise
set -euo pipefail
cd "$(dirname "$0")"

if [[ $# -lt 2 ]]; then
    sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
    exit 1
fi

lesson="$1" ex="$2" action="${3:-test}"
matches=(lessons/"$lesson"_*/src/bin/"$ex"_*.rs lessons/"$lesson"_*/fix_errors/src/bin/"$ex"_*.rs)
files=()
for f in "${matches[@]}"; do [[ -e "$f" ]] && files+=("$f"); done
if [[ ${#files[@]} -ne 1 ]]; then
    echo "error: expected exactly one exercise for lesson '$lesson' / '$ex', found ${#files[@]}" >&2
    exit 1
fi

file="${files[0]}"
bin="$(basename "$file" .rs)"
pkg_dir="$(dirname "$(dirname "$(dirname "$file")")")"
manifest="$pkg_dir/Cargo.toml"
echo ">> $file" >&2

case "$action" in
    test)   cargo test   --manifest-path "$manifest" --bin "$bin" ;;
    run)    cargo run -q --manifest-path "$manifest" --bin "$bin" ;;
    check)  cargo check  --manifest-path "$manifest" --bin "$bin" ;;
    # (--all-targets would lint every exercise in the package, so lint this bin
    #  twice instead: once normally and once with its #[cfg(test)] code)
    clippy) cargo clippy --manifest-path "$manifest" --bin "$bin" \
         && cargo clippy --manifest-path "$manifest" --bin "$bin" --profile test ;;
    fmt)    rustfmt --edition 2024 --check "$file" ;;
    *) echo "unknown action '$action' (use test|run|check|clippy|fmt)" >&2; exit 1 ;;
esac
