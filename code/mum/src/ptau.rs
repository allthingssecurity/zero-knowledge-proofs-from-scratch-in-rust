//! Reading snarkjs's powers-of-tau files (.ptau). mum reads them; it does
//! not write them. The layout, from the comment at the top of snarkjs's
//! `src/powersoftau_new.js` (v0.7.6) and the bytes of the Hermez files:
//!
//!   "ptau", version (4 bytes), number of sections (4 bytes), then each
//!   section: its kind (4 bytes), its length (8 bytes), its bytes.
//!   1 header: n8 (32), the prime p, power, ceremonyPower
//!   2 [s^i]G1, 2·2^power - 1 points     3 [s^i]G2, 2^power points
//!   4 [alpha·s^i]G1, 2^power points     5 [beta·s^i]G1, 2^power points
//!   6 [beta]G2                          7 the contribution records
//!   12-15 (only in "prepared" files) the same powers per row, made once
//!   for every circuit size up to 2^power (section 12 up to 2^(power+1)):
//!   12 [L_i(s)]G1, 13 [L_i(s)]G2, 14 [alpha·L_i(s)]G1, 15 [beta·L_i(s)]G1,
//!   where L_i is the helper curve that is 1 at w^i and 0 at the other
//!   rows. Chapter 15 reads them (`lagrange`) to make Groth16 keys for
//!   thousands of rows.
//!
//! Every number is little-endian (least significant byte first) and in
//! Montgomery form: the file holds x·2^256 mod p, not x. A G1 point is
//! x, y (64 bytes), a G2 point x0, x1, y0, y1 (128 bytes); 64 or 128 zero
//! bytes stand for O.

use crate::bn254::fp::{Fp, p};
use crate::bn254::fp2::Fp2;
use crate::bn254::g2::G2;
use crate::ceremony::Powers;
use crate::curve::{Curve, Point};
use std::sync::OnceLock;
use veil::bignum::Big;

/// One contribution record of section 7.
#[derive(Clone, Debug)]
pub struct Record {
    pub name: Option<String>,
    /// 0: a person's contribution; 1: the random beacon.
    pub kind: u32,
    /// [s]G1, [s]G2, [alpha]G1, [beta]G1, [beta]G2 after this step.
    pub tau1: Point,
    pub tau2: G2,
    pub alpha1: Point,
    pub beta1: Point,
    pub beta2: G2,
    /// The person's key: for s, alpha and beta, a point g1_s and
    /// g1_sx = x·g1_s (x their number), and x times a G2 point derived
    /// from the hash of the file so far (not checked by mum).
    pub tau_g1_s: Point,
    pub tau_g1_sx: Point,
    pub beta_g1_s: Point,
    pub beta_g1_sx: Point,
    /// The hash the next person starts from (BLAKE2b, 64 bytes).
    pub next_challenge: Vec<u8>,
    /// The beacon's 2^k rounds of hashing, if it is one.
    pub iterations_exp: Option<u8>,
    pub bytes: usize,
}

#[derive(Clone, Debug)]
pub struct Ptau {
    pub power: u32,
    pub ceremony_power: u32,
    /// (kind, length) of every section, in file order
    pub sections: Vec<(u32, u64)>,
    pub powers: Powers,
    pub records: Vec<Record>,
}

/// One over 2^256 on the p-hour clock: undoes Montgomery form.
fn r_inv() -> &'static Fp {
    static R: OnceLock<Fp> = OnceLock::new();
    R.get_or_init(|| {
        let mut b = vec![0u8; 33];
        b[0] = 1; // 2^256, most significant byte first
        Fp::new(Big::from_be_bytes(&b))
            .inv()
            .expect("2^256 is not 0")
    })
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize, what: &str) -> Result<&[u8], String> {
        if self.at + n > self.b.len() {
            return Err(format!(
                "{what}: the file ends at byte {}",
                self.b.len()
            ));
        }
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        Ok(s)
    }
    fn u32(&mut self, what: &str) -> Result<u32, String> {
        let s = self.take(4, what)?;
        Ok(u32::from_le_bytes(s.try_into().expect("4 bytes")))
    }
    fn u64(&mut self, what: &str) -> Result<u64, String> {
        let s = self.take(8, what)?;
        Ok(u64::from_le_bytes(s.try_into().expect("8 bytes")))
    }
    /// One number: 32 bytes, little-endian, Montgomery form.
    fn fp(&mut self, what: &str) -> Result<Fp, String> {
        let s = self.take(32, what)?;
        let be: Vec<u8> = s.iter().rev().copied().collect();
        let m = Big::from_be_bytes(&be);
        if m >= *p() {
            return Err(format!("{what}: a number not below p"));
        }
        Ok(Fp(m).mul(r_inv()))
    }
    fn g1(&mut self, what: &str) -> Result<Point, String> {
        let (x, y) = (self.fp(what)?, self.fp(what)?);
        if x.is_zero() && y.is_zero() {
            return Ok(Point::Infinity);
        }
        let pt = Point::At(x.0, y.0);
        if !g1().on_curve(&pt) {
            return Err(format!("{what}: not on the curve"));
        }
        Ok(pt)
    }
    fn g2(&mut self, what: &str) -> Result<G2, String> {
        let x = Fp2::new(self.fp(what)?, self.fp(what)?);
        let y = Fp2::new(self.fp(what)?, self.fp(what)?);
        if x.is_zero() && y.is_zero() {
            return Ok(G2::Infinity);
        }
        let q = G2::At(x, y);
        if !q.on_curve() {
            return Err(format!("{what}: not on the twisted curve"));
        }
        Ok(q)
    }
}

