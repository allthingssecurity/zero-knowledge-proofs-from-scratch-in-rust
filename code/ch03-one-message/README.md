# Chapter 3: one message instead of a conversation

- `proof.txt`: Peggy's login proof as `mum proof --save` writes it (seed
  20261210): the user name, the server's session number, y, t and s in
  hexadecimal. `byhand.py` checks these bytes with Python's own whole
  numbers, and `mum/tests/ch03_yourturn.rs` checks them with mum.
- `answers/`: answers to the chapter's "Your turn" (try them first);
  `mum/tests/ch03_yourturn.rs` checks them.
- `byhand.py`: every number the chapter works by hand, recomputed by python3
  (standard library only), plus RFC 7919's 2048-bit clock rebuilt from its
  formula and tested for primes, and the proof in `proof.txt` checked.
  Optional for the reader.
- `run.sh`: for verifiers; rebuilds mum, reruns byhand.py, every run the
  chapter quotes and the answers into `results/raw/ch03-*.txt`, and checks
  the seeded numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- clock
    cargo run -q --release -- schnorr
    cargo run -q --release -- forge
    cargo run -q --release -- login
    cargo run -q --release -- proof --repeat 11
    cargo run -q --release --example ch03_yourturn

`mum login` writes the server's log to `code/lab/out/ch03/server.log`.
`--seed N` replays a run with other coins (the proof then differs from
`proof.txt`).
