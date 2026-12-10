#!/bin/sh
# Chapter 15: the age circuit's rows, step by step, in circom (with
# circomlib's EdDSAPoseidonVerifier, GPL-3.0: used, never copied into
# mum) and in mum; then snarkjs counts step 3's PLONK rows.
#   sh ch15-age-proof/counts.sh
# Run from the `code` folder. Needs circom, Node.js with snarkjs and the
# Hermez 2^15 file (sh lab/setup.sh node circom ptau).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch15"
mkdir -p "$OUT"
cd "$CODE"
[ -x "$SNARKJS" ] && command -v circom >/dev/null ||
  sh lab/setup.sh node circom ptau
strip() { sed 's/\x1b\[[0-9;]*m//g'; }   # snarkjs colours even into a pipe
for s in 1 2 3; do
  case $s in
    1) what="the signature on a public M" ;;
    2) what="+ M = Poseidon(3 fields), born before" ;;
    3) what="+ holder secret, the door's nonce" ;;
  esac
  printf "circom step %s, %-40s " "$s" "$what"
  # circom's file holds both kinds of row: products and plain sums
  nice -n 10 circom "ch15-age-proof/age_step$s.circom" --r1cs --wasm \
    -l "$CIRCOMLIB/circuits" -o "$OUT" | strip | awk '
      /^non-linear constraints:/ { n = $3 }
      /^linear constraints:/ { l = $3 }
      END { printf "%d rows (%d products + %d sums)\n", n + l, n, l }'
done
printf "snarkjs plonk setup age_step3.r1cs: "
nice -n 10 "$SNARKJS" plonk setup "$OUT/age_step3.r1cs" \
  "$PTAU_DIR/powersOfTau28_hez_final_15.ptau" "$OUT/age_step3-plonk.zkey" |
  strip | sed -n 's/.*Plonk constraints: \([0-9]*\).*/\1 PLONK rows/p'
nice -n 19 cargo build -q --release -j 2 --bin mum
"$CODE/target/release/mum" age rows
