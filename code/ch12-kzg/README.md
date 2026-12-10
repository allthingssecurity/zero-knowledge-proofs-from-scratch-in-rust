# Chapter 12: committing to a whole polynomial (KZG)

- `byhand.py`: every number the chapter works by hand (the seal, the
  opening at the hour 8 and its division, the two hands, the lie, two
  curves with one receipt, the sizes, the "Your turn" answers) on chapter
  8's 67-hour curve, recomputed by python3 (standard library only; the toy
  curve and pairing come from chapter 11's `byhand.py`). Optional for the
  reader. With `--referee FILE PTAU` it is a second calculator for mum's
  BN254 run: it reads the powers from the .ptau file itself, works out the
  commitment and the receipt again, and checks the pairing equation with
  chapter 9's Python pairing.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answers, which
  `mum/tests/ch12_yourturn.rs` checks.
- `run.sh`: for verifiers; reruns everything into `results/raw/ch12-*.txt`,
  including the referee's tests against arkworks's own KZG
  (`code/referee/tests/ch12_kzg.rs`), and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- kzg hand
    cargo run -q --release -- kzg run lab/ptau/powersOfTau28_hez_final_12.ptau --out lab/out/ch12
    python3 ch12-kzg/byhand.py --referee lab/out/ch12/kzg-open.txt lab/ptau/powersOfTau28_hez_final_12.ptau
    sh tools/mum-check.sh --referee
    cargo run -q --release -- kzg sudoku lab/ptau/powersOfTau28_hez_final_12.ptau
    cargo run -q --release -- kzg times lab/ptau/powersOfTau28_hez_final_12.ptau --runs 3
    cargo run -q --release --example ch12_yourturn

KZG is `mum/src/kzg.rs` (commit, divide, open, verify, batch_open,
batch_verify, and the toy version); the commands are `mum/src/kzg_cmd.rs`;
the setup is read by chapter 11's `mum/src/ptau.rs`. `kzg run` takes
`--degree D` and `--seed S`. The curves in these runs come from a seed so
the book's numbers repeat; nothing here is secret.
