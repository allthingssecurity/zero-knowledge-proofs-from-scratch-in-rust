//! Points on the curve y^2 = x^3 + b over a prime clock, and the two
//! things you can do with them: add two points, and add a point to itself
//! k times. The same code runs the book's tiny curve (y^2 = x^3 + 3 on the
//! 7-hour clock, 13 points) and BN254's first family of points (the same
//! equation on a 254-bit clock).
//!
//! For learning: affine coordinates, one division per addition, not
//! constant-time. Never for real secrets.

use crate::clock::Clock;
use veil::bignum::Big;

/// A point: two numbers on the clock, or the point that changes nothing
/// when added (written O, "the point at infinity").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Point {
    Infinity,
    At(Big, Big),
}

/// (X, Y, Z), standing for the point (X/Z^2, Y/Z^3): inside `mul_fast`,
/// and in chapter 11's ceremony, which adds thousands of points.
pub type Jac = (Big, Big, Big);

impl Point {
    pub fn xy(x: u64, y: u64) -> Point {
        Point::At(Big::from_u64(x), Big::from_u64(y))
    }
}

/// y^2 = x^3 + b on a clock of p hours, with a starting point G whose
/// multiples G, G + G, ... come back to O after r steps.
#[derive(Clone, Debug)]
pub struct Curve {
    pub clock: Clock,
    pub b: Big,
    pub g: Point,
    pub r: Big,
}

/// BN254's p: the clock the coordinates live on (EIP-196).
pub const BN254_P: &str = "218882428718392752222464057452572750886963\
                           11157297823662689037894645226208583";

/// BN254's r: how many points its curve has, and so how many steps G's
/// walk takes before it is back at O. The same r as chapter 4's clock.
pub const BN254_R: &str = "218882428718392752222464057452572750885483\
                           64400416034343698204186575808495617";

impl Curve {
    /// The book's hand-sized curve: y^2 = x^3 + 3 on the 7-hour clock.
    /// It has 12 points and O, 13 in all; G = (1, 2) visits every one.
    pub fn tiny() -> Curve {
        Curve {
            clock: Clock::new(Big::from_u64(7)),
            b: Big::from_u64(3),
            g: Point::xy(1, 2),
            r: Big::from_u64(13),
        }
    }

    /// BN254's first family of points: the same equation, y^2 = x^3 + 3,
    /// on a clock of p hours, and the same G = (1, 2) (EIP-196).
    pub fn bn254() -> Curve {
        Curve {
            clock: Clock::new(Big::parse(BN254_P).expect("p is decimal")),
            b: Big::from_u64(3),
            g: Point::xy(1, 2),
            r: Big::parse(BN254_R).expect("r is decimal"),
        }
    }

    /// x^3 + b, the right-hand side of the equation, at x.
    pub fn rhs(&self, x: &Big) -> Big {
        let c = &self.clock;
        c.add(&c.mul(&c.mul(x, x), x), &self.b)
    }

    /// Is the point on the curve: y^2 = x^3 + b, both numbers on the
    /// clock (below p)? O counts as on the curve.
    pub fn on_curve(&self, p: &Point) -> bool {
        match p {
            Point::Infinity => true,
            Point::At(x, y) => {
                *x < self.clock.n
                    && *y < self.clock.n
                    && self.clock.mul(y, y) == self.rhs(x)
            }
        }
    }

    /// The mirror image: (x, -y). P + (-P) = O.
    pub fn neg(&self, p: &Point) -> Point {
        match p {
            Point::Infinity => Point::Infinity,
            Point::At(x, y) => {
                Point::At(x.clone(), self.clock.sub(&Big::zero(), y))
            }
        }
    }

    /// The slope of the line the ruler draws: through P and Q when they
    /// differ, (y2 - y1) / (x2 - x1); the tangent when they are the same
    /// point, 3·x^2 / (2·y). None when the line is upright, so it meets
    /// the curve at O: Q is P's mirror image (or P itself with y = 0).
    pub fn slope(&self, p: &Point, q: &Point) -> Option<Big> {
        let c = &self.clock;
        let (Point::At(x1, y1), Point::At(x2, y2)) = (p, q) else {
            return None;
        };
        if x1 != x2 {
            c.div(&c.sub(y2, y1), &c.sub(x2, x1))
        } else if y1 == y2 && !y1.is_zero() {
            let three_x2 = c.mul(&Big::from_u64(3), &c.mul(x1, x1));
            c.div(&three_x2, &c.add(y1, y1))
        } else {
            None
        }
    }

