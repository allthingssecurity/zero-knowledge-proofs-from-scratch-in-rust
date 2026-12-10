//! BN254's second family of points, G2: the same ruler rule as chapter 7,
//! on a curve whose numbers are two-part numbers. The curve is
//! y^2 = x^3 + 3 / (9 + i) (EIP-197), BN254's "twist" (the box in
//! section 9.3). Its starting point is the one EIP-197, arkworks and
//! py_ecc all use, and its walk, like G1's, is back at O after r steps.
//!
//! For learning: affine coordinates, one division per step, not
//! constant-time. Never for real secrets.

use super::fp::Fp;
use super::fp2::Fp2;
use super::fp12::gammas;
use crate::curve::BN254_R;
use std::sync::OnceLock;
use veil::bignum::Big;

/// O, or a point with two-part coordinates (x, y).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum G2 {
    Infinity,
    At(Fp2, Fp2),
}

/// The curve's number: 3 / (9 + i), worked out once.
pub fn b2() -> &'static Fp2 {
    static B: OnceLock<Fp2> = OnceLock::new();
    B.get_or_init(|| {
        let one_over_xi = Fp2::xi().inv().expect("9 + i is not 0");
        one_over_xi.scale(&Fp::from_u64(3))
    })
}

/// r, the number of steps of the walk (chapter 7's r).
pub fn r() -> &'static Big {
    static R: OnceLock<Big> = OnceLock::new();
    R.get_or_init(|| Big::parse(BN254_R).expect("r is decimal"))
}

/// G2's starting point (EIP-197; the same in arkworks and py_ecc), each
/// coordinate written plain part first.
pub fn generator() -> G2 {
    G2::At(
        Fp2::dec(
            "10857046999023057135944570762232829481370756359578518086990519993285655852781",
            "11559732032986387107991004021392285783925812861821192530917403151452391805634",
        ),
        Fp2::dec(
            "8495653923123431417604973247489272438418190587263600148770280649306958101930",
            "4082367875863433681332203403145435568316851327593401208105741076214120093531",
        ),
    )
}

/// The slope of the ruler's line through t and q (the tangent when they
/// are the same point), as in chapter 7 with two-part numbers. None when
/// the line is upright: q is t's mirror image, or O is involved.
pub fn slope(t: &G2, q: &G2) -> Option<Fp2> {
    let (G2::At(x1, y1), G2::At(x2, y2)) = (t, q) else {
        return None;
    };
    if x1 != x2 {
        Some(y2.sub(y1).mul(&x2.sub(x1).inv()?))
    } else if y1 == y2 && !y1.is_zero() {
        let three_x2 = x1.square().scale(&Fp::from_u64(3));
        Some(three_x2.mul(&y1.add(y1).inv()?))
    } else {
        None
    }
}

impl G2 {
    /// y^2 = x^3 + 3 / (9 + i)? O counts as on the curve.
    pub fn on_curve(&self) -> bool {
        match self {
            G2::Infinity => true,
            G2::At(x, y) => y.square() == x.square().mul(x).add(b2()),
        }
    }

    /// The mirror image, (x, -y).
    pub fn neg(&self) -> G2 {
        match self {
            G2::Infinity => G2::Infinity,
            G2::At(x, y) => G2::At(x.clone(), y.neg()),
        }
    }

    /// Chapter 7's three lines: slope m, then x3 = m^2 - x1 - x2 and
    /// y3 = m·(x1 - x3) - y1, every number a two-part number.
    pub fn add(&self, q: &G2) -> G2 {
        match (self, q) {
            (G2::Infinity, _) => q.clone(),
            (_, G2::Infinity) => self.clone(),
            (G2::At(x1, y1), G2::At(x2, _)) => {
                let Some(m) = slope(self, q) else {
                    return G2::Infinity;
                };
                let x3 = m.square().sub(x1).sub(x2);
                let y3 = m.mul(&x1.sub(&x3)).sub(y1);
                G2::At(x3, y3)
            }
        }
    }

    /// [k]Q by double-and-add, chapter 7's walk.
    pub fn mul(&self, k: &Big) -> G2 {
        let mut acc = G2::Infinity;
        for i in (0..k.bits()).rev() {
            acc = acc.add(&acc);
            if k.bit(i) {
                acc = acc.add(self);
            }
        }
        acc
    }

    /// [k]Q again, with the divisions put off to the very end, as chapter
    /// 7's `mul_fast` does for G1: (X, Y, Z) stands for (X/Z^2, Y/Z^3),
    /// the same formulas (dbl-2009-l, add-1998-cmo-2) on two-part numbers.
    /// Chapter 10's setup makes thousands of G2 points, one division each
    /// instead of one per step.
    pub fn mul_fast(&self, k: &Big) -> G2 {
        let G2::At(x, y) = self else {
            return G2::Infinity;
        };
        let base = (x.clone(), y.clone(), Fp2::one());
        let mut acc: Option<Jac2> = None;
        for i in (0..k.bits()).rev() {
            acc = acc.and_then(|a| jac_double(&a));
            if k.bit(i) {
                acc = match acc {
                    None => Some(base.clone()),
                    Some(a) => jac_add(&a, &base),
                };
            }
        }
        let Some((x, y, z)) = acc else {
            return G2::Infinity;
        };
        let zi = z.inv().expect("Z is not 0");
        let zi2 = zi.square();
        G2::At(x.mul(&zi2), y.mul(&zi2.mul(&zi)))
    }

