# Chapter 15: Mia at the club door again

Mia proves "over 18, says an issuer the door trusts" and nothing else: an
issuer signs a short card of numbers with EdDSA-Poseidon on Baby Jubjub,
and a circuit checks that signature, the birth date against the cutoff,
Mia's own secret and the door's fresh nonce. Proved with Groth16 (keys
from the Hermez 2^14 file) and PLONK (2^15).

- `byhand.py`: the chapter's by-hand numbers (a signature on chapter 7's
  tiny curve, Baby Jubjub's sizes, the salt, the rows by step, the bytes
  the door receives, the "Your turn" pencil answers), worked again in
  Python.
- `age_step1.circom`, `age_step2.circom`, `age_step3.circom`: the circuit
  in three steps, with circomlib's `EdDSAPoseidonVerifier`, `Poseidon` and
  `LessThan` (GPL-3.0, used, never copied into mum).
- `counts.sh`: circom's rows for the three steps, snarkjs's PLONK rows for
  step 3, and mum's rows by step and by part.
- `referee.sh`: after `mum age run`, circom's witness from Mia's numbers,
  snarkjs checking mum's two proofs, and mum checking snarkjs's two.
- `run.sh`: everything above, into `results/raw/ch15-*.txt`.
- `answers/`: the "Your turn" answers, checked by `mum/tests/ch15_yourturn.rs`.

From the `code` folder (the first line fetches the Hermez 2^14 and 2^15
files, 56 MB, once):

    sh lab/setup.sh ptau
    cargo run -q --release -- age vectors
    sh ch15-age-proof/counts.sh
    cargo run -q --release -- age run lab/ptau/powersOfTau28_hez_final_14.ptau lab/ptau/powersOfTau28_hez_final_15.ptau lab/out/ch15
    sh ch15-age-proof/referee.sh
    cargo run -q --release -- age anatomy lab/out/ch15
    cargo run -q --release -- age mine 19950620 Sam lab/out/ch15
    cargo run -q --release --example ch15_yourturn

`age run` takes about 25 minutes on an Apple M4 Pro: mum's PLONK key and
proof are the slow part (snarkjs proves the same circuit in under a
second with Groth16). The proving key it writes (`groth16-pk.bin`) is what
`age mine` uses.
