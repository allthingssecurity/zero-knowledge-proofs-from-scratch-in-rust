#!/bin/sh
# Reproduces chapter 6 for verifiers: builds mum, reruns byhand.py, every run
# the chapter quotes, the "Your turn" answers and the referee, and writes
# them to results/raw/ch06-*.txt.
#   sh code/ch06-polynomials/run.sh
# Needs only Rust and python3 (standard library). About two minutes.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
mkdir -p "$RAW" "$OUT/ch06"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch06_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 code/ch06-polynomials/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"; } > "$RAW/ch06-byhand.txt"
{ header "cargo run -q --release -- poly"; nice -n 10 "$MUM" poly; } \
  > "$RAW/ch06-poly.txt"
{ header "cargo run -q --release -- qap cubic"; nice -n 10 "$MUM" qap cubic; } \
  > "$RAW/ch06-cubic.txt"
{ header "cargo run -q --release -- qap sudoku --save lab/out/ch06/sudoku9-qap.txt"
  nice -n 10 "$MUM" qap sudoku --save lab/out/ch06/sudoku9-qap.txt; } \
  > "$RAW/ch06-sudoku.txt"
{ header "python3 ch06-polynomials/byhand.py --referee lab/out/ch06/sudoku9-qap.txt ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py" --referee lab/out/ch06/sudoku9-qap.txt; } \
  > "$RAW/ch06-referee.txt"
{ header "cargo run -q --release -- qap wall"; nice -n 10 "$MUM" qap wall; } \
  > "$RAW/ch06-wall.txt"
{ header "cargo run -q --release --example ch06_yourturn (as shipped, then the answers)"
  "$YOURS" || true
  "$YOURS" --answers
} > "$RAW/ch06-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch06-tests.txt"
# The book's numbers must come back exactly.
grep -q "2 \* helper 1 + 5 \* helper 2 + 10 \* helper 3 = x^2 + 1" "$RAW/ch06-poly.txt"
grep -q "they agree at 2 of 17 hours: 1 2" "$RAW/ch06-poly.txt"
grep -q "and at 0 of 100,000 random hours" "$RAW/ch06-poly.txt"
grep -q "degree 3,400, the 254-bit clock:  1 in 6.4e72" "$RAW/ch06-poly.txt"
grep -q "caught 14,970 times" "$RAW/ch06-cubic.txt"
grep -q "H = 7x + 11, remainder 0" "$RAW/ch06-cubic.txt"
grep -q "caught at 1,000 of 1,000" "$RAW/ch06-sudoku.txt"
grep -q "remainder 0" "$RAW/ch06-sudoku.txt"
grep -q "2,433 \* 1,701 \* 32 = 132,433,056 bytes" "$RAW/ch06-sudoku.txt"
grep -q "H of degree 1,699, remainder 0" "$RAW/ch06-sudoku.txt"
[ "$(grep -c "300 of 300" "$RAW/ch06-referee.txt")" = 4 ]
[ "$(grep -c ": True" "$RAW/ch06-referee.txt")" = 4 ]
grep -q "81 of 81 digits equal Peggy's grid" "$RAW/ch06-wall.txt"
grep -q "at 1,000 other random hours: caught 1,000 times" "$RAW/ch06-wall.txt"
grep -q "4 right" "$RAW/ch06-yourturn.txt"
echo "ch06: all runs match the book (results/raw/ch06-*.txt)"
