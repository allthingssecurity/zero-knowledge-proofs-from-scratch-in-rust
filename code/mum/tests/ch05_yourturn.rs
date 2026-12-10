//! The answers to chapter 5's "Your turn", in code/ch05-your-circuits/
//! answers/, must pass the same checks the example runs.

#[path = "../examples/ch05_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use veil::bignum::Big;
use yourturn::answers;

#[test]
fn exercise_2a_the_square() {
    let r = yourturn::check_square(answers::square).unwrap();
    assert!(r.contains("2 rows"));
    // -7 is the other square root of 49 on the clock
    let minus_7 = mum::circuit::clock254().sub(&Big::zero(), &Big::from_u64(7));
    assert!(yourturn::square_holds(answers::square, minus_7).1);
}

#[test]
fn exercise_2b_the_max() {
    let r = yourturn::check_max(answers::max).unwrap();
    assert!(r.contains("11 rows"));
}

#[test]
fn exercise_3_the_missing_row() {
    assert!(yourturn::check_fix(answers::fix).is_ok());
    // without it, the cheat who pays 0 passes
    let b = yourturn::shop(5, 0, |_, _| {});
    assert!(b.r1cs.failing(&b.values).is_empty());
}
