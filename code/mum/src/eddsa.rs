//! Chapter 15: EdDSA-Poseidon on Baby Jubjub, the signature circomlib's
//! `EdDSAPoseidonVerifier` checks. It is chapter 3's Schnorr proof turned
//! into a signature, with points in place of clock powers:
//!
//!   the issuer's secret a, public key A = [a]B8
//!   sign M:   nonce r, R8 = [r]B8, h = Poseidon(R8x, R8y, Ax, Ay, M),
//!             S = r + 8·h·a  (on the l-hour clock of steps)
//!   check:    [S]B8 = R8 + [8·h]A
//!
//! circomlibjs makes a and r from BLAKE-512 of the private key; mum makes
//! r with Poseidon, from the secret and the message, so that one secret
//! never signs two messages with the same nonce (chapter 3's PS3 story).
//! Any r below l gives a valid signature; verification is what the test
//! values pin down.

use crate::babyjub::{self as bj, Pt};
use crate::poseidon;
use veil::bignum::Big;

/// A signature: the point R8 and the number S.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub r8: Pt,
    pub s: Big,
}

/// The issuer's public key for the secret a: [a]B8.
pub fn public_key(a: &Big) -> Pt {
    bj::mul(a, bj::b8())
}

/// h = Poseidon(R8x, R8y, Ax, Ay, M): chapter 3's Fiat-Shamir challenge.
pub fn challenge(r8: &Pt, a: &Pt, m: &Big) -> Big {
    poseidon::hash(&[
        r8.x.clone(),
        r8.y.clone(),
        a.x.clone(),
        a.y.clone(),
        m.clone(),
    ])
}

/// The issuer signs M with the secret a.
pub fn sign(a: &Big, m: &Big) -> Signature {
    let k = clock_l();
    let r = k.hour(&poseidon::hash(&[a.clone(), m.clone()]));
    let r8 = bj::mul(&r, bj::b8());
    let h = challenge(&r8, &public_key(a), m);
    let eight_h = k.mul(&Big::from_u64(8), &k.hour(&h));
    Signature {
        r8,
        s: k.add(&r, &k.mul(&eight_h, a)),
    }
}

/// [S]B8 = R8 + [8·h]A, with S below l and both points on the curve.
pub fn verify(a: &Pt, m: &Big, sig: &Signature) -> bool {
    if sig.s >= *bj::l() || !bj::on_curve(a) || !bj::on_curve(&sig.r8) {
        return false;
    }
    let h = challenge(&sig.r8, a, m);
    let left = bj::mul(&sig.s, bj::b8());
    let eight_a = bj::mul(&Big::from_u64(8), a);
    let right = bj::add(&sig.r8, &bj::mul(&h, &eight_a));
    left == right
}

/// The l-hour clock, where S, r and h count steps of B8's walk.
pub fn clock_l() -> crate::clock::Clock {
    crate::clock::Clock::new(bj::l().clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big(s: &str) -> Big {
        Big::parse(s).unwrap()
    }

    /// circomlibjs test/eddsa.js, "Sign (using Poseidon) a single 10 bytes
    /// from 0 to 9"; go-iden3-crypto's TestSignVerifyPoseidon asserts the
    /// same A, R8 and S.
    pub fn vector() -> (Pt, Big, Signature) {
        let a = Pt {
            x: big("1327742743516587849777822241599351356533524214742544419\
                    9013288855685581939618"),
            y: big("1362222978465615813603677121748457117683629668664186854\
                    9125388198837476602820"),
        };
        let m = big("42649378395939397566720");
        let sig = Signature {
            r8: Pt {
                x: big("113843361766568552689774574833455351803800363541881\
                        03142384839473266348197733"),
                y: big("153834869720887972833377799413247244025014622255288\
                        36549661220478783371668959"),
            },
            s: big("16727755406458403965916091816756284515992637653800319\
                    05495115170613215233181"),
        };
        (a, m, sig)
    }

    #[test]
    fn circomlibjs_and_go_iden3_vector() {
        let (a, m, sig) = vector();
        assert!(verify(&a, &m, &sig));
        let m2 = m.add(&Big::from_u64(1));
        assert!(!verify(&a, &m2, &sig));
        let mut s2 = sig.clone();
        s2.s = s2.s.add(&Big::from_u64(1));
        assert!(!verify(&a, &m, &s2));
    }

    #[test]
    fn sign_then_verify() {
        let a = Big::from_u64(20261210);
        let m = Big::from_u64(1234);
        let sig = sign(&a, &m);
        assert!(verify(&public_key(&a), &m, &sig));
        assert!(!verify(&public_key(&a), &Big::from_u64(1235), &sig));
    }
}
