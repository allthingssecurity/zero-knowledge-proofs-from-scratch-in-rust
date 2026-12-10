#!/bin/bash
# Chapter 10's times: mum and snarkjs on the same machine, the same
# circuits (the cubic and Peggy's 9-by-9 Sudoku), wall clock of each whole
# command, as a reader would run it. Release build, niced; median, min and
# max of a few runs (3 for the slow ones, 5 for the rest).
#   nice bash ch10-groth16/times.sh
# Run from the `code` folder, after prove.sh cubic and prove.sh sudoku9.
# About eight minutes on the Mac (mum's Sudoku setup and proof dominate).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch10"
cd "$CODE"
MUM="$CODE/target/release/mum"
TIMEFORMAT=%R
# runs N LABEL CMD...: time CMD N times, print median, min and max
runs() {
  local n=$1 label=$2 t list=()
  shift 2
  for _ in $(seq "$n"); do
    t=$( { time "$@" >/dev/null 2>&1; } 2>&1 )
    list+=("$t")
  done
  printf '%s\n' "${list[@]}" | sort -n | awk -v l="$label" -v n="$n" '
    { v[NR] = $1 }
    END { printf "  %-37s %6.2f s  (min %.2f, max %.2f, %d runs)\n",
          l, v[int((n + 1) / 2)], v[1], v[n], n }'
}
for c in cubic sudoku9; do
  f="$OUT/$c"
  [ "$c" = cubic ] && { slow=5; ptau=08; } || { slow=3; ptau=11; }
  p="$PTAU_DIR/powersOfTau28_hez_final_$ptau.ptau"
  echo "$c:"
  runs "$slow" "mum setup" "$MUM" groth16 setup "$f.r1cs" "$f-t.pk" \
    "$f-t-vk.json" --seed "$FIXED_SEED"
  runs "$slow" "mum prove" "$MUM" groth16 prove "$f.pk" "$f.r1cs" \
    "$f.wtns" "$f-t-proof.json" "$f-t-public.json" --seed "$FIXED_SEED"
  runs 5 "mum verify" "$MUM" groth16 verify "$f-vk.json" "$f-public.json" \
    "$f-proof.json"
  setup_sj() {
    "$SNARKJS" groth16 setup "$f.r1cs" "$p" "$f-t0.zkey" &&
      echo "ch10" | "$SNARKJS" zkey contribute "$f-t0.zkey" "$f-t.zkey" \
        --name=ch10
  }
  runs "$slow" "snarkjs setup (and one contribution)" setup_sj
  runs "$slow" "snarkjs prove" "$SNARKJS" groth16 prove "$f-sj.zkey" \
    "$f.wtns" "$f-t-proof.json" "$f-t-public.json"
  runs 5 "snarkjs verify" "$SNARKJS" groth16 verify "$f-sj-vk.json" \
    "$f-sj-public.json" "$f-sj-proof.json"
  runs 5 "node alone (start, nothing to do)" node -e 0
done
