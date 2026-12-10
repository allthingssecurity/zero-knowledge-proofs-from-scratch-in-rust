// The answers to chapter 9's Rust exercises (mum/examples/ch09_yourturn.rs
// includes this file; mum/tests/ch09_yourturn.rs checks it).

use mum::bn254::fp12::Fp12;
use mum::bn254::g2;
use mum::bn254::pairing::pairing;
use mum::curve::Curve;
use std::time::{Duration, Instant};
use veil::bignum::Big;

/// Exercise 2: the two sides of the rule for your own a and b.
/// Left: hide a in G1 and b in G2, and pair them. Right: pair the two
/// starting points, then turn the hand a × b times: e(G1, G2)^(a × b).
pub fn sides(a: &Big, b: &Big) -> (Fp12, Fp12) {
    let c = Curve::bn254();
    let q = g2::generator();
    let left = pairing(&c.mul_fast(a, &c.g), &q.mul(b));
    let right = pairing(&c.g, &q).pow(&a.mul(b));
    (left, right)
}

/// Exercise 3: change one byte. Byte 100 is inside the first pair's G2
/// point (bytes 64 to 191): its x, plain part. Adding 1 to it moves the
/// point off its curve, so the call is refused.
pub fn break_one(input: &[u8]) -> Vec<u8> {
    let mut out = input.to_vec();
    out[100] = out[100].wrapping_add(1);
    out
}

/// Exercise 4: run `job` ten times and keep how long each run took.
pub fn time_ten(job: &mut dyn FnMut()) -> Vec<Duration> {
    (0..10)
        .map(|_| {
            let t = Instant::now();
            job();
            t.elapsed()
        })
        .collect()
}
