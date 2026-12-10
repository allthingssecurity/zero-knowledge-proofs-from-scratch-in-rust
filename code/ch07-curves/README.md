# Chapter 7: hiding numbers on a curve

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only), with its own few lines of curve
  arithmetic, sharing no code with mum. Optional for the reader. With
  `--vectors DIR` it runs go-ethereum's EIP-196 test files (bn256Add.json,
  bn256ScalarMul.json) through that Python code.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answers, which
  `mum/tests/ch07_yourturn.rs` checks with the three pencil answers.
- `run.sh`: for verifiers; reruns everything into
  `results/raw/ch07-*.txt` and checks the book's numbers. Needs the test
  files in `lab/vectors` (`sh lab/setup.sh vectors` once; they are
  go-ethereum's, LGPL, downloaded and never committed).

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- curve tiny
    cargo run -q --release -- curve hide
    cargo run -q --release -- curve bn254
    cargo run -q --release -- curve vectors lab/vectors
    cargo run -q --release -- curve anatomy
    cargo run -q --release --example ch07_yourturn

The curve is `mum/src/curve.rs`; EIP-196's byte rules and the test-file
reader are `mum/src/eip196.rs`. `referee/tests/ch07_g1.rs` compares mum's
EIP-196 addition and multiplication with arkworks
(`sh tools/mum-check.sh --referee`).
