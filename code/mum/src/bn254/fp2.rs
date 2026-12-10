//! Floor 1: two-part numbers a + b·i on the p-hour clock, with i·i = -1,
//! chapter 8's second dial at full size. On BN254's clock, as on the
//! 11-hour one, no hour squares to -1 (p leaves 3 when divided by 4), so
//! i is new. G2's points have two-part coordinates.

use super::fp::{Fp, p};
use veil::bignum::Big;

/// a + b·i: the plain part `a` and the i part `b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fp2 {
    pub a: Fp,
    pub b: Fp,
}

impl Fp2 {
    pub fn new(a: Fp, b: Fp) -> Fp2 {
        Fp2 { a, b }
    }

    /// Two decimal numbers, the plain part first.
    pub fn dec(a: &str, b: &str) -> Fp2 {
        Fp2::new(Fp::dec(a), Fp::dec(b))
    }

    pub fn from_u64(a: u64, b: u64) -> Fp2 {
        Fp2::new(Fp::from_u64(a), Fp::from_u64(b))
    }

    pub fn zero() -> Fp2 {
        Fp2::from_u64(0, 0)
    }

    pub fn one() -> Fp2 {
        Fp2::from_u64(1, 0)
    }

    /// 9 + i: the number the floor above is built on (`Fp6`).
    pub fn xi() -> Fp2 {
        Fp2::from_u64(9, 1)
    }

    pub fn is_zero(&self) -> bool {
        self.a.is_zero() && self.b.is_zero()
    }

    /// Dial by dial.
    pub fn add(&self, o: &Fp2) -> Fp2 {
        Fp2::new(self.a.add(&o.a), self.b.add(&o.b))
    }

    pub fn sub(&self, o: &Fp2) -> Fp2 {
        Fp2::new(self.a.sub(&o.a), self.b.sub(&o.b))
    }

    pub fn neg(&self) -> Fp2 {
        Fp2::new(self.a.neg(), self.b.neg())
    }

    /// (a + b·i)(c + d·i): every part times every part, and i·i = -1,
    /// so the plain part is a·c - b·d and the i part a·d + b·c.
    pub fn mul(&self, o: &Fp2) -> Fp2 {
        let plain = self.a.mul(&o.a).sub(&self.b.mul(&o.b));
        let ipart = self.a.mul(&o.b).add(&self.b.mul(&o.a));
        Fp2::new(plain, ipart)
    }

    pub fn square(&self) -> Fp2 {
        self.mul(self)
    }

    /// A two-part number times a plain hour: both dials.
    pub fn scale(&self, k: &Fp) -> Fp2 {
        Fp2::new(self.a.mul(k), self.b.mul(k))
    }

    /// a - b·i, the mirror in the plain dial. (a + b·i)(a - b·i) is
    /// a·a + b·b, a plain hour.
    pub fn conj(&self) -> Fp2 {
        Fp2::new(self.a.clone(), self.b.neg())
    }

    /// One over a + b·i: (a - b·i) / (a·a + b·b). The bottom is a plain
    /// hour, and a plain hour has a "one over" (chapter 3). None for 0.
    pub fn inv(&self) -> Option<Fp2> {
        let bottom = self.a.square().add(&self.b.square());
        Some(self.conj().scale(&bottom.inv()?))
    }

    /// Times 9 + i, the step the floor above needs:
    /// (a + b·i)(9 + i) = (9a - b) + (a + 9b)·i.
    pub fn mul_by_xi(&self) -> Fp2 {
        let nine = Fp::from_u64(9);
        Fp2::new(
            self.a.mul(&nine).sub(&self.b),
            self.a.add(&self.b.mul(&nine)),
        )
    }

    /// x^e by square-and-multiply, top bit first.
    pub fn pow(&self, e: &Big) -> Fp2 {
        let mut acc = Fp2::one();
        for i in (0..e.bits()).rev() {
            acc = acc.square();
            if e.bit(i) {
                acc = acc.mul(self);
            }
        }
        acc
    }

    /// A square root, if there is one: a number whose square is this one.
    /// Adj and Rodríguez-Henríquez (2012), "Square root computation over
    /// even extension fields", algorithm 9, for a clock with p leaving 3
    /// when divided by 4. Used only to build points for tests.
    pub fn sqrt(&self) -> Option<Fp2> {
        let pm3 = p().sub(&Big::from_u64(3))?;
        let (e, _) = pm3.divrem(&Big::from_u64(4))?;
        let a1 = self.pow(&e);
        let alpha = a1.square().mul(self);
        let a0 = alpha.conj().mul(&alpha);
        if a0 == Fp2::one().neg() {
            return None;
        }
        let x0 = a1.mul(self);
        let root = if alpha == Fp2::one().neg() {
            Fp2::from_u64(0, 1).mul(&x0)
        } else {
            Fp2::one().add(&alpha).pow(&p_minus_1_over(2)).mul(&x0)
        };
        (root.square() == *self).then_some(root)
    }

    /// "a + b·i" with both parts in decimal.
    pub fn show(&self) -> String {
        format!("{} + {}·i", self.a.to_dec(), self.b.to_dec())
    }

    /// Both parts cut to their first 8 digits, the book's way of writing
    /// long numbers: "14217963... + 87778884...·i".
    pub fn short(&self) -> String {
        format!("{} + {}·i", cut(&self.a), cut(&self.b))
    }
}

/// A long number cut to its first 8 digits and "...".
pub fn cut(a: &Fp) -> String {
    let d = a.to_dec();
    if d.len() > 8 {
        format!("{}...", &d[..8])
    } else {
        d
    }
}

/// p - 1, divided by `k` (k divides it exactly for k = 2, 3 and 6).
pub fn p_minus_1_over(k: u64) -> Big {
    let pm1 = p().sub(&Big::from_u64(1)).expect("p > 1");
    let (q, r) = pm1.divrem(&Big::from_u64(k)).expect("k is not 0");
    assert!(r.is_zero(), "{k} divides p - 1");
    q
}
