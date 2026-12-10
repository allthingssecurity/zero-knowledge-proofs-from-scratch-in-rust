//! Chapter 5's toolbox: the small pieces of circuit that real claims are
//! made of. "This wire is 0 or 1", "this number fits in n bits", "this
//! number is less than that one", "is this zero?" and "if this, then
//! that", each a few rows written with chapter 4's builder.

use crate::circuit::Builder;
use crate::r1cs::Sum;
use veil::bignum::Big;

/// A plain number as a sum: k times the wire `one` (wire 0).
pub fn number(b: &Builder, k: u64) -> Sum {
    Sum(vec![(0, b.clock().hour(&Big::from_u64(k)))])
}

/// The sum x + y.
pub fn add(x: &Sum, y: &Sum) -> Sum {
    Sum(x.0.iter().chain(&y.0).cloned().collect())
}

/// The sum x - y: y's weights turned round to their negatives.
pub fn sub(b: &Builder, x: &Sum, y: &Sum) -> Sum {
    let neg = |(w, k): &(usize, Big)| (*w, b.clock().sub(&Big::zero(), k));
    Sum(x.0.iter().cloned().chain(y.0.iter().map(neg)).collect())
}

/// 2 to the power i, as a weight.
fn two_to(i: usize) -> Big {
    (0..i).fold(Big::from_u64(1), |p, _| p.add(&p))
}

/// "x is 0 or 1": the row x * (x - 1) = 0. Only 0 and 1 make it hold:
/// a product on a prime clock is 0 only when a factor is 0.
pub fn is_bit(b: &mut Builder, x: &Sum, what: &str) {
    let x_minus_1 = sub(b, x, &number(b, 1));
    b.require(x, &x_minus_1, &Sum::default(), what);
}

/// "x fits in n bits": n new wires, x's bits from the lowest, each
/// checked to be 0 or 1, and one row (bit0 + 2 bit1 + 4 bit2 + ...) * 1
/// = x. n + 1 rows. The weighted sum is at most 2^n - 1, below the
/// clock's top, so it never wraps: x is a whole number from 0 to 2^n - 1.
pub fn bits(b: &mut Builder, x: &Sum, n: usize, name: &str) -> Vec<usize> {
    let v = b.value(x);
    let mut out = Vec::new();
    let mut weighted = Sum::default();
    for i in 0..n {
        let bit = b.private(&format!("{name}[{i}]"), v.bit(i) as u64);
        is_bit(b, &Sum::wire(bit), &format!("{name}[{i}] is 0 or 1"));
        weighted.0.push((bit, two_to(i)));
        out.push(bit);
    }
    let what = format!("the bits of {name} add up to it");
    b.require(&weighted, &Sum::wire(0), x, &what);
    out
}

/// "x < y" for numbers of n bits, as a sum that is 1 (yes) or 0 (no).
/// d = x + 2^n - y lies from 1 to 2^n - 1 when x < y, and from 2^n up
/// when not, so the top bit of d's n + 1 bits says "not less". n + 2
/// rows. Both x and y must already fit in n bits: this function does
/// not check them (circomlib's LessThan does not either).
pub fn less_than(
    b: &mut Builder,
    x: &Sum,
    y: &Sum,
    n: usize,
    name: &str,
) -> Sum {
    let shifted = add(x, &Sum(vec![(0, two_to(n))]));
    let d = sub(b, &shifted, y);
    let d_bits = bits(b, &d, n + 1, name);
    sub(b, &number(b, 1), &Sum::wire(d_bits[n]))
}

/// "Is x zero?" as a new wire, `out`: 1 if x is 0, else 0. Peggy also
/// supplies a helper, 1 / x (or 0 when x is 0). Two rows:
///   x * inv = 1 - out   (x not 0: inv is 1 / x, so out must be 0)
///   x * out = 0         (x not 0: out must be 0; x = 0: anything goes,
///                        and row 1 then says 0 = 1 - out, so out = 1)
pub fn is_zero(b: &mut Builder, x: &Sum, name: &str) -> usize {
    let v = b.value(x);
    let clock = b.clock().clone();
    let inv = clock.inv(&v).unwrap_or_else(Big::zero);
    let inv = b.private_big(&format!("{name}.inv"), inv);
    let out = b.private(&format!("{name}.out"), v.is_zero() as u64);
    let one_minus_out = sub(b, &number(b, 1), &Sum::wire(out));
    let what = format!("{name}: x times its helper is 1 - out");
    b.require(x, &Sum::wire(inv), &one_minus_out, &what);
    let what = format!("{name}: x times out is 0");
    b.require(x, &Sum::wire(out), &Sum::default(), &what);
    out
}

