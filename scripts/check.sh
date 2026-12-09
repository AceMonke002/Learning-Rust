#!/usr/bin/env bash
# Maintainer self-check for the workspace. Verifies that:
#   1. the main workspace (all unsolved exercises + their tests) compiles
#   2. every unsolved exercise has tests, and ALL of them fail (none passes by accident)
#   3. every fix_errors exercise fails to compile (as intended)
#   4. every solution passes its tests, clippy (-D warnings) and rustfmt
#   5. lessons/ and solutions/ contain the same set of exercise files
#
# Note: once you start solving exercises, step 2 will (correctly) report them.
# Run it with:  scripts/check.sh
set -uo pipefail
cd "$(dirname "$0")/.."
export CARGO_TERM_COLOR=never
fail=0
bad() { echo "  FAIL: $*"; fail=1; }

echo "== 1. main workspace builds (with tests)"
cargo test --workspace --no-run -q 2>/dev/null || bad "cargo test --workspace --no-run"
cargo build --workspace -q 2>/dev/null || bad "cargo build --workspace"

echo "== 2. unsolved exercises: every test must fail"
for f in lessons/*/src/bin/*.rs; do
    bin=$(basename "$f" .rs)
    manifest="$(dirname "$(dirname "$(dirname "$f")")")/Cargo.toml"
    out=$(cargo test -q --manifest-path "$manifest" --bin "$bin" 2>&1)
    if ! grep -qE 'test result: FAILED\. 0 passed; [1-9][0-9]* failed' <<<"$out"; then
        bad "$f: $(grep -m1 'test result' <<<"$out" || echo 'no test result')"
    fi
done

echo "== 3. fix_errors exercises must NOT compile"
for f in lessons/*/fix_errors/src/bin/*.rs; do
    bin=$(basename "$f" .rs)
    manifest="$(dirname "$(dirname "$(dirname "$f")")")/Cargo.toml"
    if cargo test -q --no-run --manifest-path "$manifest" --bin "$bin" >/dev/null 2>&1; then
        bad "$f compiles but should be broken"
    fi
done

echo "== 4. solutions pass tests, clippy and rustfmt"
manifests=(solutions/Cargo.toml solutions/*/fix_errors/Cargo.toml)
for m in "${manifests[@]}"; do
    [[ -e "$m" ]] || continue
    ws=(); [[ "$m" == solutions/Cargo.toml ]] && ws=(--workspace)
    cargo test -q --manifest-path "$m" "${ws[@]}" >/dev/null 2>&1 || bad "tests: $m"
    cargo clippy -q --manifest-path "$m" "${ws[@]}" --all-targets -- -D warnings >/dev/null 2>&1 || bad "clippy: $m"
done
find solutions -name '*.rs' -not -path '*/target/*' -print0 \
    | xargs -0 rustfmt --edition 2024 --check >/dev/null 2>&1 || bad "rustfmt --check on solutions/"

echo "== 5. lessons/ and solutions/ mirror each other"
diff <(cd lessons && find . -name '*.rs' -not -path '*/target/*' | sort) \
     <(cd solutions && find . -name '*.rs' -not -path '*/target/*' | sort) || bad "file sets differ"

if [[ $fail -eq 0 ]]; then echo "ALL CHECKS PASSED"; else echo "SOME CHECKS FAILED"; exit 1; fi
