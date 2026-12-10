//! Chapter 11: the ceremony. Many people make one setup together; each
//! multiplies the published powers by a secret of their own and throws it
//! away, so the final secret is the product of all of them, and one
//! trustworthy person is enough to keep it unknown.
//!
//! Phase 1 is the powers of tau, the part every circuit shares, laid out as
//! snarkjs's .ptau file lays it out (`ptau.rs` reads those files):
//!   [s^0], [s^1], ..., [s^(2n-2)] in G1, [s^0], ..., [s^(n-1)] in G2,
//!   [alpha·s^i] and [beta·s^i] in G1 for i below n, and [beta] in G2.
//! Phase 2 turns them into one circuit's Groth16 keys (chapter 10), and a
//! second round of people mixes in delta.
//!
//! The checks are pairing checks, many lines mixed into one with random
//! weights. For learning: plain, slow, not constant-time, never for real
//! secrets.

use crate::bn254::g2::{self, G2, Jac2};
use crate::bn254::pairing::pairing_check;
use crate::clock::Clock;
use crate::curve::{Curve, Jac, Point};
use crate::groth16::{Dice, ProvingKey, VerifyingKey, clock};
use crate::r1cs::{R1cs, Sum};
use std::sync::OnceLock;
use veil::bignum::Big;

fn g1() -> &'static Curve {
    static C: OnceLock<Curve> = OnceLock::new();
    C.get_or_init(Curve::bn254)
}

/// Phase 1: the hidden powers of the secret s, and alpha and beta riding
/// along (Groth16 needs them; chapter 10's section 10.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Powers {
    /// [s^i]G1 for i = 0 .. 2n-2
    pub tau1: Vec<Point>,
    /// [s^i]G2 for i = 0 .. n-1
    pub tau2: Vec<G2>,
    /// [alpha·s^i]G1 and [beta·s^i]G1 for i = 0 .. n-1
    pub alpha1: Vec<Point>,
    pub beta1: Vec<Point>,
    /// [beta]G2
    pub beta2: G2,
}

/// One person's secret numbers. Used once, then thrown away.
#[derive(Clone, Debug)]
pub struct Secret {
    pub tau: Big,
    pub alpha: Big,
    pub beta: Big,
}

/// What a person publishes besides the new powers: a name, and their
/// three numbers hidden in G2, so that anyone can check their step
/// (snarkjs's record does this job with a proof tied to a hash of the
/// file; see `ptau.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub name: String,
    pub tau2: G2,
    pub alpha2: G2,
    pub beta2: G2,
}

/// One check and its answer, for printing.
#[derive(Clone, Debug)]
pub struct Check {
    pub what: String,
    pub ok: bool,
}

impl Powers {
    /// The start: every secret is 1, so every point is a starting point.
    pub fn start(n: usize) -> Powers {
        let (p, q) = (g1().g.clone(), g2::generator());
        Powers {
            tau1: vec![p.clone(); 2 * n - 1],
            tau2: vec![q.clone(); n],
            alpha1: vec![p.clone(); n],
            beta1: vec![p; n],
            beta2: q,
        }
    }

    /// n: how many rows (plus public wires) a circuit may have.
    pub fn n(&self) -> usize {
        self.tau2.len()
    }
}

/// One person's step: multiply [s^i] by t^i (so s becomes s·t), alpha's
/// points by a·t^i, beta's by b·t^i. Nobody needs the old s to do it.
pub fn contribute(p: &Powers, x: &Secret, name: &str) -> (Powers, Record) {
    let (k, c) = (clock(), g1());
    let mut pw = Big::from_u64(1); // t^i
    let mut next = p.clone();
    for i in 0..p.tau1.len() {
        next.tau1[i] = c.mul_fast(&pw, &p.tau1[i]);
        if i < p.n() {
            next.tau2[i] = p.tau2[i].mul_fast(&pw);
            let a = k.mul(&x.alpha, &pw);
            next.alpha1[i] = c.mul_fast(&a, &p.alpha1[i]);
            let b = k.mul(&x.beta, &pw);
            next.beta1[i] = c.mul_fast(&b, &p.beta1[i]);
        }
        pw = k.mul(&pw, &x.tau);
    }
    next.beta2 = p.beta2.mul_fast(&x.beta);
    let q = g2::generator();
    let rec = Record {
        name: name.to_string(),
        tau2: q.mul_fast(&x.tau),
        alpha2: q.mul_fast(&x.alpha),
        beta2: q.mul_fast(&x.beta),
    };
    (next, rec)
}

