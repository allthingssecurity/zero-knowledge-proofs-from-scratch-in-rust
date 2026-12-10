//! Where PLONK's rows sit: the hours w^0, w^1, ..., w^(n-1), where w is a
//! number whose n-th power is 1 (n a power of two). On the 17-hour clock
//! with n = 4, w = 4: the rows sit at 1, 4, 16 and 13, and 13 × 4 = 52,
//! which is 1 again. Two things follow, and PLONK uses both:
//!
//! - the curve that is 0 at every row is x^n - 1, one power and one
//!   subtraction for Victor, whatever n is;
//! - moving between a curve's values at the rows and its coefficients
//!   takes about n × log2(n) steps instead of n × n (the FFT, done here
//!   on the clock: Cooley and Tukey, 1965).
//!
//! BN254's r - 1 is 2^28 times an odd number, so r's clock has such a w
//! for every n up to 2^28. snarkjs (through ffjavascript) and arkworks
//! both take w from the same root, 5^((r - 1) / 2^28), and square it down
//! to the size they need; mum does the same, so the hours agree.

use crate::clock::Clock;
use veil::bignum::Big;

/// The rows' hours for n = 2^log rows, with what the FFT needs.
#[derive(Clone, Debug)]
pub struct Domain {
    pub n: usize,
    pub log: u32,
    /// w, whose n-th power is 1 and no smaller power is
    pub w: Big,
    /// w^0, w^1, ..., w^(n-1)
    pub hours: Vec<Big>,
}

/// The n-th root for n = 2^log on BN254's r-hour clock.
pub fn root(k: &Clock, log: u32) -> Result<Big, String> {
    if log > 28 {
        return Err(format!("2^{log} rows: r's clock has roots up to 2^28"));
    }
    let one = Big::from_u64(1);
    let t =
        k.n.sub(&one)
            .expect("r > 1")
            .divrem(&crate::clock::two_to(28));
    let (t, _) = t.expect("2^28 is not 0");
    let mut w = k.pow(&Big::from_u64(5), &t);
    for _ in log..28 {
        w = k.mul(&w, &w);
    }
    Ok(w)
}

impl Domain {
    pub fn new(k: &Clock, log: u32) -> Result<Domain, String> {
        let n = 1usize << log;
        let w = root(k, log)?;
        let mut hours = Vec::with_capacity(n);
        let mut h = Big::from_u64(1);
        for _ in 0..n {
            hours.push(h.clone());
            h = k.mul(&h, &w);
        }
        if h != Big::from_u64(1) {
            return Err("w^n is not 1".into());
        }
        Ok(Domain { n, log, w, hours })
    }

    /// x^n - 1 at the hour x: 0 at every row, and only there.
    pub fn vanishing_at(&self, k: &Clock, x: &Big) -> Big {
        let n = Big::from_u64(self.n as u64);
        k.sub(&k.pow(x, &n), &Big::from_u64(1))
    }

    /// The values at the rows, w^0 .. w^(n-1), of a curve given by its
    /// coefficients (at most n of them).
    pub fn values(&self, k: &Clock, coeffs: &[Big]) -> Vec<Big> {
        let mut a = padded(coeffs, self.n);
        fft(k, &mut a, &self.w);
        a
    }

    /// The coefficients of the one curve with these n values at the rows:
    /// the FFT with 1/w in place of w, then every number divided by n.
    pub fn coeffs(&self, k: &Clock, values: &[Big]) -> Vec<Big> {
        let mut a = padded(values, self.n);
        let w_inv = k.inv(&self.w).expect("w is not 0");
        fft(k, &mut a, &w_inv);
        let n_inv = k.inv(&Big::from_u64(self.n as u64)).expect("n < r");
        a.iter().map(|v| k.mul(v, &n_inv)).collect()
    }

    /// Values at the shifted hours g·w^i (a "coset"), for a curve of up to
    /// n coefficients: the coefficient of x^i times g^i, then the FFT.
    pub fn values_at_shift(
        &self,
        k: &Clock,
        coeffs: &[Big],
        g: &Big,
    ) -> Vec<Big> {
        let mut a = padded(coeffs, self.n);
        let mut gi = Big::from_u64(1);
        for c in a.iter_mut() {
            *c = k.mul(c, &gi);
            gi = k.mul(&gi, g);
        }
        fft(k, &mut a, &self.w);
        a
    }

