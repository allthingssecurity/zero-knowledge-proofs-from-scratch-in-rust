# Chapter 9: the real pairing

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only). It also holds a second BN254 pairing,
  sharing no code with mum and built another way: one flat kind of
  12-part number (polynomials in w, w^12 = 18·w^6 - 82) instead of mum's
  floors, following the logic of py_ecc's bn128 (MIT), rewritten. With
  `--vectors lab/vectors` it runs the 14 published pairing cases. Optional
  for the reader.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answers, which
  `mum/tests/ch09_yourturn.rs` checks with the pencil answer.
- `run.sh`: for verifiers; reruns everything into
  `results/raw/ch09-*.txt`, including the referee's tests against
  arkworks (`code/referee/tests/ch09_pairing.rs`), and checks the book's
  numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- bn254 floors
    cargo run -q --release -- bn254 pairing
    cargo run -q --release -- bn254 vectors lab/vectors
    cargo run -q --release -- bn254 anatomy
    cargo run -q --release -- bn254 dark
    cargo run -q --release --example ch09_yourturn

The pairing is `mum/src/bn254/`: `fp.rs` (the clock), `fp2.rs`, `g2.rs`,
`fp6.rs`, `fp12.rs`, `pairing.rs` and `eip197.rs`. It is plain, slow and
not constant-time on purpose: it is for learning only.
