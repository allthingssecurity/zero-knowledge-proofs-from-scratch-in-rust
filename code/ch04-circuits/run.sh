#!/bin/sh
# Reproduces chapter 4 for verifiers: builds mum, reruns byhand.py, every run
# the chapter quotes, the "Your turn" answers and the circom referee, and
# writes them to results/raw/ch04-*.txt.
#   sh code/ch04-circuits/run.sh
# The circom part needs Node.js 18 or newer and the pinned circom
# (sh code/lab/setup.sh circom, which this script runs if circom is missing).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
mkdir -p "$RAW" "$OUT/ch04"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch04_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 code/ch04-circuits/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"; } > "$RAW/ch04-byhand.txt"
for what in cubic sudoku wrong anatomy; do
  { header "cargo run -q --release -- circuit $what"; "$MUM" circuit "$what"; } \
    > "$RAW/ch04-$what.txt"
done
{ header "cargo run -q --release --example ch04_yourturn (the answers)"
  "$YOURS"
  "$YOURS" rows "$HERE/answers/rows.txt"
  "$YOURS" broken a "$(grep -v '^#' "$HERE/answers/broken.txt" | sed -n 1p)"
  "$YOURS" broken b "$(grep -v '^#' "$HERE/answers/broken.txt" | sed -n 2p)"
  "$YOURS" --answers
} > "$RAW/ch04-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch04-tests.txt"
# The referee: circom compiles the same circuits, makes its own witness,
# and mum compares (circom.sh exits non-zero if they disagree).
command -v circom >/dev/null 2>&1 || sh "$CODE/lab/setup.sh" circom
{ header "sh ch04-circuits/circom.sh ($(circom --version), node $(node --version))"
  sh "$HERE/circom.sh"; } > "$RAW/ch04-circom.txt"
# The book's numbers must come back exactly.
grep -q "rows: 136   wires: 137" "$RAW/ch04-sudoku.txt"
grep -q "rows: 1,701   wires: 1,702" "$RAW/ch04-sudoku.txt"
[ "$(grep -c "rows hold$" "$RAW/ch04-sudoku.txt")" = 2 ]
grep -q "1,699 of 1,701 rows hold; 2 fail" "$RAW/ch04-wrong.txt"
grep -q "1,696 of 1,701 rows hold; 5 fail" "$RAW/ch04-wrong.txt"
grep -qF "40320 * -9 = -362880, not 0" "$RAW/ch04-wrong.txt"
grep -q "54,464 bytes" "$RAW/ch04-anatomy.txt"
[ "$(grep -c "equal to mum's: \(.*\) of \1 (and in the same order)" \
  "$RAW/ch04-circom.txt")" = 3 ]
[ "$(grep -c "rows on .* witness: *all" "$RAW/ch04-circom.txt")" = 6 ]
grep -q "non-linear constraints: 1701" "$RAW/ch04-circom.txt"
grep -q "right: the diagonal grid passes" "$RAW/ch04-yourturn.txt"
grep -q "§4.6 9 × 9: groups of 1 to 9 with sum 45 and product 362,880: 2" \
  "$RAW/ch04-byhand.txt"
echo "ch04: all runs match the book (results/raw/ch04-*.txt)"
