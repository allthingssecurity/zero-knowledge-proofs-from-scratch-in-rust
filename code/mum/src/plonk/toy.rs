//! Chapter 13 by hand: chapter 4's cubic, x^3 + x + 5 = 35, as PLONK rows
//! on the 17-hour clock. Four rows (the public one and chapter 4's
//! three) sit at the hours 1, 4, 16 and 13, the powers of 4; the seats
//! are 1, 4, 16, 13 for column a, twice those for b (2, 8, 15, 9) and
//! three times for c (3, 12, 14, 5). The same code as the full size
//! (`gates.rs`), on a clock small enough for a pencil.

use super::gates::{self, Layout, Step};
use crate::circuit;
use crate::clock::Clock;
use veil::bignum::Big;

pub const HOURS: u64 = 17;
/// 4^4 = 256 = 15 × 17 + 1: the rows' root on the 17-hour clock
pub const W: u64 = 4;
/// Victor's two random numbers in the chapter's worked example
pub const BETA: u64 = 2;
pub const GAMMA: u64 = 3;

pub fn clock() -> Clock {
    Clock::new(Big::from_u64(HOURS))
}

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

/// The rows' hours: 1, 4, 16, 13.
pub fn hours() -> Vec<Big> {
    let k = clock();
    let mut h = vec![n(1)];
    for i in 1..4 {
        h.push(k.mul(&h[i - 1], &n(W)));
    }
    h
}

/// The cubic as PLONK rows (on any clock: the rows do not depend on it).
pub fn layout(k: &Clock) -> Layout {
    gates::layout(&circuit::cubic(k.clone(), 3, 35).r1cs)
}

/// The columns a, b, c for Peggy's x. With `row3_b`, the cheat: x in
/// every place but row 3's b, which holds this number instead.
pub fn columns(k: &Clock, x: u64, row3_b: Option<u64>) -> [Vec<Big>; 3] {
    let b = circuit::cubic(k.clone(), x, 35);
    let l = gates::layout(&b.r1cs);
    let mut cols = l.columns(&l.values(k, &b.values));
    if let Some(v) = row3_b {
        cols[1][3] = k.hour(&n(v));
    }
    cols
}

/// Seats and the plan on the 17-hour clock.
pub fn seats_and_plan() -> ([Vec<Big>; 3], [Vec<Big>; 3]) {
    let k = clock();
    let seats = gates::seats(&k, &hours());
    let plan = gates::plan(&layout(&k), &seats);
    (seats, plan)
}

/// The running product row by row for these columns.
pub fn running(cols: &[Vec<Big>; 3], beta: u64, gamma: u64) -> Vec<Step> {
    let (seats, plan) = seats_and_plan();
    gates::running_product(&clock(), cols, &seats, &plan, &n(beta), &n(gamma))
}

/// Of Victor's 17 × 17 choices of beta and gamma, how many bring the
/// cheat's running product back to 1: (with beta = 0, with any other).
pub fn lucky_pairs(cols: &[Vec<Big>; 3]) -> (usize, usize) {
    let (mut zero, mut other) = (0, 0);
    for beta in 0..HOURS {
        for gamma in 0..HOURS {
            if running(cols, beta, gamma)[3].after == n(1) {
                if beta == 0 {
                    zero += 1;
                } else {
                    other += 1;
                }
            }
        }
    }
    (zero, other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poly::Poly;

    fn ns(v: &[u64]) -> Vec<Big> {
        v.iter().map(|&x| n(x)).collect()
    }

    #[test]
    fn four_rows_and_their_seats() {
        assert_eq!(hours(), ns(&[1, 4, 16, 13]));
        let (seats, plan) = seats_and_plan();
        assert_eq!(seats[1], ns(&[2, 8, 15, 9]));
        assert_eq!(seats[2], ns(&[3, 12, 14, 5]));
        // out: a0 <-> c3; x: a1 -> b1 -> b2 -> b3 -> a1
        assert_eq!(plan[0], ns(&[5, 8, 12, 14]));
        assert_eq!(plan[1], ns(&[2, 15, 9, 4]));
        assert_eq!(plan[2], ns(&[3, 16, 13, 1]));
        // (x - 1)(x - 4)(x - 16)(x - 13) = x^4 - 1 on the 17-hour clock
        let k = clock();
        let mut z = Poly::from_u64(&k, &[1]);
        for h in hours() {
            z = z.mul(&k, &Poly::new(vec![k.sub(&n(0), &h), n(1)]));
        }
        assert_eq!(z, Poly::from_u64(&k, &[16, 0, 0, 0, 1]));
    }

    #[test]
    fn the_running_product_comes_back_only_for_peggy() {
        let k = clock();
        let honest = columns(&k, 3, None);
        let z: Vec<Big> = running(&honest, BETA, GAMMA)
            .iter()
            .map(|s| s.after.clone())
            .collect();
        assert_eq!(z, ns(&[15, 4, 8, 1]));
        // the cheat: x = 2 everywhere but row 3's b, which holds 22 -> 5
        let cheat = columns(&k, 2, Some(22));
        let l = layout(&k);
        assert!(l.failing(&k, &cheat, &[n(1)]).is_empty());
        let z: Vec<Big> = running(&cheat, BETA, GAMMA)
            .iter()
            .map(|s| s.after.clone())
            .collect();
        assert_eq!(z, ns(&[15, 2, 6, 6]));
        // only beta = 0, where the seats drop out, lets her through
        assert_eq!(lucky_pairs(&cheat), (11, 0));
    }
}
