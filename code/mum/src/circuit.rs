//! A small circuit builder. A Rust program describes the computation one
//! multiplication at a time; the builder writes down the R1CS rows and,
//! at the same time, the value of every wire for Peggy's input: the
//! witness. Then the book's two circuits: x^3 + x + 5 = out, and Peggy's
//! Sudoku checker.

use crate::clock::Clock;
use crate::r1cs::{R1cs, Row, Sum};
use std::collections::HashMap;
use veil::bignum::Big;

/// The 254-bit prime circom uses by default, and with it most proof
/// systems of this kind; where this particular prime comes from is
/// chapter 7's story. Numbers on this clock never wrap in the book's
/// circuits: a Sudoku digit is at most 9.
pub const R: &str = "218882428718392752222464057452572750885483\
                     64400416034343698204186575808495617";

/// The prime clock of `R` hours.
pub fn clock254() -> Clock {
    Clock::new(Big::parse(R).expect("R is a decimal number"))
}

/// Rows and wire values, built together.
#[derive(Clone)]
pub struct Builder {
    pub r1cs: R1cs,
    pub values: Vec<Big>,
    inverses: HashMap<Vec<u8>, Big>,
}

impl Builder {
    /// A circuit with one wire, wire 0, which always holds 1.
    pub fn new(clock: Clock) -> Builder {
        Builder {
            r1cs: R1cs {
                clock,
                names: vec!["one".to_string()],
                public: 0,
                rows: Vec::new(),
            },
            values: vec![Big::from_u64(1)],
            inverses: HashMap::new(),
        }
    }

    pub fn clock(&self) -> &Clock {
        &self.r1cs.clock
    }

    fn new_wire(&mut self, name: &str, value: Big) -> usize {
        self.r1cs.names.push(name.to_string());
        self.values.push(self.r1cs.clock.hour(&value));
        self.values.len() - 1
    }

    /// A public input: Victor sees its value. Public inputs come first,
    /// right after wire 0, as circom orders them too.
    pub fn public(&mut self, name: &str, value: u64) -> usize {
        assert_eq!(self.r1cs.public + 1, self.values.len(), "public first");
        self.r1cs.public += 1;
        self.new_wire(name, Big::from_u64(value))
    }

    /// A public input with any hour of the clock as its value, however
    /// large: a list's root, a vote's stub (chapter 14).
    pub fn public_big(&mut self, name: &str, value: Big) -> usize {
        assert_eq!(self.r1cs.public + 1, self.values.len(), "public first");
        self.r1cs.public += 1;
        self.new_wire(name, value)
    }

    /// A private input: Peggy's alone.
    pub fn private(&mut self, name: &str, value: u64) -> usize {
        self.new_wire(name, Big::from_u64(value))
    }

    /// A private wire with any hour of the clock as its value, however
    /// large: an inverse, or a cheat's number near the top of the clock.
    pub fn private_big(&mut self, name: &str, value: Big) -> usize {
        self.new_wire(name, value)
    }

    /// The value of a sum, for the wires built so far.
    pub fn value(&self, s: &Sum) -> Big {
        s.value(self.clock(), &self.values)
    }

    /// The sum wire - k: weight 1 on the wire, -k on wire 0 (the 1).
    pub fn minus(&self, wire: usize, k: u64) -> Sum {
        let neg = self.clock().sub(&Big::zero(), &Big::from_u64(k));
        Sum(vec![(wire, Big::from_u64(1)), (0, neg)])
    }

    /// The sum a - b.
    pub fn diff(&self, a: usize, b: usize) -> Sum {
        let neg = self.clock().sub(&Big::zero(), &Big::from_u64(1));
        Sum(vec![(a, Big::from_u64(1)), (b, neg)])
    }

    /// The row x * y = z. It adds no wire: it only demands.
    pub fn require(&mut self, x: &Sum, y: &Sum, z: &Sum, what: &str) {
        self.r1cs.rows.push(Row {
            a: x.clone(),
            b: y.clone(),
            c: z.clone(),
            what: what.to_string(),
        });
    }

    /// A multiplication gate: a new wire holding x times y, and the row
    /// x * y = new wire that pins its value down.
    pub fn mul(&mut self, x: &Sum, y: &Sum, name: &str, what: &str) -> usize {
        let v = self.clock().mul(&self.value(x), &self.value(y));
        let w = self.new_wire(name, v);
        self.require(x, y, &Sum::wire(w), what);
        w
    }

    /// "x is not 0": a new wire holding 1 / x, and the row x * (1/x) = 1.
    /// When x is 0 there is no inverse (chapter 3): the wire holds 0, and
    /// the row fails, as it must, whatever value the wire holds.
    pub fn not_zero(&mut self, x: &Sum, name: &str, what: &str) -> usize {
        let v = self.value(x);
        let key = v.to_be_bytes(32).expect("an hour fits 32 bytes");
        let clock = self.r1cs.clock.clone();
        let inv = self
            .inverses
            .entry(key)
            .or_insert_with(|| clock.inv(&v).unwrap_or_else(Big::zero))
            .clone();
        let w = self.new_wire(name, inv);
        self.require(x, &Sum::wire(w), &Sum::wire(0), what);
        w
    }
}

