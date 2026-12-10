//! The toy pairing (chapter 8): a pairing small enough to work by hand.
//!
//! The curve is y^2 = x^3 + x on a clock of p hours, for a prime p that
//! leaves 3 when divided by 4 (the book uses 11, 23, 59 and 67). Such a
//! curve has exactly p + 1 points, and its pairing values are two-part
//! numbers a + b·i, where i·i = -1. The recipe is the reduced Tate pairing
//! with a "twin" (the distortion map (x, y) -> (-x, i·y)): multiply up the
//! values of lines along P's walk, measured at the twin of Q (Miller's
//! algorithm, 1986), then raise the result to the power (p^2 - 1) / r.
//! research/cache/scripts/tiny_pairing.py is the research's own version.
//!
//! Small numbers (u64) on purpose: every value fits on a page, and nothing
//! is hidden at this size. For learning only, never for real secrets.

/// A two-part number a + b·i on the p-hour clock, where i·i = -1: a plain
/// part `a` and an i part `b`, both hours below p.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Two {
    pub a: u64,
    pub b: u64,
}

impl Two {
    pub const ONE: Two = Two { a: 1, b: 0 };

    pub fn new(a: u64, b: u64, p: u64) -> Two {
        Two { a: a % p, b: b % p }
    }

    /// Dial by dial: (a + b·i) + (c + d·i) = (a + c) + (b + d)·i.
    pub fn add(self, o: Two, p: u64) -> Two {
        Two::new(self.a + o.a, self.b + o.b, p)
    }

    pub fn sub(self, o: Two, p: u64) -> Two {
        Two::new(self.a + p - o.a, self.b + p - o.b, p)
    }

    /// (a + b·i)(c + d·i) = a·c + a·d·i + b·c·i + b·d·i·i, and i·i = -1,
    /// so the answer is (a·c - b·d) + (a·d + b·c)·i.
    pub fn mul(self, o: Two, p: u64) -> Two {
        let plain = self.a * o.a + p * p - self.b * o.b;
        let ipart = self.a * o.b + self.b * o.a;
        Two::new(plain, ipart, p)
    }

    /// x^e by square-and-multiply (chapter 3): go through e's bits from
    /// the top; square at every bit, multiply by x at every 1 bit.
    pub fn pow(self, e: u64, p: u64) -> Two {
        let mut acc = Two::ONE;
        for i in (0..u64::BITS - e.leading_zeros()).rev() {
            acc = acc.mul(acc, p);
            if e >> i & 1 == 1 {
                acc = acc.mul(self, p);
            }
        }
        acc
    }

    /// One over a + b·i: (a - b·i) / (a^2 + b^2), since
    /// (a + b·i)(a - b·i) = a^2 + b^2, a plain number. None for 0.
    pub fn inv(self, p: u64) -> Option<Two> {
        let n = (self.a * self.a + self.b * self.b) % p;
        let n_inv = inv_hour(n, p)?;
        Some(Two::new(self.a * n_inv, (p - self.b) * n_inv, p))
    }

    pub fn div(self, o: Two, p: u64) -> Option<Two> {
        Some(self.mul(o.inv(p)?, p))
    }
}

/// One over a on the p-hour clock, by Fermat (chapter 3): a^(p-2).
pub fn inv_hour(a: u64, p: u64) -> Option<u64> {
    if a.is_multiple_of(p) {
        return None;
    }
    let mut acc = 1;
    for i in (0..u64::BITS - (p - 2).leading_zeros()).rev() {
        acc = acc * acc % p;
        if (p - 2) >> i & 1 == 1 {
            acc = acc * a % p;
        }
    }
    Some(acc)
}

/// A point of the toy curve: two hours, or O (the point at infinity).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pt {
    O,
    At(u64, u64),
}

/// A point whose numbers have two parts: Q's twin.
pub type TwinPt = (Two, Two);

/// y^2 = x^3 + x on the p-hour clock, with a starting point P (`base`)
/// whose walk P, [2]P, [3]P, ... is back at O after r steps (r prime).
#[derive(Clone, Copy, Debug)]
pub struct Toy {
    pub p: u64,
    pub r: u64,
    pub base: Pt,
}

