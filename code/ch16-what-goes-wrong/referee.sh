#!/bin/sh
# Chapter 16: snarkjs, as a second verifier, on the proofs `mum flaws`
# wrote. Three should pass and one should fail:
#   hole: the mini Sudoku circuit with r4c4's "1 to 4" rows forgotten, and
#         a grid with r4c4 empty (passes: the hole is in the circuit);
#   leak: Peggy's proof moved to wrong4.txt with one leaked setup point
#         (passes: the leak is in the setup);
#   leo:  chapter 15's age circuit with "date < cutoff" forgotten, Leo's
#         proof (passes, when `mum flaws leo` has run);
#   weak: a PLONK proof that only a careless transcript accepts (fails:
#         snarkjs hashes the public numbers).
#   sh ch16-what-goes-wrong/referee.sh   (after `mum flaws ... lab/out/ch16`)
# Run from the `code` folder.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch16"
[ -x "$SNARKJS" ] || sh "$CODE/lab/setup.sh" node
strip() { sed 's/\x1b\[[0-9;]*m//g'; }
for f in hole leak leo; do
  [ -f "$OUT/$f-proof.json" ] || continue
  v=$("$SNARKJS" groth16 verify "$OUT/$f-vk.json" "$OUT/$f-public.json" \
    "$OUT/$f-proof.json" | strip | tail -1)
  echo "$f (Groth16): $v"
done
v=$("$SNARKJS" plonk verify "$OUT/weak-vk.json" "$OUT/weak-public.json" \
  "$OUT/weak-proof.json" | strip | tail -1 || true)
echo "weak (PLONK): $v"
