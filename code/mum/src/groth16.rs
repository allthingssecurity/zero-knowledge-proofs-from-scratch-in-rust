//! Groth16: the proof of three points (Jens Groth, "On the Size of
//! Pairing-based Non-interactive Arguments", EUROCRYPT 2016, section 3.2),
//! on BN254, laid out the way snarkjs lays it out so that snarkjs can
//! check mum's proofs and mum can check snarkjs's.
//!
//! The three jobs:
//!   setup   pick the secret numbers s, alpha, beta, gamma, delta (the
//!           toxic waste), publish the circuit's pieces hidden on the
//!           curve, and throw the numbers away;
//!   prove   Peggy builds A, B and C from those pieces and her witness,
//!           plus two random masks;
//!   verify  e(A, B) = e(alpha, beta) · e(public part, gamma) · e(C, delta).
//!
//! The rows sit at the hours 1, 2, ..., m, as in chapter 6 (snarkjs uses
//! other hours; the verification key does not show which, so both kinds of
//! proof check the same way). For learning: plain, slow, not constant-time,
//! never for real secrets.

use crate::bn254::g2::{self, G2};
use crate::bn254::pairing::pairing_check;
use crate::clock::Clock;
use crate::curve::{Curve, Point};
use crate::poly::random_hour;
use crate::qap::Qap;
use crate::r1cs::{R1cs, Row, Sum};
use crate::seeded::Seeded;
use veil::bignum::Big;

/// The setup's secret numbers. Whoever keeps them can prove anything
/// (`forge`); a real setup destroys them. The book's are test values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waste {
    pub s: Big,
    pub alpha: Big,
    pub beta: Big,
    pub gamma: Big,
    pub delta: Big,
}

/// What Peggy needs: every published piece, each a hidden number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvingKey {
    pub public: usize,
    pub alpha1: Point,
    pub beta1: Point,
    pub delta1: Point,
    pub beta2: G2,
    pub delta2: G2,
    /// [A_j(s)]G1, [B_j(s)]G1 and [B_j(s)]G2 for every wire j.
    pub a1: Vec<Point>,
    pub b1: Vec<Point>,
    pub b2: Vec<G2>,
    /// [(beta·A_j(s) + alpha·B_j(s) + C_j(s)) / delta]G1, private wires.
    pub l1: Vec<Point>,
    /// [s^i · Z(s) / delta]G1 for i = 0, 1, ..., m - 2.
    pub h1: Vec<Point>,
}

/// What Victor needs: five points and one more per public wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyingKey {
    pub alpha1: Point,
    pub beta2: G2,
    pub gamma2: G2,
    pub delta2: G2,
    /// [(beta·A_j(s) + alpha·B_j(s) + C_j(s)) / gamma]G1 for wire 0 (the
    /// constant 1) and each public wire: snarkjs calls them IC.
    pub ic: Vec<Point>,
}

/// The proof: two G1 points and one G2 point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    pub a: Point,
    pub b: G2,
    pub c: Point,
}

/// Where random numbers come from: the system's random bytes (veil), or
/// a seed, so that the book's runs repeat byte for byte.
pub enum Dice {
    System,
    Seeded(Seeded),
}

impl Dice {
    /// A random hour on the clock other than 0.
    pub fn hour(&mut self, clock: &Clock) -> Result<Big, String> {
        loop {
            let h = match self {
                Dice::Seeded(s) => random_hour(clock, s),
                Dice::System => {
                    let b = veil::random::random_bytes(40)
                        .map_err(|e| format!("random bytes: {e}"))?;
                    clock.hour(&Big::from_be_bytes(&b))
                }
            };
            if !h.is_zero() {
                return Ok(h);
            }
        }
    }
}

/// BN254's r-hour clock, where hidden numbers count.
pub fn clock() -> Clock {
    Clock::new(g2::r().clone())
}

