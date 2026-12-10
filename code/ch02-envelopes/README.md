# Chapter 2: sealed envelopes

- `australia.txt`, `australia-peggy.txt`: Australia's eight states and
  territories as a map (one line per land border), and Peggy's colouring
  with three colours, her secret.
- `nevada.txt`, `nevada-cheat.txt`: Nevada and its five neighbours, a map no
  three colours can colour, and a cheat's colouring with one bad border.
- `mini.txt`, `mini-peggy.txt`: a 4 × 4 mini Sudoku (5 givens, one solution)
  and Peggy's solution. The 9 × 9 puzzle is chapter 1's `sudoku.txt`.
- `answers/`: answers to the chapter's "Your turn" (try them first), with
  the working in `answers/README.md`; `mum/tests/ch02_yourturn.rs` checks
  them. `answers/open.rs` is exercise 1 in Rust: copy it to
  `mum/examples/open.rs` and run `cargo run -q --release --example open`.
- `byhand.py`: every number the chapter works by hand, recomputed by python3
  (standard library only). Optional for the reader.
- `run.sh`: for verifiers; rebuilds mum, reruns byhand.py, every run the
  chapter quotes and the answers into `results/raw/ch02-*.txt`, and checks
  the seeded numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- envelope
    cargo run -q --release -- colour
    cargo run -q --release -- colour --trials 100000
    cargo run -q --release -- colour --fake 60000
    cargo run -q --release -- sudoku
    cargo run -q --release --example ch02_yourturn

`--seed N` replays a run with other coins; `sudoku --repeat N` times the
9 × 9 proof N times.
