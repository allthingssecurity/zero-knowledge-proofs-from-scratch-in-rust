# Chapter 6, your turn: answers

Try each exercise before you read its answer. `mine.rs` holds the Rust
answer; `mum/tests/ch06_yourturn.rs` checks it and the three pencil answers
(`cargo test -p mum`), and
`cargo run -q --release --example ch06_yourturn -- --answers` runs the Rust
answer through the same checks as your own code. The numbers below are the
lines marked `§6.12` in `byhand.py`.

## 1. A curve through three points, on the 13-hour clock

The points are (1, 3), (2, 7) and (3, 0). The hours are 1, 2 and 3, as in
section 6.3, so the helper curves are built the same way; only the clock
changed.

On the 13-hour clock, one half is 7 (2 × 7 = 14 = 13 + 1), and −1 is 12
(which is also its own "one over": 12 × 12 = 144 = 11 × 13 + 1).

| helper | school recipe | its value at its own hour | divide by it | on the clock |
|---|---|---|---|---|
| 1 | (x − 2)(x − 3) = x^2 − 5x + 6 | (1 − 2)(1 − 3) = 2 | × 7 | 7x^2 − 35x + 42 → 7x^2 + 4x + 3 |
| 2 | (x − 1)(x − 3) = x^2 − 4x + 3 | (2 − 1)(2 − 3) = −1 | × 12 | 12x^2 − 48x + 36 → 12x^2 + 4x + 10 |
| 3 | (x − 1)(x − 2) = x^2 − 3x + 2 | (3 − 1)(3 − 2) = 2 | × 7 | 7x^2 − 21x + 14 → 7x^2 + 5x + 1 |

The reductions: −35 + 39 = 4 and 42 = 3 × 13 + 3; −48 + 52 = 4 and
36 = 2 × 13 + 10; −21 + 26 = 5 and 14 = 13 + 1.

Then 3 × helper 1 + 7 × helper 2 + 0 × helper 3, power by power:

- x^2: 3 × 7 + 7 × 12 = 21 + 84 = 105 = 8 × 13 + 1, so 1;
- x: 3 × 4 + 7 × 4 = 12 + 28 = 40 = 3 × 13 + 1, so 1;
- plain number: 3 × 3 + 7 × 10 = 9 + 70 = 79 = 6 × 13 + 1, so 1.

The curve is **x^2 + x + 1**. Check: at 1, 1 + 1 + 1 = 3; at 2,
4 + 2 + 1 = 7; at 3, 9 + 3 + 1 = 13, which is 0 on this clock.

## 2. Where two curves agree

P(x) = x^2 + 3x + 1 and Q(x) = 2x + 7 on the 17-hour clock. They agree
where P − Q is 0: P − Q = x^2 + x − 6. In school you factor it as
(x + 3)(x − 2); a product is 0 only when a factor is (chapter 4), so x = 2
or x + 3 = 0, which on the 17-hour clock is x = 14 (14 + 3 = 17).

Check: P(2) = 4 + 6 + 1 = 11 and Q(2) = 4 + 7 = 11. P(14) = 196 + 42 + 1 =
239 = 14 × 17 + 1, so 1, and Q(14) = 28 + 7 = 35 = 2 × 17 + 1, so 1.

They agree at **2 and 14**, two hours, which is the most two different
curves of degree 2 can manage. Trying all 17 hours (`byhand.py` does) finds
no others.

## 3. Divide by hand

(x^3 + 2) ÷ (x − 3) on the 17-hour clock. Write the missing powers as 0:
x^3 + 0x^2 + 0x + 2.

1. Top term x^3 divided by x gives **x^2**. x^2 × (x − 3) = x^3 − 3x^2. Take it
   away: 0x^2 − (−3x^2) = 3x^2. What is left: 3x^2 + 0x + 2.
2. 3x^2 divided by x gives **3x**. 3x × (x − 3) = 3x^2 − 9x. Take it away:
   0x − (−9x) = 9x. Left: 9x + 2.
3. 9x divided by x gives **9**. 9 × (x − 3) = 9x − 27. Take it away:
   2 − (−27) = 29 = 17 + 12, so 12. Left: 12.

Quotient **x^2 + 3x + 9**, remainder **12**. The remainder is P(3):
3^3 + 2 = 29, which is 12 on this clock. That is no accident: dividing by
(x − a) always leaves P(a), so P is divisible by (x − a) exactly when
P(a) = 0. x^3 + c is divisible by x − 3 when c = −27, which on the 17-hour
clock is −27 + 34 = 7: x^3 + 7.

## 4. The one-point check in Rust

The circuit has 28 rows, so its QAP puts them at the hours 1 to 28, Z has
degree 28, A, B and C have degree at most 27, and H at most 26 (28 × 2 − 2
for A × B, minus 28 for Z).

```rust
let b = between(18, 120, Big::from_u64(x));
let q = Qap::new(&b.r1cs);
let k = &q.clock;
// Peggy
let [ta, tb, tc] = Qap::totals(&b.r1cs, &b.values);
let a = interpolate(k, &q.hours, &ta);
let bb = interpolate(k, &q.hours, &tb);
let c = interpolate(k, &q.hours, &tc);
let top = a.mul(k, &bb).sub(k, &c);
let (h, _rest) = top.divrem(k, &q.z).expect("Z is not 0");
// Victor: A(s) * B(s) - C(s) = H(s) * Z(s)
let left = k.sub(&k.mul(&a.eval(k, s), &bb.eval(k, s)), &c.eval(k, s));
let right = k.mul(&h.eval(k, s), &q.z.eval(k, s));
left == right
```

`q.curves(&b.r1cs, &b.values)` and `q.check_at(&curves, s)` do the same in
two lines; writing it out once shows every step. With x = 17 the circuit's
helper wires are filled in truthfully, and only row 18 ("lo − 1 < x") fails,
so A × B − C is 0 at 27 of the 28 hours and not at hour 18: Z does not
divide it, the remainder is not 0, and at a random hour of the 254-bit clock
the two sides differ.

A shortcut that would pass the example, `b.r1cs.failing(&b.values)
.is_empty()`, is the row-by-row check this chapter set out to replace: it
gives the right verdict and needs every value.
