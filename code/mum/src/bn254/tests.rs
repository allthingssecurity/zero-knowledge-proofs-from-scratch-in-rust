//! The floors' tests: each floor on random values (a × one over a = 1),
//! its new rule, and the pairing against the published values of
//! research/facts.md, section 3 (py_ecc's e(G1, G2) and arkworks's).

use super::eip197::ecpairing;
use super::fp::Fp;
use super::fp2::Fp2;
use super::fp6::Fp6;
use super::fp12::Fp12;
use super::g2::{self, G2};
use super::pairing::{
    ARKWORKS, PY_ECC, from_flat, loop_number, pairing, pairing_check,
    to_arkworks,
};
use crate::curve::Curve;
use crate::seeded::Seeded;
use veil::bignum::Big;

fn fp(s: &mut Seeded) -> Fp {
    Fp::new(Big::from_limbs((0..4).map(|_| s.next_u64()).collect()))
}
fn fp2(s: &mut Seeded) -> Fp2 {
    Fp2::new(fp(s), fp(s))
}
fn fp6(s: &mut Seeded) -> Fp6 {
    Fp6::new(fp2(s), fp2(s), fp2(s))
}
fn fp12(s: &mut Seeded) -> Fp12 {
    Fp12::new(fp6(s), fp6(s))
}

#[test]
fn floor_1_two_part_numbers() {
    let i = Fp2::from_u64(0, 1);
    assert_eq!(i.mul(&i), Fp2::one().neg()); // i·i = -1
    let mut s = Seeded::new(20261210);
    for _ in 0..20 {
        let a = fp2(&mut s);
        assert_eq!(a.mul(&a.inv().unwrap()), Fp2::one());
    }
    assert_eq!(Fp2::zero().inv(), None);
}

#[test]
fn floor_2_and_3_rules_and_inverses() {
    let (z, o) = (Fp2::zero, Fp2::one);
    let v = Fp6::new(z(), o(), z());
    assert_eq!(v.mul(&v).mul(&v), Fp6::new(Fp2::xi(), z(), z()));
    let w = Fp12::new(Fp6::zero(), Fp6::one());
    assert_eq!(w.mul(&w), Fp12::new(v, Fp6::zero())); // w·w = v
    let mut s = Seeded::new(20261210);
    for _ in 0..10 {
        let a = fp6(&mut s);
        assert_eq!(a.mul(&a.inv().unwrap()), Fp6::one());
        let b = fp12(&mut s);
        assert_eq!(b.mul(&b.inv().unwrap()), Fp12::one());
        let c = fp12(&mut s);
        // the floors multiply the way numbers do: (b·c)·b = b·(c·b)
        assert_eq!(b.mul(&c).mul(&b), b.mul(&c.mul(&b)));
    }
}

#[test]
fn frobenius_is_the_power_p() {
    let mut s = Seeded::new(7);
    let a = fp12(&mut s);
    assert_eq!(a.frobenius(), a.pow(super::fp::p()));
    let mut b = a.clone();
    for k in 1..=12 {
        b = b.frobenius();
        if k == 6 {
            assert_eq!(b, a.conj());
        }
    }
    assert_eq!(b, a);
}

#[test]
fn g2_walk() {
    let g = g2::generator();
    assert!(g.on_curve());
    assert!(g.in_g2());
    let two = g.add(&g);
    assert_eq!(two.add(&g), g.mul(&Big::from_u64(3)));
    assert_eq!(g.add(&g.neg()), G2::Infinity);
    assert_eq!(two.encode().len(), 128);
    assert_eq!(G2::decode(&g.encode()), Ok(g));
}

#[test]
fn the_pairing_against_published_values() {
    assert_eq!(loop_number().to_dec(), "29793968203157093288");
    let g1 = Curve::bn254().g;
    let e = pairing(&g1, &g2::generator());
    let py = from_flat(&PY_ECC.map(Fp::dec));
    assert_eq!(e, py, "py_ecc's (and EIP-197's) convention");
    let ark = Fp12::from_parts(&ARKWORKS.map(Fp::dec));
    assert_eq!(to_arkworks(&e), ark, "arkworks's convention");
    assert!(!e.is_one());
    assert!(e.pow(g2::r()).is_one());
}

#[test]
fn bilinear_and_the_check() {
    let c = Curve::bn254();
    let g = g2::generator();
    let (a, b) = (Big::from_u64(6), Big::from_u64(35));
    let left = pairing(&c.hide(&a), &g.mul(&b));
    let right = pairing(&c.g, &g).pow(&a.mul(&b));
    assert_eq!(left, right);
    // e([a]G1, [b]G2) · e(-[a·b]G1, G2) = 1
    let ab = c.neg(&c.hide(&a.mul(&b)));
    assert!(pairing_check(&[
        (c.hide(&a), g.mul(&b)),
        (ab.clone(), g.clone())
    ]));
    assert!(!pairing_check(&[(c.hide(&a), g.mul(&b)), (c.g.clone(), g)]));
    assert_eq!(ecpairing(&[]).unwrap()[31], 1); // no pairs: the product is 1
    assert!(ecpairing(&[0u8; 191]).is_err());
}
