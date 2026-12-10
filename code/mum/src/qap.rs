//! From rows to curves: a quadratic arithmetic program (QAP).
//!
//! Row j of an R1CS (counted from 1) sits at the hour j. Peggy's three
//! totals of each row, a·w, b·w and c·w, become three curves A, B and C
//! through those hours. Then
//!
//!   every row holds: (a·w) × (b·w) = (c·w) at row j, for every j
//!   = A × B - C is 0 at the hours 1, 2, ..., n
//!   = Z divides A × B - C, where Z = (x - 1)(x - 2)...(x - n),
//!
//! so Peggy can write A × B - C = H × Z with nothing left over, and Victor
//! can test that one equation at one random hour.

use crate::clock::Clock;
use crate::poly::{Poly, interpolate, interpolate_many, vanishing};
use crate::r1cs::{R1cs, Sum};
use veil::bignum::Big;

/// What the circuit gives everyone: the hour of each row, and Z, the curve
/// that is 0 at exactly those hours (the vanishing polynomial).
#[derive(Clone, Debug)]
pub struct Qap {
    pub clock: Clock,
    pub hours: Vec<Big>,
    pub z: Poly,
}

/// Peggy's curves for one witness: A, B, C through the row totals, and
/// H and the remainder from dividing A × B - C by Z. For a witness that
/// satisfies every row the remainder is 0.
#[derive(Clone, Debug)]
pub struct Curves {
    pub a: Poly,
    pub b: Poly,
    pub c: Poly,
    pub h: Poly,
    pub rest: Poly,
}

impl Qap {
    /// Row j at the hour j, and Z through them all.
    pub fn new(r1cs: &R1cs) -> Qap {
        let clock = r1cs.clock.clone();
        let hours: Vec<Big> =
            (1..=r1cs.rows.len() as u64).map(Big::from_u64).collect();
        let z = vanishing(&clock, &hours);
        Qap { clock, hours, z }
    }

    pub fn rows(&self) -> usize {
        self.hours.len()
    }

    /// The three totals of every row for the witness w: the values A, B
    /// and C must take at the row hours.
    pub fn totals(r1cs: &R1cs, w: &[Big]) -> [Vec<Big>; 3] {
        let mut out = [Vec::new(), Vec::new(), Vec::new()];
        for row in &r1cs.rows {
            for (list, v) in out.iter_mut().zip(r1cs.sides(row, w)) {
                list.push(v);
            }
        }
        out
    }

    /// Peggy's first step: the curves A, B and C through the row totals.
    pub fn abc(&self, r1cs: &R1cs, w: &[Big]) -> [Poly; 3] {
        let [a, b, c] = Qap::totals(r1cs, w);
        let lists: [&[Big]; 3] = [&a, &b, &c];
        let mut curves = interpolate_many(&self.clock, &self.hours, &lists);
        let c = curves.pop().expect("three curves");
        let b = curves.pop().expect("three curves");
        let a = curves.pop().expect("three curves");
        [a, b, c]
    }

    /// Peggy's second step: A × B - C, divided by Z.
    pub fn quotient(&self, a: &Poly, b: &Poly, c: &Poly) -> (Poly, Poly) {
        let k = &self.clock;
        let top = a.mul(k, b).sub(k, c);
        top.divrem(k, &self.z).expect("Z is not 0")
    }

    /// Both steps.
    pub fn curves(&self, r1cs: &R1cs, w: &[Big]) -> Curves {
        let [a, b, c] = self.abc(r1cs, w);
        let (h, rest) = self.quotient(&a, &b, &c);
        Curves { a, b, c, h, rest }
    }

    /// Victor's one-point check at the hour s: A(s) × B(s) - C(s) must
    /// equal H(s) × Z(s). The degrees are checked too: A, B and C go
    /// through n hours, so below n; H at most n - 2. Without that limit a
    /// cheat could hide a curve with a root at every hour of a small clock.
    pub fn check_at(&self, p: &Curves, s: &Big) -> bool {
        if !self.degrees_ok(p) {
            return false;
        }
        let (left, right) = self.sides_at(p, s);
        left == right
    }

    /// The two sides of the check at s: A(s) × B(s) - C(s) and H(s) × Z(s).
    pub fn sides_at(&self, p: &Curves, s: &Big) -> (Big, Big) {
        let k = &self.clock;
        let left =
            k.sub(&k.mul(&p.a.eval(k, s), &p.b.eval(k, s)), &p.c.eval(k, s));
        (left, k.mul(&p.h.eval(k, s), &self.z.eval(k, s)))
    }

    pub fn degrees_ok(&self, p: &Curves) -> bool {
        let n = self.rows();
        let below =
            |q: &Poly, limit: usize| q.degree().is_none_or(|d| d < limit);
        below(&p.a, n) && below(&p.b, n) && below(&p.c, n) && below(&p.h, n - 1)
    }

