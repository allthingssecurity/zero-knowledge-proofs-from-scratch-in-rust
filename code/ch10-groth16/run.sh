#!/bin/sh
# Reproduces chapter 10 for verifiers: builds mum, reruns byhand.py, every
# run the chapter quotes (mum with circom and snarkjs both ways, the local
# chain, the forgery, the times), the "Your turn" answers and the
# referee's chapter 10 tests against arkworks, and writes
# results/raw/ch10-*.txt.
#   sh code/ch10-groth16/run.sh
# Needs Rust, python3, Node.js with snarkjs, circom, the ptau files and
# anvil (sh code/lab/setup.sh). About fifteen minutes on the Mac: mum's
# Sudoku setup and proof (about 20 s each) run once per step and three
# times more in times.sh.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW="$RESULTS/raw"
mkdir -p "$RAW" "$OUT/ch10"
cd "$CODE"
[ -x "$SNARKJS" ] && command -v circom >/dev/null &&
  command -v anvil >/dev/null || sh "$CODE/lab/setup.sh"
nice -n 19 cargo build -q --release -j 2 --bins --examples
MUM="$CODE/target/release/mum"
O="$OUT/ch10"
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
home() { sed -e "s|$HOME|~|g"; }
{ header "python3 ch10-groth16/byhand.py ($(python3 --version))"
  nice -n 10 python3 "$HERE/byhand.py"; } > "$RAW/ch10-byhand.txt"
{ header "cargo run -q --release -- groth16 tiny"; "$MUM" groth16 tiny; } \
  > "$RAW/ch10-tiny.txt"
{ header "cargo run -q --release -- groth16 masks"; "$MUM" groth16 masks; } \
  > "$RAW/ch10-masks.txt"
for c in cubic sudoku9 between; do
  { header "sh ch10-groth16/prove.sh $c"; sh "$HERE/prove.sh" $c 2>&1; } |
    home > "$RAW/ch10-$c.txt"
done
{ header "cargo run -q --release -- groth16 anatomy lab/out/ch10/sudoku9-*"
  "$MUM" groth16 anatomy "$O/sudoku9-vk.json" "$O/sudoku9-public.json" \
    "$O/sudoku9-proof.json"
  for k in 31 95 255; do
    echo "# ... --flip $k"
    "$MUM" groth16 anatomy "$O/sudoku9-vk.json" "$O/sudoku9-public.json" \
      "$O/sudoku9-proof.json" --flip $k
  done; } > "$RAW/ch10-anatomy.txt"
{ header "sh ch10-groth16/forge.sh"; sh "$HERE/forge.sh" 2>&1; } | home \
  > "$RAW/ch10-forge.txt"
{ header "sh ch10-groth16/chain.sh (anvil $FOUNDRY_VERSION, solc $SOLC_VERSION)"
  sh "$HERE/chain.sh" 2>&1; } | home > "$RAW/ch10-chain.txt"
{ header "nice bash ch10-groth16/times.sh (release build, wall clock)"
  nice bash "$HERE/times.sh"; } > "$RAW/ch10-times.txt"
Y="cargo run -q --release --example ch10_yourturn"
{ header "$Y (as shipped, then the answers)"
  "$CODE/target/release/examples/ch10_yourturn" || true
  "$CODE/target/release/examples/ch10_yourturn" --answers
} > "$RAW/ch10-yourturn.txt"
{ header "cargo test -q -p mum"
  nice -n 19 cargo test -q -j 2 -p mum 2>&1 |
    grep -E "^test result|running"; } \
  > "$RAW/ch10-tests.txt"
{ header "referee: cargo test --test ch10_groth16 (arkworks $ARKWORKS_VERSION)"
  cd "$CODE/referee"
  CARGO_TARGET_DIR="$REFEREE_TARGET" nice -n 19 cargo test -j 2 \
    --test ch10_groth16 -- --test-threads 1 2>&1 | grep -E "^test |test result"
  cd "$CODE"; } > "$RAW/ch10-referee.txt"
# The book's numbers must come back exactly.
T="$RAW/ch10-tiny.txt"
grep -q "A = alpha + A(5) + m \* delta = 3 + 11 + 6 = 20 -> 3: (9, 1)" "$T"
grep -q "right: their product = 41 + 53i   (100 notches -> 15)" "$T"
grep -q "the same 289 proofs: true" "$T"
grep -q "right hand, the product: 41 + 53i; equal: True" "$RAW/ch10-byhand.txt"
grep -q "against the proof with no masks: x = 3 matches" "$RAW/ch10-masks.txt"
grep -q "against the proof with masks: no guess matches" "$RAW/ch10-masks.txt"
for c in cubic sudoku9 between; do
  [ "$(grep -c "^OK!" "$RAW/ch10-$c.txt")" = 2 ]
  grep -q "snarkJS: OK!" "$RAW/ch10-$c.txt"
done
grep -q "proof: 256 bytes" "$RAW/ch10-sudoku9.txt"
grep -q "pairing: 256; rejected by the check: 0; accepted: 0" \
  "$RAW/ch10-anatomy.txt"
grep -q "Assert Failed" "$RAW/ch10-forge.txt"
[ "$(grep -c "^OK!" "$RAW/ch10-forge.txt")" = 1 ]
grep -q "snarkJS: OK!" "$RAW/ch10-forge.txt"
[ "$(grep -c "verifyProof(mum's proof) = true" "$RAW/ch10-chain.txt")" = 2 ]
[ "$(grep -c "plus 1) = false" "$RAW/ch10-chain.txt")" = 2 ]
grep -q "4 right" "$RAW/ch10-yourturn.txt"
grep -q "test result: ok. 3 passed" "$RAW/ch10-referee.txt"
echo "ch10: all runs match the book (results/raw/ch10-*.txt)"
