//! Victor's side: the six hash numbers, a few numbers worked out from
//! Peggy's six values, one sealed curve built from the key and the proof
//! with chapter 7's two tools, and two pairings, the same way snarkjs's
//! `plonk_verify.js` and the PLONK paper's 2022 revision ask it.

use super::transcript::{self, Challenges, Hashing};
use super::{Proof, VerifyingKey, clock};
use crate::bn254::g2;
use crate::bn254::pairing::pairing_check;
use crate::curve::{Curve, Point};
use veil::bignum::Big;

/// The numbers Victor works out on the way, for the chapter's run and
/// for comparing with snarkjs's `-v` log.
#[derive(Clone, Debug)]
pub struct Working {
    pub ch: Challenges,
    /// L1(xi), L2(xi), ...: one per public number (at least one)
    pub ls: Vec<Big>,
    pub pi: Big,
    pub r0: Big,
    pub d: Point,
    pub f: Point,
    pub e: Point,
}

/// Accept or refuse. Malformed input (a public number not below r, the
/// wrong count) is an error; a proof that does not check is `false`.
pub fn verify(
    vk: &VerifyingKey,
    public: &[Big],
    p: &Proof,
) -> Result<bool, String> {
    Ok(work(vk, public, p)?.0)
}

pub fn work(
    vk: &VerifyingKey,
    public: &[Big],
    p: &Proof,
) -> Result<(bool, Working), String> {
    work_with(Hashing::Everything, vk, public, p)
}

/// Chapter 16: the same check with a careless transcript, to show the
/// forgery it accepts. `Hashing::Everything` is the real check.
pub fn verify_with(
    how: Hashing,
    vk: &VerifyingKey,
    public: &[Big],
    p: &Proof,
) -> Result<bool, String> {
    Ok(work_with(how, vk, public, p)?.0)
}

pub fn work_with(
    how: Hashing,
    vk: &VerifyingKey,
    public: &[Big],
    p: &Proof,
) -> Result<(bool, Working), String> {
    let k = clock();
    let g = Curve::bn254();
    if public.len() != vk.n_public {
        return Err(format!(
            "the key expects {} public numbers, not {}",
            vk.n_public,
            public.len()
        ));
    }
    for (i, x) in public.iter().chain(p.evals.iter()).enumerate() {
        if *x >= k.n {
            return Err(format!("number {} is not below r", i + 1));
        }
    }
    let ch = transcript::challenges_with(how, vk, public, p);
    let (beta, gamma, alpha, xi, u) =
        (&ch.beta, &ch.gamma, &ch.alpha, &ch.xi, &ch.u);
    let v = &ch.v;
    let one = Big::from_u64(1);
    let zero = Big::zero();
    let n = Big::from_u64(1u64 << vk.power);
    let xin = k.pow(xi, &n);
    let zh = k.sub(&xin, &one);
    // L_i(xi) = w^i·(xi^n - 1) / (n·(xi - w^i)): 1 at row i, 0 at the others
    let mut ls = Vec::new();
    let mut wi = one.clone();
    for _ in 0..vk.n_public.max(1) {
        let den = k.mul(&n, &k.sub(xi, &wi));
        let l = k.div(&k.mul(&wi, &zh), &den).ok_or("xi is a row's hour")?;
        ls.push(l);
        wi = k.mul(&wi, &vk.w);
    }
    let mut pi = zero.clone();
    for (x, l) in public.iter().zip(&ls) {
        pi = k.sub(&pi, &k.mul(x, l));
    }
    let l1 = ls[0].clone();
    let [a, b, c, s1, s2, zw] = &p.evals;
    let f = |v: &Big, seat: &Big| k.add(&k.add(v, &k.mul(beta, seat)), gamma);
    let alpha2 = k.mul(alpha, alpha);
    let sent2 = k.mul(&k.mul(&f(a, s1), &f(b, s2)), zw);
    // r0: the folded curve's plain number
    let r0 = k.sub(
        &k.sub(&pi, &k.mul(&alpha2, &l1)),
        &k.mul(alpha, &k.mul(&f(c, &zero), &sent2)),
    );
    let own = k.mul(
        &k.mul(&f(a, xi), &f(b, &k.mul(&vk.k1, xi))),
        &f(c, &k.mul(&vk.k2, xi)),
    );
    let d2 = k.add(&k.add(&k.mul(alpha, &own), &k.mul(&alpha2, &l1)), u);
    let d3 = k.mul(&k.mul(alpha, beta), &sent2);
    let times = |s: &Big, q: &Point| g.mul_fast(s, q);
    let sum = |terms: &[(Big, &Point)]| {
        terms
            .iter()
            .fold(Point::Infinity, |acc, (s, q)| g.add(&acc, &times(s, q)))
    };
    // D: the folded curve, sealed, built from the key's and the proof's
    // points (chapter 7: a known number times a sealed point)
    let neg = |s: &Big| k.sub(&zero, s);
    let d = sum(&[
        (k.mul(a, b), &vk.q[0]),
        (a.clone(), &vk.q[1]),
        (b.clone(), &vk.q[2]),
        (c.clone(), &vk.q[3]),
        (one.clone(), &vk.q[4]),
        (d2, &p.z),
        (neg(&d3), &vk.s[2]),
        (neg(&zh), &p.t[0]),
        (neg(&k.mul(&zh, &xin)), &p.t[1]),
        (neg(&k.mul(&zh, &k.mul(&xin, &xin))), &p.t[2]),
    ]);
    // F: D plus the five curves opened at xi, mixed with v (batching)
    let f_pt = g.add(
        &d,
        &sum(&[
            (v[0].clone(), &p.a),
            (v[1].clone(), &p.b),
            (v[2].clone(), &p.c),
            (v[3].clone(), &vk.s[0]),
            (v[4].clone(), &vk.s[1]),
        ]),
    );
    // E: the same mix of the claimed values, as one hidden number
    let mut e = k.sub(&zero, &r0);
    for (vi, x) in v.iter().zip([a, b, c, s1, s2]) {
        e = k.add(&e, &k.mul(vi, x));
    }
    e = k.add(&e, &k.mul(u, zw));
    let g1 = Point::At(Big::from_u64(1), Big::from_u64(2));
    let e_pt = times(&e, &g1);
    // e(-(Wxi + u·Wxiw), [s]G2) · e(xi·Wxi + u·xi·w·Wxiw + F - E, G2) = 1
    let left = g.add(&p.wxi, &times(u, &p.wxiw));
    let xiw = k.mul(xi, &vk.w);
    let right = g.add(
        &g.add(&times(xi, &p.wxi), &times(&k.mul(u, &xiw), &p.wxiw)),
        &g.add(&f_pt, &g.neg(&e_pt)),
    );
    let ok = pairing_check(&[
        (g.neg(&left), vk.x2.clone()),
        (right, g2::generator()),
    ]);
    Ok((
        ok,
        Working {
            ch,
            ls,
            pi,
            r0,
            d,
            f: f_pt,
            e: e_pt,
        },
    ))
}
