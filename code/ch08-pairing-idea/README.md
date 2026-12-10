# Chapter 8: multiplying in the dark, the idea of a pairing

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only), with its own two-part numbers, curve
  arithmetic and pairing, sharing no code with mum. Its pairing walks P one
  step at a time, where mum goes through r's bits, so the two agree only if
  both are right. With `--table P` it prints every e([a]P, [b]P) on the
  p-hour toy curve in the format of `mum pairing table P`. Optional for the
  reader.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answer, which
  `mum/tests/ch08_yourturn.rs` checks with the three pencil answers.
- `run.sh`: for verifiers; reruns everything into
  `results/raw/ch08-*.txt`, compares mum and `byhand.py` on every pair of
  the four toy curves, and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- pairing tiny
    cargo run -q --release -- pairing check
    cargo run -q --release -- pairing tiny --p 59 --a 2 --b 3
    cargo run -q --release -- pairing anatomy
    cargo run -q --release -- pairing wall
    cargo run -q --release --example ch08_yourturn

`mum pairing tiny` takes `--p 11`, `23`, `59` or `67` and any `--a A --b B`
to play with; `mum pairing all` checks all four curves on every pair. The
toy pairing is `mum/src/toypairing.rs`. It uses small numbers on purpose
and hides nothing: it is for learning only.