/// snarkjs's extra rows: "wire j times 0 is 0" for wire 0 and every
/// public wire. They hold for any witness, so they change nothing Peggy
/// must satisfy; they give each public wire a first curve of its own, so
/// that no mix of private pieces can stand in for a public one (Groth's
/// paper asks for exactly that of the public wires' curves).
pub fn with_public_rows(r1cs: &R1cs) -> R1cs {
    let mut out = r1cs.clone();
    for w in 0..=r1cs.public {
        out.rows.push(Row {
            a: Sum::wire(w),
            b: Sum::default(),
            c: Sum::default(),
            what: format!("wire {w} times 0 is 0"),
        });
    }
    out
}

impl Waste {
    pub fn draw(dice: &mut Dice, rows: usize) -> Result<Waste, String> {
        let k = clock();
        let mut s = dice.hour(&k)?;
        // s must not be a row's hour, or Z(s) would be 0
        while s <= Big::from_u64(rows as u64) {
            s = dice.hour(&k)?;
        }
        Ok(Waste {
            s,
            alpha: dice.hour(&k)?,
            beta: dice.hour(&k)?,
            gamma: dice.hour(&k)?,
            delta: dice.hour(&k)?,
        })
    }

    /// Each wire's three curves at s, and Z(s). Row i's helper curve,
    /// 1 at hour i and 0 at the others (chapter 6), at s is
    /// Z(s) / ((s - i) · d_i), with d_i = (i - 1)! · (-1)^(m-i) · (m - i)!
    /// the product of (i - k) over the other hours k.
    pub fn wires_at_s(&self, r1cs: &R1cs, k: &Clock) -> (Vec<[Big; 3]>, Big) {
        let m = r1cs.rows.len();
        let hour = |i: usize| Big::from_u64(i as u64);
        let mut fact = vec![Big::from_u64(1)];
        for i in 1..=m {
            fact.push(k.mul(&fact[i - 1], &hour(i)));
        }
        let mut z = Big::from_u64(1);
        for i in 1..=m {
            z = k.mul(&z, &k.sub(&self.s, &hour(i)));
        }
        let mut at =
            vec![[Big::zero(), Big::zero(), Big::zero()]; r1cs.wires()];
        for (row, i) in r1cs.rows.iter().zip(1..=m) {
            let mut d = k.mul(&fact[i - 1], &fact[m - i]);
            if (m - i) % 2 == 1 {
                d = k.sub(&Big::zero(), &d);
            }
            let bottom = k.mul(&k.sub(&self.s, &hour(i)), &d);
            let li = k.div(&z, &bottom).expect("s is not a row's hour");
            for (side, sum) in [&row.a, &row.b, &row.c].into_iter().enumerate()
            {
                for (w, weight) in &sum.0 {
                    let v = k.mul(weight, &li);
                    at[*w][side] = k.add(&at[*w][side], &v);
                }
            }
        }
        (at, z)
    }

    /// beta·A_j(s) + alpha·B_j(s) + C_j(s): wire j's share of the
    /// cross terms, the number that ties its A, B and C together.
    pub fn tie(&self, at: &[Big; 3], k: &Clock) -> Big {
        let t = k.add(&k.mul(&self.beta, &at[0]), &k.mul(&self.alpha, &at[1]));
        k.add(&t, &at[2])
    }
}

