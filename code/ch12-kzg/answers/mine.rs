// The answers to chapter 12's Rust exercise (mum/examples/ch12_yourturn.rs
// includes this file; mum/tests/ch12_yourturn.rs checks it).

use mum::bn254::pairing::pairing_check;
use mum::curve::{Curve, Point};
use mum::kzg::{self, Opening, Setup};
use mum::poly::Poly;
use veil::bignum::Big;

/// Exercise 2a: any curve with four or more coefficients. This one is
/// x^3 + 2x^2 + 3x + 4.
pub fn curve() -> Poly {
    Poly::from_u64(&kzg::clock(), &[4, 3, 2, 1])
}

/// Exercise 2b: divide by (x - z); the remainder is the value, and the
/// quotient, sealed, is the receipt.
pub fn open(setup: &Setup, f: &Poly, z: &Big) -> Opening {
    let (q, y) = kzg::divide(&kzg::clock(), f, z);
    let w = kzg::commit(setup, &q).expect("q is shorter than f");
    Opening { y, w }
}

/// Exercise 2c: e(C - [y]G1 + z·W, [1]G2) · e(-W, [s]G2) = 1.
pub fn check(setup: &Setup, c: &Point, z: &Big, o: &Opening) -> bool {
    let g = Curve::bn254();
    let y_hidden = g.mul_fast(&o.y, &setup.g1[0]);
    let left = g.add(&g.add(c, &g.neg(&y_hidden)), &g.mul_fast(z, &o.w));
    pairing_check(&[(left, setup.g2.clone()), (g.neg(&o.w), setup.s2.clone())])
}