impl Toy {
    /// The book's toy curves. p = 11, 23 and 59 with the r and P of
    /// research/facts.md, section 4; p = 67 is chapter 8's addition, whose
    /// walk has 17 steps, the 17-hour clock of chapter 6.
    pub fn new(p: u64) -> Option<Toy> {
        let (r, x, y) = match p {
            11 => (3, 5, 3),
            23 => (3, 18, 10),
            59 => (5, 35, 31),
            67 => (17, 62, 65),
            _ => return None,
        };
        Some(Toy {
            p,
            r,
            base: Pt::At(x, y),
        })
    }

    /// The final power, (p^2 - 1) / r: 40 on the 11-hour clock.
    pub fn final_power(&self) -> u64 {
        (self.p * self.p - 1) / self.r
    }

    fn hour(&self, v: u64) -> u64 {
        v % self.p
    }

    fn sub_h(&self, a: u64, b: u64) -> u64 {
        (a + self.p - b % self.p) % self.p
    }

    /// x^3 + x, the right-hand side, at the hour x.
    pub fn rhs(&self, x: u64) -> u64 {
        self.hour(self.hour(x * x) * x + x)
    }

    pub fn on_curve(&self, q: Pt) -> bool {
        match q {
            Pt::O => true,
            Pt::At(x, y) => {
                x < self.p && y < self.p && y * y % self.p == self.rhs(x)
            }
        }
    }

    /// The mirror image: (x, -y).
    pub fn neg(&self, q: Pt) -> Pt {
        match q {
            Pt::O => Pt::O,
            Pt::At(x, y) => Pt::At(x, self.sub_h(0, y)),
        }
    }

    /// The slope of the line through P and Q, or of the tangent at P when
    /// they are the same point: (3·x^2 + 1) / (2·y). The + 1 comes from
    /// the + x in this curve's equation (chapter 7's y^2 = x^3 + 3 had
    /// 3·x^2 / (2·y)). None when the line is upright.
    pub fn slope(&self, p: Pt, q: Pt) -> Option<u64> {
        let (Pt::At(x1, y1), Pt::At(x2, y2)) = (p, q) else {
            return None;
        };
        let (top, bottom) = if x1 != x2 {
            (self.sub_h(y2, y1), self.sub_h(x2, x1))
        } else if y1 == y2 && y1 != 0 {
            (self.hour(3 * x1 * x1 + 1), self.hour(2 * y1))
        } else {
            return None;
        };
        Some(self.hour(top * inv_hour(bottom, self.p)?))
    }

    /// P + Q by chapter 7's ruler rule: x3 = m^2 - x1 - x2 and
    /// y3 = m·(x1 - x3) - y1.
    pub fn add(&self, p: Pt, q: Pt) -> Pt {
        match (p, q) {
            (Pt::O, _) => q,
            (_, Pt::O) => p,
            (Pt::At(x1, y1), Pt::At(x2, _)) => {
                let Some(m) = self.slope(p, q) else {
                    return Pt::O;
                };
                let x3 = self.sub_h(self.sub_h(m * m, x1), x2);
                let y3 = self.sub_h(m * self.sub_h(x1, x3), y1);
                Pt::At(x3, y3)
            }
        }
    }

    /// [k]Q by double-and-add (chapter 7).
    pub fn mul(&self, k: u64, q: Pt) -> Pt {
        let mut acc = Pt::O;
        for i in (0..u64::BITS - k.leading_zeros()).rev() {
            acc = self.add(acc, acc);
            if k >> i & 1 == 1 {
                acc = self.add(acc, q);
            }
        }
        acc
    }

    /// Hide k: the point [k]P.
    pub fn hide(&self, k: u64) -> Pt {
        self.mul(k, self.base)
    }

    /// Every point, x from 0 up and the smaller y first, then O.
    pub fn points(&self) -> Vec<Pt> {
        let p = self.p;
        let mut all: Vec<Pt> = (0..p)
            .flat_map(|x| (0..p).map(move |y| Pt::At(x, y)))
            .filter(|&q| self.on_curve(q))
            .collect();
        all.push(Pt::O);
        all
    }

