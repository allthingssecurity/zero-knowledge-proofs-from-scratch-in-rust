//! Groth16's files. Three in snarkjs's JSON (research/facts.md, section
//! 1.2), so that either program can check the other's proofs:
//!   proof.json              pi_a, pi_b, pi_c
//!   public.json             the public numbers, in wire order
//!   verification_key.json   vk_alpha_1, vk_beta_2, vk_gamma_2, vk_delta_2,
//!                           IC
//! Every number is decimal text; points are written (x, y, 1), and a G2
//! coordinate as [plain part, i part]. Two more are mum's own: the proving
//! key, as bytes (EIP-196 and EIP-197's encodings), and the toxic waste,
//! as text, kept only when asked, for the chapter's forgery.

use crate::bn254::fp::Fp;
use crate::bn254::fp2::Fp2;
use crate::bn254::g2::{self, G2};
use crate::curve::{Curve, Point};
use crate::groth16::{Proof, ProvingKey, VerifyingKey, Waste};
use crate::json::{self, Json};
use veil::bignum::Big;

fn s(t: &str) -> Json {
    Json::Str(t.to_string())
}

pub fn g1_json(p: &Point) -> Json {
    match p {
        Point::Infinity => Json::List(vec![s("0"), s("1"), s("0")]),
        Point::At(x, y) => Json::List(vec![
            Json::Str(x.to_dec()),
            Json::Str(y.to_dec()),
            s("1"),
        ]),
    }
}

pub fn g2_json(q: &G2) -> Json {
    let pair = |a: &Fp2| {
        Json::List(vec![Json::Str(a.a.to_dec()), Json::Str(a.b.to_dec())])
    };
    let (x, y, z) = match q {
        G2::Infinity => (Fp2::zero(), Fp2::one(), Fp2::zero()),
        G2::At(x, y) => (x.clone(), y.clone(), Fp2::one()),
    };
    Json::List(vec![pair(&x), pair(&y), pair(&z)])
}

fn number(j: &Json, what: &str) -> Result<Big, String> {
    let t = j.text().ok_or(format!("{what}: expected a number"))?;
    Big::parse(t).map_err(|_| format!("{what}: '{t}' is not a whole number"))
}

fn below_p(j: &Json, what: &str) -> Result<Fp, String> {
    let n = number(j, what)?;
    if n >= *crate::bn254::fp::p() {
        return Err(format!("{what}: not below p"));
    }
    Ok(Fp(n))
}

fn items<'a>(
    j: Option<&'a Json>,
    n: usize,
    what: &str,
) -> Result<&'a [Json], String> {
    match j.and_then(Json::list) {
        Some(v) if v.len() == n => Ok(v),
        _ => Err(format!("{what}: expected a list of {n}")),
    }
}

/// A G1 point from snarkjs's [x, y, z]: z is 1, or 0 for O. Refused
/// unless it is on the curve (G1's curve has only r points, so that is
/// enough: chapter 9, section 9.3).
pub fn g1_from(j: Option<&Json>, what: &str) -> Result<Point, String> {
    let v = items(j, 3, what)?;
    let z = number(&v[2], what)?;
    if z.is_zero() {
        return Ok(Point::Infinity);
    }
    if z != Big::from_u64(1) {
        return Err(format!("{what}: z is not 1"));
    }
    let p = Point::At(below_p(&v[0], what)?.0, below_p(&v[1], what)?.0);
    if !Curve::bn254().on_curve(&p) {
        return Err(format!("{what}: not on the curve: y^2 is not x^3 + 3"));
    }
    Ok(p)
}

/// A G2 point from [[x plain, x i], [y plain, y i], [1, 0]]: refused
/// unless on the twisted curve and in G2 (r steps home).
pub fn g2_from(j: Option<&Json>, what: &str) -> Result<G2, String> {
    let v = items(j, 3, what)?;
    let two = |k: usize| -> Result<Fp2, String> {
        let p = items(Some(&v[k]), 2, what)?;
        Ok(Fp2::new(below_p(&p[0], what)?, below_p(&p[1], what)?))
    };
    let z = two(2)?;
    if z.is_zero() {
        return Ok(G2::Infinity);
    }
    if z != Fp2::one() {
        return Err(format!("{what}: z is not 1"));
    }
    let q = G2::At(two(0)?, two(1)?);
    if !q.on_curve() {
        return Err(format!("{what}: not on the twisted curve"));
    }
    if q.mul_fast(g2::r()) != G2::Infinity {
        return Err(format!("{what}: on the twisted curve, but not in G2"));
    }
    Ok(q)
}

pub fn proof_json(p: &Proof) -> String {
    Json::Obj(vec![
        ("pi_a".into(), g1_json(&p.a)),
        ("pi_b".into(), g2_json(&p.b)),
        ("pi_c".into(), g1_json(&p.c)),
        ("protocol".into(), s("groth16")),
        ("curve".into(), s("bn128")),
    ])
    .write()
}

pub fn read_proof(text: &str) -> Result<Proof, String> {
    let j = json::parse(text)?;
    Ok(Proof {
        a: g1_from(j.get("pi_a"), "pi_a")?,
        b: g2_from(j.get("pi_b"), "pi_b")?,
        c: g1_from(j.get("pi_c"), "pi_c")?,
    })
}

pub fn public_json(public: &[Big]) -> String {
    Json::List(public.iter().map(|x| Json::Str(x.to_dec())).collect()).write()
}

pub fn read_public(text: &str) -> Result<Vec<Big>, String> {
    let j = json::parse(text)?;
    let v = j.list().ok_or("public.json: expected a list")?;
    v.iter()
        .enumerate()
        .map(|(i, x)| number(x, &format!("public number {}", i + 1)))
        .collect()
}

