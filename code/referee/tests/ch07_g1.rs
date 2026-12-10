//! Chapter 7: mum's points of BN254 (the first family, coordinates on the
//! 254-bit clock) against arkworks's. Only bytes cross: mum's EIP-196
//! addition and multiplication (64-byte points, x then y, big-endian) are
//! fed and compared with arkworks's points written the same way.
use ark_bn254::{Fr, G1Affine, G1Projective};
use ark_ec::{AffineRepr, CurveGroup, PrimeGroup};
use ark_ff::{BigInteger, PrimeField, UniformRand};
use mum::eip196::{ecadd, ecmul};

/// arkworks's point as EIP-196's 64 bytes (O is 64 zero bytes).
fn bytes(p: G1Projective) -> [u8; 64] {
    let a: G1Affine = p.into_affine();
    let mut out = [0u8; 64];
    if let Some((x, y)) = a.xy() {
        out[..32].copy_from_slice(&x.into_bigint().to_bytes_be());
        out[32..].copy_from_slice(&y.into_bigint().to_bytes_be());
    }
    out
}

fn mul(p: G1Projective, k: Fr) -> [u8; 64] {
    let input = [&bytes(p)[..], &k.into_bigint().to_bytes_be()].concat();
    ecmul(&input).expect("a valid point")
}

fn add(p: G1Projective, q: G1Projective) -> [u8; 64] {
    ecadd(&[bytes(p), bytes(q)].concat()).expect("valid points")
}

#[test]
fn same_multiples_and_sums_as_arkworks() {
    let g = G1Projective::generator();
    let mut rng = ark_std::test_rng();
    for _ in 0..5 {
        let (a, b) = (Fr::rand(&mut rng), Fr::rand(&mut rng));
        assert_eq!(mul(g, a), bytes(g * a), "[a]G differs");
        assert_eq!(mul(g * b, a), bytes(g * (a * b)), "[a]([b]G) differs");
        assert_eq!(add(g * a, g * b), bytes(g * (a + b)), "sum differs");
        assert_eq!(add(g * a, g * a), bytes(g * (a + a)), "double differs");
    }
    assert_eq!(mul(g, -Fr::from(1u64)), bytes(-g), "[r - 1]G differs");
    assert_eq!(add(g, -g), [0u8; 64], "G + (-G) is not O");
}

#[test]
fn refuses_what_arkworks_cannot_build() {
    // (1, 3): arkworks's checked constructor refuses it, and so does mum.
    let x = ark_bn254::Fq::from(1u64);
    let y = ark_bn254::Fq::from(3u64);
    assert!(!G1Affine::new_unchecked(x, y).is_on_curve());
    let mut bad = [0u8; 128];
    bad[31] = 1;
    bad[63] = 3;
    assert!(ecadd(&bad).is_err());
}
