//! Chapter 16: what goes wrong. Each tool here makes one real failure
//! small enough to run, so that the chapter can show it and what stops
//! it. None of it belongs in a real prover.
//!
//! - `forget`: a circuit with one of its rows left out (the
//!   under-constrained circuit, 95 of the 99 circuit bugs in Chaliasos and
//!   co-authors' survey, USENIX Security 2024);
//! - `witnesses`: a second-witness search, every value of every private
//!   wire on a tiny clock; a learning tool, not an analyser;
//! - `leaked_points` and `move_public`: a Groth16 setup that publishes one
//!   point too many, in the spirit of Zcash's 2018 counterfeiting bug;
//! - the careless PLONK transcript is in `plonk::transcript::Hashing`.

use crate::circuit::Builder;
use crate::clock::Clock;
use crate::curve::{Curve, Point};
use crate::groth16::{self, Proof, Waste};
use crate::r1cs::{R1cs, Sum};
use crate::toolbox::bits;
use veil::bignum::Big;

/// Leave out every row whose description starts with `what`, as a writer
/// in a hurry might. The wires and their values stay; only the demand is
/// gone. Returns how many rows went.
pub fn forget(b: &mut Builder, what: &str) -> usize {
    let before = b.r1cs.rows.len();
    b.r1cs.rows.retain(|row| !row.what.starts_with(what));
    before - b.r1cs.rows.len()
}

/// The most private-wire combinations `witnesses` will try.
pub const SEARCH_LIMIT: u64 = 10_000_000;

/// Every witness for these public numbers: each private wire takes every
/// hour of the circuit's clock, and a combination is kept when every row
/// holds. Only for tiny clocks and a few private wires (at most
/// `SEARCH_LIMIT` combinations); real tools ask a solver instead.
pub fn witnesses(r1cs: &R1cs, public: &[Big]) -> Result<Vec<Vec<Big>>, String> {
    if public.len() != r1cs.public {
        return Err(format!(
            "{} public numbers, the circuit has {}",
            public.len(),
            r1cs.public
        ));
    }
    let hours = r1cs.clock.n.to_dec();
    let n: u64 = hours
        .parse()
        .map_err(|_| "the search needs a tiny clock".to_string())?;
    let private = r1cs.wires() - 1 - r1cs.public;
    let mut total: u64 = 1;
    for _ in 0..private {
        total = total
            .checked_mul(n)
            .filter(|&t| t <= SEARCH_LIMIT)
            .ok_or(format!("{n}^{private} combinations: too many to try"))?;
    }
    let mut w = vec![Big::from_u64(1)];
    w.extend(public.iter().cloned());
    w.resize(r1cs.wires(), Big::zero());
    let first = 1 + r1cs.public;
    let mut digits = vec![0u64; private];
    let mut found = Vec::new();
    for _ in 0..total {
        for (i, d) in digits.iter().enumerate() {
            w[first + i] = Big::from_u64(*d);
        }
        if r1cs.failing(&w).is_empty() {
            found.push(w.clone());
        }
        // the next combination, like an odometer
        for d in digits.iter_mut() {
            *d += 1;
            if *d < n {
                break;
            }
            *d = 0;
        }
    }
    Ok(found)
}

/// The 17-hour clock, for the search's toys.
pub fn clock17() -> Clock {
    Clock::new(Big::from_u64(17))
}

/// Chapter 5's "x fits in 2 bits" on the 17-hour clock: x public, its
/// bits b[0] and b[1] private, three rows (each bit is 0 or 1, and
/// b[0] + 2·b[1] = x). With `forget_b1`, the row "b[1] is 0 or 1" is gone.
pub fn two_bits(x: u64, forget_b1: bool) -> Builder {
    let mut b = Builder::new(clock17());
    let xw = b.public("x", x);
    bits(&mut b, &Sum::wire(xw), 2, "b");
    if forget_b1 {
        forget(&mut b, "b[1] is 0 or 1");
    }
    b
}

/// The points a careless setup publishes besides the keys: for each wire
/// listed (public wires, 1 to the number of public numbers), its tie over
/// delta, hidden: [tie_j / delta]G1. A correct setup publishes these only
/// for the private wires (chapter 10's `l1`). They come from the waste,
/// like every other piece, so throwing the waste away afterwards does not
/// take them back.
pub fn leaked_points(w: &Waste, r1cs: &R1cs, wires: &[usize]) -> Vec<Point> {
    let k = groth16::clock();
    let g1 = Curve::bn254();
    let (at, _) = w.wires_at_s(r1cs, &k);
    let one_over_delta = k.inv(&w.delta).expect("delta is not 0");
    wires
        .iter()
        .map(|&j| {
            g1.mul_fast(&k.mul(&w.tie(&at[j], &k), &one_over_delta), &g1.g)
        })
        .collect()
}

