# Chapter 13: PLONK, one setup for every puzzle

- `prove.sh cubic|sudoku9|between`: circom turns the circuit into rows and
  writes Peggy's witness; mum makes the PLONK key from the circuit and the
  Hermez file (2^8 for the cubic and between, 2^12 for the Sudoku), proves
  and checks; snarkjs checks mum's proof with mum's key; snarkjs makes its
  own key and proof from the same Hermez file and mum checks them; then
  both programs print the hash numbers (beta, gamma, alpha, xi, the five
  v's, u) and the verifier's working for both proofs, and the lines are
  compared; last, a wrong public number, refused by both. Scratch files go
  to `lab/out/ch13/` (snarkjs's Sudoku key is 59 MB, so it is made here,
  never kept in git).
- `chain.sh`: snarkjs's PLONK verifier contract, filled in with mum's key,
  on a local chain (anvil, 127.0.0.1 only), checking mum's proofs of the
  cubic and the Sudoku. After `prove.sh cubic` and `prove.sh sudoku9`.
- `times.sh`: mum and snarkjs side by side (setup, prove, verify).
- `byhand.py`: every number the chapter works by hand (the cubic as rows,
  the Sudoku's row count, the hours and seats on the 17-hour clock, the
  plan, Peggy's and the cheat's running products, the sizes, the
  "Your turn" pencil answers), recomputed by python3 (standard library
  only). Optional for the reader.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answers, which
  `mum/tests/ch13_yourturn.rs` checks.
- `run.sh`: for verifiers; reruns everything into `results/raw/ch13-*.txt`
  and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- plonk hand
    sh ch13-plonk/prove.sh cubic
    sh ch13-plonk/prove.sh sudoku9
    sh ch13-plonk/prove.sh between
    cargo run -q --release -- plonk cheat lab/out/ch13/cubic.r1cs lab/ptau/powersOfTau28_hez_final_08.ptau lab/out/ch13/cubic-vk.json lab/out/ch13/cheat-proof.json lab/out/ch13/cheat-public.json
    cargo run -q --release -- plonk anatomy lab/out/ch13/cubic-vk.json lab/out/ch13/cubic-public.json lab/out/ch13/cubic-proof.json
    sh ch13-plonk/chain.sh
    nice bash ch13-plonk/times.sh
    cargo run -q --release --example ch13_yourturn

PLONK is `mum/src/plonk/`: `gates.rs` (R1CS rows into PLONK rows, the
seats, the plan, the running product), `domain.rs` (the rows' hours and the
fast change between values and coefficients), `keccak.rs` and
`transcript.rs` (the hash numbers, in snarkjs's order), `prove.rs` (the
five rounds), `verify.rs` (Victor's check), `files.rs` (snarkjs's JSON and
the 768 bytes) and `toy.rs` (the 17-hour clock). The commands are
`mum/src/plonk_cmd.rs`. The setup file is read by chapter 11's `ptau.rs`
and used through chapter 12's `kzg.rs`. `prove` and `cheat` take
`--seed S` so the book's numbers repeat; without it Peggy's blinding
numbers are random. Nothing here is secret: the PLONK key is worked out
from the circuit and the public file. No snarkjs code is copied: mum's
PLONK is written from the PLONK paper (ePrint 2019/953) and checked
against snarkjs's output.
