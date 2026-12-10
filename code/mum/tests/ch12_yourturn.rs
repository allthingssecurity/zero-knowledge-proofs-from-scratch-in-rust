//! The answers to chapter 12's "Your turn", in code/ch12-kzg/answers/: the
//! pencil opening of 2x + 3 checks out, the reader's opening and check
//! pass, and opening at the hour s makes every receipt pass on the toy.

#[path = "../examples/ch12_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::kzg::toy;
use yourturn::{answers, check_all};

#[test]
fn exercise_1_two_x_plus_three_by_hand() {
    let s = toy::Setup::with_s(5, 1);
    let c = s.commit(&[3, 2]);
    assert_eq!(c, s.toy.hide(13)); // f(5) = 13
    let (q, y) = s.divide(&[3, 2], 4);
    assert_eq!((q.clone(), y), (vec![2], 11)); // f(4) = 11, quotient 2
    let w = s.commit(&q);
    assert_eq!(w, s.toy.hide(2));
    assert!(s.verify(c, 4, 11, w));
    assert!(!s.verify(c, 4, 12, w));
}

#[test]
fn exercise_2_your_opening_and_your_check() {
    assert!(check_all(answers::curve, answers::open, answers::check).is_ok());
}

#[test]
fn exercise_3_opening_at_s_itself() {
    // A(x) = 10x^2 + 10x at z = s = 5: [s]P - [5]P is O, so the right hand
    // never turns, and any receipt passes once y is A(5) = 11
    let s = toy::Setup::with_s(5, 2);
    let c = s.commit(&[0, 10, 10]);
    let passing = (0..17)
        .filter(|&k| s.verify(c, 5, 11, s.toy.hide(k)))
        .count();
    assert_eq!(passing, 17);
    // and a wrong value still fails, whatever the receipt
    assert!((0..17).all(|k| !s.verify(c, 5, 12, s.toy.hide(k))));
}