    /// How many steps of P's walk lead to `target` (walking: the only way
    /// back, instant on a toy curve). None if the walk misses it.
    pub fn steps_to(&self, target: Pt) -> Option<u64> {
        (0..self.r).find(|&k| self.hide(k) == target)
    }

    /// Q's twin, (-x, i·y): a point of the same curve whose numbers need
    /// the second dial. (i·y)^2 = -y^2, and (-x)^3 + (-x) = -(x^3 + x),
    /// so the twin is on the curve exactly when Q is. None for O.
    pub fn twin(&self, q: Pt) -> Option<TwinPt> {
        let Pt::At(x, y) = q else {
            return None;
        };
        Some((
            Two::new(self.sub_h(0, x), 0, self.p),
            Two::new(0, y, self.p),
        ))
    }

    /// The value at s of the line through t and q (the tangent when t = q),
    /// divided by the value at s of the upright line through t + q. When
    /// the line through t and q is itself upright, t + q = O and its value
    /// is just x_s - x_t.
    pub fn line(&self, t: Pt, q: Pt, s: TwinPt) -> Two {
        let p = self.p;
        let (Pt::At(xt, yt), Pt::At(..)) = (t, q) else {
            return Two::ONE;
        };
        let (sx, sy) = s;
        let x_t = Two::new(xt, 0, p);
        let Some(m) = self.slope(t, q) else {
            return sx.sub(x_t, p); // upright: x - x_t
        };
        // how far s lies above the line: y_s - y_t - m·(x_s - x_t)
        let height = sy.sub(Two::new(yt, 0, p), p);
        let along = Two::new(m, 0, p).mul(sx.sub(x_t, p), p);
        let value = height.sub(along, p);
        let Pt::At(x3, _) = self.add(t, q) else {
            return value;
        };
        value
            .div(sx.sub(Two::new(x3, 0, p), p), p)
            .expect("s is a twin")
    }

    /// The lines along P's walk to [r]P = O, multiplied up, measured at
    /// s. Go through r's bits from the top, as double-and-add does: at
    /// every bit, square the running value and multiply in the tangent's
    /// line at T (T doubles); at every 1 bit, also the line through T and
    /// P (T moves on by P). For r = 3 this is one tangent at P.
    pub fn lines(&self, p: Pt, s: TwinPt) -> Two {
        let (mut f, mut t) = (Two::ONE, p);
        let top = u64::BITS - self.r.leading_zeros() - 1;
        for i in (0..top).rev() {
            f = f.mul(f, self.p).mul(self.line(t, t, s), self.p);
            t = self.add(t, t);
            if self.r >> i & 1 == 1 {
                f = f.mul(self.line(t, p, s), self.p);
                t = self.add(t, p);
            }
        }
        f
    }

    /// e(P, Q): the lines along P's walk, measured at Q's twin, then the
    /// final power (p^2 - 1) / r, which puts the answer on one of the r
    /// positions of the hand. e(O, Q) = e(P, O) = 1.
    pub fn pairing(&self, p: Pt, q: Pt) -> Two {
        let Some(s) = self.twin(q) else {
            return Two::ONE;
        };
        if p == Pt::O {
            return Two::ONE;
        }
        self.lines(p, s).pow(self.final_power(), self.p)
    }
}

/// "5 + 3i", "1", "3i": a two-part number the way the book writes it.
pub fn show(x: Two) -> String {
    match (x.a, x.b) {
        (a, 0) => a.to_string(),
        (0, b) => format!("{b}i"),
        (a, b) => format!("{a} + {b}i"),
    }
}