/// "If c then x, else y": a new wire holding c * (x - y) + y, and the
/// one row c * (x - y) = out - y. c must be 0 or 1, and this function
/// does not check it: a c that comes from less_than or is_zero is a bit
/// already; a c that Peggy supplies needs is_bit.
pub fn select(b: &mut Builder, c: &Sum, x: &Sum, y: &Sum, name: &str) -> usize {
    let x_minus_y = sub(b, x, y);
    let v = b.clock().add(
        &b.clock().mul(&b.value(c), &b.value(&x_minus_y)),
        &b.value(y),
    );
    let out = b.private_big(name, v);
    let out_minus_y = sub(b, &Sum::wire(out), y);
    let what = format!("{name} is x if c = 1, y if c = 0");
    b.require(c, &x_minus_y, &out_minus_y, &what);
    out
}

/// "x equals y": the row x * 1 = y.
pub fn equal(b: &mut Builder, x: &Sum, y: &Sum, what: &str) {
    b.require(x, &Sum::wire(0), y, what);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::clock254;
    use crate::clock::Clock;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    fn holds(b: &Builder) -> bool {
        b.r1cs.failing(&b.values).is_empty()
    }

    #[test]
    fn bits_of_13() {
        // 13 = 8 + 4 + 1: bits 1, 0, 1, 1 from the lowest; 5 rows
        let mut b = Builder::new(Clock::new(n(23)));
        let x = b.private("x", 13);
        let bs = bits(&mut b, &Sum::wire(x), 4, "x");
        let v: Vec<Big> = bs.iter().map(|&w| b.values[w].clone()).collect();
        assert_eq!(v, [1, 0, 1, 1].map(n).to_vec());
        assert_eq!(b.r1cs.rows.len(), 5);
        assert!(holds(&b));
        // 20 does not fit in 4 bits: the sum row fails, whatever the bits
        let mut b = Builder::new(Clock::new(n(23)));
        let x = b.private("x", 20);
        bits(&mut b, &Sum::wire(x), 4, "x");
        assert_eq!(b.r1cs.failing(&b.values), vec![4]);
    }

    #[test]
    fn less_than_by_hand() {
        // 3 < 6: d = 3 + 8 - 6 = 5, bits 1 0 1 0 from the lowest: top
        // bit 0, so yes
        let cases = [(3, 6, 1), (6, 3, 0), (5, 5, 0)];
        for (x, y, want) in cases {
            let mut b = Builder::new(Clock::new(n(23)));
            let (x, y) = (b.private("x", x), b.private("y", y));
            let lt = less_than(&mut b, &Sum::wire(x), &Sum::wire(y), 3, "d");
            assert_eq!(b.value(&lt), n(want));
            assert_eq!(b.r1cs.rows.len(), 5);
            assert!(holds(&b));
        }
        // the wrap: 22 is not a 3-bit number, and 22 + 8 - 6 = 24 is hour 1
        let mut b = Builder::new(Clock::new(n(23)));
        let (x, y) = (b.private("x", 22), b.private("y", 6));
        let lt = less_than(&mut b, &Sum::wire(x), &Sum::wire(y), 3, "d");
        assert_eq!(b.value(&lt), n(1));
        assert!(holds(&b));
    }

    #[test]
    fn born_before_the_cutoff() {
        // the age check: LessThan(32), 33 bits and one sum row
        for (date, want) in [(20080314, 1), (20090101, 0)] {
            let mut b = Builder::new(clock254());
            let (x, y) = (b.private("x", date), b.private("y", 20081211));
            let lt = less_than(&mut b, &Sum::wire(x), &Sum::wire(y), 32, "d");
            assert_eq!(b.value(&lt), n(want));
            assert_eq!(b.r1cs.rows.len(), 34);
            assert!(holds(&b));
        }
    }

    #[test]
    fn is_zero_and_select() {
        let mut b = Builder::new(Clock::new(n(23)));
        let x = b.private("x", 5);
        let z = is_zero(&mut b, &Sum::wire(x), "z");
        assert_eq!(b.values[z - 1], n(14)); // 5 * 14 = 70 = 3 * 23 + 1
        assert_eq!(b.values[z], n(0));
        let y = b.private("y", 0);
        let z = is_zero(&mut b, &Sum::wire(y), "w");
        assert_eq!(b.values[z], n(1));
        assert!(holds(&b));
        // the cheats: out = 1 (and helper 0) for x = 5; out = 0 for x = 0
        let mut w = b.values.clone();
        (w[2], w[3]) = (n(0), n(1));
        assert_eq!(b.r1cs.failing(&w), vec![1]);
        let mut w = b.values.clone();
        w[6] = n(0);
        assert_eq!(b.r1cs.failing(&w), vec![2]);
        // select: c = 1 gives 1000, c = 0 gives 50
        for (c, want) in [(1, 1000), (0, 50)] {
            let mut b = Builder::new(clock254());
            let c = b.private("c", c);
            is_bit(&mut b, &Sum::wire(c), "c is 0 or 1");
            let (hi, lo) = (number(&b, 1000), number(&b, 50));
            let out = select(&mut b, &Sum::wire(c), &hi, &lo, "limit");
            assert_eq!(b.values[out], n(want));
            assert!(holds(&b));
        }
    }
}
