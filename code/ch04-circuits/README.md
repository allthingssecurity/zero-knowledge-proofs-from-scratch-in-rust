# Chapter 4: turning a puzzle into equations

- `cubic.circom`, `sudoku.circom`, `sudoku4.circom`, `sudoku9.circom`: the
  chapter's circuits written in circom, the referee. `sudoku.circom` holds
  the checker for any size; the other two pick the 4 × 4 and the 9 × 9.
  circom is GPL-3.0 and is only run, never copied into mum.
- `circom.sh`: compiles the three circuits with the pinned circom, makes
  circom's witness for Peggy's input with Node.js, and has mum compare the
  rows, the wire counts and every wire value (`mum circuit compare`).
- `swapped.txt`, `unfinished.txt`: two wrong grids for `mum circuit wrong`
  (with chapter 1's `stuck.txt`).
- `xsudoku.txt`, `xsudoku-solution.txt`: a diagonal Sudoku and its
  solution, for exercise 3 of "Your turn".
- `answers/`: answers to "Your turn" (try them first);
  `mum/tests/ch04_yourturn.rs` checks them.
- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only). Optional for the reader.
- `run.sh`: for verifiers; reruns everything into `results/raw/ch04-*.txt`
  and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- circuit cubic
    cargo run -q --release -- circuit sudoku
    cargo run -q --release -- circuit wrong
    sh lab/setup.sh circom        # once: circom 2.2.3 into lab/bin
    sh ch04-circuits/circom.sh
    cargo run -q --release -- circuit anatomy
    cargo run -q --release --example ch04_yourturn

`circom.sh` writes its files to `code/lab/out/ch04/`. To run circom by
hand, put the lab's tools first on your PATH: in zsh (the Mac's shell)
`. lab/env.sh`; in bash, `BOOK=$(cd .. && pwd) . lab/env.sh`.
