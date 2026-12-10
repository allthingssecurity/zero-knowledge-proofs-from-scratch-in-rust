//! R1CS: every equation of a circuit in one shape,
//!
//!   (a sum of wires) * (a sum of wires) = (a sum of wires),
//!
//! each wire times a weight, on a prime clock. A list of such rows is a
//! rank-1 constraint system. Wire 0 always holds 1, so a sum can carry a
//! plain number: 5 * wire 0 is 5.

use crate::clock::Clock;
use veil::bignum::Big;

/// A sum of wires, each times a weight: [(0, 5), (2, 1), (4, 1)] is
/// 5 * one + 1 * x + 1 * x3. Weights are hours on the clock, so -1 is
/// written as the hour just below the top.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sum(pub Vec<(usize, Big)>);

impl Sum {
    /// One wire, with weight 1.
    pub fn wire(w: usize) -> Sum {
        Sum(vec![(w, Big::from_u64(1))])
    }

    /// The value of the sum for one list of wire values: each wire's
    /// value times its weight, added up on the clock.
    pub fn value(&self, clock: &Clock, w: &[Big]) -> Big {
        let mut total = Big::zero();
        for (wire, weight) in &self.0 {
            total = clock.add(&total, &clock.mul(weight, &w[*wire]));
        }
        total
    }
}

/// One row: a * b = c, and a line saying what it checks.
#[derive(Clone, Debug)]
pub struct Row {
    pub a: Sum,
    pub b: Sum,
    pub c: Sum,
    pub what: String,
}

/// A whole circuit as rows. Wire 0 is the constant 1; wires 1 to
/// `public` are the public inputs Victor sees; every other wire is
/// private, Peggy's alone.
#[derive(Clone, Debug)]
pub struct R1cs {
    pub clock: Clock,
    pub names: Vec<String>,
    pub public: usize,
    pub rows: Vec<Row>,
}

impl R1cs {
    pub fn wires(&self) -> usize {
        self.names.len()
    }

    /// The three sums of one row, for these wire values.
    pub fn sides(&self, row: &Row, w: &[Big]) -> [Big; 3] {
        let c = &self.clock;
        [row.a.value(c, w), row.b.value(c, w), row.c.value(c, w)]
    }

    /// Does the row hold: (a sum) * (b sum) = (c sum) on the clock?
    pub fn holds(&self, row: &Row, w: &[Big]) -> bool {
        let [a, b, c] = self.sides(row, w);
        self.clock.mul(&a, &b) == c
    }

    /// Victor's check, row by row: the numbers of the rows that fail.
    /// Empty means every equation holds.
    pub fn failing(&self, w: &[Big]) -> Vec<usize> {
        assert_eq!(w.len(), self.wires(), "one value per wire");
        (0..self.rows.len())
            .filter(|&i| !self.holds(&self.rows[i], w))
            .collect()
    }

    /// The number of nonzero weights in all rows: what the rows cost to
    /// write down.
    pub fn weights(&self) -> usize {
        self.rows
            .iter()
            .map(|r| r.a.0.len() + r.b.0.len() + r.c.0.len())
            .sum()
    }
}
