//! Chapter 10: mum's Groth16 proofs, checked by arkworks's verifier
//! (ark-groth16). mum makes the setup and the proof; only decimal numbers
//! cross: each point's coordinates, a G2 coordinate as (plain part, i
//! part), which arkworks calls (c0, c1). arkworks's check is the same
//! equation snarkjs uses, e(A, B) = e(alpha, beta) · e(public part, gamma)
//! · e(C, delta), so mum's verification key fills its fields one for one
//! (IC is arkworks's `gamma_abc_g1`). The last test feeds it a forgery
//! made with the toxic waste: arkworks accepts that too, because the wall
//! is in Groth16's setup, not in mum.
use ark_bn254::{Bn254, Fq, Fq2, Fr, G1Affine, G2Affine};
use ark_groth16::{Groth16, Proof, VerifyingKey, prepare_verifying_key};
use mum::bn254::fp::Fp;
use mum::bn254::g2::G2;
use mum::circuit::{self, clock254, cubic};
use mum::curve::Point;
use mum::groth16::{self as g16, Dice, Waste};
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

/// mum's setup and proof for one circuit, seeded as in the book's runs.
fn mum_proves(
    b: &circuit::Builder,
) -> (Waste, mum::r1cs::R1cs, g16::VerifyingKey, g16::Proof) {
    let r1cs = g16::with_public_rows(&b.r1cs);
    let mut dice = Dice::Seeded(Seeded::new(20261210));
    let waste = Waste::draw(&mut dice, r1cs.rows.len()).unwrap();
    let (pk, vk) = g16::setup(&r1cs, &waste);
    let k = g16::clock();
    let (m, n) = (dice.hour(&k).unwrap(), dice.hour(&k).unwrap());
    let proof = g16::prove(&pk, &r1cs, &b.values, (&m, &n)).unwrap();
    (waste, r1cs, vk, proof)
}

#[test]
fn arkworks_accepts_mums_cubic_proof() {
    let b = cubic(clock254(), 3, 35);
    let (_, _, vk, proof) = mum_proves(&b);
    let x35 = Fp::from_u64(35).0;
    assert!(g16::verify(&vk, &[x35], &proof).unwrap(), "mum says yes");
    assert!(ark_says(&vk, &proof, &[fr("35")]), "arkworks says yes");
    assert!(!ark_says(&vk, &proof, &[fr("36")]), "arkworks: not for 36");
}

#[test]
fn arkworks_accepts_mums_mini_sudoku_proof() {
    let mini = include_str!("../../ch02-envelopes/mini.txt");
    let peggy = include_str!("../../ch02-envelopes/mini-peggy.txt");
    let puzzle = circuit::read_grid(mini, 4).unwrap();
    let grid = circuit::read_grid(peggy, 4).unwrap();
    let b = circuit::sudoku(4, &puzzle, &grid);
    let (_, r1cs, vk, proof) = mum_proves(&b);
    let public: Vec<Fr> = b.values[1..=r1cs.public]
        .iter()
        .map(|x| fr(&x.to_dec()))
        .collect();
    assert_eq!(public.len(), 16);
    assert!(ark_says(&vk, &proof, &public), "arkworks says yes");
    let mut other = public.clone();
    other[0] += Fr::from(1u64);
    assert!(
        !ark_says(&vk, &proof, &other),
        "arkworks: not another puzzle"
    );
}

#[test]
fn arkworks_also_accepts_the_forgery() {
    let b = cubic(clock254(), 3, 35);
    let (waste, r1cs, vk, _) = mum_proves(&b);
    let mut dice = Dice::Seeded(Seeded::new(20261212));
    let x36 = [Fp::from_u64(36).0];
    let fake = g16::forge(&waste, &r1cs, &x36, &mut dice).unwrap();
    assert!(g16::verify(&vk, &x36, &fake).unwrap(), "mum is fooled");
    assert!(ark_says(&vk, &fake, &[fr("36")]), "arkworks is fooled too");
}
