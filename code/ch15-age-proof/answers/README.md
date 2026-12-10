# Chapter 15, "Your turn": the answers

Try each exercise before reading on. `python3 ch15-age-proof/byhand.py`
prints the pencil answers (the lines marked §15.12), `mum/tests/
ch15_yourturn.rs` checks exercises 1, 3 and 4, and `results/raw/
ch15-mine.txt` holds exercise 2's run with snarkjs's verdict.

## 1. The date check by hand

Chapter 5's less-than for 4-bit numbers: d = date + 16 − 12, five bits, and
the top bit (the 16-coin) says "not before". 

| date | d | in bits | top bit | answer |
|------|---|---------|---------|--------|
| 9  | 9 + 16 − 12 = 13 | 01101 | 0 | before the cutoff: passes |
| 14 | 14 + 16 − 12 = 18 | 10010 | 1 | not before: refused |
| 12 | 12 + 16 − 12 = 16 | 10000 | 1 | not before: refused |

The third is the cutoff day itself. "Before 12" does not include 12, which
is why the real cutoff is 20081211, the day after the last birthday that
qualifies.

With the real dates and a float of 2^32 = 4,294,967,296:

- Mia, 20070314: d = 20070314 + 4,294,967,296 − 20081211 = 4,294,956,399,
  below 2^32, so the top coin is missing, its bit is 0: she passes.
- Leo, 20090302: d = 20090302 + 4,294,967,296 − 20081211 = 4,294,976,387,
  at least 2^32, so the top bit is 1: refused. That is the one row of
  section 15.7's first cheat, "date < cutoff".

## 2. A card of your own

`results/raw/ch15-mine.txt` is the run for Sam, born 20 June 1995:
`mum age mine 19950620 Sam lab/out/ch15`. The issuer of section 15.7
signs Sam's card, every one of the 7,630 rows holds, and mum makes a
Groth16 proof with the key `mum age run` saved. `snarkjs groth16 verify`
with mum's verification key prints `OK!`: the proof was made from a card
snarkjs has never seen, by a prover that is not snarkjs.

With a date less than 18 years before 10 December 2026, the run stops at
the rows: one row fails, "date < cutoff", and mum makes no proof. A prover
cannot make a proof from rows that do not hold (chapter 10), so there is
nothing for snarkjs to check.

In Rust, any adult's date and a name in `my_card` passes: the answer in
`mine.rs` is Sam's.

## 3. An over-21 door

21 or older on 10 December 2026 means born on or before 10 December 2005,
so the cutoff is **20051211** ("born before 11 December 2005"). The example
checks it with the two people on either side of the line: born 20051210
gets in, born 20051211 does not.

The door needs neither a new circuit nor new keys. The cutoff is a public
number of the proof (the right-hand column of section 15.5's table), so the
same circuit and the same Groth16 keys serve every cutoff; only the number
the door writes into the public numbers changes.

Mia's over-18 proof does not get her in, in two ways at once. Her proof's
public numbers say cutoff 20081211, and the over-21 door's screening
refuses "not today's cutoff". If the door forgot to screen and wrote its
own cutoff into the public numbers instead, the proof would fail the
pairing check, as the anatomy run shows ("cutoff 20051211 (over 21): the
proof checks: false"). And she cannot make a new proof: she was born
20070314, after 20051211, so with `--cutoff 20051211` her rows fail at
"date < cutoff" (the last lines of `ch15-mine.txt`).

## 4. Replay a proof

With a different nonce in the last place of `mia-public.json`, `snarkjs
groth16 verify` says the proof is invalid: the nonce is one of the numbers
the proof was made for, through the circuit's nonce row. The same happens
with a different cutoff.

At the door of section 15.7, Mallory shows yesterday's proof:

- **The door screens first** (as `Door::screen` does): an old nonce is
  refused by the third comparison, "not the nonce this door just gave",
  and a wrong cutoff by the second, before any pairing.
- **The door does not screen, but writes its own cutoff and nonce** into
  the public numbers before checking: the fourth check, the proof, fails,
  because the proof was made for the old numbers.
- **The door does not screen and takes the public numbers as Mallory sends
  them**: the proof checks, and Mallory is let in. The nonce protects only
  a door that compares it with the one it gave.

So the nonce row in the circuit and the door's own comparison work as a
pair: the row ties the proof to one nonce, and the door makes sure it is
tonight's. The same goes for the issuer's key: a door that never compares
it with the keys it trusts will accept a perfect proof under a key anyone
made up.
