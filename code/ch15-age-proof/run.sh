#!/bin/sh
# Reproduces chapter 15 for verifiers: builds mum, reruns byhand.py and
# every run the chapter quotes (Baby Jubjub and the EdDSA-Poseidon test
# vector; the age circuit's rows by step in circom and in mum; the whole
# door, with mum's Groth16 and PLONK proofs and the cheats; the referees:
# circom's witness from Mia's numbers, snarkjs checking mum's proofs and
# mum checking snarkjs's; the proof's anatomy), the "Your turn" answers
# (a card of your own, checked by snarkjs) and mum's tests, and writes
# results/raw/ch15-*.txt.
#   sh code/ch15-age-proof/run.sh
# Needs Rust, python3, circom, Node.js with snarkjs and the Hermez 2^14
# and 2^15 files (sh code/lab/setup.sh node circom ptau). About 23
# minutes on the Mac: mum's PLONK key and proof take about eight and ten.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
O="$OUT/ch15"
mkdir -p "$RAW" "$O"
cd "$CODE"
[ -f "$PTAU_DIR/powersOfTau28_hez_final_15.ptau" ] || sh "$CODE/lab/setup.sh"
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
SJ="snarkjs $SNARKJS_VERSION, circom $(circom --version | cut -d' ' -f3)"
P14="lab/ptau/powersOfTau28_hez_final_14.ptau"
P15="lab/ptau/powersOfTau28_hez_final_15.ptau"
{ header "python3 ch15-age-proof/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch15-byhand.txt"
{ header "cargo run -q --release -- age vectors"; "$MUM" age vectors; } \
  > "$RAW/ch15-vectors.txt"
{ header "sh ch15-age-proof/counts.sh ($SJ, circomlib $CIRCOMLIB_VERSION)"
  sh "$HERE/counts.sh" 2>&1; } | home > "$RAW/ch15-counts.txt"
{ header "cargo run -q --release -- age run $P14 $P15 lab/out/ch15 \
--seed $FIXED_SEED"
  nice -n 10 "$MUM" age run "$CODE/$P14" "$CODE/$P15" "$O" \
    --seed "$FIXED_SEED"; } | home > "$RAW/ch15-run.txt"
{ header "sh ch15-age-proof/referee.sh ($SJ)"
  sh "$HERE/referee.sh" 2>&1; } | home > "$RAW/ch15-referee.txt"
{ header "cargo run -q --release -- age anatomy lab/out/ch15"
  "$MUM" age anatomy "$O"; } > "$RAW/ch15-anatomy.txt"
{ header "cargo run -q --release -- age mine 19950620 Sam lab/out/ch15, \
then snarkjs groth16 verify ($SJ), then age mine 20070314 Mia --cutoff 20051211"
  nice -n 10 "$MUM" age mine 19950620 Sam "$O"
  "$SNARKJS" groth16 verify "$O/groth16-vk.json" "$O/mine-public.json" \
    "$O/mine-proof.json" | sed 's/\x1b\[[0-9;]*m//g'
  "$MUM" age mine 20070314 Mia "$O" --cutoff 20051211; } |
  home > "$RAW/ch15-mine.txt"
{ header "cargo run -q --release --example ch15_yourturn -- --answers"
  "$CODE/target/release/examples/ch15_yourturn" --answers; } \
  > "$RAW/ch15-yourturn.txt"
{ header "cargo test -q --release -j 2 -p mum"
  nice -n 19 cargo test -q --release -j 2 -p mum 2>&1 |
    grep -E "^test result|running"; } > "$RAW/ch15-tests.txt"
grep -h "same:" "$RAW/ch15-vectors.txt"
grep -h "the door:" "$RAW/ch15-run.txt"
grep -c "OK!" "$RAW/ch15-referee.txt" | sed 's/$/ OK! lines from the referees/'
