# Chapter 5, your turn: answers

Try each exercise before you read its answer. `mine.rs` holds the Rust
answers; `mum/tests/ch05_yourturn.rs` checks them (`cargo test -p mum`), and
`cargo run -q --release --example ch05_yourturn -- --answers` runs them
through the same checks as your own code. The numbers below are the lines
marked `§5.12` in `byhand.py`.

## 1. By hand

**(a) 90 in 7 bits.** 90 = 2 + 8 + 16 + 64. Lowest first, as the circuit
stores them and as the book writes them:

| bit | x[0] | x[1] | x[2] | x[3] | x[4] | x[5] | x[6] |
|---|---|---|---|---|---|---|---|
| weight | 1 | 2 | 4 | 8 | 16 | 32 | 64 |
| value | 0 | 1 | 0 | 1 | 1 | 0 | 1 |

Each bit row holds (0 × −1 = 0 or 1 × 0 = 0), and the sum row is
2 + 8 + 16 + 64 = 90, which is x.

**(b) 5 < 9 with 4-bit numbers.** Now 2^4 = 16, so d = 5 + 16 − 9 = 12, and
d has 4 + 1 = 5 bits. 12 = 4 + 8, so lowest first its bits are
0, 0, 1, 1, 0 (worth 1, 2, 4, 8, 16). The rows:

| row | what it says | with 5 < 9 |
|---|---|---|
| 1 | d[0] × (d[0] − 1) = 0 | 0 × −1 = 0 |
| 2 | d[1] × (d[1] − 1) = 0 | 0 × −1 = 0 |
| 3 | d[2] × (d[2] − 1) = 0 | 1 × 0 = 0 |
| 4 | d[3] × (d[3] − 1) = 0 | 1 × 0 = 0 |
| 5 | d[4] × (d[4] − 1) = 0 | 0 × −1 = 0 |
| 6 | (d[0] + 2 d[1] + 4 d[2] + 8 d[3] + 16 d[4]) × 1 = 5 + 16 − 9 | 12 × 1 = 12 |

The answer is 1 − d[4] = 1 − 0 = 1: yes, 5 < 9. Six rows; a circuit that
demands the answer be 1 adds a seventh, (1 − d[4]) × 1 = 1.

The other way round, 9 < 5: d = 9 + 16 − 5 = 20 = 4 + 16, lowest first
0, 0, 1, 0, 1, top bit 1, so the answer is 1 − 1 = 0.

## 2. Two circuits in Rust

**(a) "x is not zero, and x × x = 49".** Two rows: chapter 4's `not_zero`
(x × inv = 1) and x × x = 49.

```rust
b.not_zero(&Sum::wire(x), "inv", "x is not 0");
let forty_nine = number(b, 49);
b.require(&Sum::wire(x), &Sum::wire(x), &forty_nine, "x times x is 49");
```

x = 7 passes; 0 fails the first row (0 × inv is 0, never 1), and 1, 8 and
49 fail the second (1, 64 and 2,401 are not 49).

x = −7 passes too, and that is a fact about squares, not a slip in the
rows: (r − 7) × (r − 7) is 49 once the clock wraps, just as (−7) × (−7) = 49
in school. On a clock every square with one root has two. If the claim
means "x is the whole number 7", say so with section 5.3's piece: x fits in
3 bits (`bits(b, &Sum::wire(x), 3, "xbits")`, 4 more rows). Then x is from
0 to 7, its square cannot wrap, and 7 is the only answer.

**(b) max(x, y) for 8-bit numbers.** One comparison and one choice:

```rust
let c = less_than(b, &xs, &ys, 8, "d");
select(b, &c, &ys, &xs, "max")
```

c is 1 when x < y, and then max is y; otherwise it is x. The comparison is
8 + 2 = 10 rows (9 bits of x + 256 − y and their sum row), and the select is
1: 11 rows. c comes out of `less_than` already a bit, so it needs no bit
row of its own. And x and y need no new rows either: the example already
splits x and y into 8 bits before calling `my_max`, the check section 5.4
says every comparison needs first.

## 3. Find the missing row

The shop's price is select(member, 80, 100), that is
member × (80 − 100) + 100, and the price row demands it equal the public
price. Nothing says member is 0 or 1. So:

| member | member × (80 − 100) + 100 |
|---|---|
| 1 | 80 |
| 0 | 100 |
| 5 (a cheat) | −100 + 100 = 0 |
| 2 (a cheat) | 60 |
| 3 (a cheat) | 40 |

The missing row is section 5.2's: member × (member − 1) = 0.

```rust
is_bit(b, &Sum::wire(member), "member is 0 or 1");
```

With it the circuit has 3 rows; members (1, paying 80) and everyone else
(0, paying 100) pass, and the cheat with member = 5 fails it:
5 × 4 = 20, not 0.
