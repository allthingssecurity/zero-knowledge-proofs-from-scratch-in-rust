#!/bin/sh
# The referee for chapter 5: circom compiles the same circuits with
# circomlib's gadgets (Num2Bits, LessThan, IsZero, Mux1), circom's own
# witness program computes every wire, and mum compares: the row and wire
# counts, every value of mum's wires (found in circom's witness by name),
# and both sets of rows on circom's witness. Run from the `code` folder:
#   sh ch05-your-circuits/circom.sh
# Needs Node.js 18 or newer, circom and circomlib (sh lab/setup.sh circom
# node).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"   # puts the lab's circom first on PATH
OUT="$OUT/ch05"
mkdir -p "$OUT"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
# each circuit and the input circom's witness program gets: the same
# values mum's circuits use
input() {
  case $1 in
    bits8) echo '{"in": "200"}' ;;
    lessthan32) echo '{"in": ["20080314", "20081211"]}' ;;
    iszero) echo '{"in": "5"}' ;;
    select) echo '{"c": ["50", "1000"], "s": "1"}' ;;
    factor) echo '{"n": "91", "x": "7", "y": "13"}' ;;
    cubic) echo '{"x": "3"}' ;;
    between) echo '{"lo": "18", "hi": "120", "x": "19"}' ;;
  esac
}
for c in bits8 lessthan32 iszero select factor cubic between; do
  file="$HERE/$c.circom"
  [ "$c" = cubic ] && file="$CODE/ch04-circuits/cubic.circom"
  echo "== $c.circom"
  # circom colours its output; the escape codes are dropped
  circom "$file" --r1cs --wasm --sym -l "$CIRCOMLIB/circuits" -o "$OUT" |
    sed 's/\x1b\[[0-9;]*m//g' |
    grep -e "constraints" -e "^wires"
  input "$c" > "$OUT/$c-input.json"
  node "$OUT/${c}_js/generate_witness.js" "$OUT/${c}_js/$c.wasm" \
    "$OUT/$c-input.json" "$OUT/$c.wtns"
  "$MUM" circuit referee "$c" "$OUT/$c"
done
# For the curious: circom's --O2 folds every linear row it can into the
# rows that use it (the referee above uses the default, --O1).
mkdir -p "$OUT/O2"
for c in lessthan32 factor select between; do
  printf '%s with --O2: ' "$c"
  circom "$HERE/$c.circom" --r1cs --O2 -l "$CIRCOMLIB/circuits" -o "$OUT/O2" |
    sed 's/\x1b\[[0-9;]*m//g' | grep -e "constraints" | tr '\n' ' '
  echo
done
