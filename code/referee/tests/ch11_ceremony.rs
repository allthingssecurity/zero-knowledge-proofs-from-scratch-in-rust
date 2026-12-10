//! Chapter 11: a ceremony's powers and the Groth16 keys made from them,
//! checked by arkworks. mum runs three people's steps and phase 2 for the
//! cubic; arkworks checks that [s] is the same s in G1 and G2 and that the
//! powers line up (with its own pairing), and accepts the proof made with
//! the ceremony's keys. Only decimal numbers cross, as in chapter 10.
use ark_bn254::{Bn254, Fq, Fq2, Fr, G1Affine, G2Affine};
use ark_groth16::{Groth16, Proof, VerifyingKey, prepare_verifying_key};
use mum::bn254::fp::Fp;
use mum::bn254::g2::G2;
use mum::circuit::{clock254, cubic};
use mum::curve::Point;
use mum::groth16::{self as g16, Dice};
use mum::seeded::Seeded;
use std::str::FromStr;

fn fq(n: &Fp) -> Fq {
    Fq::from_str(&n.to_dec()).expect("a number below p")
}

/// A public number as arkworks's: its decimal digits.
fn fr(dec: &str) -> Fr {
    Fr::from_str(dec).expect("a number below r")
}

fn g1(p: &Point) -> G1Affine {
    match p {
        Point::Infinity => G1Affine::identity(),
        Point::At(x, y) => {
            G1Affine::new(fq(&Fp(x.clone())), fq(&Fp(y.clone())))
        }
    }
}

fn g2(q: &G2) -> G2Affine {
    match q {
        G2::Infinity => G2Affine::identity(),
        G2::At(x, y) => G2Affine::new(
            Fq2::new(fq(&x.a), fq(&x.b)),
            Fq2::new(fq(&y.a), fq(&y.b)),
        ),
    }
}

fn ark_vk(vk: &g16::VerifyingKey) -> VerifyingKey<Bn254> {
    VerifyingKey {
        alpha_g1: g1(&vk.alpha1),
        beta_g2: g2(&vk.beta2),
        gamma_g2: g2(&vk.gamma2),
        delta_g2: g2(&vk.delta2),
        gamma_abc_g1: vk.ic.iter().map(g1).collect(),
    }
}

fn ark_proof(p: &g16::Proof) -> Proof<Bn254> {
    Proof {
        a: g1(&p.a),
        b: g2(&p.b),
        c: g1(&p.c),
    }
}

/// Does arkworks accept mum's proof for these public numbers?
fn ark_says(vk: &g16::VerifyingKey, p: &g16::Proof, inputs: &[Fr]) -> bool {
    let pvk = prepare_verifying_key(&ark_vk(vk));
    Groth16::<Bn254>::verify_proof(&pvk, &ark_proof(p), inputs)
        .expect("the inputs fit the key")
}

use ark_ec::pairing::Pairing;
use mum::ceremony::{self as cer, Powers, Secret};

fn ceremony() -> Powers {
    let mut dice = Dice::Seeded(Seeded::new(20261210));
    let k = g16::clock();
    let mut p = Powers::start(8);
    for name in ["Asha", "Ben", "Chen"] {
        let x = Secret {
            tau: dice.hour(&k).unwrap(),
            alpha: dice.hour(&k).unwrap(),
            beta: dice.hour(&k).unwrap(),
        };
        p = cer::contribute(&p, &x, name).0;
    }
    p
}

#[test]
fn arkworks_sees_the_powers_line_up() {
    let p = ceremony();
    let (one1, one2) = (g1(&p.tau1[0]), g2(&p.tau2[0]));
    let s2 = g2(&p.tau2[1]);
    assert_eq!(
        Bn254::pairing(g1(&p.tau1[1]), one2),
        Bn254::pairing(one1, s2),
        "[s] agrees in G1 and G2"
    );
    for i in 0..p.tau1.len() - 1 {
        assert_eq!(
            Bn254::pairing(g1(&p.tau1[i]), s2),
            Bn254::pairing(g1(&p.tau1[i + 1]), one2),
            "G1 power {i}"
        );
    }
    // a list whose G2 side used another number is refused
    let mut bad = p.clone();
    bad.tau2[1] = p.tau2[2].clone();
    assert_ne!(
        Bn254::pairing(g1(&bad.tau1[1]), one2),
        Bn254::pairing(one1, g2(&bad.tau2[1]))
    );
}

#[test]
fn arkworks_accepts_a_proof_from_the_ceremonys_keys() {
    let p = ceremony();
    let b = cubic(clock254(), 3, 35);
    let r1cs = g16::with_public_rows(&b.r1cs);
    let (mut pk, mut vk) = cer::circuit_keys(&p, &r1cs).unwrap();
    for d in [4u64, 5, 2] {
        (pk, vk) = cer::add_delta(&pk, &vk, &mum::bn254::fp::Fp::from_u64(d).0);
    }
    let k = g16::clock();
    let mut dice = Dice::Seeded(Seeded::new(1));
    let (m, n) = (dice.hour(&k).unwrap(), dice.hour(&k).unwrap());
    let proof = g16::prove(&pk, &r1cs, &b.values, (&m, &n)).unwrap();
    assert!(ark_says(&vk, &proof, &[fr("35")]), "arkworks says yes");
    assert!(!ark_says(&vk, &proof, &[fr("36")]), "arkworks: not for 36");
}
