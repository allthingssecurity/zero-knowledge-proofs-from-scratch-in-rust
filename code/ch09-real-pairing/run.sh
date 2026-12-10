#!/bin/sh
# Reproduces chapter 9 for verifiers: builds mum, reruns byhand.py (and its
# own pairing on the 14 published cases), every run the chapter quotes, the
# "Your turn" answers and the referee's chapter 9 tests against arkworks,
# and writes results/raw/ch09-*.txt.
#   sh code/ch09-real-pairing/run.sh
# Needs Rust, python3 (standard library) and the published test files
# (`sh code/lab/setup.sh vectors`); the referee builds arkworks once
# (several minutes the first time). About two minutes after that.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
mkdir -p "$RAW" "$OUT"
cd "$CODE"
[ -f "$VECTORS_DIR/bn256Pairing.json" ] || sh "$CODE/lab/setup.sh" vectors
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch09_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 ch09-real-pairing/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch09-byhand.txt"
{ header "python3 ch09-real-pairing/byhand.py --vectors lab/vectors"
  nice -n 10 python3 "$HERE/byhand.py" --vectors "$VECTORS_DIR"; } \
  > "$RAW/ch09-byhand-vectors.txt"
{ header "cargo run -q --release -- bn254 floors"; "$MUM" bn254 floors; } \
  > "$RAW/ch09-floors.txt"
{ header "cargo run -q --release -- bn254 pairing"; "$MUM" bn254 pairing; } \
  > "$RAW/ch09-pairing.txt"
{ header "cargo run -q --release -- bn254 vectors lab/vectors"
  "$MUM" bn254 vectors "$VECTORS_DIR"; } > "$RAW/ch09-vectors.txt"
{ header "cargo run -q --release -- bn254 anatomy"; "$MUM" bn254 anatomy; } \
  > "$RAW/ch09-anatomy.txt"
{ header "cargo run -q --release -- bn254 dark"; "$MUM" bn254 dark; } \
  > "$RAW/ch09-dark.txt"
{ header "cargo run -q --release --example ch09_yourturn (as shipped, then the answers)"
  "$YOURS" || true
  "$YOURS" --answers
  echo "# ... --example ch09_yourturn -- --answers 12 1000"
  "$YOURS" --answers 12 1000
} > "$RAW/ch09-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch09-tests.txt"
{ header "referee: cargo test --test ch09_pairing (arkworks $ARKWORKS_VERSION)"
  cd "$CODE/referee"
  CARGO_TARGET_DIR="$REFEREE_TARGET" nice -n 19 cargo test -j 2 \
    --test ch09_pairing -- --test-threads 1 2>&1 | grep -E "^test |test result"
  cd "$CODE"; } > "$RAW/ch09-referee.txt"
# The book's numbers must come back exactly.
grep -q "a \* (one over a) = 1 for 1000 of 1000 random a" "$RAW/ch09-floors.txt"
grep -q "\[r\]G2 = O: true" "$RAW/ch09-floors.txt"
grep -q "\[r\] of it is O: false" "$RAW/ch09-floors.txt"
grep -q "not a square of a two-part number: true; not a cube: true" "$RAW/ch09-floors.txt"
grep -q "6u + 2 = 29793968203157093288 (65 bits, 37 of them 1)" "$RAW/ch09-pairing.txt"
grep -q "equal to py_ecc's published value (research/facts.md): true" "$RAW/ch09-pairing.txt"
grep -q "equal to arkworks's value: true" "$RAW/ch09-pairing.txt"
grep -q "e(G1, G2)^r = 1: true" "$RAW/ch09-pairing.txt"
[ "$(grep -c "equal: true" "$RAW/ch09-pairing.txt")" = 2 ]
grep -q "equal: 14 of 14" "$RAW/ch09-vectors.txt"
grep -q "G2 points in G2: 43" "$RAW/ch09-vectors.txt"
grep -q "on the curve, not in G2  refused" "$RAW/ch09-vectors.txt"
grep -q "byhand.py: 14 of 14 equal" "$RAW/ch09-byhand-vectors.txt"
grep -q "equal to the published py_ecc value: True" "$RAW/ch09-byhand.txt"
[ "$(grep -c "equal: accepted" "$RAW/ch09-dark.txt")" = 2 ]
[ "$(grep -c "different: caught" "$RAW/ch09-dark.txt")" = 2 ]
grep -q "4 right: ten pairings" "$RAW/ch09-yourturn.txt"
grep -q "test result: ok. 3 passed" "$RAW/ch09-referee.txt"
echo "ch09: all runs match the book (results/raw/ch09-*.txt)"