    /// P + Q: draw the line, find where it meets the curve a third time,
    /// take the mirror image. With slope m: x3 = m^2 - x1 - x2 and
    /// y3 = m·(x1 - x3) - y1.
    pub fn add(&self, p: &Point, q: &Point) -> Point {
        let c = &self.clock;
        match (p, q) {
            (Point::Infinity, _) => q.clone(),
            (_, Point::Infinity) => p.clone(),
            (Point::At(x1, y1), Point::At(x2, _)) => {
                let Some(m) = self.slope(p, q) else {
                    return Point::Infinity;
                };
                let x3 = c.sub(&c.sub(&c.mul(&m, &m), x1), x2);
                let y3 = c.sub(&c.mul(&m, &c.sub(x1, &x3)), y1);
                Point::At(x3, y3)
            }
        }
    }

    /// [k]P, "k times P": k copies of P added together, by double-and-add,
    /// the curve's square-and-multiply (chapter 3). Go through k's bits
    /// from the top: double at every bit, and add P at every 1 bit.
    pub fn mul(&self, k: &Big, p: &Point) -> Point {
        let mut acc = Point::Infinity;
        for i in (0..k.bits()).rev() {
            acc = self.add(&acc, &acc);
            if k.bit(i) {
                acc = self.add(&acc, p);
            }
        }
        acc
    }

    /// [k]P again, with the divisions put off to the very end: each point
    /// carries a third number Z, and (X, Y, Z) stands for (X/Z^2, Y/Z^3)
    /// ("Jacobian" coordinates; the formulas are dbl-2009-l and
    /// add-1998-cmo-2 of the Explicit-Formulas Database, hyperelliptic.org/
    /// EFD). Same answer as `mul`, one division instead of one per step.
    pub fn mul_fast(&self, k: &Big, p: &Point) -> Point {
        let Point::At(x, y) = p else {
            return Point::Infinity;
        };
        let one = Big::from_u64(1);
        let base = (x.clone(), y.clone(), one);
        let mut acc: Option<Jac> = None;
        for i in (0..k.bits()).rev() {
            acc = acc.and_then(|a| self.jac_double(&a));
            if k.bit(i) {
                acc = match acc {
                    None => Some(base.clone()),
                    Some(a) => self.jac_add(&a, &base),
                };
            }
        }
        let Some((x, y, z)) = acc else {
            return Point::Infinity;
        };
        let c = &self.clock;
        let zi = c.inv(&z).expect("Z is not 0");
        let zi2 = c.mul(&zi, &zi);
        Point::At(c.mul(&x, &zi2), c.mul(&y, &c.mul(&zi2, &zi)))
    }

    pub fn jac_double(&self, (x, y, z): &Jac) -> Option<Jac> {
        let c = &self.clock;
        if y.is_zero() {
            return None;
        }
        let (a, b) = (c.mul(x, x), c.mul(y, y));
        let cc = c.mul(&b, &b);
        let xb = c.add(x, &b);
        let d = c.sub(&c.sub(&c.mul(&xb, &xb), &a), &cc);
        let d = c.add(&d, &d);
        let e = c.add(&c.add(&a, &a), &a);
        let x3 = c.sub(&c.mul(&e, &e), &c.add(&d, &d));
        let eight_c = c.mul(&Big::from_u64(8), &cc);
        let y3 = c.sub(&c.mul(&e, &c.sub(&d, &x3)), &eight_c);
        let yz = c.mul(y, z);
        Some((x3, y3, c.add(&yz, &yz)))
    }

    pub fn jac_add(&self, p: &Jac, q: &Jac) -> Option<Jac> {
        let c = &self.clock;
        let ((x1, y1, z1), (x2, y2, z2)) = (p, q);
        let (z1s, z2s) = (c.mul(z1, z1), c.mul(z2, z2));
        let u1 = c.mul(x1, &z2s);
        let u2 = c.mul(x2, &z1s);
        let s1 = c.mul(y1, &c.mul(&z2s, z2));
        let s2 = c.mul(y2, &c.mul(&z1s, z1));
        if u1 == u2 {
            return if s1 == s2 { self.jac_double(p) } else { None };
        }
        let h = c.sub(&u2, &u1);
        let r = c.sub(&s2, &s1);
        let h2 = c.mul(&h, &h);
        let h3 = c.mul(&h2, &h);
        let u1h2 = c.mul(&u1, &h2);
        let x3 = c.sub(&c.sub(&c.mul(&r, &r), &h3), &c.add(&u1h2, &u1h2));
        let y3 = c.sub(&c.mul(&r, &c.sub(&u1h2, &x3)), &c.mul(&s1, &h3));
        Some((x3, y3, c.mul(&h, &c.mul(z1, z2))))
    }

    /// Hide the number k: the point [k]G.
    pub fn hide(&self, k: &Big) -> Point {
        self.mul(k, &self.g)
    }