fn g1() -> &'static Curve {
    static C: OnceLock<Curve> = OnceLock::new();
    C.get_or_init(Curve::bn254)
}

/// Read a whole .ptau file: header, powers, records.
pub fn read(b: &[u8]) -> Result<Ptau, String> {
    let mut r = Reader { b, at: 0 };
    if r.take(4, "magic")? != b"ptau" {
        return Err("not a ptau file: it does not start with \"ptau\"".into());
    }
    let version = r.u32("version")?;
    if version != 1 {
        return Err(format!("ptau version {version}; mum reads version 1"));
    }
    let count = r.u32("number of sections")?;
    let mut sections = Vec::new();
    let mut start = std::collections::HashMap::new();
    for _ in 0..count {
        let kind = r.u32("section kind")?;
        let len = r.u64("section length")?;
        start.insert(kind, r.at);
        sections.push((kind, len));
        r.take(len as usize, &format!("section {kind}"))?;
    }
    let at = |k: u32| {
        start
            .get(&k)
            .copied()
            .ok_or(format!("the file has no section {k}"))
    };
    r.at = at(1)?;
    let n8 = r.u32("header: n8")?;
    let prime = r.take(n8 as usize, "header: p")?;
    let be: Vec<u8> = prime.iter().rev().copied().collect();
    if n8 != 32 || Big::from_be_bytes(&be) != *p() {
        return Err("not a file for BN254: its prime is another".into());
    }
    let power = r.u32("header: power")?;
    let ceremony_power = r.u32("header: ceremonyPower")?;
    if !(1..=28).contains(&power) {
        return Err(format!("header: power {power}"));
    }
    let n = 1usize << power;
    let list1 = |r: &mut Reader, k: u32, len: usize, what: &str| {
        r.at = at(k)?;
        (0..len)
            .map(|i| r.g1(&format!("{what} point {i}")))
            .collect::<Result<Vec<_>, String>>()
    };
    let tau1 = list1(&mut r, 2, 2 * n - 1, "section 2")?;
    r.at = at(3)?;
    let tau2 = (0..n)
        .map(|i| r.g2(&format!("section 3 point {i}")))
        .collect::<Result<Vec<_>, String>>()?;
    let alpha1 = list1(&mut r, 4, n, "section 4")?;
    let beta1 = list1(&mut r, 5, n, "section 5")?;
    r.at = at(6)?;
    let beta2 = r.g2("section 6")?;
    r.at = at(7)?;
    let k = r.u32("section 7: count")?;
    let mut records = Vec::new();
    for i in 0..k {
        records.push(record(&mut r, &format!("record {}", i + 1))?);
    }
    Ok(Ptau {
        power,
        ceremony_power,
        sections,
        powers: Powers {
            tau1,
            tau2,
            alpha1,
            beta1,
            beta2,
        },
        records,
    })
}

