//! Polynomials on a prime clock. P(x) = 3x^2 + 2x + 5 is a recipe: x
//! times x times 3, plus x times 2, plus 5. mum keeps only the numbers in
//! front, the coefficients, lowest power first: [5, 2, 3]. Its graph, the
//! dots (x, P(x)) for every hour x, is what chapter 6 calls a curve.
//!
//! Everything here is the school way, one coefficient at a time: no
//! shortcuts, so a list of n coefficients times another costs n × n
//! multiplications on the clock.

use crate::clock::Clock;
use crate::seeded::Seeded;
use veil::bignum::Big;

/// Coefficients, lowest power first, with no 0 at the top end: x^2 + 1 is
/// [1, 0, 1]. The polynomial 0 is the empty list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poly(pub Vec<Big>);

impl Poly {
    /// From small numbers, lowest power first: [1, 0, 1] is x^2 + 1.
    pub fn from_u64(clock: &Clock, c: &[u64]) -> Poly {
        Poly::new(c.iter().map(|&k| clock.hour(&Big::from_u64(k))).collect())
    }

    /// Drop the zeros at the top end, so that the last coefficient, if
    /// any, is not 0.
    pub fn new(mut c: Vec<Big>) -> Poly {
        while c.last().is_some_and(Big::is_zero) {
            c.pop();
        }
        Poly(c)
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// The highest power: 1 for a line, 2 for a bend. The polynomial 0
    /// has none.
    pub fn degree(&self) -> Option<usize> {
        self.0.len().checked_sub(1)
    }

    /// The coefficient of x^i (0 above the top).
    pub fn coef(&self, i: usize) -> Big {
        self.0.get(i).cloned().unwrap_or_else(Big::zero)
    }

    /// P(x) at one hour, the way you would by hand from the top power
    /// down: start with the top coefficient; at each step multiply by x
    /// and add the next one (Horner's rule). n multiplications.
    pub fn eval(&self, clock: &Clock, x: &Big) -> Big {
        let mut acc = Big::zero();
        for c in self.0.iter().rev() {
            acc = clock.add(&clock.mul(&acc, x), c);
        }
        acc
    }

    /// Add coefficient by coefficient: same powers together.
    pub fn add(&self, clock: &Clock, other: &Poly) -> Poly {
        let n = self.0.len().max(other.0.len());
        Poly::new(
            (0..n)
                .map(|i| clock.add(&self.coef(i), &other.coef(i)))
                .collect(),
        )
    }

    pub fn sub(&self, clock: &Clock, other: &Poly) -> Poly {
        let n = self.0.len().max(other.0.len());
        Poly::new(
            (0..n)
                .map(|i| clock.sub(&self.coef(i), &other.coef(i)))
                .collect(),
        )
    }

    /// Every coefficient times the same number k.
    pub fn scale(&self, clock: &Clock, k: &Big) -> Poly {
        Poly::new(self.0.iter().map(|c| clock.mul(c, k)).collect())
    }

    /// School long multiplication: every term of one times every term of
    /// the other; x^i times x^j lands on x^(i + j).
    pub fn mul(&self, clock: &Clock, other: &Poly) -> Poly {
        if self.is_zero() || other.is_zero() {
            return Poly::default();
        }
        let mut out = vec![Big::zero(); self.0.len() + other.0.len() - 1];
        for (i, a) in self.0.iter().enumerate() {
            if a.is_zero() {
                continue;
            }
            for (j, b) in other.0.iter().enumerate() {
                out[i + j] = clock.add(&out[i + j], &clock.mul(a, b));
            }
        }
        Poly::new(out)
    }

    /// School long division: quotient and remainder, with
    /// self = quotient × d + remainder and the remainder's degree below
    /// d's. Each step divides the top term by d's top term, writes that in
    /// the quotient, and takes that many d's away. `None` when d is 0.
    pub fn divrem(&self, clock: &Clock, d: &Poly) -> Option<(Poly, Poly)> {
        let top = d.0.last()?;
        let one_over_top = clock.inv(top)?;
        let dn = d.0.len();
        if self.0.len() < dn {
            return Some((Poly::default(), self.clone()));
        }
        let mut rest = self.0.clone();
        let mut q = vec![Big::zero(); rest.len() - dn + 1];
        for i in (0..q.len()).rev() {
            // the term to clear is the top of what is left: x^(i + dn - 1)
            let k = clock.mul(&rest[i + dn - 1], &one_over_top);
            if !k.is_zero() {
                for (j, dj) in d.0.iter().enumerate() {
                    rest[i + j] = clock.sub(&rest[i + j], &clock.mul(&k, dj));
                }
            }
            q[i] = k;
        }
        rest.truncate(dn - 1);
        Some((Poly::new(q), Poly::new(rest)))
    }

    /// As a person writes it, top power first: "x^2 + 1", "3x - 1",
    /// "16x^2 + 4x + 14". Hours in the top half of a big clock are shown
    /// as negative numbers (r - 1 is -1); on a small clock every hour is
    /// written as itself, as in the book's tables.
    pub fn text(&self, clock: &Clock) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let big = clock.n.bits() > 64;
        let mut out = String::new();
        for i in (0..self.0.len()).rev() {
            let c = &self.0[i];
            if c.is_zero() {
                continue;
            }
            let neg = big && c.add(c) > clock.n;
            let k = if neg {
                clock.n.sub(c).expect("c is an hour")
            } else {
                c.clone()
            };
            let digits = k.to_dec();
            let k = if digits.len() > 20 {
                format!("{}...", &digits[..8])
            } else {
                digits
            };
            let x = match i {
                0 => String::new(),
                1 => "x".to_string(),
                _ => format!("x^{i}"),
            };
            let term = if k == "1" && i > 0 {
                x
            } else {
                format!("{k}{x}")
            };
            if out.is_empty() {
                out = if neg { format!("-{term}") } else { term };
            } else {
                out += if neg { " - " } else { " + " };
                out += &term;
            }
        }
        out
    }
}

