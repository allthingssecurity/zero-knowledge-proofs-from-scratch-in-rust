#!/bin/sh
# Chapter 10: Peggy's Groth16 proof, made by mum and checked by snarkjs,
# then snarkjs's own proof of the same circuit, checked by mum.
#   sh ch10-groth16/prove.sh cubic|sudoku9|sudoku4|between
# Run from the `code` folder. Needs circom, Node.js with snarkjs and the
# powers-of-tau files of chapter 4's setup (sh lab/setup.sh node circom ptau).
# Scratch files go to lab/out/ch10/.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch10"
mkdir -p "$OUT"
cd "$CODE"
[ -x "$SNARKJS" ] && command -v circom >/dev/null ||
  sh lab/setup.sh node circom ptau
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
c=${1:-cubic}
# each circuit: its circom file, Peggy's input, the smallest setup file
case $c in
  cubic) src=ch04-circuits/cubic.circom ptau=08 ;;
  sudoku4) src=ch04-circuits/sudoku4.circom ptau=08 ;;
  sudoku9) src=ch04-circuits/sudoku9.circom ptau=11 ;;
  between) src=ch05-your-circuits/between.circom ptau=08 ;;
  *) echo "prove.sh: cubic, sudoku9, sudoku4 or between" >&2; exit 2 ;;
esac
case $c in
  cubic) echo '{"x": "3"}' > "$OUT/$c-input.json" ;;
  sudoku4) "$MUM" circuit input 4 "$OUT/$c-input.json" ;;
  sudoku9) "$MUM" circuit input 9 "$OUT/$c-input.json" ;;
  between) echo '{"lo": "18", "hi": "120", "x": "19"}' > "$OUT/$c-input.json" ;;
esac
f="$OUT/$c"
strip() { sed 's/\x1b\[[0-9;]*m//g'; }   # snarkjs colours even into a pipe
echo "== circom: $c.circom into rows, and Peggy's witness"
circom "$src" --r1cs --wasm -l "$CIRCOMLIB/circuits" -o "$OUT" | strip |
  grep -e "constraints:" -e "^wires"
node "$OUT/${c}_js/generate_witness.js" "$OUT/${c}_js/$c.wasm" \
  "$OUT/$c-input.json" "$f.wtns"
echo "== mum: the setup, Peggy's proof, Victor's check"
"$MUM" groth16 setup "$f.r1cs" "$f.pk" "$f-vk.json" --seed "$FIXED_SEED" \
  --waste "$f-waste.txt"
"$MUM" groth16 prove "$f.pk" "$f.r1cs" "$f.wtns" "$f-proof.json" \
  "$f-public.json" --seed $((FIXED_SEED + 1))
"$MUM" groth16 verify "$f-vk.json" "$f-public.json" "$f-proof.json"
echo "== snarkjs checks mum's proof, with mum's verification key"
"$SNARKJS" groth16 verify "$f-vk.json" "$f-public.json" "$f-proof.json" |
  strip
echo "== snarkjs's own setup and proof, checked by mum"
p="$PTAU_DIR/powersOfTau28_hez_final_$ptau.ptau"
"$SNARKJS" groth16 setup "$f.r1cs" "$p" "$f-sj0.zkey" >/dev/null
echo "ch10 $FIXED_SEED" | "$SNARKJS" zkey contribute "$f-sj0.zkey" \
  "$f-sj.zkey" --name=ch10 >/dev/null
"$SNARKJS" zkey export verificationkey "$f-sj.zkey" "$f-sj-vk.json" \
  >/dev/null
"$SNARKJS" groth16 prove "$f-sj.zkey" "$f.wtns" "$f-sj-proof.json" \
  "$f-sj-public.json"
echo "snarkjs: its own setup for $c and its own proof, written"
"$MUM" groth16 verify "$f-sj-vk.json" "$f-sj-public.json" "$f-sj-proof.json"