    /// Back from values at g·w^i to coefficients.
    pub fn coeffs_from_shift(
        &self,
        k: &Clock,
        values: &[Big],
        g: &Big,
    ) -> Vec<Big> {
        let mut a = self.coeffs(k, values);
        let g_inv = k.inv(g).expect("g is not 0");
        let mut gi = Big::from_u64(1);
        for c in a.iter_mut() {
            *c = k.mul(c, &gi);
            gi = k.mul(&gi, &g_inv);
        }
        a
    }
}

fn padded(v: &[Big], n: usize) -> Vec<Big> {
    assert!(v.len() <= n, "{} numbers do not fit {n} hours", v.len());
    let mut a = v.to_vec();
    a.resize(n, Big::zero());
    a
}

/// The FFT on the clock: a curve's coefficients in, its values at
/// w^0 .. w^(n-1) out, in place. Each round pairs up halves: a curve's
/// value at h and at -h share their even and odd parts, so one
/// multiplication serves two hours.
pub fn fft(k: &Clock, a: &mut [Big], w: &Big) {
    let n = a.len();
    assert!(n.is_power_of_two());
    // put the coefficients in bit-reversed order
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = if bits == 0 {
            0
        } else {
            i.reverse_bits() >> (usize::BITS - bits)
        };
        if i < j {
            a.swap(i, j);
        }
    }
    // the powers of w the rounds need: w^0 .. w^(n/2 - 1)
    let mut pw = Vec::with_capacity(n / 2);
    let mut h = Big::from_u64(1);
    for _ in 0..n / 2 {
        pw.push(h.clone());
        h = k.mul(&h, w);
    }
    let mut len = 2;
    while len <= n {
        let step = n / len;
        for start in (0..n).step_by(len) {
            for j in 0..len / 2 {
                let u = a[start + j].clone();
                let v = k.mul(&a[start + j + len / 2], &pw[j * step]);
                a[start + j] = k.add(&u, &v);
                a[start + j + len / 2] = k.sub(&u, &v);
            }
        }
        len *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kzg::clock;
    use crate::poly::Poly;

    #[test]
    fn rows_of_the_17_hour_clock() {
        // w = 4 on the 17-hour clock: 4, 16, 64 -> 13, 52 -> 1
        let k = Clock::new(Big::from_u64(17));
        let w = Big::from_u64(4);
        let mut a: Vec<Big> =
            [5u64, 2, 0, 1].iter().map(|&v| Big::from_u64(v)).collect();
        fft(&k, &mut a, &w);
        // 5 + 2x + x^3 at 1, 4, 16, 13
        let p = Poly::from_u64(&k, &[5, 2, 0, 1]);
        for (i, h) in [1u64, 4, 16, 13].iter().enumerate() {
            assert_eq!(a[i], p.eval(&k, &Big::from_u64(*h)));
        }
    }

    #[test]
    fn there_and_back_on_bn254() {
        let k = clock();
        let d = Domain::new(&k, 4).unwrap();
        // the root agrees with snarkjs's vk.w for the cubic (n = 8)
        let d8 = Domain::new(&k, 3).unwrap();
        assert_eq!(
            d8.w.to_dec(),
            "19540430494807482326159819597004422086093766032135589407132600596362845576832"
        );
        let c: Vec<Big> = (1..=16u64).map(Big::from_u64).collect();
        let v = d.values(&k, &c);
        let p = Poly::new(c.clone());
        assert_eq!(v[3], p.eval(&k, &d.hours[3]));
        assert_eq!(d.coeffs(&k, &v), c);
        let g = Big::from_u64(7);
        let vs = d.values_at_shift(&k, &c, &g);
        assert_eq!(vs[5], p.eval(&k, &k.mul(&g, &d.hours[5])));
        assert_eq!(d.coeffs_from_shift(&k, &vs, &g), c);
    }
}
