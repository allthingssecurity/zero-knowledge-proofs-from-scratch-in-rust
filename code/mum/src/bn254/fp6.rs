//! Floor 2: a number made of three two-part numbers, c0 + c1·v + c2·v^2,
//! with one new rule: v·v·v = 9 + i. Six hours in all. The same layout as
//! arkworks's `Fp6` for BN254 (and gnark's, and mcl's), so values can be
//! compared part by part.

use super::fp2::Fp2;

/// c0 + c1·v + c2·v^2, each part a two-part number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fp6 {
    pub c0: Fp2,
    pub c1: Fp2,
    pub c2: Fp2,
}

impl Fp6 {
    pub fn new(c0: Fp2, c1: Fp2, c2: Fp2) -> Fp6 {
        Fp6 { c0, c1, c2 }
    }

    pub fn zero() -> Fp6 {
        Fp6::new(Fp2::zero(), Fp2::zero(), Fp2::zero())
    }

    pub fn one() -> Fp6 {
        Fp6::new(Fp2::one(), Fp2::zero(), Fp2::zero())
    }

    pub fn is_zero(&self) -> bool {
        self.c0.is_zero() && self.c1.is_zero() && self.c2.is_zero()
    }

    pub fn add(&self, o: &Fp6) -> Fp6 {
        Fp6::new(self.c0.add(&o.c0), self.c1.add(&o.c1), self.c2.add(&o.c2))
    }

    pub fn sub(&self, o: &Fp6) -> Fp6 {
        Fp6::new(self.c0.sub(&o.c0), self.c1.sub(&o.c1), self.c2.sub(&o.c2))
    }

    pub fn neg(&self) -> Fp6 {
        Fp6::new(self.c0.neg(), self.c1.neg(), self.c2.neg())
    }

    /// Every part times every part, nine products, gathered by their
    /// power of v. Where the powers reach v^3 or v^4, v·v·v = 9 + i
    /// brings them back down: v^3 = (9 + i) and v^4 = (9 + i)·v.
    pub fn mul(&self, o: &Fp6) -> Fp6 {
        let (a, b) = (self, o);
        let v0 = a.c0.mul(&b.c0);
        let v1 = a.c0.mul(&b.c1).add(&a.c1.mul(&b.c0));
        let v2 = a.c0.mul(&b.c2).add(&a.c1.mul(&b.c1)).add(&a.c2.mul(&b.c0));
        let v3 = a.c1.mul(&b.c2).add(&a.c2.mul(&b.c1));
        let v4 = a.c2.mul(&b.c2);
        Fp6::new(v0.add(&v3.mul_by_xi()), v1.add(&v4.mul_by_xi()), v2)
    }

    pub fn square(&self) -> Fp6 {
        self.mul(self)
    }

    /// Times v: every part moves up one power, and the top one wraps
    /// round to the bottom as v^3 = 9 + i.
    pub fn mul_by_v(&self) -> Fp6 {
        Fp6::new(self.c2.mul_by_xi(), self.c0.clone(), self.c1.clone())
    }

    /// Times a two-part number: every part.
    pub fn scale(&self, k: &Fp2) -> Fp6 {
        Fp6::new(self.c0.mul(k), self.c1.mul(k), self.c2.mul(k))
    }

    /// One over c0 + c1·v + c2·v^2. The three helper numbers t0, t1, t2
    /// make a product with the original that has no v left in it, a
    /// two-part number, which floor 1 can invert. None for 0.
    pub fn inv(&self) -> Option<Fp6> {
        let (c0, c1, c2) = (&self.c0, &self.c1, &self.c2);
        let t0 = c0.square().sub(&c1.mul(c2).mul_by_xi());
        let t1 = c2.square().mul_by_xi().sub(&c0.mul(c1));
        let t2 = c1.square().sub(&c0.mul(c2));
        let bottom =
            c0.mul(&t0).add(&c2.mul(&t1).add(&c1.mul(&t2)).mul_by_xi());
        let one_over = bottom.inv()?;
        Some(Fp6::new(t0, t1, t2).scale(&one_over))
    }
}
