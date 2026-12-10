# Chapter 14: prove you're on the list without saying who

An anonymous members-only poll: a Merkle tree of members, Poseidon (made
here from the paper's recipe and checked against circomlib's test values),
a stub per member and poll (the nullifier), and the cost of SHA-256 inside
a proof.

- `byhand.py`: the chapter's by-hand numbers (the toy tree, Peggy's path,
  Mallory's climb and forgery, one toy Poseidon round, the stubs, the
  "Your turn" pencil answers), worked again in Python.
- `hash_sha256.circom`, `hash_poseidon.circom`: one hash of a pair each,
  with circomlib's circuits (GPL-3.0, used, never copied into mum).
- `membership.circom`: the membership circuit for 8 members, with
  circomlib's Poseidon and a small Merkle check written here.
- `counts.sh`: circom's row counts for the three circuits, and snarkjs's
  PLONK count for the membership circuit.
- `referee.sh`: after `mum poll run`, circom's witness from mum's ballot,
  snarkjs checking mum's ballots, and mum checking snarkjs's proof.
- `run.sh`: everything above, into `results/raw/ch14-*.txt`.
- `answers/`: the "Your turn" answers, checked by `mum/tests/ch14_yourturn.rs`.

From the `code` folder:

    cargo run -q --release -- poll hand
    cargo run -q --release -- poll poseidon lab/node/node_modules/circomlib/test/poseidoncircuit.js
    cargo run -q --release -- poll rows
    cargo run -q --release -- poll run lab/ptau/powersOfTau28_hez_final_12.ptau lab/out/ch14
    sh ch14-membership/referee.sh
    cargo run -q --release -- poll anatomy lab/out/ch14
    cargo run -q --release --example ch14_yourturn
