//! The answers to chapter 11's "Your turn", in code/ch11-ceremony/answers/:
//! Dev's fourth step by hand checks out, the reader's own step passes
//! every check, and the agreement check catches Ben's cheat.

#[path = "../examples/ch11_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::toypairing::Toy;
use yourturn::{answers, check_agrees, check_contribution};

#[test]
fn exercise_1_dev_adds_a_fourth_step_by_hand() {
    // after Chen: [1], [5], [8]; Dev's 4: 5 * 4 = 20 -> 3, 8 * 16 -> 9
    let t = Toy::new(67).unwrap();
    let e = |a: u64, b: u64| t.pairing(t.hide(a), t.hide(b));
    assert_eq!((5 * 4 % 17, 8 * 16 % 17), (3, 9));
    assert_eq!(e(3, 1), e(5, 4)); // Dev's step
    assert_eq!(e(3, 3), e(9, 1)); // the powers line up
    assert_eq!(2 * 3 * 15 * 4 % 17, 3); // s is the product of four
}

#[test]
fn exercise_2_your_own_step() {
    assert!(check_contribution(answers::contribution).is_ok());
}

#[test]
fn exercise_3_spot_the_cheat() {
    assert!(check_agrees(answers::agrees).is_ok());
}
