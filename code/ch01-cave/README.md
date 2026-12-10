# Chapter 1: the cave and the magic door

- `sudoku.txt`: Peggy's puzzle (24 givens, exactly one solution). Later
  chapters reuse it.
- `peggy.txt`: her solution, the secret.
- `stuck.txt`, `split.txt`: a cheating Peggy's grid with two cells where no
  digit fits, first with three equal cards per cell, then with the cards on
  those two cells split (7, 7, 2 and 2, 2, 7).
- `answers/`: answers to the chapter's "Your turn" (section 1.11), checked
  by `mum/tests/ch01_answers.rs`. Try the exercises first.
- `byhand.py`: every number the chapter works by hand, recomputed by python3
  (standard library only). Optional for the reader.
- `run.sh`: for verifiers; rebuilds mum, reruns byhand.py and every run the
  chapter quotes into `results/raw/ch01-*.txt`, and checks the seeded counts.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- cave
    cargo run -q --release -- cave --trials 104857600
    cargo run -q --release -- cards
    cargo run -q --release -- cards --trials 900000
    cargo run -q --release --example ch01_check_vs_solve
    cargo run -q --release --example ch01_yourturn

`--seed N` replays the game with other coins.