/// e(a, b) = e(c, d), asked as e(a, b) · e(-c, d) = 1.
pub fn same(a: &Point, b: &G2, c: &Point, d: &G2) -> bool {
    pairing_check(&[(a.clone(), b.clone()), (g1().neg(c), d.clone())])
}

/// A random weight below 2^64: a wrong line survives the mixed check
/// with a chance of about 1 in 2^64.
pub fn weight(dice: &mut Dice) -> Result<Big, String> {
    let w = match dice {
        Dice::Seeded(s) => s.next_u64(),
        Dice::System => {
            let b = veil::random::random_bytes(8)
                .map_err(|e| format!("random bytes: {e}"))?;
            u64::from_be_bytes(b[..8].try_into().expect("8 bytes"))
        }
    };
    Ok(Big::from_u64(w.max(1)))
}

/// ρ_0·P_0 + ρ_1·P_1 + ...: many points mixed into one.
pub fn mix1(points: &[Point], ws: &[Big]) -> Point {
    let mut acc = J1::zero();
    for (p, w) in points.iter().zip(ws) {
        acc = acc.add(&J1::from(p).times(w));
    }
    acc.point()
}

pub fn mix2(points: &[G2], ws: &[Big]) -> G2 {
    let mut acc = J2::zero();
    for (p, w) in points.iter().zip(ws) {
        acc = acc.add(&J2::from(p).times(w));
    }
    acc.point()
}

/// "Each point is the one before, times s": the lines
/// e([s^i], [s]) = e([s^(i+1)], [1]), all mixed into one check.
pub fn lines_up1(
    list: &[Point],
    s2: &G2,
    dice: &mut Dice,
) -> Result<bool, String> {
    let ws = (1..list.len())
        .map(|_| weight(dice))
        .collect::<Result<Vec<_>, _>>()?;
    let left = mix1(&list[..list.len() - 1], &ws);
    let right = mix1(&list[1..], &ws);
    Ok(same(&left, s2, &right, &g2::generator()))
}

/// The same for the G2 list: e([s], [s^i]) = e([1], [s^(i+1)]).
pub fn lines_up2(
    list: &[G2],
    s1: &Point,
    dice: &mut Dice,
) -> Result<bool, String> {
    let ws = (1..list.len())
        .map(|_| weight(dice))
        .collect::<Result<Vec<_>, _>>()?;
    let left = mix2(&list[..list.len() - 1], &ws);
    let right = mix2(&list[1..], &ws);
    Ok(same(s1, &left, &g1().g, &right))
}

/// The checks anyone can run on a file of powers, knowing no secret.
pub fn check_powers(p: &Powers, dice: &mut Dice) -> Result<Vec<Check>, String> {
    let (one1, one2) = (&g1().g, &g2::generator());
    let (s1, s2) = (&p.tau1[1], &p.tau2[1]);
    let mut out = vec![Check {
        what: "the lists start at G1's and G2's starting points".into(),
        ok: p.tau1[0] == *one1 && p.tau2[0] == *one2,
    }];
    out.push(Check {
        what: "[s] is the same s in G1 and in G2".into(),
        ok: same(s1, one2, one1, s2),
    });
    out.push(Check {
        what: format!("{} G1 powers line up", p.tau1.len()),
        ok: lines_up1(&p.tau1, s2, dice)?,
    });
    out.push(Check {
        what: format!("{} G2 powers line up", p.tau2.len()),
        ok: lines_up2(&p.tau2, s1, dice)?,
    });
    out.push(Check {
        what: format!("{} alpha powers line up", p.alpha1.len()),
        ok: lines_up1(&p.alpha1, s2, dice)?,
    });
    out.push(Check {
        what: format!("{} beta powers line up", p.beta1.len()),
        ok: lines_up1(&p.beta1, s2, dice)?,
    });
    out.push(Check {
        what: "[beta] is the same beta in G1 and in G2".into(),
        ok: same(&p.beta1[0], one2, one1, &p.beta2),
    });
    Ok(out)
}

