# Chapter 13, "Your turn": the answers

Try each exercise before reading on. `python3 ch13-plonk/byhand.py` prints
the pencil answers (the lines marked §13.12), and `mum/tests/ch13_yourturn.rs`
checks exercises 1 and 3. Every number in exercise 1 is on the 17-hour
clock with the chapter's choices: the rows sit at the hours 1, 4, 16, 13;
the seats are a = 1, 4, 16, 13, b = 2, 8, 15, 9, c = 3, 12, 14, 5; and
Victor's numbers are beta = 2, gamma = 3.

## 1. x^2 + x = 6 as rows, and its running product

Peggy's secret is x = 2 (2 × 2 + 2 = 6). The wires are x, x2 (for x × x)
and the public out = 6. Three rows do it:

| row | qL | qR | qO | qM | qC | a  | b | c | check                     |
|-----|----|----|----|----|----|----|---|---|---------------------------|
| 0   | 1  | 0  | 0  | 0  | 0  | 6  |   |   | 6 − 6 (Victor's) = 0      |
| 1   | 0  | 0  | −1 | 1  | 0  | 2  | 2 | 4 | 2 × 2 − 4 = 0             |
| 2   | 1  | 1  | −1 | 0  | 0  | 4  | 2 | 6 | 4 + 2 − 6 = 0             |

Row 3 is empty (all switches off, all places 0): the clock has four hours
and three rows.

**The copies.** out is in a0 and c2; x is in a1, b1 and b2; x2 is in c1
and a2. Read the places column by column (a top to bottom, then b, then c)
and send each place to the seat of the next place with the same wire,
round in a circle:

- out: a0 → c2 (seat 14), c2 → a0 (seat 1).
- x: a1 → b1 (seat 8), b1 → b2 (seat 15), b2 → a1 (seat 4).
- x2: a2 → c1 (seat 12), c1 → a2 (seat 16).
- every empty place keeps its own seat.

So the plan is a = 14, 8, 12, 13; b = 2, 15, 4, 9; c = 3, 16, 1, 5.

**The running product.** Each card is value + 2 × seat + 3 on top and
value + 2 × (plan seat) + 3 underneath.

| row | tops            | top | bottoms          | bottom | product      |
|-----|-----------------|-----|------------------|--------|--------------|
| 0   | 11 × 7 × 9      | 13  | 3 × 7 × 9        | 2      | 1 × 13 / 2 → 15 |
| 1   | 13 × 4 × 14     | 14  | 4 × 1 × 5        | 3      | 15 × 14 / 3 → 2 |
| 2   | 5 × 1 × 3       | 15  | 14 × 13 × 11     | 13     | 2 × 15 / 13 → 1 |
| 3   | 12 × 4 × 13     | 12  | 12 × 4 × 13      | 12     | 1 × 12 / 12 → 1 |

Dividing is multiplying by "one over": one over 2 is 9 (2 × 9 = 18, one
past 17), one over 3 is 6, one over 13 is 4. Row 0: 1 × 13 × 9 = 117 =
6 × 17 + 15, so 15. Row 1: 15 × 14 × 6 = 1,260 = 74 × 17 + 2, so 2. Row 2:
2 × 15 × 4 = 120 = 7 × 17 + 1, so 1. The empty row's tops and bottoms are
the same cards, so it changes nothing. Back to 1: every copy matches.

## 2. between with PLONK, on the same Hermez file

    sh ch13-plonk/prove.sh between

What you should see (`results/raw/ch13-between.txt`): 32 R1CS rows become
2 public rows + 23 rows with a product + 9 without + 17 additions = 51 PLONK
rows, padded to n = 64. They fit in the same 2^8 Hermez file the cubic used
(it holds 511 powers, PLONK needs n + 6 = 70). mum proves in about a
second; `snarkjs plonk verify` prints OK! for mum's proof; snarkjs's own
setup also counts 51 rows, and mum accepts snarkjs's proof; the hash
numbers agree line by line (17 lines: two L(xi) lines, one per public
number). The only new thing made for between is its key, which mum works
out from the circuit and the same file with no secret: anyone can
recompute it, so it needs no ceremony. With Groth16 (chapter 10) between
needed its own phase 2.

## 3. Break one wire, in Rust

`mine.rs` holds both parts.

**3a, the running product.** Start at 1 and, for each row and each of the
three columns, multiply by the top card and divide by the bottom card.
That is mum's `gates::running_product` written out; the example checks
yours against it on Peggy's columns and on a scrambled copy.

**3b, the broken wire.** The chapter's cheat: x = 2 in rows 1 and 2
(x2 = 4, x3 = 8) and 22 in row 3's b, so 8 + 22 + 5 = 35 and every row
holds. The example checks that:

- every row still holds (so the switch check alone would pass);
- the running product does not come back to 1;
- mum's prover refuses ("the running product does not come back to 1: a
  copy differs, no proof");
- a proof forced through anyway is refused by Victor.

Which check fails? Not the rows: the curve that collects the row checks
divides evenly. The copy check fails: the running product's curve z does
not end at 1, so the part of T that says "z starts at 1 and steps by the
cards" no longer divides by x^n − 1, and Victor's pairing equation comes
out unequal. Any other cheat that keeps every row true must break a copy
somewhere, because the rows alone allow x to be different in each place.
