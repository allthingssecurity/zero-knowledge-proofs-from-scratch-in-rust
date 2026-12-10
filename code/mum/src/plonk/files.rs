//! PLONK's files in snarkjs's JSON (research/facts.md, section 1.2), so
//! that each program can check the other's proofs:
//!   verification_key.json  protocol, curve, nPublic, power, k1, k2,
//!                          Qm, Ql, Qr, Qo, Qc, S1, S2, S3, X_2, w
//!   proof.json             A, B, C, Z, T1, T2, T3, Wxi, Wxiw, and
//!                          eval_a, eval_b, eval_c, eval_s1, eval_s2,
//!                          eval_zw
//!   public.json            chapter 10's, unchanged
//! And the proof as 768 bytes: the nine points (64 bytes each, x then y,
//! big-endian) and the six numbers (32 bytes each), in that order.

use super::{Proof, VerifyingKey, clock};
use crate::curve::{Curve, Point};
use crate::json::{self, Json};
use crate::keyfiles::{g1_from, g1_json, g2_from, g2_json};
use veil::bignum::Big;

pub const POINTS: [&str; 9] =
    ["A", "B", "C", "Z", "T1", "T2", "T3", "Wxi", "Wxiw"];
pub const EVALS: [&str; 6] = [
    "eval_a", "eval_b", "eval_c", "eval_s1", "eval_s2", "eval_zw",
];
const KEY: [&str; 8] = ["Qm", "Ql", "Qr", "Qo", "Qc", "S1", "S2", "S3"];

fn s(t: &str) -> Json {
    Json::Str(t.to_string())
}

fn number(j: Option<&Json>, what: &str) -> Result<Big, String> {
    let t = j.and_then(Json::text).ok_or(format!("{what}: missing"))?;
    Big::parse(t).map_err(|_| format!("{what}: '{t}' is not a whole number"))
}

fn below_r(j: Option<&Json>, what: &str) -> Result<Big, String> {
    let v = number(j, what)?;
    if v >= clock().n {
        return Err(format!("{what}: not below r"));
    }
    Ok(v)
}

pub fn vk_json(vk: &VerifyingKey) -> String {
    let mut kv = vec![
        ("protocol".into(), s("plonk")),
        ("curve".into(), s("bn128")),
        ("nPublic".into(), Json::Num(vk.n_public.to_string())),
        ("power".into(), Json::Num(vk.power.to_string())),
        ("k1".into(), Json::Str(vk.k1.to_dec())),
        ("k2".into(), Json::Str(vk.k2.to_dec())),
    ];
    let pts = vk.q.iter().chain(vk.s.iter());
    for (name, p) in KEY.iter().zip(pts) {
        kv.push((name.to_string(), g1_json(p)));
    }
    kv.push(("X_2".into(), g2_json(&vk.x2)));
    kv.push(("w".into(), Json::Str(vk.w.to_dec())));
    Json::Obj(kv).write()
}

pub fn read_vk(text: &str) -> Result<VerifyingKey, String> {
    let j = json::parse(text)?;
    if j.get("protocol").and_then(Json::text) != Some("plonk") {
        return Err("verification key: protocol is not plonk".into());
    }
    let count = |key: &str| -> Result<usize, String> {
        number(j.get(key), key)?
            .to_dec()
            .parse()
            .map_err(|_| format!("{key}: too large"))
    };
    let power = count("power")?;
    if power > 28 {
        return Err("power: more than 28".into());
    }
    let pt = |key: &str| g1_from(j.get(key), key);
    Ok(VerifyingKey {
        n_public: count("nPublic")?,
        power: power as u32,
        k1: below_r(j.get("k1"), "k1")?,
        k2: below_r(j.get("k2"), "k2")?,
        q: [pt("Qm")?, pt("Ql")?, pt("Qr")?, pt("Qo")?, pt("Qc")?],
        s: [pt("S1")?, pt("S2")?, pt("S3")?],
        x2: g2_from(j.get("X_2"), "X_2")?,
        w: below_r(j.get("w"), "w")?,
    })
}

fn points(p: &Proof) -> [&Point; 9] {
    [
        &p.a, &p.b, &p.c, &p.z, &p.t[0], &p.t[1], &p.t[2], &p.wxi, &p.wxiw,
    ]
}

pub fn proof_json(p: &Proof) -> String {
    let mut kv: Vec<(String, Json)> = POINTS
        .iter()
        .zip(points(p))
        .map(|(name, q)| (name.to_string(), g1_json(q)))
        .collect();
    for (name, v) in EVALS.iter().zip(&p.evals) {
        kv.push((name.to_string(), Json::Str(v.to_dec())));
    }
    kv.push(("protocol".into(), s("plonk")));
    kv.push(("curve".into(), s("bn128")));
    Json::Obj(kv).write()
}

/// Read proof.json: every point on the curve, every number below r.
pub fn read_proof(text: &str) -> Result<Proof, String> {
    let j = json::parse(text)?;
    let pt = |key: &str| g1_from(j.get(key), key);
    let ev = |key: &str| below_r(j.get(key), key);
    Ok(Proof {
        a: pt("A")?,
        b: pt("B")?,
        c: pt("C")?,
        z: pt("Z")?,
        t: [pt("T1")?, pt("T2")?, pt("T3")?],
        wxi: pt("Wxi")?,
        wxiw: pt("Wxiw")?,
        evals: [
            ev("eval_a")?,
            ev("eval_b")?,
            ev("eval_c")?,
            ev("eval_s1")?,
            ev("eval_s2")?,
            ev("eval_zw")?,
        ],
    })
}

/// The proof as 9 × 64 + 6 × 32 = 768 bytes.
pub fn proof_bytes(p: &Proof) -> Vec<u8> {
    let g = Curve::bn254();
    let mut out = Vec::with_capacity(768);
    for q in points(p) {
        out.extend(g.encode(q));
    }
    for v in &p.evals {
        out.extend(v.to_be_bytes(32).expect("below r"));
    }
    out
}

/// Back from 768 bytes, with the same refusals as the JSON reader.
pub fn proof_from_bytes(b: &[u8]) -> Result<Proof, String> {
    if b.len() != 768 {
        return Err(format!("a proof is 768 bytes, not {}", b.len()));
    }
    let g = Curve::bn254();
    let mut pts = Vec::new();
    for (i, name) in POINTS.iter().enumerate() {
        let mut chunk = [0u8; 64];
        chunk.copy_from_slice(&b[64 * i..64 * i + 64]);
        pts.push(g.decode(&chunk).map_err(|e| format!("{name}: {e}"))?);
    }
    let mut ev = Vec::new();
    for (i, name) in EVALS.iter().enumerate() {
        let v = Big::from_be_bytes(&b[576 + 32 * i..576 + 32 * i + 32]);
        if v >= clock().n {
            return Err(format!("{name}: not below r"));
        }
        ev.push(v);
    }
    let [a, bb, c, z, t1, t2, t3, wxi, wxiw]: [Point; 9] =
        pts.try_into().expect("nine points");
    let evals: [Big; 6] = ev.try_into().expect("six numbers");
    Ok(Proof {
        a,
        b: bb,
        c,
        z,
        t: [t1, t2, t3],
        wxi,
        wxiw,
        evals,
    })
}
