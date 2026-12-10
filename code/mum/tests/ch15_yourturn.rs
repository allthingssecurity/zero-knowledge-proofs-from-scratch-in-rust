//! The answers to chapter 15's "Your turn", in code/ch15-age-proof/answers/:
//! the date check by hand, a card of your own, the over-21 cutoff and the
//! replayed proof.

#[path = "../examples/ch15_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::age::{self, Door, Screen};
use mum::circuit::{Builder, clock254};
use mum::eddsa;
use mum::r1cs::Sum;
use mum::toolbox::less_than;
use veil::bignum::Big;
use yourturn::{answers, at_door, check_all};

/// Chapter 5's less-than on 4-bit numbers: the top bit of d's 5 bits.
fn before(born: u64, cutoff: u64) -> (u64, bool) {
    let mut b = Builder::new(clock254());
    let y = Sum::wire(b.public("cutoff", cutoff));
    let x = Sum::wire(b.private("born", born));
    let lt = less_than(&mut b, &x, &y, 4, "d");
    (born + 16 - cutoff, b.value(&lt) == Big::from_u64(1))
}

#[test]
fn exercise_1_the_date_check_by_hand() {
    assert_eq!(before(9, 12), (13, true)); // 01101: top bit 0
    assert_eq!(before(14, 12), (18, false)); // 10010: top bit 1
    assert_eq!(before(12, 12), (16, false)); // 10000: the day itself
}

#[test]
fn exercises_2_and_3_the_answers_pass() {
    check_all(answers::card, answers::cutoff_over_21).expect("answers pass");
    assert!(at_door(20070314, "Mia", answers::cutoff_over_21()).is_err());
}

#[test]
fn exercise_4_a_replayed_proof() {
    let a = eddsa::public_key(&Big::from_u64(20261210));
    let yesterday = age::public3(&a, 20081211, &Big::from_u64(5));
    let today = Door {
        issuer: a,
        cutoff: 20081211,
        nonce: Big::from_u64(6),
    };
    assert_eq!(today.screen(&yesterday), Screen::StaleNonce);
}
