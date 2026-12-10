//! Sealed envelopes made of bytes: a commitment is the SHA-256 fingerprint
//! of a random salt followed by the value. Peggy sends the fingerprint now
//! (commit) and the salt and value later (open); Victor recomputes it.

use crate::seeded::Seeded;
use veil::sha256::Sha256;

/// What Victor holds until the envelope is opened: 32 bytes.
pub type Envelope = [u8; 32];
/// 32 random bytes Peggy mixes in, one fresh salt per envelope.
pub type Salt = [u8; 32];

/// Seal a value: SHA-256 of the salt, then the value.
pub fn commit(salt: &Salt, value: &[u8]) -> Envelope {
    let mut h = Sha256::new();
    h.update(salt);
    h.update(value);
    h.finish()
}

/// Victor's check when Peggy opens an envelope: the salt and value she
/// shows must give exactly the fingerprint she sent before.
pub fn opens(envelope: &Envelope, salt: &Salt, value: &[u8]) -> bool {
    commit(salt, value) == *envelope
}

/// A plain fingerprint, no salt: the attempt that fails (section 2.2).
pub fn fingerprint(value: &[u8]) -> Envelope {
    let mut h = Sha256::new();
    h.update(value);
    h.finish()
}

/// A salt from seeded coins, so the book's runs repeat exactly. Anyone who
/// knows the seed knows every salt: fine for the book, never for a secret.
pub fn seeded_salt(coins: &mut Seeded) -> Salt {
    let mut salt = [0u8; 32];
    for chunk in salt.chunks_mut(8) {
        chunk.copy_from_slice(&coins.next_u64().to_be_bytes());
    }
    salt
}

/// A salt nobody can predict: 32 bytes from the operating system, through
/// veil's random bytes.
pub fn fresh_salt() -> std::io::Result<Salt> {
    let bytes = veil::random::random_bytes(32)?;
    let mut salt = [0u8; 32];
    salt.copy_from_slice(&bytes);
    Ok(salt)
}

/// Bytes as hexadecimal, two digits a byte.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips_180_2_abc() {
        // FIPS 180-2, appendix B.1: SHA-256("abc").
        assert_eq!(
            hex(&fingerprint(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_sealed_value_opens_and_nothing_else_does() {
        let mut coins = Seeded::new(1);
        let salt = seeded_salt(&mut coins);
        let env = commit(&salt, b"green");
        assert!(opens(&env, &salt, b"green"));
        assert!(!opens(&env, &salt, b"blue"));
        let other = seeded_salt(&mut coins);
        assert!(!opens(&env, &other, b"green"));
    }

    #[test]
    fn same_value_new_salt_new_envelope() {
        let mut coins = Seeded::new(2);
        let a = commit(&seeded_salt(&mut coins), b"red");
        let b = commit(&seeded_salt(&mut coins), b"red");
        assert_ne!(a, b);
    }

    #[test]
    fn fresh_salts_differ() {
        assert_ne!(fresh_salt().unwrap(), fresh_salt().unwrap());
    }
}
