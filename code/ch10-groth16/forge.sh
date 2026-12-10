#!/bin/sh
# Chapter 10's wall: whoever kept the setup's toxic waste proves a puzzle
# that has no solution, and both mum and snarkjs accept the proof.
#   sh ch10-groth16/forge.sh
# Run from the `code` folder, after `sh ch10-groth16/prove.sh sudoku9`
# (its setup kept the waste in lab/out/ch10/sudoku9-waste.txt).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch10"
cd "$CODE"
f="$OUT/sudoku9"
[ -f "$f-waste.txt" ] || sh "$HERE/prove.sh" sudoku9 >/dev/null
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
strip() { sed 's/\x1b\[[0-9;]*m//g'; }
echo "== Peggy's own prover cannot: circom's witness for the wrong puzzle"
# Peggy's digits with the wrong puzzle's givens: r1c8 becomes a given 3
node -e '
  const fs = require("fs");
  const i = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
  i.puzzle[7] = "3";
  fs.writeFileSync(process.argv[2], JSON.stringify(i));' \
  "$f-input.json" "$OUT/wrong-input.json"
if node "$OUT/sudoku9_js/generate_witness.js" "$OUT/sudoku9_js/sudoku9.wasm" \
  "$OUT/wrong-input.json" "$OUT/wrong.wtns" >"$OUT/wrong.log" 2>&1; then
  echo "a witness was made: unexpected"; exit 1
fi
ln=$(grep -m 1 -o "in template Sudoku_0 line: [0-9]*" "$OUT/wrong.log" |
  grep -o "[0-9]*$")
echo "circom's witness program stops: Assert Failed, sudoku.circom line $ln"
echo "  ($(sed -n "${ln}p" ch04-circuits/sudoku.circom | sed 's/^ *//'))"
echo "== the forger: the waste, the circuit and the wrong puzzle, no grid"
"$MUM" groth16 forge "$f-waste.txt" "$f.r1cs" "$HERE/wrong-puzzle.txt" \
  "$OUT/forged-proof.json" "$OUT/forged-public.json" \
  --seed $((FIXED_SEED + 2))
echo "== Victor (mum), with the key of Peggy's real proof"
"$MUM" groth16 verify "$f-vk.json" "$OUT/forged-public.json" \
  "$OUT/forged-proof.json"
echo "== snarkjs, with the same key"
"$SNARKJS" groth16 verify "$f-vk.json" "$OUT/forged-public.json" \
  "$OUT/forged-proof.json" | strip
