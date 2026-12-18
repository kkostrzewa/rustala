#!/bin/sh
# Transpiles Catala's example programs (and the `good` programs of Catala's
# own tests) to Rustala, compiles them, runs their `#[test]` scopes, and
# writes a report per corpus under target/catala-survey/.
#
#   crates/rustala-transpile/survey.sh                # against this checkout's rustala
#   RUSTALA=/path/to/crates/rustala SUPPORTED=assertion,list-type \
#     crates/rustala-transpile/survey.sh              # against another checkout
#   MODULES=1 RUSTALA=... crates/rustala-transpile/survey.sh   # emit Rustala modules
#   MODULES=1 EXTERNALS=1 crates/rustala-transpile/survey.sh   # and hand-written externals
#
# SUPPORTED lists the features (ids from src/features.rs, or stdlib names
# such as Decimal.sum) that the rustala under test has, so they are not
# counted as blockers.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
OUT=$ROOT/target/catala-survey
SRC=$OUT/src
CATALA=a7142e887b2e3d72ea75768249263248944abc54
EXAMPLES=39006e6364b0cfa7f8754e57415e809deec621eb
RUSTALA=${RUSTALA:-$ROOT/crates/rustala}
SUPPORTED=${SUPPORTED:-}
# MODULES=1 keeps Catala modules as Rustala modules (needs PRs 23 and 26).
# EXTERNALS=1 (with MODULES=1) also implements Catala's external modules with
# the hand-written Rust in externals/examples and externals/tests.
EXT_EXAMPLES= EXT_TESTS=
if [ -n "${EXTERNALS:-}" ]; then
  [ -n "${MODULES:-}" ] || { echo "EXTERNALS=1 needs MODULES=1" >&2; exit 2; }
  EXT_EXAMPLES="--externals $ROOT/crates/rustala-transpile/externals/examples"
  EXT_TESTS="--externals $ROOT/crates/rustala-transpile/externals/tests"
fi
MODULES=${MODULES:+--modules}

fetch() { # repo commit dir
  if [ ! -d "$3/.git" ]; then
    git init -q "$3"
    git -C "$3" remote add origin "https://github.com/CatalaLang/$1.git"
  fi
  git -C "$3" fetch -q --depth 1 origin "$2"
  git -C "$3" checkout -q FETCH_HEAD
}
mkdir -p "$SRC"
fetch catala-examples $EXAMPLES "$SRC/catala-examples"
fetch catala $CATALA "$SRC/catala"

# Catala's tests: only the programs Catala accepts.
rm -rf "$SRC/catala-tests"
(cd "$SRC/catala/tests" && find . -path '*/good/*' -name '*.catala_*' -type f) | while read -r f; do
  mkdir -p "$SRC/catala-tests/$(dirname "$f")"
  cp "$SRC/catala/tests/$f" "$SRC/catala-tests/$f"
done

cargo build -q --manifest-path "$ROOT/Cargo.toml" -p rustala-transpile
BIN=$ROOT/target/debug/catala2rustala
"$BIN" survey $MODULES $EXT_EXAMPLES --out "$OUT/examples" --rustala "$RUSTALA" --supported "$SUPPORTED" \
  --title "catala-examples ($EXAMPLES)" "$SRC/catala-examples"
"$BIN" survey $MODULES $EXT_TESTS --out "$OUT/tests" --rustala "$RUSTALA" --supported "$SUPPORTED" \
  --title "Catala's tests/*/good ($CATALA)" "$SRC/catala-tests"
