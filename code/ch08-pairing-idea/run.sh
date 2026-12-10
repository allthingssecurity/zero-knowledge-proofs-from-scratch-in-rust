#!/bin/sh
# Reproduces chapter 8 for verifiers: builds mum, reruns byhand.py, every run
# the chapter quotes and the "Your turn" answers, compares mum's toy pairing
# with byhand.py's on every pair of all four toy curves, and writes
# results/raw/ch08-*.txt.
#   sh code/ch08-pairing-idea/run.sh
# Needs Rust and python3 (standard library). Under a minute.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
mkdir -p "$RAW" "$OUT"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch08_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 ch08-pairing-idea/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch08-byhand.txt"
{ header "cargo run -q --release -- pairing tiny"; "$MUM" pairing tiny; } \
  > "$RAW/ch08-tiny.txt"
{ header "cargo run -q --release -- pairing tiny --p 59 --a 2 --b 3"
  "$MUM" pairing tiny --p 59 --a 2 --b 3
  echo "# cargo run -q --release -- pairing tiny --a 2 --b 5"
  "$MUM" pairing tiny --a 2 --b 5 | sed -n '/^Play/,$p'
  echo "# cargo run -q --release -- pairing tiny --p 23"
  "$MUM" pairing tiny --p 23; } > "$RAW/ch08-play.txt"
{ header "cargo run -q --release -- pairing check"; "$MUM" pairing check; } \
  > "$RAW/ch08-check.txt"
{ header "cargo run -q --release -- pairing all"; nice -n 10 "$MUM" pairing all
  echo "# every e([a]P, [b]P): mum pairing table P against byhand.py --table P"
  for p in 11 23 59 67; do
    "$MUM" pairing table $p > "$OUT/ch08-mum-$p.txt"
    nice -n 10 python3 "$HERE/byhand.py" --table $p > "$OUT/ch08-py-$p.txt"
    n=$(wc -l < "$OUT/ch08-mum-$p.txt" | tr -d ' ')
    if cmp -s "$OUT/ch08-mum-$p.txt" "$OUT/ch08-py-$p.txt"; then
      echo "p = $p: $n of $n pairs equal"
    else
      echo "p = $p: DIFFERENT"
    fi
  done; } > "$RAW/ch08-all.txt"
{ header "cargo run -q --release -- pairing anatomy"; "$MUM" pairing anatomy; } \
  > "$RAW/ch08-anatomy.txt"
{ header "cargo run -q --release -- pairing wall"; "$MUM" pairing wall; } \
  > "$RAW/ch08-wall.txt"
{ header "cargo run -q --release --example ch08_yourturn (as shipped, then the answers)"
  "$YOURS" || true
  "$YOURS" --answers
  echo "# ... --example ch08_yourturn -- --answers 2 3 7"
  "$YOURS" --answers 2 3 7
} > "$RAW/ch08-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch08-tests.txt"
# The book's numbers must come back exactly.
grep -q "11 points and O, 12 in all:" "$RAW/ch08-tiny.txt"
grep -q "\[2\]P = (5, 8), P's mirror image" "$RAW/ch08-tiny.txt"
grep -q "= -12 + 3i -> 10 + 3i" "$RAW/ch08-tiny.txt"
grep -q "^  e(P, P) = 5 + 3i" "$RAW/ch08-tiny.txt"
grep -q "4 of 4 pairs equal" "$RAW/ch08-tiny.txt"
grep -q "16 of 16 pairs equal" "$RAW/ch08-play.txt"
grep -q "a \* b = 6 -> 1; e(P, P)^1 = 42 + 19i   equal" "$RAW/ch08-play.txt"
grep -q "a \* b = 10 -> 1; e(P, P)^1 = 5 + 3i   equal" "$RAW/ch08-play.txt"
grep -q "e(P, P) = 11 + 15i" "$RAW/ch08-play.txt"
grep -q "e(\[c\]P, P)    = 41 + 53i   equal: accepted" "$RAW/ch08-check.txt"
grep -q "30 + 46i   different: caught" "$RAW/ch08-check.txt"
grep -q "= 30 + 21i, e(\[C + 7H\]P, P) = 30 + 21i   equal: accepted" "$RAW/ch08-check.txt"
grep -q "= 30 + 46i, e(\[C + 7H\]P, P) = 7 + 32i   different: caught" "$RAW/ch08-check.txt"
[ "$(grep -c " equal  " "$RAW/ch08-all.txt")" = 3 ]
grep -q "289 of 289" "$RAW/ch08-all.txt"
[ "$(grep -c "pairs equal$" "$RAW/ch08-all.txt")" = 4 ]
! grep -q DIFFERENT "$RAW/ch08-all.txt"
grep -q "the two parts swapped    3 + 5i   cubed: 10i" "$RAW/ch08-anatomy.txt"
grep -q "met after 2 steps, the number is 2" "$RAW/ch08-wall.txt"
grep -q "15 turns" "$RAW/ch08-wall.txt"
grep -q "4 right: 5065 claims" "$RAW/ch08-yourturn.txt"
grep -q "your check says reject: right" "$RAW/ch08-yourturn.txt"
grep -q "^§8.5 (10 + 3i)^40 = .* = 5 + 3i" "$RAW/ch08-byhand.txt"
echo "ch08: all runs match the book (results/raw/ch08-*.txt)"
