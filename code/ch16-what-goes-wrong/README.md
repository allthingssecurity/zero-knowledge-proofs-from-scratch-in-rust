# Chapter 16: What goes wrong, and the close

The field's real failures, each made to happen on the book's own circuits,
with the referees' verdicts: a circuit with a row left out (Leo's age proof
without "date < cutoff"; the mini Sudoku without one cell's range check), a
second-witness search on the 17-hour clock, a Groth16 setup that publishes
one point too many (the same kind of mistake as Zcash's 2018 counterfeiting
bug), and a PLONK transcript that leaves the public numbers out of its hash
(Frozen Heart).

- `byhand.py`: the chapter's by-hand numbers (the empty cell's range rows,
  the two-bit search, the leaked point on chapter 10's toy, the forged
  public number on chapter 13's toy, the "Your turn" pencil answers),
  worked again in Python.
- `referee.sh`: after the `mum flaws` runs, snarkjs on each proof: three
  accepted (the hole, the leak, Leo), one refused (the careless transcript).
- `run.sh`: everything, plus the arkworks test
  `referee/tests/ch16_flaws.rs`, into `results/raw/ch16-*.txt`.
- `answers/`: the "Your turn" answers, checked by
  `mum/tests/ch16_yourturn.rs`.

From the `code` folder:

    cargo run -q --release -- flaws leo lab/ptau/powersOfTau28_hez_final_14.ptau lab/out/ch16
    cargo run -q --release -- flaws sudoku lab/out/ch16
    cargo run -q --release -- flaws search
    cargo run -q --release -- flaws leak lab/out/ch16
    cargo run -q --release -- flaws weak lab/ptau/powersOfTau28_hez_final_08.ptau lab/out/ch16
    sh ch16-what-goes-wrong/referee.sh
    (cd referee && cargo test --release --test ch16_flaws)
    cargo run -q --release --example ch16_yourturn

`flaws leo` takes about three minutes on an Apple M4 Pro (mum's Groth16
keys and proof for 7,629 rows); the others take seconds. The arkworks
test (the hole and the leak, checked by arkworks's Groth16 verifier)
needs about a minute for its first build; `run.sh` builds it into
`target/referee` instead.

None of this belongs in a real system: the forgetful circuits, the leaky
setup and the careless transcript exist so that the chapter can show what
each mistake lets through, and what stops it.