/// One person's step, checked against the powers before it: each of s,
/// alpha and beta was multiplied by the number the record shows hidden.
pub fn check_step(old: &Powers, new: &Powers, r: &Record) -> Vec<Check> {
    let one2 = g2::generator();
    let step = |what: &str, o: &Point, n: &Point, h: &G2| Check {
        what: format!(
            "{}: new {what} = old {what} times the number shown",
            r.name
        ),
        ok: same(n, &one2, o, h),
    };
    vec![
        step("[s]", &old.tau1[1], &new.tau1[1], &r.tau2),
        step("[alpha]", &old.alpha1[0], &new.alpha1[0], &r.alpha2),
        step("[beta]", &old.beta1[0], &new.beta1[0], &r.beta2),
    ]
}

/// A point in (X, Y, Z) form, so that adding costs no division. The
/// conversion below adds tens of thousands of points.
#[derive(Clone, Debug)]
pub struct J1(Option<Jac>);

#[derive(Clone, Debug)]
pub struct J2(Option<Jac2>);

impl J1 {
    pub fn zero() -> J1 {
        J1(None)
    }
    pub fn from(p: &Point) -> J1 {
        match p {
            Point::Infinity => J1(None),
            Point::At(x, y) => J1(Some((x.clone(), y.clone(), one()))),
        }
    }
    pub fn add(&self, o: &J1) -> J1 {
        match (&self.0, &o.0) {
            (None, _) => o.clone(),
            (_, None) => self.clone(),
            (Some(a), Some(b)) => J1(g1().jac_add(a, b)),
        }
    }
    pub fn neg(&self) -> J1 {
        let k = &g1().clock;
        J1(self
            .0
            .as_ref()
            .map(|(x, y, z)| (x.clone(), k.sub(&Big::zero(), y), z.clone())))
    }
    /// k copies, by double-and-add.
    pub fn times(&self, k: &Big) -> J1 {
        let mut acc = J1::zero();
        for i in (0..k.bits()).rev() {
            acc = J1(acc.0.and_then(|a| g1().jac_double(&a)));
            if k.bit(i) {
                acc = acc.add(self);
            }
        }
        acc
    }
    pub fn point(&self) -> Point {
        let Some((x, y, z)) = &self.0 else {
            return Point::Infinity;
        };
        let k = &g1().clock;
        let zi = k.inv(z).expect("Z is not 0");
        let zi2 = k.mul(&zi, &zi);
        Point::At(k.mul(x, &zi2), k.mul(y, &k.mul(&zi2, &zi)))
    }
}

impl J2 {
    pub fn zero() -> J2 {
        J2(None)
    }
    pub fn from(p: &G2) -> J2 {
        match p {
            G2::Infinity => J2(None),
            G2::At(x, y) => {
                J2(Some((x.clone(), y.clone(), crate::bn254::fp2::Fp2::one())))
            }
        }
    }
    pub fn add(&self, o: &J2) -> J2 {
        match (&self.0, &o.0) {
            (None, _) => o.clone(),
            (_, None) => self.clone(),
            (Some(a), Some(b)) => J2(g2::jac_add(a, b)),
        }
    }
    pub fn neg(&self) -> J2 {
        J2(self
            .0
            .as_ref()
            .map(|(x, y, z)| (x.clone(), y.neg(), z.clone())))
    }
    pub fn times(&self, k: &Big) -> J2 {
        let mut acc = J2::zero();
        for i in (0..k.bits()).rev() {
            acc = J2(acc.0.and_then(|a| g2::jac_double(&a)));
            if k.bit(i) {
                acc = acc.add(self);
            }
        }
        acc
    }
    pub fn point(&self) -> G2 {
        let Some((x, y, z)) = &self.0 else {
            return G2::Infinity;
        };
        let zi = z.inv().expect("Z is not 0");
        let zi2 = zi.square();
        G2::At(x.mul(&zi2), y.mul(&zi2.mul(&zi)))
    }
}

