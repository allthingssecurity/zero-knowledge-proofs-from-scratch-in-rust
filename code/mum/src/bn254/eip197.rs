//! EIP-197's pairing check, as Ethereum defines it: the input is any
//! number of pairs, each a G1 point (64 bytes, chapter 7's EIP-196
//! layout) and a G2 point (128 bytes, each two-part number i part
//! first), 192 bytes a pair. The answer is 32 bytes, the number 1 when
//! e(P1, Q1) · e(P2, Q2) · ... = 1 and 0 when not. An input that is not
//! a whole number of pairs, a coordinate not below p, or a point off its
//! curve or outside G2 makes the call fail. go-ethereum's
//! `bn256Pairing.json` has 14 cases (`sh code/lab/setup.sh vectors`).

use super::g2::G2;
use super::pairing::pairing_check;
use crate::curve::{Curve, Point};

/// The pairs, read and checked.
pub fn read_pairs(input: &[u8]) -> Result<Vec<(Point, G2)>, String> {
    if !input.len().is_multiple_of(192) {
        return Err(format!(
            "{} bytes: not a whole number of pairs",
            input.len()
        ));
    }
    let c = Curve::bn254();
    let mut pairs = Vec::new();
    for (k, chunk) in input.chunks(192).enumerate() {
        let g1: &[u8; 64] = chunk[..64].try_into().expect("64 bytes");
        let p = c.decode(g1).map_err(|e| format!("pair {k}, G1: {e}"))?;
        let q = G2::decode(&chunk[64..])
            .map_err(|e| format!("pair {k}, G2: {e}"))?;
        pairs.push((p, q));
    }
    Ok(pairs)
}

/// EIP-197's answer: 32 bytes, the number 1 or 0.
pub fn ecpairing(input: &[u8]) -> Result<[u8; 32], String> {
    let pairs = read_pairs(input)?;
    let mut out = [0u8; 32];
    out[31] = pairing_check(&pairs) as u8;
    Ok(out)
}
