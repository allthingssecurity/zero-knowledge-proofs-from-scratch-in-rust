//! Chapter 13: PLONK, one setup for every puzzle. Gabizon, Williamson and
//! Ciobotaru, "PLONK: Permutations over Lagrange-bases for Oecumenical
//! Noninteractive arguments of Knowledge" (ePrint 2019/953), in the form
//! snarkjs 0.7.6 proves and checks (its 2022 revision, with no r(xi) in
//! the proof), so that each program accepts the other's proofs.
//!
//! - `gates`: the circuit as rows of one shape, with switches;
//! - `domain`: the hours the rows sit at, and the FFT;
//! - `keccak`: the hash that plays Victor;
//! - `setup`, `prove`, `verify` (in this file and its neighbours);
//! - `files`: snarkjs's JSON for keys and proofs.
//!
//! The only setup is chapter 11's powers-of-tau file, through chapter
//! 12's KZG. What PLONK calls its per-circuit setup has no secret in it:
//! anyone can recompute the verification key from the circuit and the
//! file, and get the same points.

pub mod domain;
pub mod files;
pub mod gates;
pub mod keccak;
pub mod prove;
pub mod toy;
pub mod transcript;
pub mod verify;

use crate::bn254::g2::G2;
use crate::clock::Clock;
use crate::curve::Point;
use crate::kzg::{self, Setup};
use crate::poly::Poly;
use crate::r1cs::R1cs;
use domain::Domain;
use gates::Layout;
use veil::bignum::Big;

/// The two seat multipliers: column b's seats are 2·w^i, column c's 3·w^i.
pub const K1: u64 = 2;
pub const K2: u64 = 3;

/// Everything about one circuit that Peggy and Victor can both work out
/// from the circuit alone: the rows, the hours, and the curves through the
/// switches and through the shuffle plan. No secret in any of it.
#[derive(Clone, Debug)]
pub struct Circuit {
    pub layout: Layout,
    pub domain: Domain,
    /// qM, qL, qR, qO, qC as coefficients (snarkjs's order)
    pub q: [Vec<Big>; 5],
    /// the plan's curves S1, S2, S3, as coefficients
    pub s: [Vec<Big>; 3],
    /// the plan at each row: which seat each place is sent to
    pub plan: [Vec<Big>; 3],
}

/// The verification key: snarkjs's `verification_key.json` for PLONK.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyingKey {
    pub n_public: usize,
    pub power: u32,
    pub k1: Big,
    pub k2: Big,
    /// Qm, Ql, Qr, Qo, Qc: the five switch curves, sealed
    pub q: [Point; 5],
    /// S1, S2, S3: the plan's curves, sealed
    pub s: [Point; 3],
    /// [s]G2 from the setup file (snarkjs calls it X_2)
    pub x2: G2,
    /// the rows' root w
    pub w: Big,
}

/// A PLONK proof: nine points and six numbers (snarkjs's `proof.json`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    /// A, B, C: the three columns' curves, sealed (round 1)
    pub a: Point,
    pub b: Point,
    pub c: Point,
    /// Z: the running product's curve, sealed (round 2)
    pub z: Point,
    /// T1, T2, T3: the quotient, sealed in three pieces (round 3)
    pub t: [Point; 3],
    /// the receipts for the hour xi and for the next row's hour xi·w
    pub wxi: Point,
    pub wxiw: Point,
    /// a(xi), b(xi), c(xi), S1(xi), S2(xi), and z(xi·w) (round 4)
    pub evals: [Big; 6],
}

pub fn clock() -> Clock {
    kzg::clock()
}

/// The number of rows: the smallest power of two that holds every gate,
/// and at least 8 (snarkjs's rule).
pub fn rows_for(gates: usize) -> u32 {
    let mut log = 3;
    while (1usize << log) < gates {
        log += 1;
    }
    log
}

impl Circuit {
    pub fn new(r1cs: &R1cs) -> Result<Circuit, String> {
        let k = clock();
        if r1cs.clock.n != k.n {
            return Err("the circuit is not on BN254's r-hour clock".into());
        }
        let layout = gates::layout(r1cs);
        let domain = Domain::new(&k, rows_for(layout.gates.len()))?;
        let n = domain.n;
        let column = |f: &dyn Fn(&gates::Gate) -> Big| {
            let mut v: Vec<Big> = layout.gates.iter().map(f).collect();
            v.resize(n, Big::zero());
            domain.coeffs(&k, &v)
        };
        let q = [
            column(&|g| g.qm.clone()),
            column(&|g| g.ql.clone()),
            column(&|g| g.qr.clone()),
            column(&|g| g.qo.clone()),
            column(&|g| g.qc.clone()),
        ];
        let seats = gates::seats(&k, &domain.hours);
        let plan = gates::plan(&layout, &seats);
        let s = [
            domain.coeffs(&k, &plan[0]),
            domain.coeffs(&k, &plan[1]),
            domain.coeffs(&k, &plan[2]),
        ];
        Ok(Circuit {
            layout,
            domain,
            q,
            s,
            plan,
        })
    }
}

/// Seal a list of coefficients with KZG (chapter 12's `commit`).
pub fn seal(setup: &Setup, c: &[Big]) -> Result<Point, String> {
    kzg::commit(setup, &Poly::new(c.to_vec()))
}

/// The per-circuit "setup": seal the eight curves. Deterministic, so
/// anyone with the circuit and the file gets the same key.
pub fn setup(c: &Circuit, kzg_setup: &Setup) -> Result<VerifyingKey, String> {
    let need = c.domain.n + 6;
    if kzg_setup.g1.len() < need {
        return Err(format!(
            "{} rows need {need} powers in the setup file; it has {}",
            c.domain.n,
            kzg_setup.g1.len()
        ));
    }
    let seal8 = |v: &Vec<Big>| seal(kzg_setup, v);
    Ok(VerifyingKey {
        n_public: c.layout.public,
        power: c.domain.log,
        k1: Big::from_u64(K1),
        k2: Big::from_u64(K2),
        q: [
            seal8(&c.q[0])?,
            seal8(&c.q[1])?,
            seal8(&c.q[2])?,
            seal8(&c.q[3])?,
            seal8(&c.q[4])?,
        ],
        s: [seal8(&c.s[0])?, seal8(&c.s[1])?, seal8(&c.s[2])?],
        x2: kzg_setup.s2.clone(),
        w: c.domain.w.clone(),
    })
}