/// The setup: every piece of both keys, from the waste. `r1cs` must
/// already carry the public rows (`with_public_rows`).
pub fn setup(r1cs: &R1cs, w: &Waste) -> (ProvingKey, VerifyingKey) {
    let k = clock();
    let g1 = Curve::bn254();
    let gen2 = g2::generator();
    let hide1 = |n: &Big| g1.mul_fast(n, &g1.g);
    let hide2 = |n: &Big| gen2.mul_fast(n);
    let (at, z) = w.wires_at_s(r1cs, &k);
    let one_over_gamma = k.inv(&w.gamma).expect("gamma is not 0");
    let one_over_delta = k.inv(&w.delta).expect("delta is not 0");
    let public = r1cs.public;
    let ic = at[..=public]
        .iter()
        .map(|a| hide1(&k.mul(&w.tie(a, &k), &one_over_gamma)))
        .collect();
    let l1 = at[public + 1..]
        .iter()
        .map(|a| hide1(&k.mul(&w.tie(a, &k), &one_over_delta)))
        .collect();
    let mut h1 = Vec::new();
    let mut power = k.mul(&z, &one_over_delta); // s^0 · Z(s) / delta
    for _ in 0..r1cs.rows.len() - 1 {
        h1.push(hide1(&power));
        power = k.mul(&power, &w.s);
    }
    let pk = ProvingKey {
        public,
        alpha1: hide1(&w.alpha),
        beta1: hide1(&w.beta),
        delta1: hide1(&w.delta),
        beta2: hide2(&w.beta),
        delta2: hide2(&w.delta),
        a1: at.iter().map(|a| hide1(&a[0])).collect(),
        b1: at.iter().map(|a| hide1(&a[1])).collect(),
        b2: at.iter().map(|a| hide2(&a[1])).collect(),
        l1,
        h1,
    };
    let vk = VerifyingKey {
        alpha1: pk.alpha1.clone(),
        beta2: pk.beta2.clone(),
        gamma2: hide2(&w.gamma),
        delta2: pk.delta2.clone(),
        ic,
    };
    (pk, vk)
}

/// k1·P1 + k2·P2 + ...: each hidden piece times a number Peggy knows,
/// all added up (chapter 7's two tools).
pub fn sum1(points: &[Point], ks: &[Big]) -> Point {
    let g1 = Curve::bn254();
    let mut acc = Point::Infinity;
    for (p, k) in points.iter().zip(ks) {
        if !k.is_zero() {
            acc = g1.add(&acc, &g1.mul_fast(k, p));
        }
    }
    acc
}

pub fn sum2(points: &[G2], ks: &[Big]) -> G2 {
    let mut acc = G2::Infinity;
    for (p, k) in points.iter().zip(ks) {
        if !k.is_zero() {
            acc = acc.add(&p.mul_fast(k));
        }
    }
    acc
}

/// Peggy's proof. `masks` are her two random numbers (m, n); with both 0
/// the proof hides nothing (the guessing run of chapter 10 shows it).
/// Refuses a witness that breaks a row: Peggy cannot divide by Z then.
pub fn prove(
    pk: &ProvingKey,
    r1cs: &R1cs,
    w: &[Big],
    masks: (&Big, &Big),
) -> Result<Proof, String> {
    let (m, n) = masks;
    if let Some(i) = r1cs.failing(w).first() {
        return Err(format!("the witness breaks row {}", i + 1));
    }
    let g1 = Curve::bn254();
    let k = clock();
    let qap = Qap::new(r1cs);
    let curves = qap.curves(r1cs, w);
    let h: Vec<Big> = (0..pk.h1.len()).map(|i| curves.h.coef(i)).collect();
    // A = alpha + A(s) + m·delta, hidden
    let a = g1.add(
        &g1.add(&pk.alpha1, &sum1(&pk.a1, w)),
        &g1.mul_fast(m, &pk.delta1),
    );
    // B = beta + B(s) + n·delta, hidden twice: in G2 for the proof, in G1
    // for C
    let b2 = pk.beta2.add(&sum2(&pk.b2, w)).add(&pk.delta2.mul_fast(n));
    let b1 = g1.add(
        &g1.add(&pk.beta1, &sum1(&pk.b1, w)),
        &g1.mul_fast(n, &pk.delta1),
    );
    // C = (private ties + H(s)·Z(s)) / delta + n·A + m·B - m·n·delta
    let private = &w[pk.public + 1..];
    let mut c = g1.add(&sum1(&pk.l1, private), &sum1(&pk.h1, &h));
    c = g1.add(&c, &g1.mul_fast(n, &a));
    c = g1.add(&c, &g1.mul_fast(m, &b1));
    let mn = k.mul(m, n);
    c = g1.add(&c, &g1.neg(&g1.mul_fast(&mn, &pk.delta1)));
    Ok(Proof { a, b: b2, c })
}