/// x^3 + x + 5 = out, written as gates: x * x = x2, x2 * x = x3, and the
/// additions folded into one row that multiplies by the 1 of wire 0.
/// Wires: one, out (public), x (private), x2, x3.
pub fn cubic(clock: Clock, x: u64, out: u64) -> Builder {
    let mut b = Builder::new(clock);
    let out = b.public("out", out);
    let x = b.private("x", x);
    let (xs, one) = (Sum::wire(x), Sum::wire(0));
    let x2 = b.mul(&xs, &xs, "x2", "x times x");
    let x3 = b.mul(&Sum::wire(x2), &xs, "x3", "x2 times x");
    let five = Big::from_u64(5);
    let sum = Sum(vec![
        (x3, Big::from_u64(1)),
        (x, Big::from_u64(1)),
        (0, five),
    ]);
    b.require(&sum, &one, &Sum::wire(out), "x3 + x + 5 is out");
    b
}

/// The side of a box: 2 for the 4-by-4 grid, 3 for the 9-by-9.
pub fn box_side(n: usize) -> usize {
    if n == 4 { 2 } else { 3 }
}

/// A cell's name, r1c1 to r9c9 (rows and columns counted from 1).
pub fn cell_name(n: usize, cell: usize) -> String {
    format!("r{}c{}", cell / n + 1, cell % n + 1)
}

/// The 3n groups of an n-by-n Sudoku, each a list of n cells: the rows,
/// then the columns, then the boxes, with names.
pub fn groups(n: usize) -> Vec<(String, Vec<usize>)> {
    let k = box_side(n);
    let mut out = Vec::new();
    for g in 0..n {
        out.push((
            format!("row {}", g + 1),
            (0..n).map(|j| g * n + j).collect(),
        ));
    }
    for g in 0..n {
        let cells = (0..n).map(|j| j * n + g).collect();
        out.push((format!("column {}", g + 1), cells));
    }
    for g in 0..n {
        let (top, left) = (g / k * k, g % k * k);
        let cells = (0..n).map(|j| (top + j / k) * n + left + j % k).collect();
        out.push((format!("box {}", g + 1), cells));
    }
    out
}

/// "This cell holds 1 to n": (x - 1)(x - 2)...(x - n) = 0, as a chain of
/// n - 1 multiplications. A product on a prime clock is 0 only when one
/// of its factors is 0, so x must be one of 1 to n.
fn range_check(b: &mut Builder, x: usize, n: u64, name: &str, cell: usize) {
    let mut acc = b.minus(x, 1);
    for k in 2..n {
        let what =
            format!("{name} holds 1 to {n}: step {} of {}", k - 1, n - 1);
        let t = format!("t[{cell}][{}]", k - 2);
        let x_k = b.minus(x, k);
        acc = Sum::wire(b.mul(&acc, &x_k, &t, &what));
    }
    let what = format!("{name} holds 1 to {n}: step {} of {}", n - 1, n - 1);
    let x_n = b.minus(x, n);
    b.require(&acc, &x_n, &Sum::default(), &what);
}

/// Peggy's Sudoku checker for an n-by-n grid (n = 4 or 9). The puzzle is
/// public (0 for an empty cell); Peggy's digits are private.
pub fn sudoku(n: usize, puzzle: &[u8], digits: &[u8]) -> Builder {
    let mut b = Builder::new(clock254());
    let p: Vec<usize> = (0..n * n)
        .map(|i| b.public(&format!("puzzle[{i}]"), puzzle[i] as u64))
        .collect();
    let x: Vec<usize> = (0..n * n)
        .map(|i| b.private(&format!("cell[{i}]"), digits[i] as u64))
        .collect();
    // 1. Every cell holds 1 to n: n - 1 rows each.
    for (i, &xi) in x.iter().enumerate() {
        range_check(&mut b, xi, n as u64, &cell_name(n, i), i);
    }
    // 2. In every group, every pair of cells differs: one row per pair.
    for (g, (group, cells)) in groups(n).iter().enumerate() {
        let mut k = 0;
        for i in 0..n {
            for j in i + 1..n {
                let (ci, cj) = (cells[i], cells[j]);
                let what = format!(
                    "{group}: {} and {} differ",
                    cell_name(n, ci),
                    cell_name(n, cj)
                );
                let d = b.diff(x[ci], x[cj]);
                b.not_zero(&d, &format!("inv[{g}][{k}]"), &what);
                k += 1;
            }
        }
    }
    // 3. The givens: puzzle * (digit - puzzle) = 0. An empty cell has
    // puzzle 0, and 0 * anything = 0; a given cell forces digit = puzzle.
    for i in 0..n * n {
        let what = format!("{} agrees with the puzzle", cell_name(n, i));
        let d = b.diff(x[i], p[i]);
        b.require(&Sum::wire(p[i]), &d, &Sum::default(), &what);
    }
    b
}

