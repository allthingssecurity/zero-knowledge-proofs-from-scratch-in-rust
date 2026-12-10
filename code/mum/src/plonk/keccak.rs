//! Keccak-256, the hash snarkjs's PLONK uses to play Victor (chapter 3's
//! Fiat-Shamir). It is the original Keccak of the SHA-3 competition, with
//! the padding byte 0x01, not the 0x06 that FIPS 202 later gave SHA3-256,
//! so the two hashes differ on every input. Written from the Keccak
//! team's reference description: 24 rounds over 25 lanes of 64 bits.

const ROUNDS: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

/// How far each lane turns, by its column x and row y.
const TURN: [[u32; 5]; 5] = [
    [0, 36, 3, 41, 18],
    [1, 44, 10, 45, 2],
    [62, 6, 43, 15, 61],
    [28, 55, 25, 21, 56],
    [27, 20, 39, 8, 14],
];

/// The permutation: lane (x, y) is a[x + 5y].
fn permute(a: &mut [u64; 25]) {
    for rc in ROUNDS {
        // theta: mix each column's parity into its neighbours
        let mut c = [0u64; 5];
        for (x, cx) in c.iter_mut().enumerate() {
            *cx = a[x] ^ a[x + 5] ^ a[x + 10] ^ a[x + 15] ^ a[x + 20];
        }
        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                a[x + 5 * y] ^= d;
            }
        }
        // rho and pi: turn each lane and move it to a new place
        let mut b = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                b[y + 5 * ((2 * x + 3 * y) % 5)] =
                    a[x + 5 * y].rotate_left(TURN[x][y]);
            }
        }
        // chi: the one step that is not a plain XOR
        for x in 0..5 {
            for y in 0..5 {
                a[x + 5 * y] = b[x + 5 * y]
                    ^ (!b[(x + 1) % 5 + 5 * y] & b[(x + 2) % 5 + 5 * y]);
            }
        }
        // iota
        a[0] ^= rc;
    }
}

/// Keccak-256 of `data`: 32 bytes.
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    const RATE: usize = 136; // bytes taken in per permutation
    let mut msg = data.to_vec();
    msg.push(0x01);
    while !msg.len().is_multiple_of(RATE) {
        msg.push(0);
    }
    let last = msg.len() - 1;
    msg[last] |= 0x80;
    let mut a = [0u64; 25];
    for block in msg.chunks(RATE) {
        for (i, lane) in block.chunks(8).enumerate() {
            let mut b = [0u8; 8];
            b.copy_from_slice(lane);
            a[i] ^= u64::from_le_bytes(b);
        }
        permute(&mut a);
    }
    let mut out = [0u8; 32];
    for i in 0..4 {
        out[8 * i..8 * i + 8].copy_from_slice(&a[i].to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::keccak256;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|v| format!("{v:02x}")).collect()
    }

    #[test]
    fn known_answers() {
        // The Keccak team's published values (the empty input, "abc"),
        // the same ones Ethereum's tools print.
        assert_eq!(
            hex(&keccak256(b"")),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
        assert_eq!(
            hex(&keccak256(b"abc")),
            "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
        );
        // longer than one block of 136 bytes
        // (the value from the research note's own Python Keccak)
        let long = vec![b'a'; 200];
        assert_eq!(
            hex(&keccak256(&long)),
            "96ea54061def936c4be90b518992fdc6f12f535068a256229aca54267b4d084d"
        );
    }
}
