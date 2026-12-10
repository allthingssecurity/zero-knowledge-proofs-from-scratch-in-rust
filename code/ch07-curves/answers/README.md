# Chapter 7, your turn: answers

Try each exercise before you read its answer. `mine.rs` holds the Rust
answers; `mum/tests/ch07_yourturn.rs` checks them and the three pencil
answers (`cargo test -p mum`), and
`cargo run -q --release --example ch07_yourturn -- --answers` runs the Rust
answers through the same checks as your own code. The numbers below are the
lines marked `§7.11` in `byhand.py`.

All three pencil exercises are on the tiny curve, y² = x³ + 3 on the 7-hour
clock. "One over" on this clock: 1/2 = 4, 1/3 = 5, 1/4 = 2, 1/5 = 3,
1/6 = 6 (each times its partner gives 8, 15 or 36, one more than a
multiple of 7).

## 1. Add (4, 5) and (5, 3)

Two different points, so the slope is the climb over the step across:

- m = (3 − 5) / (5 − 4) = −2 / 1 = −2, which is 5 on the clock.
- x₃ = m² − x₁ − x₂ = 25 − 4 − 5 = 16 = 2 × 7 + 2, so **2**.
- y₃ = m × (x₁ − x₃) − y₁ = 5 × (4 − 2) − 5 = 5, so **5**.

(4, 5) + (5, 3) = **(2, 5)**. On the curve: 5² = 25 gives 4, and
2³ + 3 = 11 gives 4.

In the walk table, (4, 5) is [4]G and (5, 3) is [6]G, so the sum should be
[10]G, and [10]G is (2, 5). The hidden 4 plus the hidden 6 is the hidden 10.

## 2. [5]G by double-and-add

Five is 101 in binary: start with G, double (bit 0), double and add G
(bit 1).

- [2]G = (1, 2) + (1, 2): m = 3 × 1² / (2 × 2) = 3/4 = 3 × 2 = 6;
  x₃ = 36 − 2 = 34, so 6; y₃ = 6 × (1 − 6) − 2 = −32, so 3. **(6, 3)**,
  as in section 7.4.
- [4]G = (6, 3) + (6, 3): m = 3 × 6² / (2 × 3) = 108 / 6. 108 = 15 × 7 + 3,
  so the top is 3, and one over 6 is 6: m = 3 × 6 = 18, so 4.
  x₃ = 16 − 6 − 6 = 4; y₃ = 4 × (6 − 4) − 3 = 5. **(4, 5)**.
- [5]G = (4, 5) + (1, 2): m = (2 − 5) / (1 − 4) = −3 / −3 = 1;
  x₃ = 1 − 4 − 1 = −4, so 3; y₃ = 1 × (4 − 3) − 5 = −4, so 3. **(3, 3)**.

Section 7.4 found [2]G + [3]G = (3, 3) too: two different roads, the same
point, as they must be, since 2 + 3 and 4 + 1 are both 5.

## 3. On the curve or not

| point | y² | x³ + 3 | on the curve? |
|---|---|---|---|
| (5, 4) | 16 → 2 | 128 → 2 | yes |
| (4, 4) | 16 → 2 | 67 → 4 | no: the left side gives 2, the right side 4 |
| (0, 3) | 9 → 2 | 3 → 3 | no: the left side gives 2, the right side 3 |

No point at all has x = 0, since 3 is not a square on this clock
(section 7.3's table).

## 4. Hidden evaluation in Rust

`is_point` is the equation, with the clock's own operations, after
checking that both numbers are below p (a number like 8 on the 7-hour
clock is the hour 1 written wrongly, and EIP-196 refuses it):

```rust
let right = k.add(&k.mul(&k.mul(x, x), x), &c.b);
k.mul(y, y) == right
```

`evaluate` adds up [aᵢ]G times the hour to the power i, keeping the power
as it goes. The power counts steps of G's walk, so it lives on the clock of
r hours (13 on the tiny curve), not on the clock of p hours: reduce it with
`Clock::new(c.r.clone())`. Reducing on the p-hour clock instead passes the
tiny test (hour 2 squared is 4 on both clocks) but fails on BN254, where p
and r differ.

The tiny test: B(x) = 4x² + x + 6 at hour 2 is 16 + 2 + 6 = 24, which is
11 on the 13-hour clock, so the answer must be [11]G = **(6, 4)**. A sum that
forgets the hour's powers, or that multiplies by the hour itself at every
term, lands somewhere else on the walk.