/// "(5, 3)" or "O".
pub fn show_pt(q: Pt) -> String {
    match q {
        Pt::O => "O".to_string(),
        Pt::At(x, y) => format!("({x}, {y})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two(a: u64, b: u64) -> Two {
        Two { a, b }
    }

    #[test]
    fn tiny_by_hand() {
        let t = Toy::new(11).unwrap();
        let pts: Vec<Pt> = t.points();
        assert_eq!(pts.len(), 12); // p + 1
        let p = t.base;
        assert_eq!(t.slope(p, p), Some(9)); // 76 / 6 = 10 × 2 = 20 -> 9
        assert_eq!(t.hide(2), Pt::At(5, 8)); // P's mirror image
        assert_eq!(t.hide(3), Pt::O);
        let s = t.twin(p).unwrap();
        assert_eq!(s, (two(6, 0), two(0, 3)));
        // (3i)^2 = -9 -> 2 and 6^3 + 6 = 222 -> 2
        assert_eq!(s.1.mul(s.1, 11), two(2, 0));
        assert_eq!(t.lines(p, s), two(10, 3)); // the tangent at the twin
        let squares = [two(3, 5), two(6, 8), two(5, 8), two(5, 3), two(5, 8)];
        let mut x = two(10, 3);
        for want in squares {
            x = x.mul(x, 11);
            assert_eq!(x, want);
        }
        assert_eq!(t.final_power(), 40);
        assert_eq!(t.pairing(p, p), two(5, 3));
        assert_eq!(two(5, 3).pow(3, 11), Two::ONE);
        // e([2]P, P) by hand: tangent at (5, 8) has slope 2; 1 + 3i
        assert_eq!(t.slope(t.hide(2), t.hide(2)), Some(2));
        assert_eq!(t.lines(t.hide(2), s), two(1, 3));
        assert_eq!(t.pairing(t.hide(2), p), two(5, 8));
    }

    #[test]
    fn two_part_numbers() {
        let p = 11;
        assert_eq!(two(5, 3).mul(two(5, 3), p), two(5, 8));
        assert_eq!(two(5, 8).mul(two(5, 3), p), Two::ONE);
        assert_eq!(two(0, 1).mul(two(0, 1), p), two(10, 0)); // i·i = -1
        for a in 0..p {
            for b in 0..p {
                let x = two(a, b);
                if let Some(y) = x.inv(p) {
                    assert_eq!(x.mul(y, p), Two::ONE);
                    // Fermat for two-part numbers: x^(p·p - 1) = 1
                    assert_eq!(x.pow(p * p - 1, p), Two::ONE);
                } else {
                    assert_eq!(x, two(0, 0));
                }
            }
        }
        // on the plain 11-hour clock, only 1 cubes to 1
        let cubes: Vec<u64> = (1..p).filter(|&a| a * a * a % p == 1).collect();
        assert_eq!(cubes, [1]);
    }

    /// research/facts.md, section 4, and the research script's output.
    #[test]
    fn research_values() {
        let cases: [(u64, &[(u64, Two)]); 4] = [
            (11, &[(1, two(5, 3)), (2, two(5, 8))]),
            (23, &[(1, two(11, 15)), (2, two(11, 8))]),
            (
                59,
                &[
                    (1, two(42, 19)),
                    (2, two(46, 3)),
                    (3, two(46, 56)),
                    (4, two(42, 40)),
                ],
            ),
            (
                67,
                &[(1, two(50, 39)), (15, two(41, 53)), (16, two(50, 28))],
            ),
        ];
        for (p, values) in cases {
            let t = Toy::new(p).unwrap();
            assert_eq!(t.points().len() as u64, p + 1);
            for &(k, v) in values {
                assert_eq!(t.pairing(t.base, t.hide(k)), v, "p = {p}, k = {k}");
            }
        }
    }

    /// Every pair, on every toy curve: e([a]P, [b]P) = e(P, P)^(a·b),
    /// e(P, P) is not 1, and e(P, P)^r = 1.
    #[test]
    fn bilinear_on_every_pair() {
        for p in [11, 23, 59, 67] {
            let t = Toy::new(p).unwrap();
            let g = t.pairing(t.base, t.base);
            assert_ne!(g, Two::ONE);
            assert_eq!(g.pow(t.r, p), Two::ONE);
            for a in 0..t.r {
                for b in 0..t.r {
                    let e = t.pairing(t.hide(a), t.hide(b));
                    assert_eq!(e, g.pow(a * b, p), "p = {p}, a = {a}, b = {b}");
                }
            }
        }
    }
}
