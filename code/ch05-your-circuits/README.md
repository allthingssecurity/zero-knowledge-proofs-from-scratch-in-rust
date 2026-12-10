# Chapter 5: writing your own circuits

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only). Optional for the reader.
- `bits8.circom`, `lessthan32.circom`, `iszero.circom`, `select.circom`:
  circomlib's Num2Bits(8), LessThan(32), IsZero and Mux1, each alone.
  `factor.circom` and `between.circom`: two of the reader's circuits
  written with them (the third, x^3 + x + 5 = 35, is chapter 4's
  `cubic.circom`). circom and circomlib are GPL-3.0: run, never copied
  into mum.
- `circom.sh`: compiles them with the pinned circom, makes circom's
  witness with Node.js, and has mum compare (`mum circuit referee`): row
  and wire counts, every value of mum's wires (found in circom's witness
  by name), and both sets of rows on circom's witness.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answers, which
  `mum/tests/ch05_yourturn.rs` checks.
- `run.sh`: for verifiers; reruns everything into
  `results/raw/ch05-*.txt` and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- circuit toolbox
    cargo run -q --release -- circuit claims
    sh ch05-your-circuits/circom.sh
    cargo run -q --release -- circuit lie
    cargo run -q --release -- circuit between
    cargo run -q --release --example ch05_yourturn

The toolbox is `mum/src/toolbox.rs`; the claims are `mum/src/claims.rs`.
`circom.sh` writes its files to `code/lab/out/ch05/`.
