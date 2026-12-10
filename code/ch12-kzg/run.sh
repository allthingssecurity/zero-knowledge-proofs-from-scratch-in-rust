#!/bin/sh
# Reproduces chapter 12 for verifiers: builds mum, reruns byhand.py, every
# run the chapter quotes (KZG by hand on the 67-hour curve; KZG on BN254
# with the Hermez 2^12 setup, checked again by byhand.py's own Python, and
# the 2^12 file itself checked with chapter 11's ptau check;
# the times by degree; Peggy's Sudoku curve sealed and opened), the "Your
# turn" answers, mum's tests and the referee's chapter 12 tests against
# arkworks's own KZG, and writes results/raw/ch12-*.txt.
#   sh code/ch12-kzg/run.sh
# Needs Rust, python3 and the ptau files (sh code/lab/setup.sh). About four
# minutes on the Mac, most of it the timing runs (degree 4,095, three times).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
O="$OUT/ch12"
mkdir -p "$RAW" "$O"
cd "$CODE"
[ -f "$PTAU_DIR/powersOfTau28_hez_final_12.ptau" ] || sh "$CODE/lab/setup.sh"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
home() { sed -e "s|$CODE/||g" -e "s|$HOME|~|g"; }
H="lab/ptau/powersOfTau28_hez_final"
{ header "python3 ch12-kzg/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch12-byhand.txt"
{ header "cargo run -q --release -- kzg hand"; "$MUM" kzg hand; } \
  > "$RAW/ch12-hand.txt"
{ header "cargo run -q --release -- kzg run ${H}_12.ptau --out lab/out/ch12"
  nice -n 10 "$MUM" kzg run "${H}_12.ptau" --out "$O"; } |
  home > "$RAW/ch12-run.txt"
{ header "python3 ch12-kzg/byhand.py --referee lab/out/ch12/kzg-open.txt ${H}_12.ptau"
  nice -n 10 python3 "$HERE/byhand.py" --referee "$O/kzg-open.txt" \
    "${H}_12.ptau"; } | home > "$RAW/ch12-referee-python.txt"
{ header "cargo run -q --release -- kzg times ${H}_12.ptau --runs 3"
  nice -n 10 "$MUM" kzg times "${H}_12.ptau" --runs 3; } |
  home > "$RAW/ch12-times.txt"
{ header "cargo run -q --release -- ptau check ${H}_12.ptau"
  nice -n 10 "$MUM" ptau check "${H}_12.ptau"; } |
  home > "$RAW/ch12-hermez12-check.txt"
{ header "cargo run -q --release -- kzg sudoku ${H}_12.ptau"
  nice -n 10 "$MUM" kzg sudoku "${H}_12.ptau"; } |
  home > "$RAW/ch12-sudoku.txt"
Y="cargo run -q --release --example ch12_yourturn"
{ header "$Y (as shipped, then the answers)"
  "$CODE/target/release/examples/ch12_yourturn" || true
  "$CODE/target/release/examples/ch12_yourturn" --answers
} > "$RAW/ch12-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 |
    grep -E "^test result|running"; } > "$RAW/ch12-tests.txt"
{ header "referee: cargo test --test ch12_kzg (arkworks $ARKWORKS_VERSION)"
  cd "$CODE/referee"
  CARGO_TARGET_DIR="$REFEREE_TARGET" nice -n 19 cargo test -j 2 \
    --test ch12_kzg -- --test-threads 1 2>&1 | grep -E "^test |test result"
  cd "$CODE"; } > "$RAW/ch12-referee.txt"
# The book's numbers must come back exactly.
T="$RAW/ch12-hand.txt"
grep -q "the commitment: \[11\]P" "$T"
grep -q "the receipt: 10 \* \[s\]P + 5 \* \[1\]P = (21, 6) = \[4\]P" "$T"
grep -q "right: e((21, 6), (9, 66)) = 65 + 8i" "$T"
grep -q "different: caught" "$T"
grep -q "1 passes, \[10\]P" "$T"
grep -q "equal: both accepted" "$T"
grep -q "1 lets the two lies through" "$T"
R="$RAW/ch12-run.txt"
grep -q "^  yes" "$R"
grep -q "the value y + 1, same receipt: no" "$R"
grep -q "Victor mixes and checks: yes" "$R"
grep -q "the second value plus 1: no" "$R"
P="$RAW/ch12-referee-python.txt"
grep -q "Python pairing: True" "$P"
grep -q "with y + 1: False" "$P"
[ "$(grep -c "mum's.*: True" "$P")" = 3 ]
grep -q "64 bytes each, at every degree" "$RAW/ch12-times.txt"
[ "$(grep -c ": yes$" "$RAW/ch12-hermez12-check.txt")" -ge 8 ]
grep -q "8191 G1 powers line up: yes" "$RAW/ch12-hermez12-check.txt"
S="$RAW/ch12-sudoku.txt"
grep -q "Victor checks: yes" "$S"
grep -q "A wrong claim, A(z) + 1: no" "$S"
grep -q "160 bytes, against 54,432" "$S"
grep -q "2 right" "$RAW/ch12-yourturn.txt"
grep -q "test result: ok. 2 passed" "$RAW/ch12-referee.txt"
echo "ch12: all runs match the book (results/raw/ch12-*.txt)"
