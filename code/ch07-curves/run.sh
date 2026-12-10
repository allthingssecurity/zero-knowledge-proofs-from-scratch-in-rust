#!/bin/sh
# Reproduces chapter 7 for verifiers: builds mum, reruns byhand.py, every run
# the chapter quotes and the "Your turn" answers, and writes them to
# results/raw/ch07-*.txt.
#   sh code/ch07-curves/run.sh
# Needs Rust, python3 (standard library) and go-ethereum's EIP-196 test
# files in $VECTORS_DIR (`sh code/lab/setup.sh vectors` downloads them once).
# About a minute.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
mkdir -p "$RAW"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch07_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 ch07-curves/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"; } > "$RAW/ch07-byhand.txt"
{ header "cargo run -q --release -- curve tiny"; nice -n 10 "$MUM" curve tiny; } \
  > "$RAW/ch07-tiny.txt"
{ header "cargo run -q --release -- curve hide"; nice -n 10 "$MUM" curve hide; } \
  > "$RAW/ch07-hide.txt"
{ header "cargo run -q --release -- curve bn254"; "$MUM" curve bn254; } \
  > "$RAW/ch07-bn254.txt"
{ header "cargo run -q --release -- curve vectors lab/vectors"
  nice -n 10 "$MUM" curve vectors "$VECTORS_DIR"
  echo "# python3 ch07-curves/byhand.py --vectors lab/vectors"
  nice -n 10 python3 "$HERE/byhand.py" --vectors "$VECTORS_DIR"; } \
  > "$RAW/ch07-vectors.txt"
{ header "cargo run -q --release -- curve anatomy"; nice -n 10 "$MUM" curve anatomy; } \
  > "$RAW/ch07-anatomy.txt"
{ header "cargo run -q --release --example ch07_yourturn (as shipped, then the answers)"
  "$YOURS" || true
  "$YOURS" --answers
} > "$RAW/ch07-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch07-tests.txt"
# The book's numbers must come back exactly.
grep -q "12 points and O, 13 in all:" "$RAW/ch07-tiny.txt"
grep -q "\[2\]G = (6, 3); on the curve" "$RAW/ch07-tiny.txt"
grep -q "\[2\]G + \[3\]G = (3, 3); on the curve" "$RAW/ch07-tiny.txt"
grep -q "add G -> \[11\]G = (6, 4)" "$RAW/ch07-tiny.txt"
grep -q "met after 8 steps, k = 8" "$RAW/ch07-tiny.txt"
grep -q "sum: (4, 2) = \[9\]G" "$RAW/ch07-hide.txt"
grep -q "on the curve: false" "$RAW/ch07-hide.txt"
grep -q "(20324363..., 19773274...) equal" "$RAW/ch07-hide.txt"
grep -q "\[r\]G = O" "$RAW/ch07-bn254.txt"
grep -q "16 cases, additions equal: 16 of 16" "$RAW/ch07-vectors.txt"
grep -q "19 cases, multiplications equal: 19 of 19" "$RAW/ch07-vectors.txt"
[ "$(grep -c "refused:" "$RAW/ch07-vectors.txt")" = 3 ]
grep -q "bn256Add.json: 16 of 16 equal" "$RAW/ch07-vectors.txt"
grep -q "bn256ScalarMul.json: 19 of 19 equal" "$RAW/ch07-vectors.txt"
grep -q "y replaced by p - y    \[r - 5\]G" "$RAW/ch07-anatomy.txt"
grep -q "4a right" "$RAW/ch07-yourturn.txt"
grep -q "4b right" "$RAW/ch07-yourturn.txt"
echo "ch07: all runs match the book (results/raw/ch07-*.txt)"
