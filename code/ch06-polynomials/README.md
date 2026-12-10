# Chapter 6: polynomials, thousands of checks in one

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only). Optional for the reader. With
  `--referee FILE` it checks the curves mum saved for Peggy's 9-by-9 Sudoku
  with its own Python code: A, B and C through all 1,701 row totals, the
  division by Z redone from scratch, and Lagrange's formula and the
  one-point equation at 300 random hours.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answer, which
  `mum/tests/ch06_yourturn.rs` checks with the three pencil answers.
- `run.sh`: for verifiers; reruns everything into
  `results/raw/ch06-*.txt` and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- poly
    cargo run -q --release -- qap cubic
    cargo run -q --release -- qap sudoku --save lab/out/ch06/sudoku9-qap.txt
    python3 ch06-polynomials/byhand.py --referee lab/out/ch06/sudoku9-qap.txt
    cargo run -q --release -- qap wall
    cargo run -q --release --example ch06_yourturn

The polynomials are `mum/src/poly.rs`; rows to curves is `mum/src/qap.rs`.
