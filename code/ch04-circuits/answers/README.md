# Chapter 4, your turn: answers

Try each exercise before you read its answer. `mum/tests/ch04_yourturn.rs`
checks every answer here (`cargo test -p mum`); `rows.txt` holds the rows of
exercise 1, `broken.txt` the answers to exercise 2 and `diagonal.rs` the
rule of exercise 3. `cargo run -q --release --example ch04_yourturn --
--answers` runs them all.

## 1. Write the rows yourself

The claim: x × y = 91, with x one of 2 to 7. Wires, in order:
one, n, x, y, t0, t1, t2, t3. Peggy's values: 1, 91, 7, 13, and then the
helpers worked out below.

One row for the product, five for the range (six factors, x − 2 to x − 7,
need five multiplications):

| row | first sum | × | second sum | = | third sum | with x = 7, y = 13 |
|---|---|---|---|---|---|---|
| 1 | x | × | y | = | n | 7 × 13 = 91 |
| 2 | x − 2 | × | x − 3 | = | t0 | 5 × 4 = 20 |
| 3 | t0 | × | x − 4 | = | t1 | 20 × 3 = 60 |
| 4 | t1 | × | x − 5 | = | t2 | 60 × 2 = 120 |
| 5 | t2 | × | x − 6 | = | t3 | 120 × 1 = 120 |
| 6 | t3 | × | x − 7 | = | 0 | 120 × 0 = 0 |

So the witness is (1, 91, 7, 13, 20, 60, 120, 120). As weights, "x − 2"
is 1 on the wire x and −2 on the wire one; "= 0" is a third sum with no
weights at all. `rows.txt` writes the six rows that way.

Why the range matters: without it, x = 1, y = 91 and x = 91, y = 1 and
x = 13, y = 7 all pass row 1. With it, each of them fails one range row:
for x = 1, row 6 (worked out in exercise 2); for x = 91 and x = 13, the
chain never meets a zero, so the last row's product is not 0.

And why row 1 matters: the five range rows say nothing about y. Without
row 1, x = 7 with y = 12 (or any y at all) passes every row, and 7 × 12 is
84, not 91. The example tries exactly that cheat, so a rows file without
the product row is told it is wrong.

## 2. Find the broken row

(a) (1, 91, 7, 13, 20, 60, 120, 100). Check the rows in order: rows 1 to 4
hold (7 × 13 = 91, 5 × 4 = 20, 20 × 3 = 60, 60 × 2 = 120). Row 5 says
t2 × (x − 6) = t3: 120 × 1 = 120, but t3 holds 100. Row 6 still holds,
because 100 × 0 = 0. The only failing row defines t3, and every value
before it is right, so the wrong wire is **t3**.

(b) (1, 91, 1, 91, 2, −6, 24, −120), a cheat with x = 1. Row 1 holds:
1 × 91 = 91. Down the chain, with x = 1:

1. (1 − 2) × (1 − 3) = −1 × −2 = 2 = t0.
2. 2 × (1 − 4) = 2 × −3 = −6 = t1.
3. −6 × (1 − 5) = −6 × −4 = 24 = t2.
4. 24 × (1 − 6) = 24 × −5 = −120 = t3.
5. The last row: t3 × (x − 7) = −120 × −6 = **720**, which should be 0.

Every helper is right for x = 1, so only the last row fails: no factor of
the chain is 0, because 1 is not one of 2 to 7.

## 3. A diagonal Sudoku

Count first. Each diagonal has 9 cells, so 9 × 8 / 2 = 36 pairs, and the
two diagonals need 2 × 36 = 72 new rows (and 72 new inverse wires). No new
range checks: every cell, the diagonal ones included, is already checked
for 1 to 9 by section 4.5's rows. "1 to 9 on the diagonal" then means only
"no repeat on the diagonal".

`diagonal.rs` adds, for every pair on each diagonal, `b.diff` (the sum
"a − b") and `b.not_zero` (a new inverse wire and the row
(a − b) × inv = 1), as section 4.6 does for rows, columns and boxes.

The run: the diagonal Sudoku in `xsudoku-solution.txt` passes all
1,701 + 72 = 1,773 rows; Peggy's grid, whose diagonals repeat digits, fails
6 of the new rows.

A note for the careful: 18 of the 72 pairs are already checked. Each
diagonal crosses three boxes with three cells in each, and the 3 pairs
inside each box were checked by that box's rows: 3 boxes × 3 pairs ×
2 diagonals = 18. Skipping them would give 54 rows. Keeping them, as the
answer does, keeps the rule easy to read; the circuit is still right either
way.
