#!/bin/sh
# Chapter 13: Peggy's PLONK proof, made by mum and checked by snarkjs, then
# snarkjs's own PLONK proof of the same circuit, checked by mum, with the
# two programs' hash numbers compared line by line.
#   sh ch13-plonk/prove.sh cubic|sudoku9|between
# Run from the `code` folder. Needs circom, Node.js with snarkjs and the
# Hermez files (sh lab/setup.sh node circom ptau). Scratch files, the
# proving keys snarkjs makes among them (59 MB for the Sudoku), go to
# lab/out/ch13/.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch13"
mkdir -p "$OUT"
cd "$CODE"
[ -x "$SNARKJS" ] && command -v circom >/dev/null ||
  sh lab/setup.sh node circom ptau
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
c=${1:-cubic}
# each circuit: its circom file and the one Hermez file for every circuit
# of its size (2^8 holds 250 rows; 2^12 holds 4,090)
case $c in
  cubic) src=ch04-circuits/cubic.circom ptau=08 ;;
  sudoku9) src=ch04-circuits/sudoku9.circom ptau=12 ;;
  between) src=ch05-your-circuits/between.circom ptau=08 ;;
  *) echo "prove.sh: cubic, sudoku9 or between" >&2; exit 2 ;;
esac
case $c in
  cubic) echo '{"x": "3"}' > "$OUT/$c-input.json" ;;
  sudoku9) "$MUM" circuit input 9 "$OUT/$c-input.json" >/dev/null ;;
  between) echo '{"lo": "18", "hi": "120", "x": "19"}' > "$OUT/$c-input.json" ;;
esac
f="$OUT/$c"
p="$PTAU_DIR/powersOfTau28_hez_final_$ptau.ptau"
strip() { sed 's/\x1b\[[0-9;]*m//g'; }   # snarkjs colours even into a pipe
echo "== circom: $c.circom into rows, and Peggy's witness"
circom "$src" --r1cs --wasm -l "$CIRCOMLIB/circuits" -o "$OUT" | strip |
  grep -e "constraints:" -e "^wires"
node "$OUT/${c}_js/generate_witness.js" "$OUT/${c}_js/$c.wasm" \
  "$OUT/$c-input.json" "$f.wtns"
echo "== mum: the key from the circuit and the Hermez file, the proof, the check"
"$MUM" plonk setup "$f.r1cs" "$p" "$f-vk.json"
"$MUM" plonk prove "$f.r1cs" "$f.wtns" "$p" "$f-vk.json" "$f-proof.json" \
  "$f-public.json" --seed $((FIXED_SEED + 1))
"$MUM" plonk verify "$f-vk.json" "$f-public.json" "$f-proof.json"
echo "== snarkjs checks mum's proof, with mum's verification key"
"$SNARKJS" plonk verify "$f-vk.json" "$f-public.json" "$f-proof.json" | strip
echo "== snarkjs's own setup and proof, from the same Hermez file, checked by mum"
"$SNARKJS" plonk setup "$f.r1cs" "$p" "$f-sj.zkey" | strip |
  grep "Plonk constraints"
"$SNARKJS" zkey export verificationkey "$f-sj.zkey" "$f-sj-vk.json" \
  >/dev/null
"$SNARKJS" plonk prove "$f-sj.zkey" "$f.wtns" "$f-sj-proof.json" \
  "$f-sj-public.json"
echo "snarkjs: its own key for $c and its own proof, written"
"$MUM" plonk verify "$f-sj-vk.json" "$f-sj-public.json" "$f-sj-proof.json"
echo "== the hash numbers: mum's against snarkjs's -v log, for both proofs"
for g in "$f" "$f-sj"; do
  "$MUM" plonk verify "$g-vk.json" "$g-public.json" "$g-proof.json" -v |
    grep -E "^(beta|gamma|alpha|xi|v|u|L[0-9]+\(xi\)|PI|r0|D|F|E)" \
    > "$g-mum-v.txt"
  "$SNARKJS" plonk verify -v "$g-vk.json" "$g-public.json" "$g-proof.json" |
    strip | sed -n 's/^\[DEBUG\] snarkJS: //p' > "$g-snarkjs-v.txt"
  if cmp -s "$g-mum-v.txt" "$g-snarkjs-v.txt"; then
    echo "$(basename "$g")-proof.json: the same $(wc -l < "$g-mum-v.txt" |
      tr -d ' ') lines (beta, gamma, alpha, xi, five v's, u, L(xi), PI(xi), \
r0, D, F, E)"
    grep -E "^(beta|xi):" "$g-mum-v.txt" | sed 's/^/  /'
  else
    diff "$g-mum-v.txt" "$g-snarkjs-v.txt"; exit 1
  fi
done
echo "== a wrong public number: the first one plus 1"
python3 -c "import json,sys; p=json.load(open(sys.argv[1])); \
p[0]=str(int(p[0])+1); json.dump(p,open(sys.argv[2],'w'))" \
  "$f-public.json" "$f-wrong.json"
"$MUM" plonk verify "$f-vk.json" "$f-wrong.json" "$f-proof.json" | tail -2 |
  head -1 || true
"$SNARKJS" plonk verify "$f-vk.json" "$f-wrong.json" "$f-proof.json" |
  strip | grep -v STARTED || true