fn one() -> Big {
    Big::from_u64(1)
}

/// What the conversion needs of a hidden point: add, take away, scale.
pub trait Hidden: Clone {
    fn plus(&self, o: &Self) -> Self;
    fn minus(&self, o: &Self) -> Self;
    fn scale(&self, k: &Big) -> Self;
}

impl Hidden for J1 {
    fn plus(&self, o: &J1) -> J1 {
        self.add(o)
    }
    fn minus(&self, o: &J1) -> J1 {
        self.add(&o.neg())
    }
    fn scale(&self, k: &Big) -> J1 {
        self.times(k)
    }
}

impl Hidden for J2 {
    fn plus(&self, o: &J2) -> J2 {
        self.add(o)
    }
    fn minus(&self, o: &J2) -> J2 {
        self.add(&o.neg())
    }
    fn scale(&self, k: &Big) -> J2 {
        self.times(k)
    }
}

/// Chapter 10's setup worked out each row's helper curve at s, L_i(s),
/// because it knew s. Here s is hidden, so the helpers are built from the
/// hidden powers [s^t] with additions and multiples by small numbers:
///  1. [(s-1)(s-2)...(s-k) · s^t] for every k, one level from the last:
///     level k+1 at t = level k at t+1, minus (k+1) times level k at t.
///     Level m at t is [Z(s) · s^t], the pieces H needs (`with_h`).
///  2. divided by k!, level k at t = 0 is "s - 1 choose k", hidden;
///  3. Newton's rule for the hours 1, 2, ..., m turns those into the
///     helpers: the sum of N_k·(y - 1)^k, its coefficient of y^i is
///     [L_(i+1)(s)] (worked out with Horner's rule, additions only).
///
/// Returns the m helpers and, with `with_h`, the m - 1 pieces of H.
pub fn rows_at_s<H: Hidden>(
    powers: &[H],
    m: usize,
    with_h: bool,
) -> (Vec<H>, Vec<H>) {
    let k = clock();
    let top = if with_h { 2 * m - 2 } else { m - 1 };
    let mut level: Vec<H> = powers[..=top].to_vec();
    let mut newton = vec![level[0].clone()];
    let levels = if with_h { m } else { m - 1 };
    let mut fact = one();
    for j in 0..levels {
        let n = Big::from_u64(j as u64 + 1);
        level = (0..level.len() - 1)
            .map(|t| level[t + 1].minus(&level[t].scale(&n)))
            .collect();
        if j + 1 < m {
            fact = k.mul(&fact, &n);
            let over = k.inv(&fact).expect("k! is not 0 below r");
            newton.push(level[0].scale(&over));
        }
    }
    let h = if with_h { level } else { Vec::new() };
    // Horner: q = N_(m-1); then q = q·(y - 1) + N_k for k = m-2 .. 0
    let mut q = vec![newton[m - 1].clone()];
    for nk in newton[..m - 1].iter().rev() {
        let mut next = Vec::with_capacity(q.len() + 1);
        next.push(nk.minus(&q[0]));
        for j in 1..q.len() {
            next.push(q[j - 1].minus(&q[j]));
        }
        next.push(q[q.len() - 1].clone());
        q = next;
    }
    (q, h)
}

/// Σ weight · helper over one side's entries for one wire, per wire.
fn per_wire<H: Hidden>(
    r1cs: &R1cs,
    side: fn(&crate::r1cs::Row) -> &Sum,
    rows: &[H],
    zero: H,
) -> Vec<H> {
    let mut out = vec![zero; r1cs.wires()];
    for (row, l) in r1cs.rows.iter().zip(rows) {
        for (w, weight) in &side(row).0 {
            out[*w] = out[*w].plus(&l.scale(weight));
        }
    }
    out
}

