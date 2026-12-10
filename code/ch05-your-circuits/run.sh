#!/bin/sh
# Reproduces chapter 5 for verifiers: builds mum, reruns byhand.py, every run
# the chapter quotes, the "Your turn" answers and the circom referee, and
# writes them to results/raw/ch05-*.txt.
#   sh code/ch05-your-circuits/run.sh
# The circom part needs Node.js 18 or newer, circom and circomlib
# (sh code/lab/setup.sh circom node, which this script runs if either is
# missing).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
mkdir -p "$RAW" "$OUT/ch05"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch05_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 code/ch05-your-circuits/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"; } > "$RAW/ch05-byhand.txt"
for what in toolbox claims lie between; do
  { header "cargo run -q --release -- circuit $what"; "$MUM" circuit "$what"; } \
    > "$RAW/ch05-$what.txt"
done
{ header "cargo run -q --release --example ch05_yourturn (as shipped, then the answers)"
  "$YOURS" || true
  "$YOURS" --answers
} > "$RAW/ch05-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch05-tests.txt"
# The referee: circom compiles the same circuits with circomlib's gadgets,
# makes its own witness, and mum compares (circom.sh exits non-zero if they
# disagree).
command -v circom >/dev/null 2>&1 || sh "$CODE/lab/setup.sh" circom
[ -d "$CIRCOMLIB/circuits" ] || sh "$CODE/lab/setup.sh" node
{ header "sh ch05-your-circuits/circom.sh ($(circom --version), node $(node --version), circomlib $CIRCOMLIB_VERSION)"
  sh "$HERE/circom.sh"; } > "$RAW/ch05-circom.txt"
# The book's numbers must come back exactly.
grep -q "rows: 68  wires: 68" "$RAW/ch05-toolbox.txt"
grep -q "born -1: 35 of 35 rows hold" "$RAW/ch05-toolbox.txt"
grep -q "c = 2, limit = 1950, no bit row for c: 1 of 1 rows hold" \
  "$RAW/ch05-toolbox.txt"
grep -q "rows: 19   wires: 20" "$RAW/ch05-claims.txt"
grep -q "rows: 28   wires: 27" "$RAW/ch05-claims.txt"
grep -q "without the 7-bit checks: 3 of 3 rows hold" "$RAW/ch05-claims.txt"
grep -qF 'without the row "d[7] is 0 or 1": 10 of 10 rows hold' \
  "$RAW/ch05-lie.txt"
grep -q "864 bytes" "$RAW/ch05-between.txt"
[ "$(grep -c "rows on circom's values: all hold" "$RAW/ch05-circom.txt")" = 7 ]
grep -q "circom 36 (33 non-linear + 3 linear)" "$RAW/ch05-circom.txt"
grep -q "circom 32 (23 non-linear + 9 linear)" "$RAW/ch05-circom.txt"
grep -q "3 right: 3 rows" "$RAW/ch05-yourturn.txt"
grep -q "between with --O2: non-linear constraints: 21 linear constraints: 0" \
  "$RAW/ch05-circom.txt"
echo "ch05: all runs match the book (results/raw/ch05-*.txt)"
