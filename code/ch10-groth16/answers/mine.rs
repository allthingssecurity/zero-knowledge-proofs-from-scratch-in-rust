// The answer to chapter 10's Rust exercise (mum/examples/ch10_yourturn.rs
// includes this file; mum/tests/ch10_yourturn.rs checks it).

use mum::bn254::g2;
use mum::curve::Curve;
use mum::groth16::{self as g16, Proof, Waste};
use mum::r1cs::R1cs;
use veil::bignum::Big;

/// Exercise 4: the cheat's own A and B, as her prover would make them
/// without masks (alpha + A(s), beta + B(s), from her x = 4 wires), and
/// then the one C that balances Victor's check:
///   C · delta = A · B - alpha · beta - (the public wires' ties)
/// Only the waste lets her divide by delta in the open.
pub fn forge(w: &Waste, r1cs: &R1cs, cheat: &[Big]) -> Proof {
    let k = g16::clock();
    let (at, _) = w.wires_at_s(r1cs, &k);
    let total = |side: usize| {
        let mut t = Big::zero();
        for (v, a) in cheat.iter().zip(&at) {
            t = k.add(&t, &k.mul(v, &a[side]));
        }
        t
    };
    let a = k.add(&w.alpha, &total(0));
    let b = k.add(&w.beta, &total(1));
    let mut top = k.sub(&k.mul(&a, &b), &k.mul(&w.alpha, &w.beta));
    for j in 0..=r1cs.public {
        // wire 0 is 1, wire 1 is the public 35
        top = k.sub(&top, &k.mul(&cheat[j], &w.tie(&at[j], &k)));
    }
    let c = k.div(&top, &w.delta).expect("delta is not 0");
    let g1 = Curve::bn254();
    Proof {
        a: g1.mul_fast(&a, &g1.g),
        b: g2::generator().mul_fast(&b),
        c: g1.mul_fast(&c, &g1.g),
    }
}