/// The public part: IC_0 + x_1·IC_1 + ... for the public numbers x_i.
pub fn public_part(vk: &VerifyingKey, public: &[Big]) -> Result<Point, String> {
    if public.len() + 1 != vk.ic.len() {
        return Err(format!(
            "{} public numbers, but the key expects {}",
            public.len(),
            vk.ic.len() - 1
        ));
    }
    let r = g2::r();
    if let Some(i) = public.iter().position(|x| x >= r) {
        return Err(format!("public number {} is not below r", i + 1));
    }
    let g1 = Curve::bn254();
    Ok(g1.add(&vk.ic[0], &sum1(&vk.ic[1..], public)))
}

/// Victor's check, asked as one product equal to 1 (EIP-197's form):
/// e(-A, B) · e(alpha, beta) · e(public part, gamma) · e(C, delta) = 1.
pub fn verify(
    vk: &VerifyingKey,
    public: &[Big],
    proof: &Proof,
) -> Result<bool, String> {
    let g1 = Curve::bn254();
    let x = public_part(vk, public)?;
    Ok(pairing_check(&[
        (g1.neg(&proof.a), proof.b.clone()),
        (vk.alpha1.clone(), vk.beta2.clone()),
        (x, vk.gamma2.clone()),
        (proof.c.clone(), vk.delta2.clone()),
    ]))
}

/// The forger's proof, from the waste alone: no witness, any public
/// numbers. Pick A and B at random, then solve the check for C:
/// C = (a·b - alpha·beta - the public ties) / delta, all in the open.
/// The same recipe is the simulator of chapter 2: proofs made this way
/// look exactly like Peggy's.
pub fn forge(
    w: &Waste,
    r1cs: &R1cs,
    public: &[Big],
    dice: &mut Dice,
) -> Result<Proof, String> {
    if public.len() != r1cs.public {
        return Err(format!(
            "{} public numbers, expected {}",
            public.len(),
            r1cs.public
        ));
    }
    let k = clock();
    let g1 = Curve::bn254();
    let (at, _) = w.wires_at_s(r1cs, &k);
    let (a, b) = (dice.hour(&k)?, dice.hour(&k)?);
    let mut top = k.sub(&k.mul(&a, &b), &k.mul(&w.alpha, &w.beta));
    let one = Big::from_u64(1);
    for (x, wire) in std::iter::once(&one).chain(public).zip(&at) {
        top = k.sub(&top, &k.mul(x, &w.tie(wire, &k)));
    }
    let c = k.div(&top, &w.delta).expect("delta is not 0");
    Ok(Proof {
        a: g1.mul_fast(&a, &g1.g),
        b: g2::generator().mul_fast(&b),
        c: g1.mul_fast(&c, &g1.g),
    })
}

/// A whole proof in the open: the numbers A, B and C hide, and the parts
/// they are made of. Only someone holding the waste can work these out;
/// chapter 10's tiny run prints them, on a curve too small to hide
/// anything, so that each step can be followed with a pencil.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    pub at: Vec<[Big; 3]>,
    pub z: Big,
    /// A(s), B(s), C(s) and H(s): Peggy's curves at the hidden hour.
    pub curves: [Big; 4],
    /// The public wires' ties over gamma, and the private part of C.
    pub public: Big,
    pub private: Big,
    pub a: Big,
    pub b: Big,
    pub c: Big,
}

