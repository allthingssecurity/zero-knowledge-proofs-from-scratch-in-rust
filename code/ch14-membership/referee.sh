#!/bin/sh
# Chapter 14: the referees for the poll that `mum poll run` held.
# 1. circom computes the witness of membership.circom (circomlib's
#    Poseidon) from Peggy's ballot as mum wrote it: the circuit's own
#    checks pass only if circomlib's hashes give mum's root and stub.
# 2. snarkjs checks each ballot mum made, with mum's key.
# 3. snarkjs makes its own key and proof for membership.circom; mum checks.
#   sh ch14-membership/referee.sh   (after `mum poll run ... lab/out/ch14`)
# Run from the `code` folder.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch14"
cd "$CODE"
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
P12="$PTAU_DIR/powersOfTau28_hez_final_12.ptau"
strip() { sed 's/\x1b\[[0-9;]*m//g'; }
now() { python3 -c 'import time; print(time.time())'; }
took() { python3 -c "import sys; print('%.2f s' % (float(sys.argv[2]) - float(sys.argv[1])))" "$@"; }
echo "== circom: Peggy's ballot through circomlib's Poseidon"
circom ch14-membership/membership.circom --r1cs --wasm \
  -l "$CIRCOMLIB/circuits" -o "$OUT" >/dev/null
for who in peggy mallory; do
  node "$OUT/membership_js/generate_witness.js" \
    "$OUT/membership_js/membership.wasm" "$OUT/$who-input.json" \
    "$OUT/$who.wtns"
  echo "$who-input.json: circom's witness is complete, every check holds"
done
echo "== snarkjs checks mum's ballots, with mum's key"
for i in 1 2 3 4 5; do
  t0=$(now)
  v=$("$SNARKJS" plonk verify "$OUT/poll-vk.json" \
    "$OUT/ballot-$i-public.json" "$OUT/ballot-$i-proof.json" | strip |
    tail -1)
  echo "ballot $i: $v ($(took "$t0" "$(now)"))"
done
echo "== snarkjs's own key and proof for membership.circom, checked by mum"
"$SNARKJS" plonk setup "$OUT/membership.r1cs" "$P12" "$OUT/membership-sj.zkey" |
  strip | grep "Plonk constraints"
"$SNARKJS" zkey export verificationkey "$OUT/membership-sj.zkey" \
  "$OUT/membership-sj-vk.json" >/dev/null
t0=$(now)
"$SNARKJS" plonk prove "$OUT/membership-sj.zkey" "$OUT/peggy.wtns" \
  "$OUT/peggy-sj-proof.json" "$OUT/peggy-sj-public.json"
echo "snarkjs proves Peggy's ballot: $(took "$t0" "$(now)")"
if python3 -c "import json,sys; a,b=(json.load(open(f)) for f in sys.argv[1:])
sys.exit(a != b)" "$OUT/peggy-sj-public.json" "$OUT/ballot-1-public.json"; then
  echo "snarkjs's public numbers for Peggy: the same four as mum's ballot 1"
else
  echo "snarkjs's public numbers differ from mum's ballot 1"; exit 1
fi
"$MUM" plonk verify "$OUT/membership-sj-vk.json" "$OUT/peggy-sj-public.json" \
  "$OUT/peggy-sj-proof.json" | tail -2
