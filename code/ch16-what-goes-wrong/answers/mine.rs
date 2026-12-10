// The answers to chapter 16's Rust exercises (mum/examples/ch16_yourturn.rs
// includes this file; mum/tests/ch16_yourturn.rs checks it).

use mum::circuit::Builder;
use mum::plonk;
use mum::r1cs::Sum;
use veil::bignum::Big;

/// Exercise 1: the row chapter 5's "is it zero?" has and `is_equal`
/// forgot, d · out = 0. Without it, x = 3 and y = 5 have 17 witnesses, one
/// for every out; inv = 0 and out = 1 says "3 equals 5". With it, d not 0
/// forces out = 0, and then inv = 1 / d.
pub fn fix(b: &mut Builder, d: &Sum, out: usize) {
    b.require(d, &Sum::wire(out), &Sum::default(), "d times out is 0");
}

/// Exercise 2: section 16.6's formula. T(xi) grew by shift, so Z(xi)·T
/// grew by shift·Z(xi); PI(xi) = -x·L1(xi) must grow by the same, and
/// Z(xi) / L1(xi) = n·(xi - 1). So x moves by -shift·n·(xi - 1).
pub fn forged_number(x: &Big, shift: &Big, xi: &Big, n: u64) -> Big {
    let k = plonk::clock();
    let one = Big::from_u64(1);
    let step = k.mul(&Big::from_u64(n), &k.sub(xi, &one));
    k.sub(x, &k.mul(shift, &step))
}

/// Exercise 3: section 5.9's trick at 32 bits. Leo's d is 2^32 + 9,091,
/// so its top bit, d[32], is 1 and the answer is 0. Take the top bit
/// away and put a 2 in d[31]: 2 · 2^31 = 2^32, so the sum row still
/// holds, the answer is 1, and only "d[31] is 0 or 1" fails.
pub fn cheat(w: &mut [Big], names: &[String]) {
    let at = |name: &str| names.iter().position(|n| n == name).unwrap();
    w[at("d[32]")] = Big::from_u64(0);
    w[at("d[31]")] = Big::from_u64(2);
}
