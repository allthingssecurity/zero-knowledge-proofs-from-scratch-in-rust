#!/bin/sh
# Reproduces chapter 2 for verifiers: builds mum, reruns byhand.py, every run
# the chapter quotes and the "Your turn" answers, and writes them to
# results/raw/ch02-*.txt. The reader needs only Rust (and, optionally,
# python3 for byhand.py).
#   sh code/ch02-envelopes/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
CODE=$(cd "$HERE/.." && pwd)
RAW=$(cd "$CODE/.." && pwd)/results/raw
mkdir -p "$RAW"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch02_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 code/ch02-envelopes/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"; } > "$RAW/ch02-byhand.txt"
{ header "cargo run -q --release -- envelope"; "$MUM" envelope; } \
  > "$RAW/ch02-envelope.txt"
{ header "cargo run -q --release -- colour"; "$MUM" colour; } \
  > "$RAW/ch02-colour.txt"
{ header "cargo run -q --release -- colour --trials 100000"
  "$MUM" colour --trials 100000; } > "$RAW/ch02-colour-trials.txt"
{ header "cargo run -q --release -- colour --fake 60000"
  "$MUM" colour --fake 60000; } > "$RAW/ch02-fake.txt"
# The Sudoku run, timed: release build, the 9 × 9 proof repeated 5 times.
{ header "cargo run -q --release -- sudoku --repeat 5"
  "$MUM" sudoku --repeat 5; } > "$RAW/ch02-sudoku.txt"
{ header "cargo run --example ch02_yourturn (the answers in answers/)"
  A="$HERE/answers"
  "$YOURS"
  "$YOURS" open "$(grep -v '^#' "$A/open.txt")"
  "$YOURS" rounds $(grep -v '^#' "$A/rounds.txt")
  "$YOURS" map "$A/new-england.txt" "$A/new-england-colouring.txt"
  "$YOURS" map "$HERE/nevada.txt" "$HERE/nevada-cheat.txt" || true
} > "$RAW/ch02-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch02-tests.txt"
# The runs are seeded: the book's numbers must come back exactly.
grep -q "passed 132 of 132 rounds" "$RAW/ch02-colour.txt"
grep -q "round 11: Victor picks CA-OR" "$RAW/ch02-colour.txt"
grep -q "average round caught: 10.04" "$RAW/ch02-colour-trials.txt"
grep -q "fake 60,000 of 60,000" "$RAW/ch02-fake.txt"
grep -q "passed 22,472 of 22,472 rounds" "$RAW/ch02-sudoku.txt"
grep -q "transcript 59,840,066 bytes" "$RAW/ch02-sudoku.txt"
grep -q "caught in round 501" "$RAW/ch02-sudoku.txt"
grep -q "2,992,386,628,788 bytes" "$RAW/ch02-byhand.txt"
echo "ch02: all runs match the book (results/raw/ch02-*.txt)"
