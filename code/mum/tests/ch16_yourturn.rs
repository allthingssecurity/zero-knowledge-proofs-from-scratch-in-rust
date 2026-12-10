//! The answers to chapter 16's "Your turn", in
//! code/ch16-what-goes-wrong/answers/: the missing row, the forger's
//! public number, and Leo's cheat; and the pencil numbers of exercise 2.

#[path = "../examples/ch16_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::flaws;
use veil::bignum::Big;
use yourturn::{answers, check_cheat, check_fix, check_forged, is_equal};

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

#[test]
fn exercise_1_the_missing_row() {
    // without the fix, x = 3 and y = 5 have 17 witnesses, one for every
    // out; among them inv 0, out 1: "3 equals 5"
    let b = is_equal(3, 5, |_, _, _| {});
    let found = flaws::witnesses(&b.r1cs, &[n(3), n(5)]).unwrap();
    assert_eq!(found.len(), 17);
    assert!(found.iter().any(|w| w[3] == n(0) && w[4] == n(1)));
    assert!(check_fix(answers::fix).is_ok());
}

#[test]
fn exercise_2_the_forgers_number() {
    // by hand on the 17-hour clock: x = 1, shift 3, n = 4, xi = 2:
    // 1 - 3 · 4 · (2 - 1) = -11, which is 6; and section 16.12's
    // x = 1, shift 2, xi = 5: 1 - 2 · 4 · (5 - 1) = -31, which is 3
    let forged =
        |x: i64, shift: i64, xi: i64| (x - shift * 4 * (xi - 1)).rem_euclid(17);
    assert_eq!(forged(1, 3, 2), 6);
    assert_eq!(forged(1, 2, 5), 3);
    let r = check_forged(answers::forged_number);
    assert!(r.is_ok(), "{r:?}");
}

#[test]
fn exercise_3_leos_cheat() {
    assert!(check_cheat(answers::cheat).is_ok());
}
