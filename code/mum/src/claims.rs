//! Chapter 5: small claims written as circuits with the toolbox. Each is
//! one short function: the wires first, public before private, then one
//! line per rule of the claim.

use crate::circuit::{Builder, clock254};
use crate::r1cs::Sum;
use crate::toolbox::{add, bits, equal, less_than, number};
use veil::bignum::Big;

/// Mia's door: "my birth date is before the cutoff", dates written as
/// 8-digit numbers (20081211 is 11 December 2008), which fit in 32 bits
/// and keep their order. `check_date` adds the rows that make the date a
/// 32-bit number; section 5.4 shows what happens without them.
pub fn born_before(cutoff: u64, date: Big, check_date: bool) -> Builder {
    let mut b = Builder::new(clock254());
    let cutoff = b.public("cutoff", cutoff);
    let date = b.private_big("date", date);
    let (date, cutoff) = (Sum::wire(date), Sum::wire(cutoff));
    if check_date {
        bits(&mut b, &date, 32, "date");
    }
    let before = less_than(&mut b, &date, &cutoff, 32, "d");
    let one = number(&b, 1);
    equal(&mut b, &before, &one, "date < cutoff");
    b
}

/// "I know two numbers whose product is n, and neither is 1." Both fit
/// in 7 bits, so x * y is at most 127 * 127 = 16,129: the product cannot
/// wrap round the clock, and the clock's product is the school product.
pub fn factor(n: u64, x: Big, y: Big) -> Builder {
    let mut b = Builder::new(clock254());
    let n = b.public("n", n);
    let (x, y) = (b.private_big("x", x), b.private_big("y", y));
    b.require(
        &Sum::wire(x),
        &Sum::wire(y),
        &Sum::wire(n),
        "x times y is n",
    );
    let (x_1, y_1) = (b.minus(x, 1), b.minus(y, 1));
    b.not_zero(&x_1, "xone.inv", "x is not 1");
    b.not_zero(&y_1, "yone.inv", "y is not 1");
    bits(&mut b, &Sum::wire(x), 7, "xbits");
    bits(&mut b, &Sum::wire(y), 7, "ybits");
    b
}

/// "I know x with x^3 + x + 5 = 35": chapter 4's circuit, written with
/// the toolbox's add and equal.
pub fn cubic(x: u64) -> Builder {
    let mut b = Builder::new(clock254());
    let out = b.public("out", 35);
    let x = b.private("x", x);
    let xs = Sum::wire(x);
    let x2 = b.mul(&xs, &xs, "x2", "x times x");
    let x3 = b.mul(&Sum::wire(x2), &xs, "x3", "x2 times x");
    let left = add(&add(&Sum::wire(x3), &xs), &number(&b, 5));
    equal(&mut b, &left, &Sum::wire(out), "x3 + x + 5 is out");
    b
}

/// "My secret number is between lo and hi" (18 and 120 in the book):
/// x fits in 7 bits, lo - 1 < x, and x < hi + 1.
pub fn between(lo: u64, hi: u64, x: Big) -> Builder {
    let mut b = Builder::new(clock254());
    let (lo, hi) = (b.public("lo", lo), b.public("hi", hi));
    let x = Sum::wire(b.private_big("x", x));
    let one = number(&b, 1);
    bits(&mut b, &x, 7, "xbits");
    let lo_minus_1 = b.minus(lo, 1);
    let above = less_than(&mut b, &lo_minus_1, &x, 7, "above");
    equal(&mut b, &above, &one, "lo - 1 < x");
    let hi_plus_1 = add(&Sum::wire(hi), &one);
    let below = less_than(&mut b, &x, &hi_plus_1, 7, "below");
    equal(&mut b, &below, &one, "x < hi + 1");
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    fn failing(b: &Builder) -> usize {
        b.r1cs.failing(&b.values).len()
    }

    #[test]
    fn row_counts() {
        assert_eq!(
            born_before(20081211, n(20080314), true).r1cs.rows.len(),
            68
        );
        assert_eq!(factor(91, n(7), n(13)).r1cs.rows.len(), 19);
        assert_eq!(cubic(3).r1cs.rows.len(), 3);
        assert_eq!(between(18, 120, n(19)).r1cs.rows.len(), 28);
        assert_eq!(between(18, 120, n(19)).r1cs.wires(), 27);
    }

    #[test]
    fn right_and_wrong_witnesses() {
        assert_eq!(failing(&born_before(20081211, n(20080314), true)), 0);
        assert_eq!(failing(&born_before(20081211, n(20090101), true)), 1);
        assert_eq!(failing(&factor(91, n(7), n(13))), 0);
        assert_eq!(failing(&factor(91, n(1), n(91))), 1);
        assert_eq!(failing(&cubic(3)), 0);
        assert_eq!(failing(&cubic(4)), 1);
        assert_eq!(failing(&between(18, 120, n(19))), 0);
        assert_eq!(failing(&between(18, 120, n(17))), 1);
        assert_eq!(failing(&between(18, 120, n(121))), 1);
    }

    #[test]
    fn the_wrap_needs_the_input_checks() {
        let r = clock254();
        let minus_1 = r.sub(&Big::zero(), &n(1));
        // a birth date at the top of the clock passes without its bits
        assert_eq!(failing(&born_before(20081211, minus_1.clone(), false)), 0);
        assert!(failing(&born_before(20081211, minus_1, true)) > 0);
        // 2 times "91 / 2" is 91 on the clock; the 7-bit check stops it
        let half = r.mul(&n(91), &r.inv(&n(2)).unwrap());
        let b = factor(91, n(2), half);
        let bad = b.r1cs.failing(&b.values);
        assert!(!bad.is_empty());
        assert!(bad.iter().all(|&i| b.r1cs.rows[i].what.contains("ybits")));
    }
}
