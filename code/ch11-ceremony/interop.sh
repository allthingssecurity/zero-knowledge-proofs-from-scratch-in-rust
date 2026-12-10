#!/bin/sh
# Chapter 11: a three-person ceremony made by snarkjs, read and checked by
# mum; then Groth16 keys from it both ways: mum's phase 2 and proof,
# checked by snarkjs; snarkjs's phase 2 and proof, checked by mum.
#   sh ch11-ceremony/interop.sh
# Run from the `code` folder. Needs Node.js with snarkjs (sh lab/setup.sh
# node). Scratch files go to lab/out/ch11/. mum reads .ptau files; it does
# not write them, so snarkjs makes every one here.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
O="$OUT/ch11"
mkdir -p "$O/interop"
cd "$CODE"
[ -x "$SNARKJS" ] || sh lab/setup.sh node
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
strip() { sed 's/\x1b\[[0-9;]*m//g'; }   # snarkjs colours even into a pipe
s() { "$SNARKJS" "$@" | strip; }
P="$O/interop/pot"
echo "== snarkjs: a new ceremony for 2^8 rows, and three people"
s powersoftau new bn128 8 "${P}0.ptau" >/dev/null
i=0
for who in Asha Ben Chen; do
  s powersoftau contribute "$P$i.ptau" "$P$((i + 1)).ptau" --name="$who" \
    -e="$who's own random words for chapter 11" >/dev/null
  i=$((i + 1))
  echo "snarkjs: $who contributed -> pot$i.ptau"
done
echo "== snarkjs powersoftau verify pot3.ptau"
now() { python3 -c 'import time; print(time.time())'; }
t0=$(now)
s powersoftau verify "${P}3.ptau" | grep -iE "contribution #|ok!" |
  sed 's/^\[INFO\]  snarkJS: //'
python3 -c "print('time: %.1f s' % ($(now) - $t0))"
echo "== mum reads it"
"$MUM" ptau show "${P}3.ptau" | grep -v "^    1[2-5] "
"$MUM" ptau check "${P}3.ptau"
echo "== mum: phase 2 and Peggy's proof from snarkjs's ceremony"
"$MUM" ceremony run --from "${P}3.ptau" --out "$O/interop"
echo "== snarkjs checks mum's proof"
s groth16 verify "$O/interop/sudoku4-vk.json" "$O/interop/sudoku4-public.json" \
  "$O/interop/sudoku4-proof.json"
echo "== snarkjs: its own phase 2 from the same ceremony, checked by mum"
"$MUM" circuit input 4 "$O/interop/sudoku4-input.json"
circom ch04-circuits/sudoku4.circom --r1cs --wasm -l "$CIRCOMLIB/circuits" \
  -o "$O/interop" >/dev/null
node "$O/interop/sudoku4_js/generate_witness.js" \
  "$O/interop/sudoku4_js/sudoku4.wasm" "$O/interop/sudoku4-input.json" \
  "$O/interop/sudoku4.wtns"
s powersoftau prepare phase2 "${P}3.ptau" "${P}3f.ptau" >/dev/null
Z="$O/interop/sj"
s groth16 setup "$O/interop/sudoku4.r1cs" "${P}3f.ptau" "${Z}0.zkey" >/dev/null
i=0
for who in Asha Ben Chen; do
  s zkey contribute "$Z$i.zkey" "$Z$((i + 1)).zkey" --name="$who" \
    -e="$who's phase 2 words" >/dev/null
  i=$((i + 1))
done
s zkey verify "$O/interop/sudoku4.r1cs" "${P}3f.ptau" "${Z}3.zkey" |
  grep -iE "zkey ok|contribution #" | sed 's/^\[INFO\]  snarkJS: //'
s zkey export verificationkey "${Z}3.zkey" "$Z-vk.json" >/dev/null
s groth16 prove "${Z}3.zkey" "$O/interop/sudoku4.wtns" "$Z-proof.json" \
  "$Z-public.json"
echo "snarkjs: phase 2 by three people, then its own proof of the 4-by-4 Sudoku"
"$MUM" groth16 verify "$Z-vk.json" "$Z-public.json" "$Z-proof.json"
# snarkjs's gamma is G2's starting point, as in mum's ceremony
g=10857046999023057135944570762232829481370756359578518086990519993285655852781
if tr -d ' \n' < "$Z-vk.json" | grep -q "\"vk_gamma_2\":\[\[\"$g\""; then
  echo "snarkjs's gamma: G2's starting point (gamma = 1), as in mum's"
fi
