#!/bin/sh
# Chapter 15: the referees for Mia's proofs that `mum age run` made.
# 1. circom computes the witness of age_step3.circom (circomlib's
#    EdDSAPoseidonVerifier and Poseidon) from Mia's numbers as mum wrote
#    them: every check holds only if circomlib accepts mum's signature.
# 2. snarkjs checks mum's Groth16 and PLONK proofs, with mum's keys.
# 3. snarkjs makes its own keys and proofs for age_step3.circom (the
#    Hermez 2^14 file for Groth16, 2^15 for PLONK); mum checks them.
#   sh ch15-age-proof/referee.sh   (after `mum age run ... lab/out/ch15`)
# Run from the `code` folder.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch15"
cd "$CODE"
[ -x "$SNARKJS" ] && command -v circom >/dev/null ||
  sh lab/setup.sh node circom ptau
nice -n 19 cargo build -q --release -j 2 --bin mum
MUM="$CODE/target/release/mum"
P14="$PTAU_DIR/powersOfTau28_hez_final_14.ptau"
P15="$PTAU_DIR/powersOfTau28_hez_final_15.ptau"
F="$OUT/age_step3"
strip() { sed 's/\x1b\[[0-9;]*m//g'; }
now() { python3 -c 'import time; print(time.time())'; }
took() { python3 -c "import sys; print('%.2f s' % (float(sys.argv[2]) - float(sys.argv[1])))" "$@"; }
echo "== circom: Mia's numbers through circomlib's EdDSA verifier"
nice -n 10 circom ch15-age-proof/age_step3.circom --r1cs --wasm \
  -l "$CIRCOMLIB/circuits" -o "$OUT" >/dev/null
node "${F}_js/generate_witness.js" "${F}_js/age_step3.wasm" \
  "$OUT/mia-input.json" "$F.wtns"
echo "mia-input.json: circom's witness is complete, every check holds"
echo "== snarkjs checks mum's proofs, with mum's keys"
t0=$(now)
v=$("$SNARKJS" groth16 verify "$OUT/groth16-vk.json" "$OUT/mia-public.json" \
  "$OUT/mia-groth16-proof.json" | strip | tail -1)
echo "Groth16: $v ($(took "$t0" "$(now)"))"
t0=$(now)
v=$("$SNARKJS" plonk verify "$OUT/plonk-vk.json" "$OUT/mia-public.json" \
  "$OUT/mia-plonk-proof.json" | strip | tail -1)
echo "PLONK:   $v ($(took "$t0" "$(now)"))"
echo "== snarkjs's own keys and proofs, checked by mum"
nice -n 10 "$SNARKJS" groth16 setup "$F.r1cs" "$P14" "$F-sj0.zkey" >/dev/null
echo "ch15 door" | "$SNARKJS" zkey contribute "$F-sj0.zkey" "$F-sj.zkey" \
  --name=ch15 >/dev/null
"$SNARKJS" zkey export verificationkey "$F-sj.zkey" "$F-sj-vk.json" >/dev/null
t0=$(now)
"$SNARKJS" groth16 prove "$F-sj.zkey" "$F.wtns" "$F-sj-proof.json" \
  "$F-sj-public.json"
echo "snarkjs Groth16 proof of Mia's age: $(took "$t0" "$(now)")"
if python3 -c "import json,sys; a,b=(json.load(open(f)) for f in sys.argv[1:])
sys.exit(a != b)" "$F-sj-public.json" "$OUT/mia-public.json"; then
  echo "its public numbers: the same four as mum's"
else
  echo "its public numbers differ from mum's"; exit 1
fi
echo "mum checks it:"
"$MUM" groth16 verify "$F-sj-vk.json" "$F-sj-public.json" "$F-sj-proof.json" |
  tail -3
nice -n 10 "$SNARKJS" plonk setup "$F.r1cs" "$P15" "$F-plonk.zkey" >/dev/null
"$SNARKJS" zkey export verificationkey "$F-plonk.zkey" "$F-plonk-vk.json" \
  >/dev/null
t0=$(now)
"$SNARKJS" plonk prove "$F-plonk.zkey" "$F.wtns" "$F-plonk-proof.json" \
  "$F-plonk-public.json"
echo "snarkjs PLONK proof of Mia's age: $(took "$t0" "$(now)")"
echo "mum checks it:"
"$MUM" plonk verify "$F-plonk-vk.json" "$F-plonk-public.json" \
  "$F-plonk-proof.json" | tail -3
