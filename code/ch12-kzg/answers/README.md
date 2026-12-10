# Chapter 12, "Your turn": the answers

Try each exercise before reading on. `python3 ch12-kzg/byhand.py` prints
the pencil answers (the lines marked §12.13), and `mum/tests/ch12_yourturn.rs`
checks all three. Every number below is on chapter 8's 67-hour curve with
chapter 10's toolbox, s = 5: [1]P = (62, 65), [s]P = (17, 21),
[s^2]P = (64, 29), and hidden numbers count on the 17-hour clock.

## 1. Seal and open 2x + 3, by hand

**The seal.** f(x) = 2x + 3 has two coefficients, so Peggy needs only
[1]P and [s]P: 2 × [s]P + 3 × [1]P. In hidden numbers that is
2 × 5 + 3 × 1 = 13, so the seal is [13]P = (21, 61). Check it the long way:
f(5) = 2 × 5 + 3 = 13.

**The opening at the hour 4.** f(4) = 2 × 4 + 3 = 11. Then
f(x) − 11 = 2x + 3 − 11 = 2x − 8, and 2x − 8 = 2 × (x − 4): one round of
division, quotient 2, remainder 0. The quotient is the plain number 2, so
the receipt is 2 × [1]P = [2]P = (36, 44).

**Victor's check.** e([f(s)] − [y], [1]P) = e(receipt, [s]P − [z]P).

- Left: [13]P − [11]P = [2]P, paired with [1]P: 2 × 1 = 2 notches.
- Right: [s]P − [4]P = [5 − 4]P = [1]P, paired with the receipt [2]P:
  2 × 1 = 2 notches.

Both hands are 41 + 14i: accepted. A wrong value, say 12, makes the left
side [1]P, one notch (50 + 39i), and the check fails.

## 2. Your own curve, opened and checked in Rust

`mine.rs` holds one answer: the curve x^3 + 2x^2 + 3x + 4, an `open` that
divides by (x − z) with `kzg::divide` and seals the quotient with
`kzg::commit`, and a `check` that makes the one product of two pairings:

    e(C − [y]G1 + z·W, [1]G2) · e(−W, [s]G2) = 1

The example opens your curve at three hours from a seed, checks each
opening with mum's `kzg::verify` and with your check, and then gives your
check three wrong claims: the value plus 1, another hour's opening, and an
opening of another curve. A check that says yes to any of them is
refused.

    $ cargo run -q --release --example ch12_yourturn -- --answers
    2 right: your curve of degree 3 opened at three hours, and your check catches three wrong claims

## 3. What if the hour z is s itself?

The prediction: Victor's right-hand point is [s]P − [z]P = [s − z]P, and
with z = s that is [0]P, the point O. A pairing with O never turns the
hand: e(anything, O) = 1. So the right side is the same, 1, for **every**
receipt: the receipt stops mattering. On the toy, with A(x) = 10x^2 + 10x
and z = 5, all 17 points [0]P to [16]P pass as receipts.

The check does still pin the value: the left side is [A(5) − y]P, and its
hand is 1 only when y = A(5) = 11. So at z = s the check is no longer about
a receipt at all; it compares the seal with [y]P directly.

Why does that matter, and why can it not happen in practice? The receipt
is unforgeable at every other hour because a forger would need
(A(s) − y) / (s − z), a number that needs s; at z = s that formula divides
by 0, and the receipt is not needed. So the hour z = s is the one hour where
the receipt carries no proof, and finding it means finding s, the secret
the ceremony of chapter 11 destroyed. Whoever knows s can forge a receipt
at every other hour. On the toy anyone can walk P's 17 steps and see that
[s]P = (17, 21) is [5]P; on BN254 nobody knows how to find s from [s]G1, and
a random z equals s about once in 2^254 tries.
