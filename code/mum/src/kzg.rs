//! Chapter 12: one point seals a whole curve, one more point opens it at
//! any hour. Kate, Zaverucha and Goldberg's polynomial commitment (KZG,
//! ASIACRYPT 2010), on BN254, with the setup taken from a powers-of-tau
//! file (chapter 11): the hidden powers [s^i]G1, and [1]G2 and [s]G2.
//!
//!   commit:  C = [f(s)]G1, worked out from the hidden powers (chapter 7)
//!   open:    y = f(z), and W = [q(s)]G1, where q(x) = (f(x) - y) / (x - z)
//!   check:   e(C - [y]G1 + z·W, [1]G2) = e(W, [s]G2)
//!
//! The check is f(s) - y = q(s)·(s - z), with z·q(s) moved to the left so
//! that Victor needs only two fixed G2 points, [1] and [s].
//!
//! For learning: no salt (a commitment to a curve someone can guess is
//! not hidden from them), not constant-time. Never for real secrets.

use crate::bn254::g2::{self, G2};
use crate::bn254::pairing::pairing_check;
use crate::ceremony::mix1;
use crate::clock::Clock;
use crate::curve::{Curve, Point};
use crate::poly::Poly;
use crate::ptau::Ptau;
use std::sync::OnceLock;
use veil::bignum::Big;

/// What KZG needs of a setup: the hidden powers [s^0]G1, [s^1]G1, ...
/// and two G2 points, [1]G2 and [s]G2.
#[derive(Clone, Debug)]
pub struct Setup {
    pub g1: Vec<Point>,
    pub g2: G2,
    pub s2: G2,
}

/// One opening: the value Peggy claims, and her receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    pub y: Big,
    pub w: Point,
}

fn bn254() -> &'static Curve {
    static C: OnceLock<Curve> = OnceLock::new();
    C.get_or_init(Curve::bn254)
}

/// BN254's r-hour clock, where hidden numbers (and so curves) count.
pub fn clock() -> Clock {
    Clock::new(g2::r().clone())
}

impl Setup {
    /// From a ceremony file: section 2's powers in G1, and the first two
    /// of section 3's in G2. Nothing else in the file is needed.
    pub fn from_ptau(p: &Ptau) -> Result<Setup, String> {
        let p = &p.powers;
        if p.tau1.len() < 2 || p.tau2.len() < 2 {
            return Err("the file has fewer than two powers".into());
        }
        Ok(Setup {
            g1: p.tau1.clone(),
            g2: p.tau2[0].clone(),
            s2: p.tau2[1].clone(),
        })
    }

    /// The highest degree a curve may have: one power per coefficient.
    pub fn max_degree(&self) -> usize {
        self.g1.len() - 1
    }
}

/// [f(s)]G1: each coefficient times its hidden power, all added up
/// (chapter 7's two tools; chapter 10's cashier, one coin at a time).
pub fn commit(setup: &Setup, f: &Poly) -> Result<Point, String> {
    if f.0.len() > setup.g1.len() {
        return Err(format!(
            "a curve of degree {} needs {} powers; the setup has {}",
            f.0.len() - 1,
            f.0.len(),
            setup.g1.len()
        ));
    }
    Ok(mix1(&setup.g1[..f.0.len()], &f.0))
}

/// f(x) divided by (x - z), the short way: from the top coefficient down,
/// each new one is the one above plus z times the last one written. What
/// is left at the end is the remainder, and it is f(z) (chapter 6's box).
/// Returns (q, f(z)), with f(x) = q(x)·(x - z) + f(z).
pub fn divide(k: &Clock, f: &Poly, z: &Big) -> (Poly, Big) {
    let mut q = vec![Big::zero(); f.0.len().saturating_sub(1)];
    let mut carry = Big::zero();
    for i in (0..f.0.len()).rev() {
        carry = k.add(&f.0[i], &k.mul(&carry, z));
        if i > 0 {
            q[i - 1] = carry.clone();
        }
    }
    (Poly::new(q), carry)
}

/// Peggy opens her curve at the hour z: the value, and the receipt
/// [q(s)]G1. Subtracting y first changes only the remainder, so the
/// quotient of f is the quotient of f - y.
pub fn open(setup: &Setup, f: &Poly, z: &Big) -> Result<Opening, String> {
    let (q, y) = divide(&clock(), f, z);
    Ok(Opening {
        y,
        w: commit(setup, &q)?,
    })
}

