//! The answers to chapter 13's "Your turn", in code/ch13-plonk/answers/:
//! x^2 + x = 6 as PLONK rows and its running product by hand, and the
//! reader's running product and broken wire.

#[path = "../examples/ch13_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::circuit::{Builder, clock254};
use mum::clock::Clock;
use mum::plonk::gates::{self, running_product};
use mum::plonk::toy;
use mum::r1cs::Sum;
use veil::bignum::Big;
use yourturn::{answers, check_all};

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

/// x^2 + x = 6 with x = 2: out public, x private, x2 = x·x, x2 + x = out.
fn quadratic(k: Clock) -> Builder {
    let mut b = Builder::new(k);
    let out = b.public("out", 6);
    let x = b.private("x", 2);
    let x2 = b.mul(&Sum::wire(x), &Sum::wire(x), "x2", "x times x");
    let sum = Sum(vec![(x2, n(1)), (x, n(1))]);
    b.require(&sum, &Sum::wire(0), &Sum::wire(out), "x2 + x is out");
    b
}

#[test]
fn exercise_1_three_rows_and_their_running_product() {
    // the rows, in plain numbers
    let b = quadratic(clock254());
    let l = gates::layout(&b.r1cs);
    assert_eq!(l.gates.len(), 3);
    let k = clock254();
    let cols = l.columns(&l.values(&k, &b.values));
    assert_eq!(cols[0], vec![n(6), n(2), n(4)]);
    assert_eq!(cols[1], vec![n(0), n(2), n(2)]);
    assert_eq!(cols[2], vec![n(0), n(4), n(6)]);
    assert!(l.failing(&k, &cols, &[n(6)]).is_empty());
    // the running product on the 17-hour clock, beta = 2, gamma = 3,
    // the rows at 1, 4, 16 and 13 (row 3 empty)
    let k = toy::clock();
    let b = quadratic(k.clone());
    let l = gates::layout(&b.r1cs);
    let mut cols = l.columns(&l.values(&k, &b.values));
    for c in cols.iter_mut() {
        c.push(n(0));
    }
    let seats = gates::seats(&k, &toy::hours());
    let plan = gates::plan(&l, &seats);
    assert_eq!(plan[0], vec![n(14), n(8), n(12), n(13)]);
    let z: Vec<Big> = running_product(&k, &cols, &seats, &plan, &n(2), &n(3))
        .iter()
        .map(|s| s.after.clone())
        .collect();
    assert_eq!(z, vec![n(15), n(2), n(1), n(1)]);
}

#[test]
fn exercise_3_your_product_and_your_broken_wire() {
    assert!(check_all(answers::product, answers::cheat).is_ok());
}
