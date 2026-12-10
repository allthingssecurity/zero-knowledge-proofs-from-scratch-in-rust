# Chapter 1, your turn: answers

Try each exercise before you read its answer. `mum/tests/ch01_answers.rs`
checks every answer here (`cargo test -p mum`).

## 1. Proofs by pencil

**(a) An odd number plus an even number is odd.** One way to write it, in
the form of section 1.1:

1. Let a be odd and b even. By the meaning of the words, a = 2m + 1 and
   b = 2n for some whole numbers m and n (two letters: a and b need not
   be related).
2. Then a + b = 2m + 1 + 2n.
3. = 2m + 2n + 1 (the same three terms, in another order).
4. = 2(m + n) + 1 (2m + 2n is 2 times m + n).
5. m + n is a whole number, so a + b is twice a whole number, plus 1: odd.

Check: 7 + 4 = 11, with m = 3, n = 2: 2 × (3 + 2) + 1 = 11.

**(b) The broken step.** The "proof" that 2 = 1:

1. Let a and b be two numbers, not 0, with a = b.
2. Multiply both sides by a: a^2 = ab.
3. Take b^2 from both sides: a^2 - b^2 = ab - b^2.
4. Write both sides as products: (a + b) × (a - b) = b × (a - b).
5. Divide both sides by a - b: a + b = b.
6. Since a = b, that is b + b = b, so 2b = b.
7. Divide both sides by b: 2 = 1.

**Line 5** is broken. Since a = b, a - b is 0, and line 5 divides by 0.
Line 4 is true (0 = 0), but "x times 0 = y times 0" does not mean x = y.
At a = b = 3 the two sides of lines 2, 3 and 4 are 9 = 9, 0 = 0, 0 = 0;
line 5 says 6 = 3. `byhand.py` prints every line at a = b = 3 (section
1.11 lines). Line 7 is fine as a step: b is not 0, so dividing by b is
allowed; it only inherits the mistake.

## 2. The cave, one in a billion

**30 rounds**. One in a billion is 1 in 10^9 = 1 in 1,000,000,000.
2^29 = 536,870,912 is not enough; 2^30 = 1,073,741,824 is. A quick way to
see it: 2^10 = 1,024 is a little over a thousand, so 2^30 = (2^10)^3 is a
little over a thousand × a thousand × a thousand, a billion.

## 3. Your own cheat

`cheats.rs` holds four cheats; `cargo run -q --release --example
ch01_yourturn -- --answers` plays them all. The one idea behind them: the
table holds 27 cards of each digit, and 27 packets of 1 to 9 need exactly 27
of each. A layout that changes how many 7s (or 2s, or 5s) there are is
caught on every deal. So a cheat must split at least two cells, and then
each split cell is dealt right in 2 of its 6 orders.

| cheat | cards | deals that pass |
|---|---|---|
| one split cell | r1c1 7 7 2 | 0 of 6 |
| the wrong way round | r1c1 7 2 2, r2c4 2 7 7 | 0 of 36 |
| section 1.9's | r1c1 7 7 2, r2c4 2 2 7 | 4 of 36 = 1 in 9 |
| a third digit | r1c1 7 2 5, r2c4 2 2 7 | 0 of 36 |

Nothing beats 1 in 9: that is the paper's Lemma 2 (section 1.9).