    /// The circuit's own curves for one wire, the same for every witness:
    /// through (row j's hour, the wire's weight in row j's first, second
    /// and third sums). Peggy's A is the sum of every wire's first curve
    /// times that wire's value (see `combine`).
    pub fn wire_curves(&self, r1cs: &R1cs, wire: usize) -> [Poly; 3] {
        let weight = |s: &Sum| {
            let mut total = Big::zero();
            for (w, k) in &s.0 {
                if *w == wire {
                    total = self.clock.add(&total, k);
                }
            }
            total
        };
        let col = |pick: fn(&crate::r1cs::Row) -> &Sum| -> Vec<Big> {
            r1cs.rows.iter().map(|r| weight(pick(r))).collect()
        };
        let k = &self.clock;
        [
            interpolate(k, &self.hours, &col(|r| &r.a)),
            interpolate(k, &self.hours, &col(|r| &r.b)),
            interpolate(k, &self.hours, &col(|r| &r.c)),
        ]
    }

    /// Wire i's curve times its value w[i], all added up.
    pub fn combine(&self, per_wire: &[Poly], w: &[Big]) -> Poly {
        let mut total = Poly::default();
        for (p, v) in per_wire.iter().zip(w) {
            total = total.add(&self.clock, &p.scale(&self.clock, v));
        }
        total
    }

    /// How many of the 3 × wires circuit curves are not 0: a wire that
    /// never appears in any first sum has the curve 0 there.
    pub fn nonzero_wire_curves(r1cs: &R1cs) -> [usize; 3] {
        let mut seen = vec![[false; 3]; r1cs.wires()];
        for row in &r1cs.rows {
            for (k, s) in [&row.a, &row.b, &row.c].into_iter().enumerate() {
                for (w, weight) in &s.0 {
                    if !weight.is_zero() {
                        seen[*w][k] = true;
                    }
                }
            }
        }
        let count = |k: usize| seen.iter().filter(|s| s[k]).count();
        [count(0), count(1), count(2)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::{clock254, cubic};
    use crate::poly::random_hour;
    use crate::seeded::Seeded;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn the_cubic_on_the_17_hour_clock() {
        // Sections 6.6 to 6.8: x^3 + x + 5 = 35 with x = 3.
        let b = cubic(Clock::new(n(17)), 3, 35);
        let k = &b.r1cs.clock;
        let q = Qap::new(&b.r1cs);
        assert_eq!(q.z, Poly::from_u64(k, &[11, 11, 11, 1]));
        let [ta, tb, tc] = Qap::totals(&b.r1cs, &b.values);
        assert_eq!(
            (ta, tb, tc),
            (
                vec![n(3), n(9), n(1)],
                vec![n(3), n(3), n(1)],
                vec![n(9), n(10), n(1)]
            )
        );
        let p = q.curves(&b.r1cs, &b.values);
        assert_eq!(p.a, Poly::from_u64(k, &[0, 10, 10]));
        assert_eq!(p.b, Poly::from_u64(k, &[1, 3, 16]));
        assert_eq!(p.c, Poly::from_u64(k, &[15, 16, 12]));
        assert_eq!(p.h, Poly::from_u64(k, &[11, 7]));
        assert!(p.rest.is_zero());
        // Peggy passes at every hour of the clock
        assert!((0..17).all(|s| q.check_at(&p, &n(s))));
        // the circuit's own curves give the same A, B, C
        let per: Vec<[Poly; 3]> = (0..b.r1cs.wires())
            .map(|i| q.wire_curves(&b.r1cs, i))
            .collect();
        for (k_, want) in [&p.a, &p.b, &p.c].into_iter().enumerate() {
            let list: Vec<Poly> = per.iter().map(|c| c[k_].clone()).collect();
            assert_eq!(q.combine(&list, &b.values), *want);
        }
    }

    #[test]
    fn the_cheat_passes_only_at_the_rows_she_got_right() {
        // x = 4: rows 1 and 2 hold, row 3 does not. Her remainder is 0 at
        // the hours 1 and 2 only, and there alone she passes.
        let b = cubic(Clock::new(n(17)), 4, 35);
        let q = Qap::new(&b.r1cs);
        let p = q.curves(&b.r1cs, &b.values);
        assert_eq!(p.rest, Poly::from_u64(&q.clock, &[4, 11, 2]));
        let pass: Vec<u64> =
            (0..17).filter(|&s| q.check_at(&p, &n(s))).collect();
        assert_eq!(pass, vec![1, 2]);
    }

    #[test]
    fn the_mini_sudoku_divides_and_a_wrong_grid_does_not() {
        let read = crate::circuit::read_grid;
        let mini = include_str!("../../ch02-envelopes/mini.txt");
        let peggy = include_str!("../../ch02-envelopes/mini-peggy.txt");
        let puzzle = read(mini, 4).unwrap();
        let good = read(peggy, 4).unwrap();
        let mut bad = good.clone();
        bad[2] = 3; // r1c3 holds 3: two 3s in row 1
        let mut rng = Seeded::new(20261210);
        for (grid, ok) in [(good, true), (bad, false)] {
            let b = crate::circuit::sudoku(4, &puzzle, &grid);
            assert_eq!(b.r1cs.failing(&b.values).is_empty(), ok);
            let q = Qap::new(&b.r1cs);
            let p = q.curves(&b.r1cs, &b.values);
            assert_eq!(p.rest.is_zero(), ok);
            assert_eq!(q.z.degree(), Some(136));
            for _ in 0..20 {
                let s = random_hour(&clock254(), &mut rng);
                assert_eq!(q.check_at(&p, &s), ok);
            }
        }
    }
}
