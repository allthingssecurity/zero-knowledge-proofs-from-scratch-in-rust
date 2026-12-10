#!/bin/sh
# Chapter 14: what a hash costs inside a proof. circom compiles three small
# circuits with circomlib's SHA-256 and Poseidon (GPL-3.0: used, never
# copied into mum) and the membership circuit, and prints their rows; then
# snarkjs counts the membership circuit's PLONK rows.
#   sh ch14-membership/counts.sh
# Run from the `code` folder. Needs circom, Node.js with snarkjs and the
# Hermez 2^12 file (sh lab/setup.sh node circom ptau).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch14"
mkdir -p "$OUT"
cd "$CODE"
[ -x "$SNARKJS" ] && command -v circom >/dev/null ||
  sh lab/setup.sh node circom ptau
strip() { sed 's/\x1b\[[0-9;]*m//g'; }   # snarkjs colours even into a pipe
for c in hash_sha256 hash_poseidon membership; do
  case $c in
    hash_sha256) what="SHA-256 of a pair (512 bits in, 256 out)" ;;
    hash_poseidon) what="Poseidon of a pair (2 numbers in, 1 out)" ;;
    membership) what="membership: 8 members, a stub and a vote" ;;
  esac
  echo "== $c.circom: $what"
  nice -n 10 circom "ch14-membership/$c.circom" --r1cs \
    -l "$CIRCOMLIB/circuits" -o "$OUT" | strip |
    grep -e "constraints:" -e "^wires"
done
for d in 4 10; do
  echo "== membership.circom with Membership($d): $((1 << d)) members"
  sed "s/Membership(3)/Membership($d)/" ch14-membership/membership.circom \
    > "$OUT/membership$d.circom"
  nice -n 10 circom "$OUT/membership$d.circom" --r1cs \
    -l "$CIRCOMLIB/circuits" -l ch14-membership -o "$OUT" | strip |
    grep -e "constraints:"
done
echo "== snarkjs plonk setup membership.r1cs (the Hermez 2^12 file)"
"$SNARKJS" plonk setup "$OUT/membership.r1cs" \
  "$PTAU_DIR/powersOfTau28_hez_final_12.ptau" "$OUT/membership-sj.zkey" |
  strip | grep "Plonk constraints"
