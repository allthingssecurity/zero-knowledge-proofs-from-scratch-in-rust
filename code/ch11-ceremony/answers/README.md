# Chapter 11, "Your turn": answers

Try each exercise first. `python3 ch11-ceremony/byhand.py` prints the
pencil numbers (the lines marked `§11.12`); `mum/tests/ch11_yourturn.rs`
checks every answer here, and
`cargo run -q --release --example ch11_yourturn -- --answers` runs the Rust
ones.

## 1. A fourth person, by hand

After Chen the G1 list is [1]P, [5]P, [8]P and the G2 list [1]P, [5]P, on
the 67-hour curve with P = (62, 65); hidden numbers count on the 17-hour
clock. Dev's secret is 4, so he multiplies by 1, 4 and 4 × 4 = 16.

1. [s^0]: 1 × 1 = 1, so [1]P = (62, 65).
2. [s^1]: 5 × 4 = 20 = 17 + 3, so [3]P = (9, 1).
3. [s^2]: 8 × 16 = 128 = 7 × 17 + 9, so [9]P = (64, 38).
4. His G2 list: [1]P, [3]P. His point for the check: [4]P = (21, 6).

The checks of section 11.3:

- Check 1, his step: e(new [s], [1]P) = e([3]P, [1]P) turns 3 notches;
  e(old [s], his [4]P) = e([5]P, [4]P) turns 5 × 4 = 20 notches, which is
  3 on the clock. Both hands are 30 + 21i.
- Check 2, his list: e([3]P, [3]P) turns 3 × 3 = 9 notches; e([9]P, [1]P)
  turns 9. Both hands are 40 + 3i.
- Check 3, G1 and G2 agree: e([3]P, [1]P) and e([1]P, [3]P), both 3
  notches.

The setup's secret is now 2 × 3 × 15 × 4 = 360 = 21 × 17 + 3, so s = 3,
and the list is the toolbox for s = 3 (3 × 3 = 9). Nobody knows it: each
of the four knows one factor, and the product needs all four.

## 2. Your own step

In Rust, `answers/mine.rs`, `contribution`:

- draws the three numbers (t for s, and one each for alpha and beta) with
  `Dice::System`, the system's random bytes;
- calls `ceremony::contribute` on the list, which multiplies [s^i] by t^i
  and the alpha and beta lists the same way, and returns the new list and
  the record ([t]G2, [a]G2, [b]G2);
- returns, and the numbers go out of scope with it: nothing writes them
  down.

Why not a seed? The book's own runs use seeds so that their numbers
repeat, and that means anyone who reads the script knows them. A number
someone else can work out is no secret, and a step made with it adds no
padlock: the door opens without it. The example also refuses a number of
1, since multiplying by 1 changes nothing.

`cargo run -q --release --example ch11_yourturn -- --answers` prints

    2 right: your step passes every check, and s is now the product of four people's numbers

The example checks your step as section 11.3 does: the step multiplied
the old [s], [alpha] and [beta] by the numbers in your record, and the
new lists still line up and agree.

**On the command line instead.** `sh ch11-ceremony/interop.sh` leaves
snarkjs's three-person ceremony in `lab/out/ch11/interop/pot3.ptau`. From
the `code` folder, add yourself as the fourth person and check the longer
chain both ways:

    lab/node/node_modules/.bin/snarkjs powersoftau contribute \
        lab/out/ch11/interop/pot3.ptau lab/out/ch11/interop/pot4.ptau \
        --name="the reader" -e="some words only you know"
    cargo run -q --release -- ptau check lab/out/ch11/interop/pot4.ptau
    lab/node/node_modules/.bin/snarkjs powersoftau verify lab/out/ch11/interop/pot4.ptau

mum reports `[s] and [beta] times the person's number: 4 of 4`, and
snarkjs lists `Contribution #4: the reader` and ends with
`Powers of Tau Ok!`. snarkjs mixes your words with fresh random bytes from
the system, so even someone who guesses the words cannot redo your step.

## 3. Spot the cheat

After Asha the lists are [1]P, [2]P, [4]P and [1]P, [2]P. Lazy Ben
multiplies the G1 list by 3 (and 9) as he should, so it becomes [1]P,
[6]P, [2]P, but the G2 list by 4, so it becomes [1]P, [8]P. His record
shows [3]P.

- Check 1, his step, in G1: e([6]P, [1]P) turns 6 notches; e([2]P, [3]P)
  turns 2 × 3 = 6. Both 57 + 54i: he passes.
- Check 2, the G1 list on its own: e([6]P, [6]P) turns 36, which is 2;
  e([2]P, [1]P) turns 2. Both 41 + 14i: he passes. The G1 list is a
  perfectly good list for s = 6.
- Check 3, G1 and G2 agree: e([6]P, [1]P) turns 6 notches, 57 + 54i;
  e([1]P, [8]P) turns 8, 40 + 64i. Different: caught.

So the check that catches him is the one comparing the two lists, and it
is one pairing check: e([s]G1, [1]G2) = e([1]G1, [s]G2). In Rust, `agrees`
in `answers/mine.rs` asks exactly that with `ceremony::same`, on the
second point of each list. The example builds Ben's cheat at real size and
prints

    3 right: the book's list passes, Ben's cheat is caught

(mum's own `check_powers` would catch Ben twice: at real size it checks
that the G1 list lines up by pairing it with [s] from the G2 list, which
is Ben's 8, so the G1 lines fail too.)

Why does the cheat matter? Groth16's proof pairs G1 points with G2
points. If the two lists hide different secrets, the keys built from
them do not fit together, and Peggy's proofs, even true ones, fail
Victor's check.
