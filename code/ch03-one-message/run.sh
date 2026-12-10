#!/bin/sh
# Reproduces chapter 3 for verifiers: builds mum, reruns byhand.py, every run
# the chapter quotes and the "Your turn" answers, and writes them to
# results/raw/ch03-*.txt. The reader needs only Rust (and, optionally,
# python3 for byhand.py).
#   sh code/ch03-one-message/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
CODE=$(cd "$HERE/.." && pwd)
RAW=$(cd "$CODE/.." && pwd)/results/raw
OUT="$CODE/lab/out/ch03"
mkdir -p "$RAW" "$OUT"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
YOURS="$CODE/target/release/examples/ch03_yourturn"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 code/ch03-one-message/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"; } > "$RAW/ch03-byhand.txt"
{ header "cargo run -q --release -- clock"; "$MUM" clock; } \
  > "$RAW/ch03-clock.txt"
{ header "cargo run -q --release -- schnorr"; "$MUM" schnorr; } \
  > "$RAW/ch03-schnorr.txt"
{ header "cargo run -q --release -- forge"; "$MUM" forge; } \
  > "$RAW/ch03-forge.txt"
{ header "cargo run -q --release -- login"; "$MUM" login; } \
  > "$RAW/ch03-login.txt"
# The proof run, timed: release build, 11 proofs and checks.
{ header "cargo run -q --release -- proof --repeat 11"
  "$MUM" proof --repeat 11 --save "$OUT/proof.txt"; } > "$RAW/ch03-proof.txt"
{ header "cargo run -q --release --example ch03_yourturn (the answers)"
  "$YOURS"
  "$YOURS" schnorr $(grep -v '^#' "$HERE/answers/numbers.txt" | sed -n 1p)
  "$YOURS" rewind $(grep -v '^#' "$HERE/answers/numbers.txt" | sed -n 2p)
  "$YOURS" --answers
} > "$RAW/ch03-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 | grep -E "^test result|running"; } \
  > "$RAW/ch03-tests.txt"
# The runs are seeded: the book's numbers must come back exactly.
cmp "$OUT/proof.txt" "$HERE/proof.txt"
grep -q "p rebuilt from the RFC's formula with e = 2.71828...: the same" \
  "$RAW/ch03-schnorr.txt"
grep -q "(s' - s) / (c' - c) = .*: Peggy's x" "$RAW/ch03-schnorr.txt"
[ "$(grep -c "ACCEPTED" "$RAW/ch03-forge.txt")" = 3 ]
grep -q "try 4: s = 3, t = 16, hash says c = 3" "$RAW/ch03-forge.txt"
grep -q "server: accepted, welcome peggy" "$RAW/ch03-login.txt"
[ "$(grep -c "not there" "$RAW/ch03-login.txt")" = 3 ]
grep -q "^    ee9c36af1fae2177" "$RAW/ch03-proof.txt"
[ "$(grep -c "ACCEPTED" "$RAW/ch03-proof.txt")" = 2 ]
grep -q "Python's check g^s = t·y^c on the same bytes: True" \
  "$RAW/ch03-byhand.txt"
grep -q "the same list: True" "$RAW/ch03-byhand.txt"
echo "ch03: all runs match the book (results/raw/ch03-*.txt)"
