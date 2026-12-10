// The answer to chapter 6's Rust exercise (mum/examples/ch06_yourturn.rs
// includes this file; mum/tests/ch06_yourturn.rs checks it).

use mum::claims::between;
use mum::poly::interpolate;
use mum::qap::Qap;
use veil::bignum::Big;

/// Exercise 4: the one-point check for "between 18 and 120". Peggy's
/// part: the row totals become A, B and C (one interpolation each), and
/// A * B - C divided by Z gives H. Victor's part: one equation at s.
pub fn check(x: u64, s: &Big) -> bool {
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
}