/// The curve that is 0 at every hour in `xs` and nowhere else:
/// (x - xs[0]) × (x - xs[1]) × ... One factor per hour, built one
/// multiplication at a time.
pub fn vanishing(clock: &Clock, xs: &[Big]) -> Poly {
    let one = Big::from_u64(1);
    let mut z = Poly(vec![one.clone()]);
    for x in xs {
        let factor = Poly(vec![clock.sub(&Big::zero(), x), one.clone()]);
        z = z.mul(clock, &factor);
    }
    z
}

/// Lagrange's helper curve for point j: 1 at xs[j], 0 at every other
/// hour in xs. It is the product of (x - xs[k]) for every k but j, which
/// is 0 at the other hours, divided by its own value at xs[j], which
/// makes it 1 there.
pub fn helper(clock: &Clock, xs: &[Big], j: usize) -> Poly {
    let others: Vec<Big> = (0..xs.len())
        .filter(|&k| k != j)
        .map(|k| xs[k].clone())
        .collect();
    let p = vanishing(clock, &others);
    let at_j = p.eval(clock, &xs[j]);
    let one_over = clock.inv(&at_j).expect("the hours in xs differ");
    p.scale(clock, &one_over)
}

/// The curve of lowest degree through the points (xs[j], ys[j]):
/// Lagrange's idea, one helper curve per point, each times the value
/// wanted there, all added up. The hours in xs must all differ.
pub fn interpolate(clock: &Clock, xs: &[Big], ys: &[Big]) -> Poly {
    interpolate_many(clock, xs, &[ys]).remove(0)
}

/// The same for several lists of values on the same hours (a QAP's A, B
/// and C share their rows): each helper curve is made once and used for
/// every list. Each helper is the whole vanishing curve divided by its own
/// (x - xs[j]): one short division instead of a long product.
pub fn interpolate_many(
    clock: &Clock,
    xs: &[Big],
    lists: &[&[Big]],
) -> Vec<Poly> {
    let z = vanishing(clock, xs);
    let mut out = vec![Poly::default(); lists.len()];
    let one = Big::from_u64(1);
    for (j, xj) in xs.iter().enumerate() {
        if lists.iter().all(|ys| ys[j].is_zero()) {
            continue; // a 0 adds nothing
        }
        let factor = Poly(vec![clock.sub(&Big::zero(), xj), one.clone()]);
        let (p, _) = z.divrem(clock, &factor).expect("x - xj is not 0");
        let at_j = p.eval(clock, xj);
        let one_over = clock.inv(&at_j).expect("the hours in xs differ");
        for (k, ys) in lists.iter().enumerate() {
            if !ys[j].is_zero() {
                let weight = clock.mul(&ys[j], &one_over);
                out[k] = out[k].add(clock, &p.scale(clock, &weight));
            }
        }
    }
    out
}