    /// Every point of a small curve, x from 0 up and the smaller y first,
    /// then O. Tries every (x, y), so only for clocks below 2^16 hours.
    pub fn points(&self) -> Vec<Point> {
        let p = self.clock.n.limbs().first().copied().unwrap_or(0);
        assert!(p < 1 << 16, "only for a tiny clock");
        let mut all: Vec<Point> = (0..p)
            .flat_map(|x| (0..p).map(move |y| Point::xy(x, y)))
            .filter(|pt| self.on_curve(pt))
            .collect();
        all.push(Point::Infinity);
        all
    }

    /// How many steps of G's walk lead to `target`: walk G, G + G, ...
    /// until you meet it. The only way back this book knows, and hopeless
    /// at real size. None if the walk is back at O first.
    pub fn steps_to(&self, target: &Point) -> Option<u64> {
        let (mut at, mut k) = (Point::Infinity, 0u64);
        loop {
            if at == *target {
                return Some(k);
            }
            at = self.add(&at, &self.g);
            k += 1;
            if at == Point::Infinity {
                return None;
            }
        }
    }

    /// 64 bytes: x then y, 32 bytes each, most significant byte first
    /// (EIP-196). O is written as 64 zero bytes; (0, 0) is not on the
    /// curve, since 0 is not 0^3 + 3, so nothing else looks like it.
    pub fn encode(&self, p: &Point) -> [u8; 64] {
        let mut out = [0u8; 64];
        if let Point::At(x, y) = p {
            out[..32].copy_from_slice(&x.to_be_bytes(32).expect("x < p"));
            out[32..].copy_from_slice(&y.to_be_bytes(32).expect("y < p"));
        }
        out
    }

    /// The 64 bytes back to a point, refusing anything that is not one:
    /// a number not below p, or (x, y) off the curve (EIP-196).
    pub fn decode(&self, bytes: &[u8; 64]) -> Result<Point, String> {
        let x = Big::from_be_bytes(&bytes[..32]);
        let y = Big::from_be_bytes(&bytes[32..]);
        if x.is_zero() && y.is_zero() {
            return Ok(Point::Infinity);
        }
        if x >= self.clock.n || y >= self.clock.n {
            return Err("a coordinate is not below p".into());
        }
        let p = Point::At(x, y);
        if !self.on_curve(&p) {
            return Err("not on the curve: y^2 is not x^3 + 3".into());
        }
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn tiny_curve_by_hand() {
        let t = Curve::tiny();
        let pts = t.points();
        assert_eq!(pts.len(), 13);
        let g = t.g.clone();
        let g2 = t.add(&g, &g);
        assert_eq!(g2, Point::xy(6, 3)); // slope 6
        assert_eq!(t.slope(&g, &g), Some(n(6)));
        let g3 = t.add(&g, &g2);
        assert_eq!(g3, Point::xy(2, 2)); // slope 3
        assert_eq!(t.add(&g2, &g3), Point::xy(3, 3)); // [5]G, slope 2
        let walk = [
            (1, 2),
            (6, 3),
            (2, 2),
            (4, 5),
            (3, 3),
            (5, 3),
            (5, 4),
            (3, 4),
            (4, 2),
            (2, 5),
            (6, 4),
            (1, 5),
        ];
        for (k, (x, y)) in walk.iter().enumerate() {
            assert_eq!(t.hide(&n(k as u64 + 1)), Point::xy(*x, *y));
        }
        assert_eq!(t.hide(&n(13)), Point::Infinity);
        assert_eq!(t.steps_to(&Point::xy(3, 4)), Some(8));
        assert_eq!(t.neg(&g), Point::xy(1, 5));
        assert!(!t.on_curve(&Point::xy(4, 4)));
        assert!(t.on_curve(&Point::xy(5, 4)));
        for k in 0..30 {
            assert_eq!(t.mul_fast(&n(k), &g), t.hide(&n(k)));
        }
    }

    #[test]
    fn hidden_numbers_add() {
        let t = Curve::tiny();
        for a in 0..13 {
            for b in 0..13 {
                let sum = t.add(&t.hide(&n(a)), &t.hide(&n(b)));
                assert_eq!(sum, t.hide(&n((a + b) % 13)));
            }
        }
    }

    #[test]
    fn bn254_g_and_r() {
        let c = Curve::bn254();
        assert!(c.on_curve(&c.g));
        assert_eq!(c.clock.n.bits(), 254);
        assert_eq!(c.hide(&c.r), Point::Infinity);
        let two = c.add(&c.g, &c.g);
        assert_eq!(c.hide(&n(2)), two);
        let bytes = c.encode(&two);
        assert_eq!(c.decode(&bytes), Ok(two));
        assert!(c.decode(&c.encode(&Point::xy(1, 3))).is_err());
        let k = c.r.sub(&n(5)).unwrap();
        assert_eq!(c.mul_fast(&k, &c.g), c.mul(&k, &c.g));
        assert_eq!(c.mul_fast(&c.r, &c.g), Point::Infinity);
    }
}