/// An n-by-n grid from text: n lines of n characters, a digit or `.` for
/// an empty cell (0); lines starting with `#` are comments.
pub fn read_grid(text: &str, n: usize) -> Result<Vec<u8>, String> {
    let mut cells = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.chars().count() != n {
            return Err(format!("line {}: expected {n} characters", i + 1));
        }
        for ch in line.chars() {
            match ch {
                '.' => cells.push(0),
                '1'..='9' if (ch as u8 - b'0') as usize <= n => {
                    cells.push(ch as u8 - b'0')
                }
                _ => return Err(format!("line {}: bad '{ch}'", i + 1)),
            }
        }
    }
    if cells.len() != n * n {
        return Err(format!("{} cells, expected {}", cells.len(), n * n));
    }
    Ok(cells)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    const MINI: &str = include_str!("../../ch02-envelopes/mini.txt");
    const MINI_PEGGY: &str =
        include_str!("../../ch02-envelopes/mini-peggy.txt");
    const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
    const PEGGY: &str = include_str!("../../ch01-cave/peggy.txt");
    const STUCK: &str = include_str!("../../ch01-cave/stuck.txt");

    #[test]
    fn cubic_by_hand_on_the_23_hour_clock() {
        // Section 4.2: x = 3, wires one, out, x, x2, x3 = 1, 12, 3, 9, 4.
        let b = cubic(Clock::new(n(23)), 3, 35);
        assert_eq!(b.values, [1, 12, 3, 9, 4].map(n).to_vec());
        assert!(b.r1cs.failing(&b.values).is_empty());
        assert_eq!(b.r1cs.rows.len(), 3);
        // the same circuit on the 254-bit clock: nothing wraps
        let b = cubic(clock254(), 3, 35);
        assert_eq!(b.values, [1, 35, 3, 9, 27].map(n).to_vec());
        assert!(b.r1cs.failing(&b.values).is_empty());
        // a cheat with x = 4: 64 + 4 + 5 = 73, and row 3 fails
        let b = cubic(clock254(), 4, 35);
        assert_eq!(b.r1cs.failing(&b.values), vec![2]);
    }

    #[test]
    fn range_check_by_hand() {
        // Section 4.4, 4-by-4: x = 3 passes; x = 5 fails the last step.
        let mut b = Builder::new(Clock::new(n(23)));
        let x = b.private("x", 3);
        range_check(&mut b, x, 4, "x", 0);
        assert_eq!(b.values[2..], [n(2), n(0)]);
        assert!(b.r1cs.failing(&b.values).is_empty());
        let mut b = Builder::new(Clock::new(n(23)));
        let x = b.private("x", 5);
        range_check(&mut b, x, 4, "x", 0);
        assert_eq!(b.values[2..], [n(12), n(1)]); // 24 = 23 + 1
        assert_eq!(b.r1cs.failing(&b.values), vec![2]);
        // On a 12-hour clock, not prime, x = 6 slips through: 5 * 4 * 3
        // * 2 = 120 = 10 * 12.
        let mut b = Builder::new(Clock::new(n(12)));
        let x = b.private("x", 6);
        range_check(&mut b, x, 4, "x", 0);
        assert!(b.r1cs.failing(&b.values).is_empty());
    }

    #[test]
    fn counts_4x4_and_9x9() {
        let puzzle = read_grid(MINI, 4).unwrap();
        let peggy = read_grid(MINI_PEGGY, 4).unwrap();
        let b = sudoku(4, &puzzle, &peggy);
        assert_eq!(b.r1cs.rows.len(), 16 * 3 + 12 * 6 + 16);
        assert_eq!(b.r1cs.rows.len(), 136);
        assert_eq!(b.r1cs.wires(), 137);
        assert_eq!(b.r1cs.public, 16);
        assert!(b.r1cs.failing(&b.values).is_empty());
        let puzzle = read_grid(PUZZLE, 9).unwrap();
        let peggy = read_grid(PEGGY, 9).unwrap();
        let b = sudoku(9, &puzzle, &peggy);
        assert_eq!(b.r1cs.rows.len(), 81 * 8 + 27 * 36 + 81);
        assert_eq!(b.r1cs.rows.len(), 1701);
        assert_eq!(b.r1cs.wires(), 1702);
        assert!(b.r1cs.failing(&b.values).is_empty());
    }

    #[test]
    fn the_stuck_grid_fails_two_rows() {
        let puzzle = read_grid(PUZZLE, 9).unwrap();
        let stuck = read_grid(STUCK, 9).unwrap();
        let b = sudoku(9, &puzzle, &stuck);
        let bad = b.r1cs.failing(&b.values);
        assert_eq!(bad.len(), 2);
        assert!(b.r1cs.rows[bad[0]].what.contains("r1c1 and r1c9"));
        assert!(b.r1cs.rows[bad[1]].what.contains("r2c3 and r2c4"));
    }

    #[test]
    fn groups_match_chapter_1() {
        let g = groups(9);
        let u = crate::sudoku::units();
        for i in 0..27 {
            assert_eq!(g[i].1, u[i].to_vec());
        }
        assert_eq!(groups(4)[8].1, vec![0, 1, 4, 5]); // box 1 of the 4-by-4
    }
}
