#!/bin/sh
# Reproduces chapter 13 for verifiers: builds mum, reruns byhand.py and
# every run the chapter quotes (PLONK by hand on the 17-hour clock; mum's
# PLONK setup, proof and check for the cubic, Peggy's Sudoku and between,
# each refereed both ways by snarkjs, with the hash numbers compared line
# by line; the broken wire at full size; the proof's 768 bytes; the
# verifier contract on a local chain; the times), the "Your turn" answers
# and mum's tests, and writes results/raw/ch13-*.txt.
#   sh code/ch13-plonk/run.sh
# Needs Rust, python3, circom, Node.js with snarkjs, anvil and the ptau
# files (sh code/lab/setup.sh node circom ptau foundry). About twenty-five
# minutes on the Mac: the Sudoku's setup and proof are a minute each, and
# times.sh runs them three times more. SKIP_TIMES=1 leaves the times out.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
O="$OUT/ch13"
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
strip() { sed 's/\x1b\[[0-9;]*m//g'; }
H="lab/ptau/powersOfTau28_hez_final"
SJ="snarkjs $SNARKJS_VERSION, circom $(circom --version | cut -d' ' -f3)"
{ header "python3 ch13-plonk/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch13-byhand.txt"
{ header "cargo run -q --release -- plonk hand"; "$MUM" plonk hand; } \
  > "$RAW/ch13-hand.txt"
for c in cubic between sudoku9; do
  { header "sh ch13-plonk/prove.sh $c ($SJ)"
    nice -n 10 sh "$HERE/prove.sh" $c 2>&1; } | home > "$RAW/ch13-$c.txt"
done
{ header "cargo run -q --release -- plonk cheat lab/out/ch13/cubic.r1cs \
${H}_08.ptau ... --seed $FIXED_SEED, then snarkjs plonk verify"
  "$MUM" plonk cheat "$O/cubic.r1cs" "${H}_08.ptau" "$O/cubic-vk.json" \
    "$O/cheat-proof.json" "$O/cheat-public.json" --seed "$FIXED_SEED"
  echo "snarkjs plonk verify, the same proof:"
  "$SNARKJS" plonk verify "$O/cubic-vk.json" "$O/cheat-public.json" \
    "$O/cheat-proof.json" | strip || true
} | home > "$RAW/ch13-cheat.txt"
{ header "cargo run -q --release -- plonk anatomy lab/out/ch13/cubic-vk.json \
lab/out/ch13/cubic-public.json lab/out/ch13/cubic-proof.json"
  nice -n 10 "$MUM" plonk anatomy "$O/cubic-vk.json" "$O/cubic-public.json" \
    "$O/cubic-proof.json"; } > "$RAW/ch13-anatomy.txt"
{ header "sh ch13-plonk/chain.sh ($SJ, solc-js $SOLC_VERSION)"
  sh "$HERE/chain.sh" 2>&1; } | home > "$RAW/ch13-chain.txt"
if [ -z "${SKIP_TIMES:-}" ]; then
  { header "nice bash ch13-plonk/times.sh ($SJ, node $(node --version))"
    nice bash "$HERE/times.sh"; } > "$RAW/ch13-times.txt"
fi
Y="cargo run -q --release --example ch13_yourturn"
{ header "$Y (as shipped, then the answers)"
  "$CODE/target/release/examples/ch13_yourturn" || true
  "$CODE/target/release/examples/ch13_yourturn" --answers
} > "$RAW/ch13-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 |
    grep -E "^test result|running"; } > "$RAW/ch13-tests.txt"
# The book's numbers must come back exactly.
T="$RAW/ch13-hand.txt"
grep -q "27 + 3 - 35 + 5 = 0" "$T"
grep -q "Seats: column a   1  4 16 13, b   2  8 15  9, c   3 12 14  5" "$T"
grep -q "a   5  8 12 14, b   2 15  9  4, c   3 16 13  1" "$T"
grep -q "row 0: top 6 · 7 · 9 -> 4, bottom 14 · 7 · 9 -> 15, product 1 · 4 / 15 -> 15" "$T"
grep -q "product 8 · 14 / 10 -> 1" "$T"
grep -q "product 6 · 4 / 4 -> 6" "$T"
grep -q "rows that hold: 4 of 4" "$T"
grep -q "any other beta: 0 of 272" "$T"
B="$RAW/ch13-byhand.txt"
grep -q "§13.4 Peggy: the running product ends at 1" "$B"
grep -q "§13.4 cheat: the running product ends at 6, not 1" "$B"
grep -q "11 with beta = 0 let her through, 0 with any other beta" "$B"
grep -q "§13.12 the running product ends at 1" "$B"
for c in cubic between sudoku9; do
  P="$RAW/ch13-$c.txt"
  [ "$(grep -c "^OK!" "$P")" = 2 ]                  # mum, both proofs
  [ "$(grep -c "snarkJS: OK!" "$P")" = 1 ]          # snarkjs, mum's proof
  [ "$(grep -c "proof.json: the same" "$P")" = 2 ]  # both transcripts
  grep -q "^Invalid proof" "$P"
  grep -q "snarkJS: Invalid Proof" "$P"
done
grep -q "= 2,835" "$RAW/ch13-sudoku9.txt"
grep -q "Plonk constraints: 2835" "$RAW/ch13-sudoku9.txt"
grep -q "Plonk constraints: 51" "$RAW/ch13-between.txt"
C="$RAW/ch13-cheat.txt"
grep -q "does not come back to 1" "$C"
grep -q "Victor (mum): Invalid proof" "$C"
grep -q "snarkJS: Invalid Proof" "$C"
A="$RAW/ch13-anatomy.txt"
grep -q "576 + 192 = 768 bytes" "$A"
grep -q "refused before any pairing: 576; rejected by the check: 192; accepted: 0" "$A"
[ "$(grep -c "= true" "$RAW/ch13-chain.txt")" = 2 ]
[ "$(grep -c "= false" "$RAW/ch13-chain.txt")" = 2 ]
grep -q "3 right" "$RAW/ch13-yourturn.txt"
echo "ch13: all runs match the book (results/raw/ch13-*.txt)"
