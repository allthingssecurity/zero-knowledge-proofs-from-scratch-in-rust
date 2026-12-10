//! The answers to chapter 10's "Your turn", in code/ch10-groth16/answers/:
//! the pencil proof balances, the reader's own circuit proves and
//! verifies, each changed byte is refused by the check the README says,
//! and the Rust forger's proof is accepted.

#[path = "../examples/ch10_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::bn254::g2::G2;
use mum::circuit::{clock254, cubic};
use mum::claims::between;
use mum::clock::Clock;
use mum::curve::Curve;
use mum::groth16::{self as g16, Dice, Waste};
use mum::seeded::Seeded;
use veil::bignum::Big;
use yourturn::{answers, check_forge};

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

#[test]
fn exercise_1_a_second_proof_by_hand() {
    // masks m = 2, n = 1: A = 26 -> 9, B = 16, C = 43 -> 9, and
    // 9 * 16 = 144 -> 8 = 6 + 16 + 9 * 6 = 76 -> 8 on the 17-hour clock
    let k = Clock::new(n(17));
    let b = cubic(k.clone(), 3, 35);
    let w = Waste {
        s: n(5),
        alpha: n(3),
        beta: n(2),
        gamma: n(4),
        delta: n(6),
    };
    let o = g16::open_proof(&w, &b.r1cs, &b.values, (&n(2), &n(1)), &k);
    assert_eq!((o.a.clone(), o.b.clone(), o.c.clone()), (n(9), n(16), n(9)));
    assert_eq!(o.public, n(4));
    assert_eq!(k.mul(&o.a, &o.b), n(8));
}

#[test]
fn exercise_2_between_18_and_120() {
    let b = between(18, 120, n(19));
    let r1cs = g16::with_public_rows(&b.r1cs);
    let mut dice = Dice::Seeded(Seeded::new(20261210));
    let waste = Waste::draw(&mut dice, r1cs.rows.len()).unwrap();
    let (pk, vk) = g16::setup(&r1cs, &waste);
    let (m, nn) = (n(7), n(11));
    let proof = g16::prove(&pk, &r1cs, &b.values, (&m, &nn)).unwrap();
    assert!(g16::verify(&vk, &[n(18), n(120)], &proof).unwrap());
    assert!(!g16::verify(&vk, &[n(18), n(121)], &proof).unwrap());
    // x = 17 is below 18: the rows break, and the prover refuses
    let low = between(18, 120, n(17));
    assert!(g16::prove(&pk, &r1cs, &low.values, (&m, &nn)).is_err());
}

#[test]
fn exercise_3_one_byte_in_each_part() {
    let b = cubic(clock254(), 3, 35);
    let r1cs = g16::with_public_rows(&b.r1cs);
    let mut dice = Dice::Seeded(Seeded::new(20261210));
    let waste = Waste::draw(&mut dice, r1cs.rows.len()).unwrap();
    let (pk, _) = g16::setup(&r1cs, &waste);
    let p = g16::prove(&pk, &r1cs, &b.values, (&n(5), &n(9))).unwrap();
    let g1 = Curve::bn254();
    let mut a = g1.encode(&p.a);
    a[31] ^= 1; // the last byte of A's x
    assert!(g1.decode(&a).unwrap_err().contains("not on the curve"));
    let mut bb = p.b.encode();
    bb[95] ^= 1; // the last byte of B's x, i part
    assert_eq!(G2::decode(&bb).unwrap_err(), "not on the twisted curve");
    let mut c = g1.encode(&p.c);
    c[63] ^= 1; // the last byte of C's y: byte 255 of the proof
    assert!(g1.decode(&c).unwrap_err().contains("not on the curve"));
}

#[test]
fn exercise_4_the_waste_proves_x_4() {
    assert!(check_forge(answers::forge).is_ok());
}
