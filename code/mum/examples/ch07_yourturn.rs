//! Chapter 7, your turn: exercise 4, which says right or wrong.
//!   cargo run -q --release --example ch07_yourturn             # yours
//!   cargo run -q --release --example ch07_yourturn -- --answers
//! Exercises 1 to 3 are for a pencil (byhand.py checks them). Answers:
//! code/ch07-curves/answers/ (mum's tests check them).

use mum::clock::Clock;
use mum::curve::{Curve, Point};
use mum::seeded::Seeded;
use veil::bignum::Big;

#[path = "../../ch07-curves/answers/mine.rs"]
pub mod answers;

/// YOUR CODE for 4a: is `p` a point of the curve `c`? Both numbers must
/// be below p (`c.clock.n`) and y^2 must equal x^3 + 3 (`c.b` is the 3).
/// O is a point. Tools: `c.clock.mul`, `c.clock.add` (section 7.9).
fn my_is_point(c: &Curve, p: &Point) -> bool {
    let _ = (c, p); // your check here
    true
}

/// YOUR CODE for 4b: `hidden` holds [a0]G, [a1]G, [a2]G, ..., Peggy's
/// numbers hidden. Return [a0 + a1 * hour + a2 * hour^2 + ...]G without
/// knowing any a. Tools: `c.add`, `c.mul` (section 7.6 shows the sum).
fn my_evaluate(c: &Curve, hidden: &[Point], hour: &Big) -> Point {
    let _ = (hidden, hour); // your sum here
    c.g.clone()
}

pub type IsPoint = fn(&Curve, &Point) -> bool;
pub type Evaluate = fn(&Curve, &[Point], &Big) -> Point;

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

/// A point as "(x, y)", long numbers cut to their first 8 digits.
fn show(p: &Point) -> String {
    let d = |v: &Big| {
        let s = v.to_dec();
        if s.len() > 10 {
            format!("{}...", &s[..8])
        } else {
            s
        }
    };
    match p {
        Point::Infinity => "O".to_string(),
        Point::At(x, y) => format!("({}, {})", d(x), d(y)),
    }
}

/// Points that must pass and points that must not, on both curves.
pub fn check_points(mine: IsPoint) -> Result<String, String> {
    let (t, c) = (Curve::tiny(), Curve::bn254());
    let p_plus_1 = c.clock.n.add(&n(1));
    let good = [
        (&t, Point::xy(5, 4)),
        (&t, Point::xy(1, 2)),
        (&t, Point::Infinity),
        (&c, c.g.clone()),
        (&c, c.hide(&n(5))),
    ];
    let bad = [
        (&t, Point::xy(4, 4)),
        (&t, Point::xy(0, 3)),
        (&t, Point::xy(8, 2)), // (1, 2) written with 8 for 1
        (&c, Point::xy(1, 3)),
        (&c, Point::At(p_plus_1, n(2))),
    ];
    for (curve, p) in &good {
        if !mine(curve, p) {
            return Err(format!("4a: {} is a point, but was refused", show(p)));
        }
    }
    for (curve, p) in &bad {
        if mine(curve, p) {
            return Err(format!("4a: {} is not a point, but passed", show(p)));
        }
    }
    Ok("4a right: 5 points accepted, 5 impostors refused".to_string())
}

/// B(x) = 4x^2 + x + 6 hidden on the tiny curve and evaluated at hour 2;
/// then random curves on BN254 at random public hours.
pub fn check_evaluate(mine: Evaluate) -> Result<String, String> {
    let t = Curve::tiny();
    let hidden: Vec<Point> = [6, 1, 4].iter().map(|&a| t.hide(&n(a))).collect();
    let got = mine(&t, &hidden, &n(2));
    if got != Point::xy(6, 4) {
        return Err(format!(
            "4b: B(2) hidden should be [11]G = (6, 4), got {}",
            show(&got)
        ));
    }
    let c = Curve::bn254();
    let steps = Clock::new(c.r.clone());
    let mut rng = Seeded::new(20261210);
    let mut random = || {
        steps.hour(&Big::from_limbs((0..4).map(|_| rng.next_u64()).collect()))
    };
    for _ in 0..3 {
        let a: Vec<Big> = (0..4).map(|_| random()).collect();
        let hour = random();
        let hidden: Vec<Point> = a.iter().map(|ai| c.hide(ai)).collect();
        let mut value = Big::zero();
        for ai in a.iter().rev() {
            value = steps.add(&steps.mul(&value, &hour), ai);
        }
        if mine(&c, &hidden, &hour) != c.hide(&value) {
            return Err("4b: a hidden cubic on BN254 came out wrong".into());
        }
    }
    Ok(
        "4b right: (6, 4) on the tiny curve, and 3 hidden cubics on BN254 \
        at random hours"
            .to_string(),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (is_point, evaluate): (IsPoint, Evaluate) = if args.is_empty() {
        (my_is_point, my_evaluate)
    } else if args == ["--answers"] {
        (answers::is_point, answers::evaluate)
    } else {
        eprintln!("usage: ch07_yourturn [--answers]");
        std::process::exit(2);
    };
    let mut failed = false;
    for result in [check_points(is_point), check_evaluate(evaluate)] {
        match result {
            Ok(s) => println!("{s}"),
            Err(e) => {
                println!("not yet: {e}");
                failed = true;
            }
        }
    }
    if failed {
        std::process::exit(1);
    }
}
