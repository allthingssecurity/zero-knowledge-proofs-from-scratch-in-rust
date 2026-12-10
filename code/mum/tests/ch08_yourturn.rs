//! The answers to chapter 8's "Your turn", in code/ch08-pairing-idea/answers/:
//! the Rust one passes the example's checks, and the pencil ones agree with
//! mum's toy pairing.

#[path = "../examples/ch08_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::toypairing::{Pt, Toy, Two};

fn two(a: u64, b: u64) -> Two {
    Two { a, b }
}

#[test]
fn exercise_1_two_part_numbers() {
    // (2 + 5i)(3 + 4i) = 6 - 20 + (8 + 15)i = -14 + 23i -> 8 + i
    assert_eq!(two(2, 5).mul(two(3, 4), 11), two(8, 1));
    // (5 + 3i)(5 + 8i) = 25 - 24 + (40 + 15)i = 1 + 55i -> 1
    assert_eq!(two(5, 3).mul(two(5, 8), 11), Two::ONE);
}

#[test]
fn exercise_2_the_hand_on_59() {
    let t = Toy::new(59).unwrap();
    let g = t.pairing(t.base, t.base);
    let hand: Vec<Two> = (0..5).map(|k| g.pow(k, 59)).collect();
    assert_eq!(
        hand,
        [Two::ONE, two(42, 19), two(46, 3), two(46, 56), two(42, 40)]
    );
    let e23 = t.pairing(t.hide(2), t.hide(3));
    assert_eq!(e23, two(42, 19));
    // 6 on the 5-hour clock is 1; and e^2 × e^4 by hand
    assert_eq!(g.pow(6, 59), e23);
    assert_eq!(two(46, 3).mul(two(42, 40), 59), two(42, 19));
}

#[test]
fn exercise_3_the_cheat() {
    let t = Toy::new(59).unwrap();
    // c = 7 is 2 on the 5-hour clock: e([7]P, P) = e(P, P)^2 = 46 + 3i
    assert_eq!(t.hide(7), t.hide(2));
    assert_eq!(t.pairing(t.hide(7), t.base), two(46, 3));
    assert_ne!(
        t.pairing(t.hide(7), t.base),
        t.pairing(t.hide(2), t.hide(3))
    );
    // c = 11 is 1, the same hidden point as 6
    assert_eq!(t.hide(11), t.hide(6));
    assert_eq!(t.hide(11), Pt::At(35, 31));
}

#[test]
fn exercise_4_hidden_product_check() {
    yourturn::check_all(yourturn::answers::check).unwrap();
}
