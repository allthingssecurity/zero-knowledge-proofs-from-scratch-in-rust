//! Chapter 15: Groth16 for circuits of thousands of rows. Chapter 10 put
//! the rows at the hours 1, 2, ..., m and chapter 11 made each row's
//! helper curve at the hidden s in three walks of about m × m steps:
//! seconds for the 4 × 4 Sudoku's 153 rows, days for the 8,000 of a
//! signature check. So here the rows sit where chapter 13's PLONK put
//! them, at w^0, w^1, ..., w^(n-1), as snarkjs puts them too, and the
//! helper curves at s come ready made in the Hermez file's prepared
//! sections (`ptau::lagrange`): phase 2 becomes a sum per wire.
//!
//! The prover changes in one place, H. A·B - C is 0 at every row, so it
//! is determined by its values at the n hours halfway between the rows
//! (the odd powers of a 2n-th root); with the prepared [L_k(s)] for those
//! hours, H·Z at s is a plain sum of those values times the points. No
//! division by Z is needed. snarkjs's `groth16 setup` and `prove` (at
//! the pinned version, `src/zkey_new.js` and `src/groth16_prove.js`) do
//! the same, which is why its keys and mum's have the same shape.

use crate::bn254::g2::{self, G2};
use crate::ceremony::{J1, J2};
use crate::clock::Clock;
use crate::curve::{Curve, Point};
use crate::groth16::{self, Proof, ProvingKey, VerifyingKey, sum1, sum2};
use crate::plonk::domain::{Domain, root};
use crate::ptau::Lagrange;
use crate::r1cs::{R1cs, Sum};
use veil::bignum::Big;

/// The smallest power of two that holds `rows` rows.
pub fn log_for(rows: usize) -> u32 {
    let mut log = 0;
    while (1usize << log) < rows {
        log += 1;
    }
    log
}

/// k·P with k on r's clock; a k near the top is a small negative number,
/// so take P's mirror image and the small number instead.
fn times1(p: &J1, k: &Big, c: &Clock) -> J1 {
    let half = c.n.divrem(&Big::from_u64(2)).expect("2 is not 0").0;
    if *k > half {
        p.neg().times(&c.sub(&Big::zero(), k))
    } else {
        p.times(k)
    }
}

fn times2(p: &J2, k: &Big, c: &Clock) -> J2 {
    let half = c.n.divrem(&Big::from_u64(2)).expect("2 is not 0").0;
    if *k > half {
        p.neg().times(&c.sub(&Big::zero(), k))
    } else {
        p.times(k)
    }
}

/// For every wire: the sum over rows of the wire's weight on one side
/// times that row's point.
fn per_wire1(
    r1cs: &R1cs,
    side: fn(&crate::r1cs::Row) -> &Sum,
    pts: &[J1],
) -> Vec<J1> {
    let c = groth16::clock();
    let mut out = vec![J1::zero(); r1cs.wires()];
    for (row, p) in r1cs.rows.iter().zip(pts) {
        for (w, k) in &side(row).0 {
            out[*w] = out[*w].add(&times1(p, k, &c));
        }
    }
    out
}

/// Phase 2 from a prepared file: one circuit's keys, with gamma = delta =
/// 1 (the delta round, chapter 11's `add_delta`, comes next). `r1cs`
/// must carry the public rows (`groth16::with_public_rows`).
pub fn keys(
    r1cs: &R1cs,
    lag: &Lagrange,
    alpha1: &Point,
    beta1: &Point,
    beta2: &G2,
) -> Result<(ProvingKey, VerifyingKey), String> {
    let n = 1usize << lag.log;
    if r1cs.rows.len() > n {
        return Err(format!(
            "{} rows do not fit 2^{}",
            r1cs.rows.len(),
            lag.log
        ));
    }
    let c = groth16::clock();
    let j = |v: &[Point]| v.iter().map(J1::from).collect::<Vec<_>>();
    let (l, la, lb) = (j(&lag.tau1), j(&lag.alpha1), j(&lag.beta1));
    let l2: Vec<J2> = lag.tau2.iter().map(J2::from).collect();
    let a1 = per_wire1(r1cs, |r| &r.a, &l);
    let b1 = per_wire1(r1cs, |r| &r.b, &l);
    let mut b2 = vec![J2::zero(); r1cs.wires()];
    for (row, p) in r1cs.rows.iter().zip(&l2) {
        for (w, k) in &row.b.0 {
            b2[*w] = b2[*w].add(&times2(p, k, &c));
        }
    }
    // the ties: beta·A_j(s) + alpha·B_j(s) + C_j(s), hidden
    let ta = per_wire1(r1cs, |r| &r.a, &lb);
    let tb = per_wire1(r1cs, |r| &r.b, &la);
    let tc = per_wire1(r1cs, |r| &r.c, &l);
    let ties: Vec<Point> = (0..r1cs.wires())
        .map(|w| ta[w].add(&tb[w]).add(&tc[w]).point())
        .collect();
    let pts = |v: Vec<J1>| v.iter().map(J1::point).collect::<Vec<_>>();
    let public = r1cs.public;
    let g = Curve::bn254().g;
    let pk = ProvingKey {
        public,
        alpha1: alpha1.clone(),
        beta1: beta1.clone(),
        delta1: g,
        beta2: beta2.clone(),
        delta2: g2::generator(),
        a1: pts(a1),
        b1: pts(b1),
        b2: b2.iter().map(J2::point).collect(),
        l1: ties[public + 1..].to_vec(),
        h1: lag.odd1.clone(),
    };
    let vk = VerifyingKey {
        alpha1: alpha1.clone(),
        beta2: beta2.clone(),
        gamma2: g2::generator(),
        delta2: g2::generator(),
        ic: ties[..=public].to_vec(),
    };
    Ok((pk, vk))
}