/// The forger's whole job: take a proof anyone may see, for the public
/// numbers `old`, and turn it into one for `new`. Victor's public part
/// moves by (new - old) times each wire's tie, divided by gamma and
/// multiplied back by gamma; C, divided by delta and multiplied back by
/// delta, must move by the same amount the other way. `leaked[i]` is
/// public number i's leaked point, or `None` if the setup kept it back.
/// No witness, no waste.
pub fn move_public(
    p: &Proof,
    leaked: &[Option<Point>],
    old: &[Big],
    new: &[Big],
) -> Result<Proof, String> {
    if old.len() != new.len() || leaked.len() != old.len() {
        return Err("one leaked point, old and new number per public".into());
    }
    let k = groth16::clock();
    let g1 = Curve::bn254();
    let mut c = p.c.clone();
    for (i, ((o, n), l)) in old.iter().zip(new).zip(leaked).enumerate() {
        if o == n {
            continue;
        }
        let l = l
            .as_ref()
            .ok_or(format!("public number {} has no leaked point", i + 1))?;
        let by = k.sub(n, o);
        c = g1.add(&c, &g1.neg(&g1.mul_fast(&by, l)));
    }
    Ok(Proof {
        a: p.a.clone(),
        b: p.b.clone(),
        c,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::{read_grid, sudoku};
    use crate::groth16::{Dice, setup, verify, with_public_rows};
    use crate::seeded::Seeded;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn two_bits_search() {
        // the full circuit: 0 to 3 have one witness each, 4 to 16 none
        for x in 0..17 {
            let b = two_bits(x, false);
            let found = witnesses(&b.r1cs, &[n(x)]).unwrap();
            assert_eq!(found.len(), if x < 4 { 1 } else { 0 }, "x = {x}");
        }
        // without b[1]'s row: every x has two, b[0] = 0 and b[0] = 1
        for x in 0..17 {
            let b = two_bits(x, true);
            assert_eq!(witnesses(&b.r1cs, &[n(x)]).unwrap().len(), 2);
        }
        // x = 3: (1, 1), and (0, 10) since 2 · 10 = 20 = 17 + 3
        let b = two_bits(3, true);
        let found = witnesses(&b.r1cs, &[n(3)]).unwrap();
        let pairs: Vec<(Big, Big)> =
            found.iter().map(|w| (w[2].clone(), w[3].clone())).collect();
        assert!(pairs.contains(&(n(1), n(1))));
        assert!(pairs.contains(&(n(0), n(10))));
    }

    #[test]
    fn forget_counts_rows() {
        let mut b = two_bits(3, false);
        assert_eq!(b.r1cs.rows.len(), 3);
        assert_eq!(forget(&mut b, "b["), 2);
        assert_eq!(b.r1cs.rows.len(), 1);
    }

    #[test]
    fn one_leaked_point_moves_one_given() {
        let mini = include_str!("../../ch02-envelopes/mini.txt");
        let peggy = include_str!("../../ch02-envelopes/mini-peggy.txt");
        let wrong = include_str!("../../ch11-ceremony/wrong4.txt");
        let (puzzle, grid) =
            (read_grid(mini, 4).unwrap(), read_grid(peggy, 4).unwrap());
        let wrong = read_grid(wrong, 4).unwrap();
        let b = sudoku(4, &puzzle, &grid);
        let r1cs = with_public_rows(&b.r1cs);
        let mut dice = Dice::Seeded(Seeded::new(20261210));
        let w = Waste::draw(&mut dice, r1cs.rows.len()).unwrap();
        let (pk, vk) = setup(&r1cs, &w);
        let masks = (dice.hour(&groth16::clock()).unwrap(), n(7));
        let proof = groth16::prove(&pk, &r1cs, &b.values, (&masks.0, &masks.1))
            .unwrap();
        let old: Vec<Big> = puzzle.iter().map(|&d| n(d as u64)).collect();
        let new: Vec<Big> = wrong.iter().map(|&d| n(d as u64)).collect();
        assert!(verify(&vk, &old, &proof).unwrap());
        // the two puzzles differ in one given, r1c3: public wire 3
        let mut leaked = vec![None; 16];
        leaked[2] = Some(leaked_points(&w, &r1cs, &[3]).remove(0));
        let forged = move_public(&proof, &leaked, &old, &new).unwrap();
        assert!(verify(&vk, &new, &forged).unwrap());
        assert!(!verify(&vk, &new, &proof).unwrap());
        // with no leaked point for that given, the forger is stuck
        assert!(move_public(&proof, &vec![None; 16], &old, &new).is_err());
    }
}
