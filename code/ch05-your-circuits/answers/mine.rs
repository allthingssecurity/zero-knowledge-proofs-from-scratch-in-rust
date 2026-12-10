// The answers to chapter 5's Rust exercises (mum/examples/ch05_yourturn.rs
// includes this file; mum/tests/ch05_yourturn.rs checks it).

use mum::circuit::Builder;
use mum::r1cs::Sum;
use mum::toolbox::{is_bit, less_than, number, select};

/// Exercise 2a: "x is not zero, and x times x is 49". Two rows.
pub fn square(b: &mut Builder, x: usize) {
    b.not_zero(&Sum::wire(x), "inv", "x is not 0");
    let forty_nine = number(b, 49);
    b.require(&Sum::wire(x), &Sum::wire(x), &forty_nine, "x times x is 49");
}

/// Exercise 2b: the larger of two 8-bit numbers. "x < y" gives a bit c,
/// and c picks y (when x < y) or x. 11 rows.
pub fn max(b: &mut Builder, x: usize, y: usize) -> usize {
    let (xs, ys) = (Sum::wire(x), Sum::wire(y));
    let c = less_than(b, &xs, &ys, 8, "d");
    select(b, &c, &ys, &xs, "max")
}

/// Exercise 3: the missing row. `member` picks the price, and nothing
/// said it must be 0 or 1.
pub fn fix(b: &mut Builder, member: usize) {
    is_bit(b, &Sum::wire(member), "member is 0 or 1");
}
