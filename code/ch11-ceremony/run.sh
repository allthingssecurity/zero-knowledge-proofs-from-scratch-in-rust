#!/bin/sh
# Reproduces chapter 11 for verifiers: builds mum, reruns byhand.py, every
# run the chapter quotes (the ceremony by hand, the three-person ceremony on
# BN254 with phase 2, Peggy's 4-by-4 Sudoku and the forger, snarkjs's
# ceremony read by mum both ways, the Hermez file checked and laid out),
# the "Your turn" answers and the referee's chapter 11 tests against
# arkworks, and writes results/raw/ch11-*.txt.
#   sh code/ch11-ceremony/run.sh
# Needs Rust, python3, Node.js with snarkjs, circom and the ptau files
# (sh code/lab/setup.sh). About three minutes on the Mac. It does not rerun
# `snarkjs powersoftau verify` on the Hermez file (26 minutes, one core):
# results/raw/ch11-hermez-snarkjs.txt holds that one run.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
O="$OUT/ch11"
mkdir -p "$RAW" "$O"
cd "$CODE"
[ -x "$SNARKJS" ] && command -v circom >/dev/null &&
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
  echo "# $OS, $(rustc --version), node $(node --version)," \
    "snarkjs $SNARKJS_VERSION, $(circom --version), $(date -u +%Y-%m-%d)"
}
home() { sed -e "s|$HOME|~|g" -e "s|$CODE/||g"; }
strip() { sed 's/\x1b\[[0-9;]*m//g'; }
H="$PTAU_DIR/powersOfTau28_hez_final"
{ header "python3 ch11-ceremony/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch11-byhand.txt"
{ header "cargo run -q --release -- ceremony hand"; "$MUM" ceremony hand; } \
  > "$RAW/ch11-hand.txt"
{ header "cargo run -q --release -- ceremony run --out lab/out/ch11"
  "$MUM" ceremony run --out "$O"
  echo "# snarkjs groth16 verify lab/out/ch11/sudoku4-{vk,public,proof}.json"
  "$SNARKJS" groth16 verify "$O/sudoku4-vk.json" \
    "$O/sudoku4-public.json" "$O/sudoku4-proof.json" | strip
} | home > "$RAW/ch11-run.txt"
{ header "sh ch11-ceremony/interop.sh"; sh "$HERE/interop.sh" 2>&1; } |
  home > "$RAW/ch11-interop.txt"
{ header "cargo run -q --release -- ptau check lab/ptau/powersOfTau28_hez_final_08.ptau"
  "$MUM" ptau check "${H}_08.ptau"; } | home > "$RAW/ch11-hermez-check.txt"
{ header "cargo run -q --release -- ptau show lab/ptau/powersOfTau28_hez_final_08.ptau"
  "$MUM" ptau show "${H}_08.ptau"
  for p in 09 10 11 12; do
    echo "# ... ptau show lab/ptau/powersOfTau28_hez_final_$p.ptau (first lines)"
    "$MUM" ptau show "${H}_$p.ptau" | sed -n '1,2p;/     7 /p'
  done; } | home > "$RAW/ch11-hermez-show.txt"
Y="cargo run -q --release --example ch11_yourturn"
{ header "$Y (as shipped, then the answers)"
  "$CODE/target/release/examples/ch11_yourturn" || true
  "$CODE/target/release/examples/ch11_yourturn" --answers
} > "$RAW/ch11-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 |
    grep -E "^test result|running"; } > "$RAW/ch11-tests.txt"
{ header "referee: cargo test --test ch11_ceremony (arkworks $ARKWORKS_VERSION)"
  cd "$CODE/referee"
  CARGO_TARGET_DIR="$REFEREE_TARGET" nice -n 19 cargo test -j 2 \
    --test ch11_ceremony -- --test-threads 1 2>&1 | grep -E "^test |test result"
  cd "$CODE"; } > "$RAW/ch11-referee.txt"
# The book's numbers must come back exactly.
T="$RAW/ch11-hand.txt"
grep -q "publishes \[1\]P, \[5\]P, \[8\]P = (62, 65), (17, 21), (64, 29)" "$T"
grep -q "different: caught" "$T"
grep -q "nobody knows s: 2 \* 3 \* 15 = 90 = 5 \* 17 + 5, so s = 5" \
  "$RAW/ch11-byhand.txt"
R="$RAW/ch11-run.txt"
grep -q "Victor checks: OK!" "$R"
grep -q "snarkJS: OK!" "$R"
grep -q "not Chen's: Victor rejects the forgery" "$R"
grep -q "all three people's numbers: Victor accepts the forgery" "$R"
I="$RAW/ch11-interop.txt"
grep -q "Powers of Tau Ok!" "$I"
grep -q "snarkJS: OK!" "$I"
grep -q "^OK!" "$I"
grep -q "times the person's number: 3 of 3" "$I"
grep -q "times the person's number: 55 of 55" "$RAW/ch11-hermez-check.txt"
grep -q "the last record's points are the file's powers: yes" \
  "$RAW/ch11-hermez-check.txt"
grep -q "#55 (no name), the random beacon" "$RAW/ch11-hermez-show.txt"
grep -q "2 right" "$RAW/ch11-yourturn.txt"
grep -q "3 right" "$RAW/ch11-yourturn.txt"
grep -q "test result: ok. 2 passed" "$RAW/ch11-referee.txt"
echo "ch11: all runs match the book (results/raw/ch11-*.txt)"
