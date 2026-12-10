# Chapter 11: the ceremony

- `byhand.py`: every number the chapter works by hand (Asha's, Ben's and
  Chen's steps on chapter 8's 67-hour curve and their pairing checks, the
  mixed check, the 2^28 hashing behind snarkjs's 26 minutes, the .ptau
  file sizes), recomputed by python3 (standard library only). Optional
  for the reader.
- `interop.sh`: snarkjs makes a three-person ceremony and checks it; mum
  reads it (`mum ptau show`, `mum ptau check`); then Groth16 keys for the
  4-by-4 Sudoku both ways: mum's phase 2 and proof, which snarkjs accepts,
  and snarkjs's phase 2 and proof, which mum accepts. mum reads .ptau
  files and does not write them.
- `wrong4.txt`: a 4-by-4 puzzle with no solution, for the forger.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answers, which
  `mum/tests/ch11_yourturn.rs` checks.
- `run.sh`: for verifiers; reruns everything into `results/raw/ch11-*.txt`,
  including the referee's tests against arkworks
  (`code/referee/tests/ch11_ceremony.rs`), and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- ceremony hand
    cargo run -q --release -- ceremony run --out lab/out/ch11
    sh ch11-ceremony/interop.sh
    cargo run -q --release -- ptau check lab/ptau/powersOfTau28_hez_final_08.ptau
    cargo run -q --release -- ptau show lab/ptau/powersOfTau28_hez_final_08.ptau
    cargo run -q --release --example ch11_yourturn

`ceremony run --from FILE.ptau` takes phase 1 from a .ptau file (the
Hermez file, or the one `interop.sh` makes) instead of three people of
its own. The ceremony is `mum/src/ceremony.rs`; the file reader is
`mum/src/ptau.rs`. The people's numbers in these runs are seeded so the
book's numbers repeat, which means they are no secret: never use these
keys for anything real.
