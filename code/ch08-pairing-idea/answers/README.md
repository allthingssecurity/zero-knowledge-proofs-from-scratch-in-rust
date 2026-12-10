# Chapter 8, your turn: answers

Try each exercise before you read its answer. `mine.rs` holds the Rust
answer; `mum/tests/ch08_yourturn.rs` checks it and the three pencil
answers (`cargo test -p mum`), and
`cargo run -q --release --example ch08_yourturn -- --answers` runs the Rust
answer through the same checks as your own code. The numbers below are the
lines marked `§8.10` in `byhand.py`.

Two-part numbers multiply like this (section 8.3): multiply every part by
every part, and wherever i meets i, write −1 instead:

    (a + b·i)(c + d·i) = (a × c − b × d) + (a × d + b × c)·i

## 1. Multiply two-part numbers on the 11-hour clock

**(2 + 5i) × (3 + 4i).**

| part times part | gives |
|---|---|
| 2 × 3 | 6 |
| 2 × 4i | 8i |
| 5i × 3 | 15i |
| 5i × 4i | 20 × (i × i) = −20 |

Plain parts: 6 − 20 = −14. On the 11-hour clock −14 is −14 + 22 = 8.
i parts: 8 + 15 = 23 = 2 × 11 + 1, so 1. The answer is **8 + i**.

**(5 + 3i) × (5 + 8i).** Plain parts: 25 − 24 = 1. i parts: 40 + 15 = 55 =
5 × 11, so 0. The answer is **1**. These are two positions of the toy
pairing's hand (section 8.5): 5 + 3i turned once and 5 + 8i turned twice
make three turns, a full circle, back to 1.

## 2. e([2]P, [3]P) against e(P, P)⁶ on the 59-hour curve

The hand on the 59-hour curve has five positions:

| k | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| e(P, P)^k | 1 | 42 + 19i | 46 + 3i | 46 + 56i | 42 + 40i |

The pairing machine gives e([2]P, [3]P) = **42 + 19i**.

Hidden numbers count on the clock of steps, which here has 5 hours, so
2 × 3 = 6 is 1, and e(P, P)⁶ is e(P, P)¹ = **42 + 19i**. They are equal.

The long way confirms it: e(P, P)⁶ = e(P, P)² × e(P, P)⁴ =
(46 + 3i) × (42 + 40i). Plain parts: 46 × 42 − 3 × 40 = 1932 − 120 = 1812 =
30 × 59 + 42, so 42. i parts: 46 × 40 + 3 × 42 = 1840 + 126 = 1966 =
33 × 59 + 19, so 19. Again **42 + 19i**.

## 3. Catch two cheats

Both claimants are cheats: 2 × 3 is 6, not 7 and not 11.

The first claims c = 7 for a = 2 and b = 3. Victor compares
e([2]P, [3]P) = 42 + 19i with e([7]P, P). Seven on the 5-hour clock of
steps is 2, so [7]P is [2]P = (25, 29), and e([7]P, P) = e(P, P)² =
**46 + 3i**. The two differ: the first cheat is caught. Victor never needed
to know a, b or c.

The second, who says c = 11, slips through: 11 wraps round to 6 on the
5-hour clock of steps (11 = 6 + 5, and both are 1), so [11]P is the very
point [6]P = (35, 31). On this clock 11 *is* 2 × 3. On a real curve the
clock of steps has 254 bits, and the wrap-around only happens at numbers
that size.

## 4. Victor's check in Rust

    pub fn check(t: &Toy, pa: Pt, pb: Pt, pc: Pt) -> bool {
        t.pairing(pa, pb) == t.pairing(pc, t.base)
    }

The left pairing turns the hand a × b times, the right one c × 1 times;
the hands match exactly when a × b = c on the clock of steps. The example
tries all 125 claims on the 59-hour curve (25 true, 100 false), then the
11- and 67-hour curves, 5,065 claims in all. With three numbers it judges
your own claim:

    cargo run -q --release --example ch08_yourturn -- 2 3 7

A common slip is to compare e([a]P, [b]P) with e([c]P, [c]P). That turns
the hand c × c times, not c times. It happens to accept 2 × 3 = 6 (36 and 6
are both 1 on the 5-hour clock), and the example's other claims catch it.