/// A random hour on the clock, for Victor: 64 more random bits than the
/// clock needs, then the remainder, so that every hour is as good as
/// equally likely. Seeded, so the book's runs repeat (chapter 1).
pub fn random_hour(clock: &Clock, rng: &mut Seeded) -> Big {
    let limbs = clock.n.bits().div_ceil(64) + 1;
    let raw: Vec<u64> = (0..limbs).map(|_| rng.next_u64()).collect();
    clock.hour(&Big::from_limbs(raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    fn hours(v: &[u64]) -> Vec<Big> {
        v.iter().map(|&k| n(k)).collect()
    }

    fn c17() -> Clock {
        Clock::new(n(17))
    }

    #[test]
    fn the_line_on_the_17_hour_clock() {
        // Section 6.2: the line through (1, 2) and (2, 5) is 3x - 1,
        // which the 17-hour clock writes 3x + 16.
        let c = c17();
        let line = interpolate(&c, &hours(&[1, 2]), &hours(&[2, 5]));
        assert_eq!(line, Poly::from_u64(&c, &[16, 3]));
        let at: Vec<Big> = (0..17).map(|x| line.eval(&c, &n(x))).collect();
        let want = [16, 2, 5, 8, 11, 14, 0, 3, 6, 9, 12, 15, 1, 4, 7, 10, 13];
        assert_eq!(at, hours(&want));
    }

    #[test]
    fn three_helpers_and_the_bend() {
        // Section 6.3: the helpers for the hours 1, 2, 3, and the curve
        // through (1, 2), (2, 5), (3, 10), which is x^2 + 1.
        let c = c17();
        let xs = hours(&[1, 2, 3]);
        assert_eq!(helper(&c, &xs, 0), Poly::from_u64(&c, &[3, 6, 9]));
        assert_eq!(helper(&c, &xs, 1), Poly::from_u64(&c, &[14, 4, 16]));
        assert_eq!(helper(&c, &xs, 2), Poly::from_u64(&c, &[1, 7, 9]));
        let p = interpolate(&c, &xs, &hours(&[2, 5, 10]));
        assert_eq!(p, Poly::from_u64(&c, &[1, 0, 1]));
        assert_eq!(p.text(&c), "x^2 + 1");
        assert_eq!(p.degree(), Some(2));
        // its roots on this clock: 4 and 13 (4 × 4 = 16, which is -1)
        let roots: Vec<u64> =
            (0..17).filter(|&x| p.eval(&c, &n(x)).is_zero()).collect();
        assert_eq!(roots, vec![4, 13]);
    }

    #[test]
    fn two_curves_agree_twice() {
        // Section 6.4: change the third value from 10 to 11 and the new
        // curve meets x^2 + 1 only at the hours 1 and 2.
        let c = c17();
        let xs = hours(&[1, 2, 3]);
        let p = interpolate(&c, &xs, &hours(&[2, 5, 10]));
        let q = interpolate(&c, &xs, &hours(&[2, 5, 11]));
        assert_eq!(q, Poly::from_u64(&c, &[2, 7, 10]));
        let agree: Vec<u64> = (0..17)
            .filter(|&x| p.eval(&c, &n(x)) == q.eval(&c, &n(x)))
            .collect();
        assert_eq!(agree, vec![1, 2]);
        // the difference is the third helper curve, 9(x - 1)(x - 2)
        assert_eq!(q.sub(&c, &p), helper(&c, &xs, 2));
    }

    #[test]
    fn multiply_and_divide_by_hand() {
        // Section 6.7: on the 17-hour clock, (x - 1)(x - 2)(x - 3) is
        // x^3 + 11x^2 + 11x + 11, and 7x^4 + 3x^3 + 11x^2 + 11x + 2 divided
        // by it is 7x + 11, nothing left over.
        let c = c17();
        let z = vanishing(&c, &hours(&[1, 2, 3]));
        assert_eq!(z, Poly::from_u64(&c, &[11, 11, 11, 1]));
        let a = Poly::from_u64(&c, &[0, 10, 10]);
        let b = Poly::from_u64(&c, &[1, 3, 16]);
        assert_eq!(a.mul(&c, &b), Poly::from_u64(&c, &[0, 10, 6, 3, 7]));
        let d = Poly::from_u64(&c, &[2, 11, 11, 3, 7]);
        let (h, rest) = d.divrem(&c, &z).unwrap();
        assert_eq!(h, Poly::from_u64(&c, &[11, 7]));
        assert!(rest.is_zero());
        assert_eq!(h.mul(&c, &z), d);
        // school numbers on a big clock: x^2 + 5x + 6 = (x + 2)(x + 3)
        let big = crate::circuit::clock254();
        let p = Poly::from_u64(&big, &[6, 5, 1]);
        let (q, r) = p.divrem(&big, &Poly::from_u64(&big, &[2, 1])).unwrap();
        assert_eq!((q.text(&big), r.is_zero()), ("x + 3".to_string(), true));
        assert_eq!(p.divrem(&big, &Poly::default()), None);
    }

    #[test]
    fn remainder_is_the_value() {
        // Dividing by (x - a) leaves P(a): x^3 + 2 divided by x - 3 on the
        // 17-hour clock leaves 3^3 + 2 = 29, which is 12.
        let c = c17();
        let p = Poly::from_u64(&c, &[2, 0, 0, 1]);
        let (q, r) = p.divrem(&c, &Poly::from_u64(&c, &[14, 1])).unwrap();
        assert_eq!(q, Poly::from_u64(&c, &[9, 3, 1]));
        assert_eq!(r, Poly::from_u64(&c, &[12]));
        assert_eq!(p.eval(&c, &n(3)), n(12));
    }

    #[test]
    fn interpolation_hits_every_point_on_the_big_clock() {
        let c = crate::circuit::clock254();
        let mut rng = Seeded::new(6);
        let xs: Vec<Big> = (1..=40).map(n).collect();
        let ys: Vec<Big> =
            xs.iter().map(|_| random_hour(&c, &mut rng)).collect();
        let p = interpolate(&c, &xs, &ys);
        assert!(p.degree().unwrap() <= 39);
        for (x, y) in xs.iter().zip(&ys) {
            assert_eq!(p.eval(&c, x), *y);
        }
        // and a product divides back exactly
        let q = interpolate(&c, &xs[..9], &ys[..9]);
        let (back, rest) = p.mul(&c, &q).divrem(&c, &q).unwrap();
        assert_eq!((back, rest.is_zero()), (p, true));
    }
}
