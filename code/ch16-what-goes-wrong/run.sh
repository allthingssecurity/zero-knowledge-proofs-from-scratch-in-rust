#!/bin/sh
# Reproduces chapter 16 for verifiers: builds mum, reruns byhand.py and
# every run the chapter quotes (the second-witness search; the mini Sudoku
# with a forgotten range check; Leo's proof through the age circuit with
# "date < cutoff" forgotten; the leaked setup point; the careless PLONK
# transcript), asks snarkjs and arkworks about each proof, runs the "Your
# turn" answers and mum's tests, and writes results/raw/ch16-*.txt.
#   sh code/ch16-what-goes-wrong/run.sh
# Needs Rust, python3, Node.js with snarkjs and the Hermez 2^8 and 2^14
# files (sh code/lab/setup.sh node ptau). About 8 minutes on the Mac:
# Leo's keys and proof take about three, the referee's first build more.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
O="$OUT/ch16"
mkdir -p "$RAW" "$O"
cd "$CODE"
[ -f "$PTAU_DIR/powersOfTau28_hez_final_14.ptau" ] || sh "$CODE/lab/setup.sh"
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
P8="lab/ptau/powersOfTau28_hez_final_08.ptau"
P14="lab/ptau/powersOfTau28_hez_final_14.ptau"
{ header "python3 ch16-what-goes-wrong/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch16-byhand.txt"
{ header "cargo run -q --release -- flaws search"
  "$MUM" flaws search; } > "$RAW/ch16-search.txt"
{ header "cargo run -q --release -- flaws sudoku lab/out/ch16"
  "$MUM" flaws sudoku "$O"; } | home > "$RAW/ch16-sudoku.txt"
{ header "cargo run -q --release -- flaws leo $P14 lab/out/ch16"
  nice -n 10 "$MUM" flaws leo "$CODE/$P14" "$O"; } | home > "$RAW/ch16-leo.txt"
{ header "cargo run -q --release -- flaws leak lab/out/ch16"
  "$MUM" flaws leak "$O"; } | home > "$RAW/ch16-leak.txt"
{ header "cargo run -q --release -- flaws weak $P8 lab/out/ch16"
  nice -n 10 "$MUM" flaws weak "$CODE/$P8" "$O"; } | home > "$RAW/ch16-weak.txt"
{ header "sh ch16-what-goes-wrong/referee.sh (snarkjs $SNARKJS_VERSION)"
  sh "$HERE/referee.sh" 2>&1; } | home > "$RAW/ch16-referee.txt"
Y="cargo run -q --release --example ch16_yourturn"
{ header "$Y (as shipped, then the answers)"
  "$CODE/target/release/examples/ch16_yourturn" || true
  "$CODE/target/release/examples/ch16_yourturn" --answers
} > "$RAW/ch16-yourturn.txt"
{ header "cargo test -q --release -j 2 -p mum"
  nice -n 19 cargo test -q --release -j 2 -p mum 2>&1 |
    grep -E "^test result|running"; } > "$RAW/ch16-tests.txt"
{ header "referee: cargo test --test ch16_flaws (arkworks $ARKWORKS_VERSION)"
  cd "$CODE/referee"
  CARGO_TARGET_DIR="$REFEREE_TARGET" nice -n 19 cargo test -j 2 \
    --test ch16_flaws -- --test-threads 1 2>&1 | grep -E "^test |test result"
  cd "$CODE"; } > "$RAW/ch16-arkworks.txt"
# The book's numbers must come back exactly.
grep -q "17 of 17; most witnesses for one x: 2" "$RAW/ch16-search.txt"
grep -q "x = 3: (b\[0\], b\[1\]) = (1, 1) and (0, 10)" "$RAW/ch16-search.txt"
grep -q "133 of 133 rows hold" "$RAW/ch16-sudoku.txt"
grep -q "^Victor (mum): OK!" "$RAW/ch16-sudoku.txt"
grep -q "the proof checks: let in" "$RAW/ch16-leo.txt"
grep -q "with the key of Peggy's real setup: OK!" "$RAW/ch16-leak.txt"
grep -q "careless transcript: OK!" "$RAW/ch16-weak.txt"
grep -q "the real transcript: Invalid proof" "$RAW/ch16-weak.txt"
for f in hole leak leo; do
  grep -q "^$f (Groth16): .*snarkJS: OK!" "$RAW/ch16-referee.txt"
done
grep -q "^weak (PLONK): .*snarkJS: Invalid Proof" "$RAW/ch16-referee.txt"
grep -q "balanced: True" "$RAW/ch16-byhand.txt"
[ "$(grep -c " right" "$RAW/ch16-yourturn.txt")" = 3 ]
grep -q "2 passed" "$RAW/ch16-arkworks.txt"
grep -h "Victor\|door:" "$RAW"/ch16-sudoku.txt "$RAW"/ch16-leo.txt \
  "$RAW"/ch16-leak.txt "$RAW"/ch16-weak.txt
cat "$RAW/ch16-referee.txt" | tail -4