/// Victor's check, as one product of two pairings equal to 1:
/// e(C - [y]G1 + z·W, [1]G2) · e(-W, [s]G2) = 1.
pub fn verify(setup: &Setup, c: &Point, z: &Big, o: &Opening) -> bool {
    let g = bn254();
    let k = clock();
    let one = &setup.g1[0];
    let left = g.add(
        &g.add(c, &g.neg(&g.mul_fast(&k.hour(&o.y), one))),
        &g.mul_fast(&k.hour(z), &o.w),
    );
    pairing_check(&[(left, setup.g2.clone()), (g.neg(&o.w), setup.s2.clone())])
}

/// 1, v, v^2, ...: the weights that mix several curves into one.
pub fn weights(k: &Clock, v: &Big, n: usize) -> Vec<Big> {
    let mut out = Vec::with_capacity(n);
    let mut w = Big::from_u64(1);
    for _ in 0..n {
        out.push(w.clone());
        w = k.mul(&w, v);
    }
    out
}

/// f_0 + v·f_1 + v^2·f_2 + ...: several curves mixed into one.
pub fn mix(k: &Clock, fs: &[Poly], v: &Big) -> Poly {
    let mut out = Poly::default();
    for (f, w) in fs.iter().zip(weights(k, v, fs.len())) {
        out = out.add(k, &f.scale(k, &w));
    }
    out
}

/// Several curves opened at one hour with one receipt: every value, and
/// the receipt of the mixed curve. Victor picks v after Peggy has sent
/// her commitments and values.
pub fn batch_open(
    setup: &Setup,
    fs: &[Poly],
    z: &Big,
    v: &Big,
) -> Result<(Vec<Big>, Point), String> {
    let k = clock();
    let ys = fs.iter().map(|f| f.eval(&k, z)).collect();
    let o = open(setup, &mix(&k, fs, v), z)?;
    Ok((ys, o.w))
}

/// Victor mixes the commitments and the values with the same weights,
/// then makes the one check of `verify`.
pub fn batch_verify(
    setup: &Setup,
    cs: &[Point],
    z: &Big,
    ys: &[Big],
    v: &Big,
    w: &Point,
) -> bool {
    if cs.len() != ys.len() {
        return false;
    }
    let k = clock();
    let ws = weights(&k, v, cs.len());
    let c = mix1(cs, &ws);
    let mut y = Big::zero();
    for (yi, wi) in ys.iter().zip(&ws) {
        y = k.add(&y, &k.mul(yi, wi));
    }
    let o = Opening { y, w: w.clone() };
    verify(setup, &c, z, &o)
}

/// A point as it travels: x and y, 32 bytes each, most significant byte
/// first (the layout of chapter 7's anatomy).
pub fn bytes(p: &Point) -> [u8; 64] {
    bn254().encode(p)
}

/// The same three steps on chapter 8's 67-hour toy curve, where hidden
/// numbers count on the 17-hour clock: small enough to check by hand.
pub mod toy {
    use crate::toypairing::{Pt, Toy, Two};

    /// The toolbox: [s^0]P, [s^1]P, ... for the curve, and [1]P, [s]P for
    /// the second slot of the pairing (chapter 11's two lists).
    pub struct Setup {
        pub toy: Toy,
        pub g1: Vec<Pt>,
        pub g2: [Pt; 2],
    }

    impl Setup {
        /// Chapter 10's toolbox, made with a known s (only a toy may know
        /// it): s^0, s^1, ... up to `degree`.
        pub fn with_s(s: u64, degree: usize) -> Setup {
            let toy = Toy::new(67).expect("the 67-hour curve");
            let mut pw = 1;
            let mut g1 = Vec::new();
            for _ in 0..=degree {
                g1.push(toy.hide(pw));
                pw = pw * s % toy.r;
            }
            Setup {
                g2: [toy.base, toy.hide(s % toy.r)],
                g1,
                toy,
            }
        }

        /// c_0·[1]P + c_1·[s]P + ...: the curve at the hidden s, hidden.
        pub fn commit(&self, coeffs: &[u64]) -> Pt {
            let t = &self.toy;
            coeffs
                .iter()
                .zip(&self.g1)
                .fold(Pt::O, |acc, (&c, &p)| t.add(acc, t.mul(c % t.r, p)))
        }

        /// The quotient of f(x) by (x - z), and the remainder f(z),
        /// lowest power first, on the 17-hour clock.
        pub fn divide(&self, coeffs: &[u64], z: u64) -> (Vec<u64>, u64) {
            let r = self.toy.r;
            let mut q = vec![0; coeffs.len().saturating_sub(1)];
            let mut carry = 0;
            for i in (0..coeffs.len()).rev() {
                carry = (coeffs[i] + carry * z) % r;
                if i > 0 {
                    q[i - 1] = carry;
                }
            }
            (q, carry)
        }

