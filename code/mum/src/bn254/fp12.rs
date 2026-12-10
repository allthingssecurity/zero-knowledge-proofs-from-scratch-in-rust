//! Floor 3: a number made of two floor-2 numbers, c0 + c1·w, with one new
//! rule: w·w = v. Two parts of three two-part numbers: twelve hours in
//! all. BN254's pairing values live here. The layout is arkworks's
//! `Fp12` for BN254: c0.c0, c0.c1, c0.c2, c1.c0, c1.c1, c1.c2, each a
//! two-part number.

use super::fp::Fp;
use super::fp2::{Fp2, p_minus_1_over};
use super::fp6::Fp6;
use std::sync::OnceLock;
use veil::bignum::Big;

/// c0 + c1·w, each part a floor-2 number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fp12 {
    pub c0: Fp6,
    pub c1: Fp6,
}

impl Fp12 {
    pub fn new(c0: Fp6, c1: Fp6) -> Fp12 {
        Fp12 { c0, c1 }
    }

    pub fn one() -> Fp12 {
        Fp12::new(Fp6::one(), Fp6::zero())
    }

    pub fn is_one(&self) -> bool {
        *self == Fp12::one()
    }

    pub fn add(&self, o: &Fp12) -> Fp12 {
        Fp12::new(self.c0.add(&o.c0), self.c1.add(&o.c1))
    }

    pub fn sub(&self, o: &Fp12) -> Fp12 {
        Fp12::new(self.c0.sub(&o.c0), self.c1.sub(&o.c1))
    }

    /// (a0 + a1·w)(b0 + b1·w): four products, and w·w = v turns the
    /// a1·b1 part into a1·b1·v, which joins the plain part.
    pub fn mul(&self, o: &Fp12) -> Fp12 {
        let (a, b) = (self, o);
        let plain = a.c0.mul(&b.c0).add(&a.c1.mul(&b.c1).mul_by_v());
        let wpart = a.c0.mul(&b.c1).add(&a.c1.mul(&b.c0));
        Fp12::new(plain, wpart)
    }

    pub fn square(&self) -> Fp12 {
        self.mul(self)
    }

    /// c0 - c1·w. On this floor it is also the number raised to the
    /// power p^6 (the box in section 9.6), which the final power uses.
    pub fn conj(&self) -> Fp12 {
        Fp12::new(self.c0.clone(), self.c1.neg())
    }

    /// One over c0 + c1·w: (c0 - c1·w) / (c0·c0 - c1·c1·v). The bottom
    /// has no w in it, a floor-2 number, which floor 2 can invert.
    pub fn inv(&self) -> Option<Fp12> {
        let bottom = self.c0.square().sub(&self.c1.square().mul_by_v());
        let one_over = bottom.inv()?;
        Some(Fp12::new(
            self.c0.mul(&one_over),
            self.c1.neg().mul(&one_over),
        ))
    }

    /// x^e by square-and-multiply, top bit first (chapter 3).
    pub fn pow(&self, e: &Big) -> Fp12 {
        let mut acc = Fp12::one();
        for i in (0..e.bits()).rev() {
            acc = acc.square();
            if e.bit(i) {
                acc = acc.mul(self);
            }
        }
        acc
    }

    /// The number raised to the power p, cheaply. Each two-part part
    /// sits at a power of w, w^k (k = 0 to 5); raising to the power p
    /// mirrors it (a + b·i becomes a - b·i) and multiplies it by the fixed
    /// number (9 + i)^(k·(p - 1)/6). The box in section 9.6 says why.
    pub fn frobenius(&self) -> Fp12 {
        let g = gammas();
        let at = |x: &Fp2, k: usize| x.conj().mul(&g[k]);
        let (a, b) = (&self.c0, &self.c1);
        Fp12::new(
            Fp6::new(at(&a.c0, 0), at(&a.c1, 2), at(&a.c2, 4)),
            Fp6::new(at(&b.c0, 1), at(&b.c1, 3), at(&b.c2, 5)),
        )
    }

    /// The twelve hours, in arkworks's order: c0.c0.a, c0.c0.b, c0.c1.a,
    /// ..., c1.c2.b.
    pub fn parts(&self) -> [Fp; 12] {
        let twos = [
            &self.c0.c0,
            &self.c0.c1,
            &self.c0.c2,
            &self.c1.c0,
            &self.c1.c1,
            &self.c1.c2,
        ];
        let mut out: [Fp; 12] = std::array::from_fn(|_| Fp::zero());
        for (k, t) in twos.iter().enumerate() {
            out[2 * k] = t.a.clone();
            out[2 * k + 1] = t.b.clone();
        }
        out
    }

    /// The twelve hours back into a number, in `parts`'s order.
    pub fn from_parts(h: &[Fp; 12]) -> Fp12 {
        let t = |k: usize| Fp2::new(h[2 * k].clone(), h[2 * k + 1].clone());
        Fp12::new(Fp6::new(t(0), t(1), t(2)), Fp6::new(t(3), t(4), t(5)))
    }

    /// 384 bytes: the twelve hours, 32 bytes each, in `parts`'s order.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.parts().iter().flat_map(|h| h.to_bytes()).collect()
    }
}

/// (9 + i)^(k·(p - 1)/6) for k = 0 to 5, worked out once: the fixed
/// numbers raising to the power p multiplies each part by.
pub fn gammas() -> &'static [Fp2; 6] {
    static G: OnceLock<[Fp2; 6]> = OnceLock::new();
    G.get_or_init(|| {
        let g1 = Fp2::xi().pow(&p_minus_1_over(6));
        let mut out: [Fp2; 6] = std::array::from_fn(|_| Fp2::one());
        for k in 1..6 {
            out[k] = out[k - 1].mul(&g1);
        }
        out
    })
}
