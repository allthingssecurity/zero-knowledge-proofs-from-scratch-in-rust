//! The answers to chapter 6's "Your turn", in code/ch06-polynomials/
//! answers/: the Rust one passes the example's checks, and the pencil
//! ones agree with mum's polynomials.

#[path = "../examples/ch06_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::clock::Clock;
use mum::poly::{Poly, interpolate};
use veil::bignum::Big;

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

#[test]
fn exercise_1_the_curve_through_three_points() {
    // (1, 3), (2, 7), (3, 0) on the 13-hour clock: x^2 + x + 1
    let c = Clock::new(n(13));
    let xs = [n(1), n(2), n(3)];
    let p = interpolate(&c, &xs, &[n(3), n(7), n(0)]);
    assert_eq!(p.text(&c), "x^2 + x + 1");
}

#[test]
fn exercise_2_where_two_curves_agree() {
    let c = Clock::new(n(17));
    let p = Poly::from_u64(&c, &[1, 3, 1]);
    let q = Poly::from_u64(&c, &[7, 2]);
    let agree: Vec<u64> = (0..17)
        .filter(|&x| p.eval(&c, &n(x)) == q.eval(&c, &n(x)))
        .collect();
    assert_eq!(agree, vec![2, 14]);
}

#[test]
fn exercise_3_divide_by_hand() {
    let c = Clock::new(n(17));
    let p = Poly::from_u64(&c, &[2, 0, 0, 1]);
    let d = Poly::from_u64(&c, &[14, 1]); // x - 3
    let (q, r) = p.divrem(&c, &d).unwrap();
    assert_eq!(
        (q.text(&c), r.text(&c)),
        ("x^2 + 3x + 9".into(), "12".into())
    );
    // x^3 + 7 has no remainder: 7 is -27 on this clock
    let (_, r) = Poly::from_u64(&c, &[7, 0, 0, 1]).divrem(&c, &d).unwrap();
    assert!(r.is_zero());
}

#[test]
fn exercise_4_the_one_point_check() {
    let r = yourturn::check(yourturn::answers::check).unwrap();
    assert!(r.starts_with("4 right"));
}