/// Peggy's proof with keys from `keys`: as chapter 10's, except H.
pub fn prove(
    pk: &ProvingKey,
    r1cs: &R1cs,
    w: &[Big],
    masks: (&Big, &Big),
    log: u32,
) -> Result<Proof, String> {
    let (m, n) = masks;
    if let Some(i) = r1cs.failing(w).first() {
        return Err(format!("the witness breaks row {}", i + 1));
    }
    let k = groth16::clock();
    let g1 = Curve::bn254();
    let d = Domain::new(&k, log)?;
    // each side's value at every row, then the one curve through them
    let side = |f: fn(&crate::r1cs::Row) -> &Sum| {
        let vals: Vec<Big> =
            r1cs.rows.iter().map(|r| f(r).value(&k, w)).collect();
        d.coeffs(&k, &vals)
    };
    let (ac, bc, cc) = (side(|r| &r.a), side(|r| &r.b), side(|r| &r.c));
    // the same curves at the n hours halfway between the rows
    let half = root(&k, log + 1)?;
    let at = |c: &[Big]| d.values_at_shift(&k, c, &half);
    let (ao, bo, co) = (at(&ac), at(&bc), at(&cc));
    let p: Vec<Big> = (0..d.n)
        .map(|i| k.sub(&k.mul(&ao[i], &bo[i]), &co[i]))
        .collect();
    let a = g1.add(
        &g1.add(&pk.alpha1, &sum1(&pk.a1, w)),
        &g1.mul_fast(m, &pk.delta1),
    );
    let b2 = pk.beta2.add(&sum2(&pk.b2, w)).add(&pk.delta2.mul_fast(n));
    let b1 = g1.add(
        &g1.add(&pk.beta1, &sum1(&pk.b1, w)),
        &g1.mul_fast(n, &pk.delta1),
    );
    let private = &w[pk.public + 1..];
    let mut c = g1.add(&sum1(&pk.l1, private), &sum1(&pk.h1, &p));
    c = g1.add(&c, &g1.mul_fast(n, &a));
    c = g1.add(&c, &g1.mul_fast(m, &b1));
    let mn = k.mul(m, n);
    c = g1.add(&c, &g1.neg(&g1.mul_fast(&mn, &pk.delta1)));
    Ok(Proof { a, b: b2, c })
}

#[cfg(test)]
mod tests {
    #[test]
    fn log_for_counts_up() {
        assert_eq!(super::log_for(1), 0);
        assert_eq!(super::log_for(8_000), 13);
        assert_eq!(super::log_for(8_192), 13);
        assert_eq!(super::log_for(8_193), 14);
    }

    /// Keys from the Hermez 2^8 file's prepared rows, then a proof of
    /// chapter 4's cubic that chapter 10's verifier accepts. Skipped when
    /// the file is not there (it is not in git: `sh code/lab/setup.sh ptau`).
    #[test]
    fn hermez_keys_prove_the_cubic() {
        use crate::groth16::{self, Dice};
        use crate::seeded::Seeded;
        let dir = std::env::var("PTAU_DIR").unwrap_or_else(|_| {
            format!("{}/../lab/ptau", env!("CARGO_MANIFEST_DIR"))
        });
        let path = format!("{dir}/powersOfTau28_hez_final_08.ptau");
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        let pt = crate::ptau::read(&bytes).unwrap();
        let b = crate::claims::cubic(3);
        let r1cs = groth16::with_public_rows(&b.r1cs);
        let log = super::log_for(r1cs.rows.len());
        let lag = crate::ptau::lagrange(&bytes, log).unwrap();
        let p = &pt.powers;
        let (pk, vk) =
            super::keys(&r1cs, &lag, &p.alpha1[0], &p.beta1[0], &p.beta2)
                .unwrap();
        let seven = veil::bignum::Big::from_u64(7);
        let (pk, vk) = crate::ceremony::add_delta(&pk, &vk, &seven);
        let mut d = Dice::Seeded(Seeded::new(1));
        let k = groth16::clock();
        let (m, n) = (d.hour(&k).unwrap(), d.hour(&k).unwrap());
        let proof = super::prove(&pk, &r1cs, &b.values, (&m, &n), log).unwrap();
        let public = b.values[1..=r1cs.public].to_vec();
        assert!(groth16::verify(&vk, &public, &proof).unwrap());
        let wrong = vec![k.add(&public[0], &veil::bignum::Big::from_u64(1))];
        assert!(!groth16::verify(&vk, &wrong, &proof).unwrap());
    }
}
