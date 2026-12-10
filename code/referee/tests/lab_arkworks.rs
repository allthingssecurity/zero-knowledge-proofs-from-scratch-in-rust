//! The lab's smoke test of the referee itself (code/lab/setup.sh,
//! probe.sh): before any chapter compares mum with arkworks, check that
//! arkworks's BN254 pairing does what a pairing must. e(G1, G2) is not the
//! identity, and it is bilinear: e(aP, bQ) = e(P, Q)^(ab) for scalars a and
//! b. The scalars come from arkworks's seeded test source, so every run uses
//! the same ones.
use ark_bn254::{Bn254, Fr, G1Projective, G2Projective};
use ark_ec::{PrimeGroup, pairing::Pairing};
use ark_ff::{PrimeField, UniformRand};
use ark_std::Zero;

#[test]
fn pairing_of_generators_is_not_trivial() {
    let g1 = G1Projective::generator();
    let g2 = G2Projective::generator();
    let gt = Bn254::pairing(g1, g2);
    // arkworks writes the target group additively: zero is the identity 1.
    assert!(!gt.is_zero(), "e(G1, G2) is the identity");
    // Its order divides r: e(G1, G2)^r = 1.
    assert!(gt.mul_bigint(Fr::MODULUS).is_zero());
}

#[test]
fn pairing_is_bilinear_on_random_scalars() {
    let mut rng = ark_std::test_rng();
    let p = G1Projective::generator();
    let q = G2Projective::generator();
    let base = Bn254::pairing(p, q);
    for _ in 0..3 {
        let a = Fr::rand(&mut rng);
        let b = Fr::rand(&mut rng);
        let lhs = Bn254::pairing(p * a, q * b);
        assert_eq!(lhs, base * (a * b), "e(aP, bQ) != e(P, Q)^(ab)");
        assert_eq!(lhs, Bn254::pairing(p * (a * b), q));
        assert_eq!(lhs, Bn254::pairing(p, q * (a * b)));
    }
    // e(P1 + P2, Q) = e(P1, Q) e(P2, Q): linear in the first argument too.
    let p1 = p * Fr::rand(&mut rng);
    let p2 = p * Fr::rand(&mut rng);
    assert_eq!(
        Bn254::pairing(p1 + p2, q),
        Bn254::pairing(p1, q) + Bn254::pairing(p2, q)
    );
}
