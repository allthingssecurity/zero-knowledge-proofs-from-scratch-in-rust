//! The answers to chapter 7's "Your turn", in code/ch07-curves/answers/:
//! the Rust ones pass the example's checks, and the pencil ones agree with
//! mum's curve.

#[path = "../examples/ch07_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::curve::{Curve, Point};
use veil::bignum::Big;

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

#[test]
fn exercise_1_add_two_points() {
    // (4, 5) + (5, 3) is [4]G + [6]G = [10]G = (2, 5)
    let t = Curve::tiny();
    assert_eq!(t.slope(&Point::xy(4, 5), &Point::xy(5, 3)), Some(n(5)));
    assert_eq!(t.add(&Point::xy(4, 5), &Point::xy(5, 3)), Point::xy(2, 5));
    assert_eq!(t.steps_to(&Point::xy(2, 5)), Some(10));
}

#[test]
fn exercise_2_five_times_g() {
    // 5 = 101: [2]G = (6, 3), [4]G = (4, 5), [4]G + G = (3, 3)
    let t = Curve::tiny();
    let g2 = t.add(&t.g, &t.g);
    let g4 = t.add(&g2, &g2);
    assert_eq!((g2.clone(), g4.clone()), (Point::xy(6, 3), Point::xy(4, 5)));
    assert_eq!(t.slope(&g2, &g2), Some(n(4)));
    assert_eq!(t.add(&g4, &t.g), Point::xy(3, 3));
    assert_eq!(t.mul(&n(5), &t.g), Point::xy(3, 3));
}

#[test]
fn exercise_3_on_the_curve_or_not() {
    let t = Curve::tiny();
    assert!(t.on_curve(&Point::xy(5, 4)));
    assert!(!t.on_curve(&Point::xy(4, 4)));
    assert!(!t.on_curve(&Point::xy(0, 3)));
}

#[test]
fn exercise_4_the_rust_answers() {
    let a = yourturn::check_points(yourturn::answers::is_point).unwrap();
    assert!(a.starts_with("4a right"));
    let b = yourturn::check_evaluate(yourturn::answers::evaluate).unwrap();
    assert!(b.starts_with("4b right"));
}
