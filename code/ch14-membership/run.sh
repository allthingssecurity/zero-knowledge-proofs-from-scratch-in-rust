#!/bin/sh
# Reproduces chapter 14 for verifiers: builds mum, reruns byhand.py and
# every run the chapter quotes (the toy tree, path and stubs by hand;
# mum's Poseidon against circomlib's test values; SHA-256 against Poseidon
# and the membership circuit's rows in circom and in mum; the whole poll,
# with mum's PLONK proofs; the referees: circom's witness from mum's
# ballot, snarkjs checking mum's ballots and mum checking snarkjs's; the
# ballot's anatomy), the "Your turn" answers and mum's tests, and writes
# results/raw/ch14-*.txt.
#   sh code/ch14-membership/run.sh
# Needs Rust, python3, circom, Node.js with snarkjs and the Hermez 2^12
# file (sh code/lab/setup.sh node circom ptau). About ten minutes on the
# Mac: the poll makes five PLONK proofs of about a minute each.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
O="$OUT/ch14"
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
SJ="snarkjs $SNARKJS_VERSION, circom $(circom --version | cut -d' ' -f3)"
P12="lab/ptau/powersOfTau28_hez_final_12.ptau"
{ header "python3 ch14-membership/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch14-byhand.txt"
{ header "cargo run -q --release -- poll hand"; "$MUM" poll hand; } \
  > "$RAW/ch14-hand.txt"
{ header "cargo run -q --release -- poll poseidon \$POSEIDON_VECTORS \
(circomlib $CIRCOMLIB_VERSION)"
  "$MUM" poll poseidon "$POSEIDON_VECTORS"; } | home > "$RAW/ch14-poseidon.txt"
{ header "sh ch14-membership/counts.sh ($SJ, circomlib $CIRCOMLIB_VERSION)"
  sh "$HERE/counts.sh" 2>&1; } | home > "$RAW/ch14-counts.txt"
{ header "cargo run -q --release -- poll rows"; "$MUM" poll rows; } \
  > "$RAW/ch14-rows.txt"
{ header "cargo run -q --release -- poll run $P12 lab/out/ch14 \
--seed $FIXED_SEED"
  nice -n 10 "$MUM" poll run "$CODE/$P12" "$O" --seed "$FIXED_SEED"; } |
  home > "$RAW/ch14-poll.txt"
{ header "sh ch14-membership/referee.sh ($SJ)"
  sh "$HERE/referee.sh" 2>&1; } | home > "$RAW/ch14-referee.txt"
{ header "cargo run -q --release -- poll anatomy lab/out/ch14"
  "$MUM" poll anatomy "$O"; } > "$RAW/ch14-anatomy.txt"
{ header "cargo run -q --release --example ch14_yourturn -- --answers"
  "$CODE/target/release/examples/ch14_yourturn" --answers; } \
  > "$RAW/ch14-yourturn.txt"
{ header "cargo test -q --release -j 2 -p mum"
  nice -n 19 cargo test -q --release -j 2 -p mum 2>&1 |
    grep -E "^test result|running"; } > "$RAW/ch14-tests.txt"
grep -h "the same\|DIFFERENT" "$RAW/ch14-poseidon.txt" | tail -1
grep -h "^Tally" "$RAW/ch14-poll.txt"
grep -c "OK!" "$RAW/ch14-referee.txt" | sed 's/$/ OK! lines from the referees/'