        /// The two hands: e(C - [y]P, [1]P) and e(W, [s]P - [z]P).
        pub fn hands(&self, c: Pt, z: u64, y: u64, w: Pt) -> (Two, Two) {
            let t = &self.toy;
            let left = t.add(c, t.neg(t.mul(y % t.r, self.g2[0])));
            let right = t.add(self.g2[1], t.neg(t.mul(z % t.r, self.g2[0])));
            (t.pairing(left, self.g2[0]), t.pairing(w, right))
        }

        pub fn verify(&self, c: Pt, z: u64, y: u64, w: Pt) -> bool {
            let (a, b) = self.hands(c, z, y, w);
            a == b
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ceremony::Powers;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    /// A made-up setup with a known s, for the tests only.
    fn known(s: u64, len: usize) -> Setup {
        let g = Curve::bn254();
        let k = clock();
        let mut pw = n(1);
        let mut g1 = Vec::new();
        for _ in 0..len {
            g1.push(g.mul_fast(&pw, &g.g));
            pw = k.mul(&pw, &n(s));
        }
        let q = g2::generator();
        Setup {
            g1,
            s2: q.mul_fast(&n(s)),
            g2: q,
        }
    }

    /// The chapter's hand example, divided on the 17-hour clock:
    /// A(x) = 10x^2 + 10x at the hour 8 is 6, and the quotient is 10x + 5.
    #[test]
    fn tiny_division() {
        let k = Clock::new(n(17));
        let a = Poly::from_u64(&k, &[0, 10, 10]);
        let (q, y) = divide(&k, &a, &n(8));
        assert_eq!(y, n(6));
        assert_eq!(q, Poly::from_u64(&k, &[5, 10]));
        // the long division of chapter 6 agrees
        let a6 = a.sub(&k, &Poly::from_u64(&k, &[6]));
        let (q2, rem) = a6.divrem(&k, &Poly::from_u64(&k, &[9, 1])).unwrap();
        assert_eq!(q2, q);
        assert!(rem.is_zero());
    }

    #[test]
    fn open_and_check() {
        let k = clock();
        let s = known(5, 4);
        let f = Poly::from_u64(&k, &[3, 0, 10, 10]);
        let c = commit(&s, &f).unwrap();
        // the commitment is [f(5)]G1
        let g = Curve::bn254();
        assert_eq!(c, g.mul_fast(&f.eval(&k, &n(5)), &g.g));
        let o = open(&s, &f, &n(8)).unwrap();
        assert_eq!(o.y, f.eval(&k, &n(8)));
        assert!(verify(&s, &c, &n(8), &o));
        let lie = Opening {
            y: k.add(&o.y, &n(1)),
            w: o.w.clone(),
        };
        assert!(!verify(&s, &c, &n(8), &lie));
        assert!(!verify(&s, &c, &n(9), &o));
        assert!(commit(&s, &Poly::from_u64(&k, &[1, 1, 1, 1, 1])).is_err());
    }

    #[test]
    fn batch() {
        let k = clock();
        let s = known(7, 3);
        let fs = [
            Poly::from_u64(&k, &[0, 10, 10]),
            Poly::from_u64(&k, &[1, 3, 16]),
        ];
        let cs: Vec<Point> =
            fs.iter().map(|f| commit(&s, f).unwrap()).collect();
        let (ys, w) = batch_open(&s, &fs, &n(8), &n(3)).unwrap();
        assert!(batch_verify(&s, &cs, &n(8), &ys, &n(3), &w));
        let mut bad = ys.clone();
        bad[1] = k.add(&bad[1], &n(1));
        assert!(!batch_verify(&s, &cs, &n(8), &bad, &n(3), &w));
    }

    /// The toy agrees with the hand example: A(x) = 10x^2 + 10x, s = 5.
    #[test]
    fn tiny_toy() {
        let s = toy::Setup::with_s(5, 2);
        let c = s.commit(&[0, 10, 10]);
        assert_eq!(c, s.toy.hide(11));
        let (q, y) = s.divide(&[0, 10, 10], 8);
        assert_eq!((q.clone(), y), (vec![5, 10], 6));
        let w = s.commit(&q);
        assert_eq!(w, s.toy.hide(4));
        assert!(s.verify(c, 8, 6, w));
        assert!(!s.verify(c, 8, 7, w));
    }

    /// A ceremony's powers make a setup that works without anyone knowing s.
    #[test]
    fn from_powers() {
        let p = Powers::start(2);
        let s = Setup {
            g1: p.tau1.clone(),
            g2: p.tau2[0].clone(),
            s2: p.tau2[1].clone(),
        };
        let k = clock();
        let f = Poly::from_u64(&k, &[2, 3, 4]);
        let c = commit(&s, &f).unwrap();
        let o = open(&s, &f, &n(11)).unwrap();
        assert!(verify(&s, &c, &n(11), &o));
    }
}
