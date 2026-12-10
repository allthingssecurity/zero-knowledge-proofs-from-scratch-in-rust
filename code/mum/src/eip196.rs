//! The published test values for BN254's points: EIP-196's addition and
//! multiplication, as go-ethereum's test files give them (16 additions,
//! 19 multiplications; `sh code/lab/setup.sh vectors` downloads them).
//!
//! EIP-196's rules for the bytes: an addition reads two points of 64
//! bytes (128 bytes), a multiplication one point and a 32-byte number
//! (96 bytes). Shorter input counts as padded with zero bytes at the end;
//! longer input is cut. A coordinate not below p, or a point off the
//! curve, makes the call fail. The answer is one point, 64 bytes.

use crate::curve::Curve;
use veil::bignum::Big;

/// EIP-196's input: exactly `n` bytes, zero-padded or cut.
fn exactly(input: &[u8], n: usize) -> Vec<u8> {
    let mut v: Vec<u8> = input.iter().take(n).copied().collect();
    v.resize(n, 0);
    v
}

fn point_at(c: &Curve, bytes: &[u8]) -> Result<crate::curve::Point, String> {
    let b: &[u8; 64] = bytes.try_into().expect("64 bytes");
    c.decode(b)
}

/// EIP-196 addition: two points in, their sum out.
pub fn ecadd(input: &[u8]) -> Result<[u8; 64], String> {
    let c = Curve::bn254();
    let v = exactly(input, 128);
    let p = point_at(&c, &v[..64]).map_err(|e| format!("first point: {e}"))?;
    let q = point_at(&c, &v[64..]).map_err(|e| format!("second point: {e}"))?;
    Ok(c.encode(&c.add(&p, &q)))
}

/// EIP-196 multiplication: a point and a 32-byte number k, [k]P out.
pub fn ecmul(input: &[u8]) -> Result<[u8; 64], String> {
    let c = Curve::bn254();
    let v = exactly(input, 96);
    let p = point_at(&c, &v[..64])?;
    let k = Big::from_be_bytes(&v[64..]);
    Ok(c.encode(&c.mul(&k, &p)))
}

/// One case of go-ethereum's test files.
#[derive(Clone, Debug)]
pub struct Vector {
    pub name: String,
    pub input: Vec<u8>,
    pub expected: Vec<u8>,
}

/// Hexadecimal text to bytes; None if it is not.
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// The string after `"key":` in one JSON object's text.
fn field(obj: &str, key: &str) -> Result<String, String> {
    let tag = format!("\"{key}\"");
    let at = obj.find(&tag).ok_or(format!("no {tag}"))?;
    let rest = &obj[at + tag.len()..];
    let open = rest.find('"').ok_or(format!("{tag} has no value"))?;
    let rest = &rest[open + 1..];
    let close = rest.find('"').ok_or(format!("{tag} is not closed"))?;
    Ok(rest[..close].to_string())
}

/// go-ethereum's file: a JSON list of objects with "Input", "Expected"
/// and "Name" (and "Gas", which we do not need). A small reader for just
/// that shape: mum has no JSON library, and needs none.
pub fn read_vectors(text: &str) -> Result<Vec<Vector>, String> {
    let mut out = Vec::new();
    for (i, obj) in text.split('{').skip(1).enumerate() {
        let obj = obj.split('}').next().unwrap_or("");
        let at = |e: String| format!("case {}: {e}", i + 1);
        let hex = |k: &str| -> Result<Vec<u8>, String> {
            let s = field(obj, k).map_err(at)?;
            unhex(&s).ok_or_else(|| at(format!("{k} is not hexadecimal")))
        };
        out.push(Vector {
            name: field(obj, "Name").map_err(at)?,
            input: hex("Input")?,
            expected: hex("Expected")?,
        });
    }
    if out.is_empty() {
        return Err("no test cases in the file".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g_plus_g_and_bad_points() {
        let c = Curve::bn254();
        let g = c.encode(&c.g);
        let two = ecadd(&[g, g].concat()).unwrap();
        let mut k = [0u8; 32];
        k[31] = 2;
        assert_eq!(ecmul(&[&g[..], &k[..]].concat()).unwrap(), two);
        // (1, 3) is off the curve: 9 is not 1 + 3
        let mut bad = g;
        bad[63] = 3;
        assert!(ecadd(&[bad, g].concat()).is_err());
        // an empty input is two O's, and O + O = O
        assert_eq!(ecadd(&[]).unwrap(), [0u8; 64]);
    }

    #[test]
    fn the_reader() {
        let text = r#"[{"Input": "00ff", "Expected": "01", "Name": "a"},
                       {"Input": "", "Expected": "", "Name": "b"}]"#;
        let v = read_vectors(text).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].input, vec![0, 255]);
        assert_eq!(v[1].name, "b");
        assert!(read_vectors("[]").is_err());
    }
}
