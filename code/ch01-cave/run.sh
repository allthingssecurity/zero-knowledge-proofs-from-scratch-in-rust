#!/bin/sh
# Reproduces chapter 1 for verifiers: builds mum, reruns byhand.py and every
# run the chapter quotes, and writes them to results/raw/ch01-*.txt. The
# chapter's reader needs none of this: only Rust and a terminal.
#   sh code/ch01-cave/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
CODE=$(cd "$HERE/.." && pwd)
RAW=$(cd "$CODE/.." && pwd)/results/raw
mkdir -p "$RAW"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2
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
{ header "python3 code/ch01-cave/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"; } > "$RAW/ch01-byhand.txt"
{ header "cargo run -q --release -- cave"; "$MUM" cave; } > "$RAW/ch01-cave.txt"
{ header "cargo run -q --release -- cave --trials 104857600"
  "$MUM" cave --trials 104857600
  echo "# the same with other seeds (survivors only)"
  for s in 1 2 3 4 5; do
    printf 'seed %s: ' "$s"
    "$MUM" cave --trials 104857600 --seed "$s" | grep survived
  done; } > "$RAW/ch01-cave-trials.txt"
{ header "cargo run -q --release -- cards"; "$MUM" cards; } > "$RAW/ch01-cards.txt"
{ header "cargo run -q --release -- cards --trials 900000"
  "$MUM" cards --trials 900000; } > "$RAW/ch01-cards-trials.txt"
{ header "cargo run -q --release --example ch01_check_vs_solve"
  nice -n 19 cargo run -q --release -j 2 --example ch01_check_vs_solve; } \
  > "$RAW/ch01-check-vs-solve.txt"
{ header "cargo run -q --release --example ch01_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch01_yourturn
  nice -n 19 cargo run -q --release -j 2 --example ch01_yourturn -- --answers; } \
  > "$RAW/ch01-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch01-tests.txt"
# The runs are seeded: the book's counts must come back exactly.
grep -q "survived all 20:          119" "$RAW/ch01-cave-trials.txt"
grep -q "split cards  passed   100,228 times" "$RAW/ch01-cards-trials.txt"
grep -q "Victor accepts: all 27 packets" "$RAW/ch01-cards.txt"
grep -q "89,132 digits written" "$RAW/ch01-check-vs-solve.txt"
grep -q "4 of 36 pass" "$RAW/ch01-yourturn.txt"
echo "ch01: all runs match the book (results/raw/ch01-*.txt)"