    /// On the curve, and back at O after r steps: a point of G2 and not
    /// of the rest of the twisted curve (EIP-197 refuses those). The
    /// twisted curve has many more points than r; the box in 9.3 says
    /// why this check is needed here and not for G1.
    pub fn in_g2(&self) -> bool {
        self.on_curve() && self.mul(r()) == G2::Infinity
    }

    /// The point raised to the power p, coordinate by coordinate, written
    /// back on the twisted curve: mirror each coordinate (a + b·i becomes
    /// a - b·i) and multiply x by (9 + i)^((p - 1)/3), y by
    /// (9 + i)^((p - 1)/2). The Miller loop's last two lines use it.
    pub fn frobenius(&self) -> G2 {
        match self {
            G2::Infinity => G2::Infinity,
            G2::At(x, y) => {
                let g = gammas();
                G2::At(x.conj().mul(&g[2]), y.conj().mul(&g[3]))
            }
        }
    }

    /// EIP-197's 128 bytes: x then y, each two-part number written i part
    /// first (b, then a), 32 bytes each. O is 128 zero bytes.
    pub fn decode(bytes: &[u8]) -> Result<G2, String> {
        if bytes.len() != 128 {
            return Err("a G2 point is 128 bytes".into());
        }
        if bytes.iter().all(|&b| b == 0) {
            return Ok(G2::Infinity);
        }
        let h = |k: usize| Fp::from_bytes(&bytes[32 * k..32 * (k + 1)]);
        let x = Fp2::new(h(1)?, h(0)?);
        let y = Fp2::new(h(3)?, h(2)?);
        let q = G2::At(x, y);
        if !q.on_curve() {
            return Err("not on the twisted curve".into());
        }
        if q.mul(r()) != G2::Infinity {
            return Err("on the twisted curve, but not in G2".into());
        }
        Ok(q)
    }

    /// The same 128 bytes, checked only for being on the twisted curve:
    /// for mum's own proving key, which the setup wrote and which holds
    /// thousands of points (the walk of r steps costs about as much as a
    /// multiplication each). Points from anyone else go through `decode`.
    pub fn decode_own(bytes: &[u8]) -> Result<G2, String> {
        if bytes.len() != 128 {
            return Err("a G2 point is 128 bytes".into());
        }
        if bytes.iter().all(|&b| b == 0) {
            return Ok(G2::Infinity);
        }
        let h = |k: usize| Fp::from_bytes(&bytes[32 * k..32 * (k + 1)]);
        let q = G2::At(Fp2::new(h(1)?, h(0)?), Fp2::new(h(3)?, h(2)?));
        if !q.on_curve() {
            return Err("not on the twisted curve".into());
        }
        Ok(q)
    }

    /// The same 128 bytes, written.
    pub fn encode(&self) -> [u8; 128] {
        let mut out = [0u8; 128];
        if let G2::At(x, y) = self {
            for (k, h) in [&x.b, &x.a, &y.b, &y.a].iter().enumerate() {
                out[32 * k..32 * (k + 1)].copy_from_slice(&h.to_bytes());
            }
        }
        out
    }
}

/// (X, Y, Z) for the point (X/Z^2, Y/Z^3), inside `mul_fast` and
/// chapter 11's ceremony.
pub type Jac2 = (Fp2, Fp2, Fp2);

pub fn jac_double((x, y, z): &Jac2) -> Option<Jac2> {
    if y.is_zero() {
        return None;
    }
    let (a, b) = (x.square(), y.square());
    let c = b.square();
    let xb = x.add(&b);
    let d = xb.square().sub(&a).sub(&c);
    let d = d.add(&d);
    let e = a.add(&a).add(&a);
    let x3 = e.square().sub(&d.add(&d));
    let eight_c = c.scale(&Fp::from_u64(8));
    let y3 = e.mul(&d.sub(&x3)).sub(&eight_c);
    let yz = y.mul(z);
    Some((x3, y3, yz.add(&yz)))
}

pub fn jac_add(p: &Jac2, q: &Jac2) -> Option<Jac2> {
    let ((x1, y1, z1), (x2, y2, z2)) = (p, q);
    let (z1s, z2s) = (z1.square(), z2.square());
    let (u1, u2) = (x1.mul(&z2s), x2.mul(&z1s));
    let s1 = y1.mul(&z2s.mul(z2));
    let s2 = y2.mul(&z1s.mul(z1));
    if u1 == u2 {
        return if s1 == s2 { jac_double(p) } else { None };
    }
    let h = u2.sub(&u1);
    let r = s2.sub(&s1);
    let h2 = h.square();
    let h3 = h2.mul(&h);
    let u1h2 = u1.mul(&h2);
    let x3 = r.square().sub(&h3).sub(&u1h2.add(&u1h2));
    let y3 = r.mul(&u1h2.sub(&x3)).sub(&s1.mul(&h3));
    Some((x3, y3, h.mul(&z1.mul(z2))))
}
