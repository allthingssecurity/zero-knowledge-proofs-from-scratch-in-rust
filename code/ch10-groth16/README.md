# Chapter 10: Groth16, the 200-byte proof

- `byhand.py`: every number the chapter works by hand (the tiny Groth16
  on chapter 8's 67-hour curve: the waste, each wire's pieces, Peggy's
  A, B and C, Victor's check, the masks), recomputed by python3
  (standard library only). Optional for the reader.
- `prove.sh NAME` (NAME = cubic, sudoku9, sudoku4 or between): circom
  turns the circuit into rows and makes Peggy's witness; mum runs the
  setup, proves and checks; snarkjs checks mum's proof with mum's key;
  then snarkjs makes its own setup and proof, and mum checks those.
- `forge.sh`: the wall. With the waste that `prove.sh sudoku9` kept, mum
  proves `wrong-puzzle.txt` (two 3s in row 1, no solution), and both mum
  and snarkjs accept.
- `chain.sh`: the verifier contract snarkjs exports, filled with mum's
  key, on a local chain (anvil on 127.0.0.1 only, no network, no money):
  `true` for mum's proofs, `false` with a public number changed.
- `times.sh`: mum and snarkjs timed on the same machine (bash).
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answer, which
  `mum/tests/ch10_yourturn.rs` checks.
- `run.sh`: for verifiers; reruns everything into `results/raw/ch10-*.txt`,
  including the referee's tests against arkworks
  (`code/referee/tests/ch10_groth16.rs`), and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- groth16 tiny
    cargo run -q --release -- groth16 masks
    sh ch10-groth16/prove.sh cubic
    sh ch10-groth16/prove.sh sudoku9
    cargo run -q --release -- groth16 anatomy lab/out/ch10/sudoku9-vk.json \
        lab/out/ch10/sudoku9-public.json lab/out/ch10/sudoku9-proof.json
    sh ch10-groth16/forge.sh
    sh ch10-groth16/chain.sh
    cargo run -q --release --example ch10_yourturn

Groth16 is `mum/src/groth16.rs` (setup, prove, verify, forge) and
`mum/src/keyfiles.rs` with `mum/src/json.rs` (snarkjs's three JSON files
and mum's own key file); circom's `.r1cs` and `.wtns` are read by
`mum/src/circom.rs` from chapter 4. It is plain, slow and not
constant-time on purpose: it is for learning only. The setups in these
scripts are seeded so the book's numbers repeat, which means their toxic
waste is no secret at all: never use them for anything real.
