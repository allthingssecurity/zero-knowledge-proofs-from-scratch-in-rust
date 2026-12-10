//! Chapter 16: two of the chapter's failures, checked by arkworks's
//! Groth16 verifier (ark-groth16), with the same number-only exchange as
//! chapter 10's test. A circuit with one cell's "1 to 4" rows forgotten
//! proves a mini Sudoku with a hole in it; a setup that published one
//! extra point lets a forger turn Peggy's proof into one for a puzzle with
//! no solution. arkworks accepts both: neither failure is in the
//! verifier, so no verifier can catch it.
use ark_bn254::{Bn254, Fq, Fq2, Fr, G1Affine, G2Affine};
use ark_groth16::{Groth16, Proof, VerifyingKey, prepare_verifying_key};
use mum::bn254::fp::Fp;
use mum::bn254::g2::G2;
use mum::circuit;
use mum::curve::Point;
use mum::flaws;
use mum::groth16::{self as g16, Dice, Waste};
use mum::seeded::Seeded;
use std::str::FromStr;

fn fq(n: &Fp) -> Fq {
    Fq::from_str(&n.to_dec()).expect("a number below p")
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

const MINI: &str = include_str!("../../ch02-envelopes/mini.txt");
const PEGGY: &str = include_str!("../../ch02-envelopes/mini-peggy.txt");
const WRONG4: &str = include_str!("../../ch11-ceremony/wrong4.txt");

fn grid(text: &str) -> Vec<u8> {
    circuit::read_grid(text, 4).unwrap()
}

fn frs(cells: &[u8]) -> Vec<Fr> {
    cells.iter().map(|&d| Fr::from(d as u64)).collect()
}

fn nums(cells: &[u8]) -> Vec<veil::bignum::Big> {
    cells
        .iter()
        .map(|&d| veil::bignum::Big::from_u64(d as u64))
        .collect()
}

/// Seeded as in `mum flaws`: the setup's waste, both keys, and a proof.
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
fn arkworks_accepts_a_grid_with_a_hole() {
    let (puzzle, mut hole) = (grid(MINI), grid(PEGGY));
    hole[15] = 0; // r4c4 left empty
    let mut b = circuit::sudoku(4, &puzzle, &hole);
    assert!(
        !b.r1cs.failing(&b.values).is_empty(),
        "the full circuit: no"
    );
    assert_eq!(flaws::forget(&mut b, "r4c4 holds 1 to 4"), 3);
    let (_, _, vk, proof) = mum_proves(&b);
    assert!(ark_says(&vk, &proof, &frs(&puzzle)), "arkworks says yes");
}

#[test]
fn arkworks_accepts_the_leaked_point_forgery() {
    let (puzzle, peggy, wrong) = (grid(MINI), grid(PEGGY), grid(WRONG4));
    let b = circuit::sudoku(4, &puzzle, &peggy);
    let (waste, r1cs, vk, proof) = mum_proves(&b);
    assert!(ark_says(&vk, &proof, &frs(&puzzle)), "Peggy's proof: yes");
    assert!(!ark_says(&vk, &proof, &frs(&wrong)), "not for wrong4");
    // r1c3 is public wire 3, public number 3
    let mut leaked = vec![None; 16];
    leaked[2] = Some(flaws::leaked_points(&waste, &r1cs, &[3]).remove(0));
    let forged =
        flaws::move_public(&proof, &leaked, &nums(&puzzle), &nums(&wrong))
            .unwrap();
    assert!(ark_says(&vk, &forged, &frs(&wrong)), "arkworks is fooled");
}
