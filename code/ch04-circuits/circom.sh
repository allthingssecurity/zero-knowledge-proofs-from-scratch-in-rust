#!/bin/sh
# The referee for chapter 4: circom compiles the same circuits mum builds
# (cubic.circom, sudoku4.circom, sudoku9.circom), circom's own witness
# program computes every wire for Peggy's input, and mum compares the two
# circuits and the two witnesses. Run from the `code` folder:
#   sh ch04-circuits/circom.sh
# Needs Node.js 18 or newer and the pinned circom (sh lab/setup.sh circom).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"   # puts the lab's circom first on PATH
OUT="$OUT/ch04"
mkdir -p "$OUT"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
for c in cubic sudoku4 sudoku9; do
  which=${c#sudoku}
  echo "== $c.circom"
  # circom colours its output; the escape codes are dropped
  circom "$HERE/$c.circom" --r1cs --wasm --sym -o "$OUT" |
    sed 's/\x1b\[[0-9;]*m//g' | grep -v -e '^Written' -e '^Everything'
  "$MUM" circuit input "$which" "$OUT/$c-input.json"
  node "$OUT/${c}_js/generate_witness.js" "$OUT/${c}_js/$c.wasm" \
    "$OUT/$c-input.json" "$OUT/$c.wtns"
  "$MUM" circuit compare "$which" "$OUT/$c"
done