/// The numbers behind `setup` and `prove`, on any clock (no public rows:
/// the tiny run keeps chapter 6's three rows).
pub fn open_proof(
    w: &Waste,
    r1cs: &R1cs,
    wit: &[Big],
    masks: (&Big, &Big),
    k: &Clock,
) -> Open {
    let (m, n) = masks;
    let (at, z) = w.wires_at_s(r1cs, k);
    let qap = Qap::new(r1cs);
    let cv = qap.curves(r1cs, wit);
    let curves = [&cv.a, &cv.b, &cv.c, &cv.h].map(|p| p.eval(k, &w.s));
    let total = |from: usize, to: usize| {
        let mut t = Big::zero();
        for j in from..to {
            t = k.add(&t, &k.mul(&wit[j], &w.tie(&at[j], k)));
        }
        t
    };
    let public = k.div(&total(0, r1cs.public + 1), &w.gamma).expect("gamma");
    let hz = k.mul(&curves[3], &z);
    let private = k
        .div(&k.add(&total(r1cs.public + 1, wit.len()), &hz), &w.delta)
        .expect("delta is not 0");
    let a = k.add(&k.add(&w.alpha, &curves[0]), &k.mul(m, &w.delta));
    let b = k.add(&k.add(&w.beta, &curves[1]), &k.mul(n, &w.delta));
    let mut c = k.add(&private, &k.add(&k.mul(n, &a), &k.mul(m, &b)));
    c = k.sub(&c, &k.mul(&k.mul(m, n), &w.delta));
    Open {
        at,
        z,
        curves,
        public,
        private,
        a,
        b,
        c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::{clock254, cubic};

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn the_tiny_proof_balances_on_the_17_hour_clock() {
        // Chapter 10's tiny run: chapter 6's cubic at s = 5, alpha 3,
        // beta 2, gamma 4, delta 6, masks 1 and 2.
        let k = Clock::new(n(17));
        let b = cubic(k.clone(), 3, 35);
        let w = Waste {
            s: n(5),
            alpha: n(3),
            beta: n(2),
            gamma: n(4),
            delta: n(6),
        };
        let o = open_proof(&w, &b.r1cs, &b.values, (&n(1), &n(2)), &k);
        assert_eq!(o.curves, [n(11), n(8), n(4), n(12)]);
        assert_eq!(
            (o.a.clone(), o.b.clone(), o.c.clone()),
            (n(3), n(5), n(13))
        );
        let left = k.mul(&o.a, &o.b);
        let right = k.add(
            &k.add(&k.mul(&w.alpha, &w.beta), &k.mul(&o.public, &w.gamma)),
            &k.mul(&o.c, &w.delta),
        );
        assert_eq!(left, right);
    }

    #[test]
    fn the_cubic_proves_verifies_and_the_waste_forges() {
        let b = cubic(clock254(), 3, 35);
        let r1cs = with_public_rows(&b.r1cs);
        let mut dice = Dice::Seeded(Seeded::new(20261210));
        let waste = Waste::draw(&mut dice, r1cs.rows.len()).unwrap();
        let (pk, vk) = setup(&r1cs, &waste);
        let (m, nn) =
            (dice.hour(&clock()).unwrap(), dice.hour(&clock()).unwrap());
        let proof = prove(&pk, &r1cs, &b.values, (&m, &nn)).unwrap();
        assert!(verify(&vk, &[n(35)], &proof).unwrap());
        assert!(!verify(&vk, &[n(36)], &proof).unwrap());
        // the files round-trip
        let text = crate::keyfiles::proof_json(&proof);
        assert_eq!(crate::keyfiles::read_proof(&text).unwrap(), proof);
        let back = crate::keyfiles::read_vk(&crate::keyfiles::vk_json(&vk));
        assert_eq!(back.unwrap(), vk);
        let pk2 = crate::keyfiles::read_pk(&crate::keyfiles::pk_bytes(&pk));
        assert_eq!(pk2.unwrap(), pk);
        // a cheat's witness is refused; the waste proves the lie anyway
        let cheat = cubic(clock254(), 4, 35);
        assert!(prove(&pk, &r1cs, &cheat.values, (&m, &nn)).is_err());
        let fake = forge(&waste, &r1cs, &[n(36)], &mut dice).unwrap();
        assert!(verify(&vk, &[n(36)], &fake).unwrap());
    }
}