/// Phase 2, first half: one circuit's Groth16 keys from the powers alone,
/// with gamma = 1 and delta = 1 (snarkjs does the same; delta comes next,
/// from the second round of people). `r1cs` must carry the public rows.
pub fn circuit_keys(
    p: &Powers,
    r1cs: &R1cs,
) -> Result<(ProvingKey, VerifyingKey), String> {
    let m = r1cs.rows.len();
    if m > p.n() {
        return Err(format!(
            "{m} rows, but the powers serve at most {}",
            p.n()
        ));
    }
    let j1 = |v: &[Point]| v.iter().map(J1::from).collect::<Vec<_>>();
    let (l, h) = rows_at_s(&j1(&p.tau1), m, true);
    let (la, _) = rows_at_s(&j1(&p.alpha1), m, false);
    let (lb, _) = rows_at_s(&j1(&p.beta1), m, false);
    let t2: Vec<J2> = p.tau2.iter().map(J2::from).collect();
    let (l2, _) = rows_at_s(&t2, m, false);
    let a1 = per_wire(r1cs, |r| &r.a, &l, J1::zero());
    let b1 = per_wire(r1cs, |r| &r.b, &l, J1::zero());
    let b2 = per_wire(r1cs, |r| &r.b, &l2, J2::zero());
    // the ties: beta·A_j(s) + alpha·B_j(s) + C_j(s), hidden
    let ta = per_wire(r1cs, |r| &r.a, &lb, J1::zero());
    let tb = per_wire(r1cs, |r| &r.b, &la, J1::zero());
    let tc = per_wire(r1cs, |r| &r.c, &l, J1::zero());
    let ties: Vec<Point> = (0..r1cs.wires())
        .map(|j| ta[j].plus(&tb[j]).plus(&tc[j]).point())
        .collect();
    let points = |v: Vec<J1>| v.iter().map(J1::point).collect::<Vec<_>>();
    let public = r1cs.public;
    let pk = ProvingKey {
        public,
        alpha1: p.alpha1[0].clone(),
        beta1: p.beta1[0].clone(),
        delta1: g1().g.clone(),
        beta2: p.beta2.clone(),
        delta2: g2::generator(),
        a1: points(a1),
        b1: points(b1),
        b2: b2.iter().map(J2::point).collect(),
        l1: ties[public + 1..].to_vec(),
        h1: points(h),
    };
    let vk = VerifyingKey {
        alpha1: pk.alpha1.clone(),
        beta2: pk.beta2.clone(),
        gamma2: g2::generator(),
        delta2: g2::generator(),
        ic: ties[..=public].to_vec(),
    };
    Ok((pk, vk))
}

/// Phase 2, second half: one person mixes in their own d. delta becomes
/// delta·d, and every piece that was divided by delta is divided by d.
pub fn add_delta(
    pk: &ProvingKey,
    vk: &VerifyingKey,
    d: &Big,
) -> (ProvingKey, VerifyingKey) {
    let k = clock();
    let over = k.inv(d).expect("d is not 0");
    let c = g1();
    let mut pk2 = pk.clone();
    pk2.delta1 = c.mul_fast(d, &pk.delta1);
    pk2.delta2 = pk.delta2.mul_fast(d);
    pk2.l1 = pk.l1.iter().map(|p| c.mul_fast(&over, p)).collect();
    pk2.h1 = pk.h1.iter().map(|p| c.mul_fast(&over, p)).collect();
    let mut vk2 = vk.clone();
    vk2.delta2 = pk2.delta2.clone();
    (pk2, vk2)
}

