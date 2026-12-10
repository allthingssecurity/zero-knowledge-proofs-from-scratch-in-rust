// The answers to chapter 7's Rust exercise (mum/examples/ch07_yourturn.rs
// includes this file; mum/tests/ch07_yourturn.rs checks it).

use mum::curve::{Curve, Point};
use veil::bignum::Big;

/// Exercise 4a: Victor's question, "is this a point?". Both numbers must
/// be hours of the clock (below p), and y squared must equal x cubed
/// plus 3. O counts as a point.
pub fn is_point(c: &Curve, p: &Point) -> bool {
    let Point::At(x, y) = p else {
        return true;
    };
    let k = &c.clock;
    if *x >= k.n || *y >= k.n {
        return false;
    }
    let right = k.add(&k.mul(&k.mul(x, x), x), &c.b);
    k.mul(y, y) == right
}

/// Exercise 4b: evaluate a hidden curve at a public hour. `hidden[i]` is
/// [a_i]G, the hidden number in front of x^i. The answer is
/// [a_0]G + hour * [a_1]G + hour^2 * [a_2]G + ..., which is
/// [A(hour)]G for her curve A, made without knowing a single a_i. The powers of the hour
/// count steps of G's walk, so they live on the clock of r hours.
pub fn evaluate(c: &Curve, hidden: &[Point], hour: &Big) -> Point {
    let steps = mum::clock::Clock::new(c.r.clone());
    let mut power = Big::from_u64(1);
    let mut sum = Point::Infinity;
    for h in hidden {
        sum = c.add(&sum, &c.mul(&power, h));
        power = steps.mul(&power, hour);
    }
    sum
}