pub fn vk_json(vk: &VerifyingKey) -> String {
    Json::Obj(vec![
        ("protocol".into(), s("groth16")),
        ("curve".into(), s("bn128")),
        ("nPublic".into(), Json::Num((vk.ic.len() - 1).to_string())),
        ("vk_alpha_1".into(), g1_json(&vk.alpha1)),
        ("vk_beta_2".into(), g2_json(&vk.beta2)),
        ("vk_gamma_2".into(), g2_json(&vk.gamma2)),
        ("vk_delta_2".into(), g2_json(&vk.delta2)),
        ("IC".into(), Json::List(vk.ic.iter().map(g1_json).collect())),
    ])
    .write()
}

pub fn read_vk(text: &str) -> Result<VerifyingKey, String> {
    let j = json::parse(text)?;
    if j.get("protocol").and_then(Json::text) != Some("groth16") {
        return Err("verification key: protocol is not groth16".into());
    }
    let ic = j
        .get("IC")
        .and_then(Json::list)
        .ok_or("IC: expected a list")?;
    Ok(VerifyingKey {
        alpha1: g1_from(j.get("vk_alpha_1"), "vk_alpha_1")?,
        beta2: g2_from(j.get("vk_beta_2"), "vk_beta_2")?,
        gamma2: g2_from(j.get("vk_gamma_2"), "vk_gamma_2")?,
        delta2: g2_from(j.get("vk_delta_2"), "vk_delta_2")?,
        ic: ic
            .iter()
            .enumerate()
            .map(|(i, p)| g1_from(Some(p), &format!("IC[{i}]")))
            .collect::<Result<_, _>>()?,
    })
}

const MAGIC: &[u8; 8] = b"mumpk010";

/// The proving key as bytes: the magic, four counts (u32, big-endian),
/// then every point, G1 in 64 bytes and G2 in 128 (EIP-196 and EIP-197).
pub fn pk_bytes(pk: &ProvingKey) -> Vec<u8> {
    let g1 = Curve::bn254();
    let mut out = MAGIC.to_vec();
    for n in [pk.public, pk.a1.len(), pk.l1.len(), pk.h1.len()] {
        out.extend_from_slice(&(n as u32).to_be_bytes());
    }
    let mut p1 = |p: &Point| out.extend_from_slice(&g1.encode(p));
    for p in [&pk.alpha1, &pk.beta1, &pk.delta1] {
        p1(p);
    }
    for p in pk.a1.iter().chain(&pk.b1).chain(&pk.l1).chain(&pk.h1) {
        p1(p);
    }
    for q in [&pk.beta2, &pk.delta2].into_iter().chain(&pk.b2) {
        out.extend_from_slice(&q.encode());
    }
    out
}

pub fn read_pk(b: &[u8]) -> Result<ProvingKey, String> {
    if b.len() < 24 || &b[..8] != MAGIC {
        return Err("not a mum proving key (chapter 10)".into());
    }
    let count = |i: usize| {
        u32::from_be_bytes(b[8 + 4 * i..12 + 4 * i].try_into().expect("4"))
            as usize
    };
    let (public, wires, l, h) = (count(0), count(1), count(2), count(3));
    let n1 = 3 + 2 * wires + l + h;
    let n2 = 2 + wires;
    if b.len() != 24 + 64 * n1 + 128 * n2 {
        return Err("proving key: wrong length".into());
    }
    let g1 = Curve::bn254();
    let mut at = 24;
    let mut next1 = || -> Result<Point, String> {
        let chunk: &[u8; 64] = b[at..at + 64].try_into().expect("64");
        at += 64;
        g1.decode(chunk).map_err(|e| format!("proving key: {e}"))
    };
    let alpha1 = next1()?;
    let beta1 = next1()?;
    let delta1 = next1()?;
    let mut list = |n: usize| (0..n).map(|_| next1()).collect::<Result<_, _>>();
    let a1 = list(wires)?;
    let b1 = list(wires)?;
    let l1 = list(l)?;
    let h1 = list(h)?;
    let start2 = 24 + 64 * n1;
    let q = |k: usize| {
        let at = start2 + 128 * k;
        G2::decode_own(&b[at..at + 128])
            .map_err(|e| format!("proving key: {e}"))
    };
    Ok(ProvingKey {
        public,
        alpha1,
        beta1,
        delta1,
        beta2: q(0)?,
        delta2: q(1)?,
        a1,
        b1,
        b2: (0..wires).map(|k| q(2 + k)).collect::<Result<_, _>>()?,
        l1,
        h1,
    })
}

pub fn waste_text(w: &Waste) -> String {
    format!(
        "# Toxic waste of a mum Groth16 setup: test values for the book.\n\
         # Whoever holds these numbers can prove anything with this key.\n\
         # A real setup destroys them.\n\
         s {}\nalpha {}\nbeta {}\ngamma {}\ndelta {}\n",
        w.s.to_dec(),
        w.alpha.to_dec(),
        w.beta.to_dec(),
        w.gamma.to_dec(),
        w.delta.to_dec()
    )
}

pub fn read_waste(text: &str) -> Result<Waste, String> {
    let get = |name: &str| -> Result<Big, String> {
        let line = text
            .lines()
            .find(|l| l.split_whitespace().next() == Some(name))
            .ok_or(format!("waste: no line '{name}'"))?;
        let v = line.split_whitespace().nth(1).unwrap_or("");
        Big::parse(v).map_err(|_| format!("waste: '{name}' is not a number"))
    };
    Ok(Waste {
        s: get("s")?,
        alpha: get("alpha")?,
        beta: get("beta")?,
        gamma: get("gamma")?,
        delta: get("delta")?,
    })
}