/// A phase-2 step, checked: delta agrees in G1 and G2, and every L and H
/// piece was divided by the same number delta was multiplied by.
pub fn check_delta(
    old: &ProvingKey,
    new: &ProvingKey,
    dice: &mut Dice,
) -> Result<Vec<Check>, String> {
    let one2 = g2::generator();
    let mut out = vec![Check {
        what: "[delta] is the same delta in G1 and in G2".into(),
        ok: same(&new.delta1, &one2, &g1().g, &new.delta2),
    }];
    let olds: Vec<Point> = old.l1.iter().chain(&old.h1).cloned().collect();
    let news: Vec<Point> = new.l1.iter().chain(&new.h1).cloned().collect();
    let ws = (0..olds.len())
        .map(|_| weight(dice))
        .collect::<Result<Vec<_>, _>>()?;
    out.push(Check {
        what: format!("{} pieces divided by the same d", news.len()),
        ok: same(
            &mix1(&news, &ws),
            &new.delta2,
            &mix1(&olds, &ws),
            &old.delta2,
        ),
    });
    out.push(Check {
        what: "everything else unchanged".into(),
        ok: old.a1 == new.a1
            && old.b1 == new.b1
            && old.b2 == new.b2
            && old.alpha1 == new.alpha1
            && old.beta2 == new.beta2,
    });
    Ok(out)
}

/// The secret of everyone together: the product of their numbers.
pub fn product(numbers: &[Big], k: &Clock) -> Big {
    numbers.iter().fold(one(), |acc, x| k.mul(&acc, x))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::{clock254, cubic};
    use crate::groth16::{self as g16, Waste};
    use crate::seeded::Seeded;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn the_toy_ceremony_lands_on_chapter_10s_hour() {
        // Asha 2, Ben 3, Chen 15 on the 17-hour clock: s = 90 -> 5
        let k = Clock::new(n(17));
        assert_eq!(product(&[n(2), n(3), n(15)], &k), n(5));
    }

    #[test]
    fn three_steps_check_and_give_chapter_10s_keys() {
        let mut dice = Dice::Seeded(Seeded::new(11));
        let r1cs = g16::with_public_rows(&cubic(clock254(), 3, 35).r1cs);
        let mut p = Powers::start(8);
        let mut secrets = Vec::new();
        for name in ["Asha", "Ben", "Chen"] {
            let k = clock();
            let x = Secret {
                tau: dice.hour(&k).unwrap(),
                alpha: dice.hour(&k).unwrap(),
                beta: dice.hour(&k).unwrap(),
            };
            let (next, rec) = contribute(&p, &x, name);
            assert!(check_step(&p, &next, &rec).iter().all(|c| c.ok));
            secrets.push(x);
            p = next;
        }
        assert!(check_powers(&p, &mut dice).unwrap().iter().all(|c| c.ok));
        // the same keys as chapter 10's setup with the product as waste
        let k = clock();
        let all = |f: fn(&Secret) -> &Big| {
            product(
                &secrets.iter().map(|x| f(x).clone()).collect::<Vec<_>>(),
                &k,
            )
        };
        let waste = Waste {
            s: all(|x| &x.tau),
            alpha: all(|x| &x.alpha),
            beta: all(|x| &x.beta),
            gamma: n(1),
            delta: n(1),
        };
        let (pk, vk) = circuit_keys(&p, &r1cs).unwrap();
        let (pk10, vk10) = g16::setup(&r1cs, &waste);
        assert_eq!((pk.clone(), vk.clone()), (pk10, vk10));
        let (pk2, vk2) = add_delta(&pk, &vk, &n(7));
        assert!(
            check_delta(&pk, &pk2, &mut dice)
                .unwrap()
                .iter()
                .all(|c| c.ok)
        );
        let b = cubic(clock254(), 3, 35);
        let proof = g16::prove(&pk2, &r1cs, &b.values, (&n(5), &n(9))).unwrap();
        assert!(g16::verify(&vk2, &[n(35)], &proof).unwrap());
    }

    #[test]
    fn a_step_with_different_g1_and_g2_secrets_is_caught() {
        let mut dice = Dice::Seeded(Seeded::new(12));
        let p = Powers::start(4);
        let x = Secret {
            tau: n(3),
            alpha: n(5),
            beta: n(7),
        };
        let (mut next, _) = contribute(&p, &x, "Ben");
        let y = Secret {
            tau: n(4),
            alpha: n(5),
            beta: n(7),
        };
        let (other, _) = contribute(&p, &y, "Ben");
        next.tau2 = other.tau2;
        let checks = check_powers(&next, &mut dice).unwrap();
        assert!(!checks[1].ok, "G1 and G2 disagree");
    }
}
