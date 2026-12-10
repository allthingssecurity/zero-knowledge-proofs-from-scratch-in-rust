# Chapter 9, your turn: answers

Try each exercise before you read its answer. `mine.rs` holds the Rust
answers; `mum/tests/ch09_yourturn.rs` checks them and the pencil answer
(`cargo test -p mum`), and
`cargo run -q --release --example ch09_yourturn -- --answers` runs the Rust
answers through the same checks as your own code. The pencil numbers below
are the lines marked `§9.11` in `byhand.py`.

## 1. Two-part numbers by hand, on the 11-hour clock

**(3 + 4i) × (8 + 2i).** Section 9.2's table:

| part times part | gives |
|---|---|
| 3 × 8 | 24 |
| 3 × 2i | 6i |
| 4i × 8 | 32i |
| 4i × 2i | 8 × (i × i) = −8 |

Plain parts: 24 − 8 = 16, which is 16 − 11 = 5. i parts: 6 + 32 = 38 =
3 × 11 + 5, so 5. The answer is **5 + 5i**.

**One over 3 + 4i.** The mirror recipe:

1. Multiply by the mirror, 3 − 4i: the bottom is 3 × 3 + 4 × 4 = 25, and
   25 = 2 × 11 + 3, so 3.
2. One over 3 on the 11-hour clock is 4, because 3 × 4 = 12 = 11 + 1.
3. So one over 3 + 4i is (3 − 4i) × 4 = 12 − 16i. On the clock 12 is 1 and
   −16 is −16 + 22 = 6: **1 + 6i**.

Check: (3 + 4i) × (1 + 6i). Plain parts: 3 − 24 = −21, which is
−21 + 22 = 1. i parts: 18 + 4 = 22 = 2 × 11, so 0. The answer is 1.

## 2. The rule for your own numbers

    pub fn sides(a: &Big, b: &Big) -> (Fp12, Fp12) {
        let c = Curve::bn254();
        let q = g2::generator();
        let left = pairing(&c.mul_fast(a, &c.g), &q.mul(b));
        let right = pairing(&c.g, &q).pow(&a.mul(b));
        (left, right)
    }

The left side hides a in the G1 slot and b in the G2 slot and runs the
machine. The right side runs the machine once on the two starting points
and turns the hand a × b notches: the power a × b. For a = 6 and b = 35
both are e(G1, G2)^210, whose first hour starts 12509723 (the example
prints it). `a.mul(b)` is the plain product, not cut down on the r-hour
clock; that is fine, because a hand of r notches comes back to the same
place after r more turns. For large a and b, cutting first (a × b on the
r-hour clock) saves time.

## 3. Break a published case

    pub fn break_one(input: &[u8]) -> Vec<u8> {
        let mut out = input.to_vec();
        out[100] = out[100].wrapping_add(1);
        out
    }

Each pair is 192 bytes: G1's x and y (bytes 0 to 63), then G2's x and y,
each written i part first (bytes 64 to 191). Byte 100 is inside the first
G2 point's x, plain part. Adding 1 to it moves the point off its curve,
and the check is refused:

    3 right: byte 100 of pair 0 (G2 x, plain part) changed: refused: pair 0, G2: not on the twisted curve

Any one-byte change counts as right unless the answer is still 1.
Almost every byte behaves the same way: a changed coordinate is almost
never on the curve. A change that is not refused has to keep the point on
its curve. The mirror image is one: G1's y replaced by p − y (section 9.7
does that), which changes many bytes at once. With a single byte, landing on the curve
again is very rare; and a G2 point that did would almost certainly not be
in G2 (refused), while a G1 point would be a different point, giving a
different hand (answer 0).

## 4. Time ten pairings

    pub fn time_ten(job: &mut dyn FnMut()) -> Vec<Duration> {
        (0..10)
            .map(|_| {
                let t = Instant::now();
                job();
                t.elapsed()
            })
            .collect()
    }

On the author's Mac (Apple M4 Pro, release build) the median was
123.1 ms (min 116.3, max 127.1; `results/raw/ch09-yourturn.txt`), close to
section 9.7's "one pairing". The example sorts the ten
times and prints the middle one, the fastest and the slowest: the spread
is a few milliseconds, from other work the machine was doing.