fn record(r: &mut Reader, what: &str) -> Result<Record, String> {
    let begin = r.at;
    let tau1 = r.g1(what)?;
    let tau2 = r.g2(what)?;
    let alpha1 = r.g1(what)?;
    let beta1 = r.g1(what)?;
    let beta2 = r.g2(what)?;
    // the key: s, sx for tau, alpha, beta in G1; then three G2 points
    let tau_g1_s = r.g1(what)?;
    let tau_g1_sx = r.g1(what)?;
    let _alpha = (r.g1(what)?, r.g1(what)?);
    let beta_g1_s = r.g1(what)?;
    let beta_g1_sx = r.g1(what)?;
    for _ in 0..3 {
        r.g2(what)?;
    }
    r.take(216, &format!("{what}: partial hash"))?;
    let next_challenge = r.take(64, &format!("{what}: hash"))?.to_vec();
    let kind = r.u32(what)?;
    let len = r.u32(what)? as usize;
    let params = r.take(len, &format!("{what}: parameters"))?.to_vec();
    let (mut name, mut iterations_exp) = (None, None);
    let mut i = 0;
    while i < params.len() {
        let field = |k: usize| {
            params
                .get(k)
                .copied()
                .ok_or(format!("{what}: parameters cut short"))
        };
        match field(i)? {
            1 => {
                let l = field(i + 1)? as usize;
                let s = params
                    .get(i + 2..i + 2 + l)
                    .ok_or(format!("{what}: name cut short"))?;
                name = Some(String::from_utf8_lossy(s).into_owned());
                i += 2 + l;
            }
            2 => {
                iterations_exp = Some(field(i + 1)?);
                i += 2;
            }
            3 => i += 2 + field(i + 1)? as usize,
            t => return Err(format!("{what}: unknown parameter {t}")),
        }
    }
    Ok(Record {
        name,
        kind,
        tau1,
        tau2,
        alpha1,
        beta1,
        beta2,
        tau_g1_s,
        tau_g1_sx,
        beta_g1_s,
        beta_g1_sx,
        next_challenge,
        iterations_exp,
        bytes: r.at - begin,
    })
}

/// The prepared sections for one size n = 2^log: each row's helper curve
/// at the hidden s, ready made (snarkjs's `groth16 setup` reads the same).
#[derive(Clone, Debug)]
pub struct Lagrange {
    pub log: u32,
    /// [L_i(s)]G1, [L_i(s)]G2, [alpha·L_i(s)]G1, [beta·L_i(s)]G1, n each
    pub tau1: Vec<Point>,
    pub tau2: Vec<G2>,
    pub alpha1: Vec<Point>,
    pub beta1: Vec<Point>,
    /// [L_k(s)]G1 for the 2n rows of the size twice as large, odd k only:
    /// what Groth16's H needs (section 15.7's box)
    pub odd1: Vec<Point>,
}

/// Read sections 12 to 15 of a prepared file for rows w^0 .. w^(n-1),
/// n = 2^log. Each section lists the sizes 1, 2, 4, ... in turn, so size
/// 2^k starts at point number 2^k - 1.
pub fn lagrange(b: &[u8], log: u32) -> Result<Lagrange, String> {
    let mut r = Reader { b, at: 12 };
    if b.len() < 12 || &b[..4] != b"ptau" {
        return Err("not a ptau file".into());
    }
    let count = u32::from_le_bytes(b[8..12].try_into().expect("4 bytes"));
    let mut start = std::collections::HashMap::new();
    for _ in 0..count {
        let kind = r.u32("section kind")?;
        let len = r.u64("section length")?;
        start.insert(kind, (r.at, len as usize));
        r.take(len as usize, &format!("section {kind}"))?;
    }
    let n = 1usize << log;
    // move the reader to the first point of size `size` in `kind`
    let seek = |r: &mut Reader, kind: u32, size: usize, point: usize| {
        let &(s, len) = start
            .get(&kind)
            .ok_or(format!("no section {kind}: not a prepared file"))?;
        if (2 * size - 1) * point > len {
            return Err(format!("section {kind} has no rows for 2^{log}"));
        }
        r.at = s + (size - 1) * point;
        Ok::<_, String>(())
    };
    let g1s = |r: &mut Reader, kind: u32, size: usize| {
        seek(r, kind, size, 64)?;
        (0..size)
            .map(|i| r.g1(&format!("section {kind} point {i}")))
            .collect::<Result<Vec<_>, String>>()
    };
    let tau1 = g1s(&mut r, 12, n)?;
    let alpha1 = g1s(&mut r, 14, n)?;
    let beta1 = g1s(&mut r, 15, n)?;
    let double = g1s(&mut r, 12, 2 * n)?;
    let odd1 = double.into_iter().skip(1).step_by(2).collect();
    seek(&mut r, 13, n, 128)?;
    let tau2 = (0..n)
        .map(|i| r.g2(&format!("section 13 point {i}")))
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Lagrange {
        log,
        tau1,
        tau2,
        alpha1,
        beta1,
        odd1,
    })
}
