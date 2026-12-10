//! Chapter 9: mum's floors, G2 and pairing against arkworks's. Only
//! numbers cross, as decimal text: each floor's product and "one over" on
//! random values, G2's multiples as EIP-197's 128 bytes, and the pairing
//! value part by part. Convention (research/facts.md, section 3): mum's
//! e(P, Q) is py_ecc's and EIP-197's "textbook" value; arkworks's
//! `Bn254::pairing(P, Q)` is that value raised to the power
//! 12u^3 + 6u^2 + 2u, so the test raises mum's value first (`to_arkworks`).
use ark_bn254::{Bn254, Fq, Fq2, Fq6, Fq12, Fr, G1Projective, G2Projective};
use ark_ec::pairing::Pairing;
use ark_ec::{AffineRepr, CurveGroup, PrimeGroup};
use ark_ff::{Field, One, PrimeField, UniformRand};
use mum::bn254::fp::Fp;
use mum::bn254::fp2::Fp2;
use mum::bn254::fp6::Fp6;
use mum::bn254::fp12::Fp12;
use mum::bn254::g2::G2;
use mum::bn254::pairing::{pairing, pairing_check, to_arkworks};
use mum::curve::{Curve, Point};

fn fp(x: &Fq) -> Fp {
    Fp::dec(&x.into_bigint().to_string())
}
fn fp2(x: &Fq2) -> Fp2 {
    Fp2::new(fp(&x.c0), fp(&x.c1))
}
fn fp6(x: &Fq6) -> Fp6 {
    Fp6::new(fp2(&x.c0), fp2(&x.c1), fp2(&x.c2))
}
fn fp12(x: &Fq12) -> Fp12 {
    Fp12::new(fp6(&x.c0), fp6(&x.c1))
}

/// A number below r, as mum's whole number (r is below p, so reading it
/// onto the p-hour clock leaves it as it is).
fn big(k: &Fr) -> Fp {
    Fp::dec(&k.into_bigint().to_string())
}

fn g1(p: G1Projective) -> Point {
    match p.into_affine().xy() {
        None => Point::Infinity,
        Some((x, y)) => Point::At(fp(&x).0, fp(&y).0),
    }
}

fn g2(q: G2Projective) -> G2 {
    match q.into_affine().xy() {
        None => G2::Infinity,
        Some((x, y)) => G2::At(fp2(&x), fp2(&y)),
    }
}

#[test]
fn the_floors_multiply_and_invert_like_arkworks() {
    let mut rng = ark_std::test_rng();
    for _ in 0..10 {
        let (a, b) = (Fq2::rand(&mut rng), Fq2::rand(&mut rng));
        assert_eq!(fp2(&a).mul(&fp2(&b)), fp2(&(a * b)), "floor 1 product");
        assert_eq!(fp2(&a).inv().unwrap(), fp2(&a.inverse().unwrap()));
        let (a, b) = (Fq6::rand(&mut rng), Fq6::rand(&mut rng));
        assert_eq!(fp6(&a).mul(&fp6(&b)), fp6(&(a * b)), "floor 2 product");
        assert_eq!(fp6(&a).inv().unwrap(), fp6(&a.inverse().unwrap()));
        let (a, b) = (Fq12::rand(&mut rng), Fq12::rand(&mut rng));
        assert_eq!(fp12(&a).mul(&fp12(&b)), fp12(&(a * b)), "floor 3");
        assert_eq!(fp12(&a).inv().unwrap(), fp12(&a.inverse().unwrap()));
        assert_eq!(fp12(&a).frobenius(), fp12(&a.frobenius_map(1)), "power p");
    }
}

#[test]
fn g2_multiples_like_arkworks() {
    let q = G2Projective::generator();
    assert_eq!(g2(q), mum::bn254::g2::generator(), "the starting point");
    let mut rng = ark_std::test_rng();
    for _ in 0..3 {
        let (a, b) = (Fr::rand(&mut rng), Fr::rand(&mut rng));
        let mine = g2(q).mul(&big(&a).0);
        assert_eq!(mine, g2(q * a), "[a]G2");
        assert_eq!(mine.encode(), g2(q * a).encode());
        assert_eq!(g2(q * a).add(&g2(q * b)), g2(q * (a + b)), "sum");
    }
}

#[test]
fn the_pairing_like_arkworks() {
    let (p, q) = (G1Projective::generator(), G2Projective::generator());
    let mut rng = ark_std::test_rng();
    let ark = Bn254::pairing(p, q).0;
    let mine = pairing(&g1(p), &g2(q));
    assert_eq!(to_arkworks(&mine), fp12(&ark), "e(G1, G2)");
    for _ in 0..2 {
        let (a, b) = (Fr::rand(&mut rng), Fr::rand(&mut rng));
        let ark = Bn254::pairing(p * a, q * b).0;
        let mine = pairing(&g1(p * a), &g2(q * b));
        assert_eq!(to_arkworks(&mine), fp12(&ark), "e([a]G1, [b]G2)");
        // the product check: both say yes, then both say no
        let (c, d) = (a * b, a * b + Fr::from(1u64));
        for (k, want) in [(c, true), (d, false)] {
            let pairs = [(p * a, q * b), (-(p * k), q)];
            let ark_one = Bn254::multi_pairing(
                pairs.map(|(x, _)| x.into_affine()),
                pairs.map(|(_, y)| y.into_affine()),
            )
            .0
            .is_one();
            let mum_pairs = pairs.map(|(x, y)| (g1(x), g2(y)));
            assert_eq!(ark_one, want);
            assert_eq!(pairing_check(&mum_pairs), want);
        }
    }
    // mum's own curve type agrees on G1 too
    assert_eq!(g1(p), Curve::bn254().g);
}
