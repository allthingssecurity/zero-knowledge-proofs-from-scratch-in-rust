//! Victor's random numbers, made by a hash (chapter 3's Fiat-Shamir),
//! byte for byte as snarkjs 0.7.6 makes them (its `Keccak256Transcript`
//! and `plonk_verify.js`, read for the order only; research/facts.md
//! section 1.4). Each number is Keccak-256 of the bytes listed for it,
//! read as a big-endian number and brought onto the r-hour clock:
//!
//!   beta   the 8 key points, every public number, A, B, C
//!   gamma  beta
//!   alpha  beta, gamma, Z
//!   xi     alpha, T1, T2, T3
//!   v      xi and the six numbers of round 4 (then v^2 .. v^5)
//!   u      Wxi, Wxiw
//!
//! A point is 64 bytes, x then y, 32 bytes each, big-endian; the point at
//! infinity is 64 zero bytes. A number is 32 bytes, big-endian.

use super::keccak::keccak256;
use super::{Proof, VerifyingKey, clock};
use crate::curve::Point;
use veil::bignum::Big;

pub fn point_bytes(p: &Point) -> Vec<u8> {
    match p {
        Point::Infinity => vec![0; 64],
        Point::At(x, y) => {
            let mut b = x.to_be_bytes(32).expect("x < p");
            b.extend(y.to_be_bytes(32).expect("y < p"));
            b
        }
    }
}

pub fn number_bytes(v: &Big) -> Vec<u8> {
    v.to_be_bytes(32)
        .expect("a number on r's clock fits 32 bytes")
}

/// Keccak-256 of the parts, one after another, as an hour on r's clock.
pub fn hash(parts: &[Vec<u8>]) -> Big {
    let all: Vec<u8> = parts.concat();
    clock().hour(&Big::from_be_bytes(&keccak256(&all)))
}

/// All six, in the order Victor needs them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Challenges {
    pub beta: Big,
    pub gamma: Big,
    pub alpha: Big,
    pub xi: Big,
    /// v^1 .. v^5
    pub v: [Big; 5],
    pub u: Big,
}

pub fn beta(vk: &VerifyingKey, public: &[Big], abc: [&Point; 3]) -> Big {
    beta_with(Hashing::Everything, vk, public, abc)
}

/// What goes into beta's hash. `LeavesOutPublic` is the Frozen Heart
/// mistake (Trail of Bits, 2022): chapter 16's careless transcript, used
/// only to show the forgery it lets through. Never use it for a proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hashing {
    Everything,
    LeavesOutPublic,
}

pub fn beta_with(
    how: Hashing,
    vk: &VerifyingKey,
    public: &[Big],
    abc: [&Point; 3],
) -> Big {
    let mut parts: Vec<Vec<u8>> = vk.q.iter().map(point_bytes).collect();
    parts.extend(vk.s.iter().map(point_bytes));
    if how == Hashing::Everything {
        parts.extend(public.iter().map(number_bytes));
    }
    parts.extend(abc.iter().map(|p| point_bytes(p)));
    hash(&parts)
}

pub fn gamma(beta: &Big) -> Big {
    hash(&[number_bytes(beta)])
}

pub fn alpha(beta: &Big, gamma: &Big, z: &Point) -> Big {
    hash(&[number_bytes(beta), number_bytes(gamma), point_bytes(z)])
}

pub fn xi(alpha: &Big, t: &[Point; 3]) -> Big {
    let mut parts = vec![number_bytes(alpha)];
    parts.extend(t.iter().map(point_bytes));
    hash(&parts)
}

/// v, and its powers v^1 .. v^5 (snarkjs hashes once and takes powers).
pub fn v(xi: &Big, evals: &[Big; 6]) -> [Big; 5] {
    let mut parts = vec![number_bytes(xi)];
    parts.extend(evals.iter().map(number_bytes));
    let v1 = hash(&parts);
    let k = clock();
    let mut out = [v1.clone(), v1.clone(), v1.clone(), v1.clone(), v1.clone()];
    for i in 1..5 {
        out[i] = k.mul(&out[i - 1], &v1);
    }
    out
}

pub fn u(wxi: &Point, wxiw: &Point) -> Big {
    hash(&[point_bytes(wxi), point_bytes(wxiw)])
}

/// The six numbers for a finished proof, as Victor works them out.
pub fn challenges(vk: &VerifyingKey, public: &[Big], p: &Proof) -> Challenges {
    challenges_with(Hashing::Everything, vk, public, p)
}

pub fn challenges_with(
    how: Hashing,
    vk: &VerifyingKey,
    public: &[Big],
    p: &Proof,
) -> Challenges {
    let b = beta_with(how, vk, public, [&p.a, &p.b, &p.c]);
    let g = gamma(&b);
    let a = alpha(&b, &g, &p.z);
    let x = xi(&a, &p.t);
    Challenges {
        v: v(&x, &p.evals),
        u: u(&p.wxi, &p.wxiw),
        beta: b,
        gamma: g,
        alpha: a,
        xi: x,
    }
}
