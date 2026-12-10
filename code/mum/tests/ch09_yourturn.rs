//! The answers to chapter 9's "Your turn", in code/ch09-real-pairing/
//! answers/: the Rust ones pass the example's checks, and the pencil one
//! agrees with mum's two-part numbers (on the 11-hour clock, with chapter
//! 8's `Two`).

#[path = "../examples/ch09_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::bn254::g2;
use mum::curve::Curve;
use mum::toypairing::Two;
use yourturn::{Mine, answers};

fn mine() -> Mine {
    Mine {
        sides: answers::sides,
        breaker: answers::break_one,
        timer: answers::time_ten,
    }
}

#[test]
fn exercise_1_two_part_numbers_by_hand() {
    let two = |a, b| Two { a, b };
    // (3 + 4i)(8 + 2i) = 24 - 8 + (6 + 32)i = 16 + 38i -> 5 + 5i
    assert_eq!(two(3, 4).mul(two(8, 2), 11), two(5, 5));
    // one over 3 + 4i = (3 - 4i) / 25, 25 -> 3, one over 3 is 4: 1 + 6i
    assert_eq!(two(3, 4).mul(two(1, 6), 11), Two::ONE);
}

#[test]
fn exercise_2_bilinear_for_your_own_numbers() {
    yourturn::check_sides(&mine(), 6, 35).unwrap();
}

#[test]
fn exercise_3_break_a_case() {
    // A case built here (the published file is not in git): e(G1, G2) ·
    // e(-G1, G2) = 1, 384 bytes.
    let c = Curve::bn254();
    let q = g2::generator().encode();
    let input = [&c.encode(&c.g)[..], &q, &c.encode(&c.neg(&c.g)), &q].concat();
    assert_eq!(mum::bn254::eip197::ecpairing(&input).unwrap()[31], 1);
    let said = yourturn::check_break(&mine(), &input).unwrap();
    assert!(said.contains("refused"), "{said}");
}

#[test]
fn exercise_4_ten_timings() {
    yourturn::check_time(&mine()).unwrap();
}
