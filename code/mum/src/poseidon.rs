//! Chapter 14: Poseidon, a hash made of clock arithmetic, so that it is
//! cheap inside a proof. Grassi, Khovratovich, Rechberger, Roy and
//! Schofnegger, "Poseidon: A New Hash Function for Zero-Knowledge Proof
//! Systems" (USENIX Security 2021, ePrint 2019/458), with the parameters
//! circomlib uses for BN254's r-hour clock: width t = inputs + 1, 8 full
//! rounds, the partial rounds below, and x^5 as the "S-box".
//!
//! Each round: add the round's constants, raise to the fifth (all t
//! numbers in a full round, only the first in a partial one), then stir
//! the state with a fixed t-by-t table, the MDS matrix.
//!
//! The constants are not copied from anywhere: they are made here, from
//! the paper's own recipe (its appendix F and the reference script
//! `generate_parameters_grain.sage`): an 80-bit shift register named
//! Grain, seeded with the parameters, run for 160 steps, then read in
//! pairs. The same recipe gives circomlib's constants, which is why mum's
//! hash agrees with circomlib's published test values.

use crate::circuit::Builder;
use crate::clock::Clock;
use crate::r1cs::Sum;
use std::sync::OnceLock;
use veil::bignum::Big;

/// Full rounds, half before the partial rounds and half after.
pub const FULL: usize = 8;

/// Partial rounds for t = 2 to 17, as circomlib's `N_ROUNDS_P`.
pub const PARTIAL: [usize; 16] = [
    56, 57, 56, 60, 60, 63, 64, 63, 60, 66, 60, 65, 70, 60, 64, 68,
];

/// The constants for one width t.
#[derive(Clone, Debug)]
pub struct Params {
    pub t: usize,
    pub partial: usize,
    /// (FULL + partial) × t round constants, round by round
    pub c: Vec<Big>,
    /// the t-by-t stirring table: new[i] = sum of m[i][j] × old[j]
    pub m: Vec<Vec<Big>>,
}

/// BN254's r-hour clock (the circuits' clock).
pub fn clock() -> Clock {
    crate::circuit::clock254()
}

/// Grain: an 80-bit shift register. Each step's new bit is the XOR of
/// six taps; the "self-shrinking" read takes bits in pairs and keeps the
/// second only when the first is 1.
struct Grain {
    bits: Vec<u8>,
}

impl Grain {
    fn new(t: usize, full: usize, partial: usize) -> Grain {
        // field 1 (a prime clock), S-box 0 (x^alpha), 254-bit numbers,
        // t, full and partial rounds, then thirty 1s: 80 bits
        let mut bits = Vec::new();
        for (v, w) in [
            (1, 2),
            (0, 4),
            (254, 12),
            (t, 12),
            (full, 10),
            (partial, 10),
        ] {
            for i in (0..w).rev() {
                bits.push(((v >> i) & 1) as u8);
            }
        }
        bits.extend([1u8; 30]);
        let mut g = Grain { bits };
        for _ in 0..160 {
            g.step();
        }
        g
    }

    fn step(&mut self) -> u8 {
        let b = &self.bits;
        let new = b[62] ^ b[51] ^ b[38] ^ b[23] ^ b[13] ^ b[0];
        self.bits.remove(0);
        self.bits.push(new);
        new
    }

    fn bit(&mut self) -> u8 {
        loop {
            if self.step() == 1 {
                return self.step();
            }
            self.step();
        }
    }

    /// 254 bits, biggest first, as a number.
    fn number(&mut self) -> Big {
        let mut bytes = [0u8; 32];
        for i in 2..256 {
            bytes[i / 8] |= self.bit() << (7 - i % 8);
        }
        Big::from_be_bytes(&bytes)
    }
}

fn make(t: usize) -> Params {
    let k = clock();
    let partial = PARTIAL[t - 2];
    let mut g = Grain::new(t, FULL, partial);
    let mut c = Vec::new();
    while c.len() < (FULL + partial) * t {
        let v = g.number();
        if v < k.n {
            c.push(v); // a number at or above r is thrown back
        }
    }
    // the table: 1 / (x_i + y_j) for 2t distinct random numbers
    loop {
        let xy: Vec<Big> = (0..2 * t).map(|_| k.hour(&g.number())).collect();
        let distinct = (0..2 * t).all(|i| (0..i).all(|j| xy[i] != xy[j]));
        if !distinct {
            continue;
        }
        let inv = |i: usize, j: usize| k.inv(&k.add(&xy[i], &xy[t + j]));
        let m: Option<Vec<Vec<Big>>> = (0..t)
            .map(|i| (0..t).map(|j| inv(i, j)).collect())
            .collect();
        if let Some(m) = m {
            return Params { t, partial, c, m };
        }
    }
}

static PARAMS: [OnceLock<Params>; 16] = [const { OnceLock::new() }; 16];

/// The constants for t = inputs + 1, made once and kept.
pub fn params(t: usize) -> &'static Params {
    assert!((2..=17).contains(&t), "Poseidon takes 1 to 16 inputs");
    PARAMS[t - 2].get_or_init(|| make(t))
}

/// Is round r a full one? The first four and the last four are.
pub fn is_full(p: &Params, r: usize) -> bool {
    r < FULL / 2 || r >= FULL / 2 + p.partial
}

/// Poseidon of 1 to 16 numbers: the state starts as 0 followed by the
/// inputs, goes through every round, and the hash is its first number.
pub fn hash(inputs: &[Big]) -> Big {
    let k = clock();
    let p = params(inputs.len() + 1);
    let mut s: Vec<Big> = std::iter::once(Big::zero())
        .chain(inputs.iter().map(|x| k.hour(x)))
        .collect();
    let five = Big::from_u64(5);
    for r in 0..FULL + p.partial {
        for (i, x) in s.iter_mut().enumerate() {
            *x = k.add(x, &p.c[r * p.t + i]); // add the round's constants
        }
        let n = if is_full(p, r) { p.t } else { 1 };
        for x in s.iter_mut().take(n) {
            *x = k.pow(x, &five); // raise to the fifth
        }
        s = stir(&k, p, &s); // and stir
    }
    s.swap_remove(0)
}

/// The stirring: each new number is a weighted sum of all the old ones.
pub fn stir(k: &Clock, p: &Params, s: &[Big]) -> Vec<Big> {
    p.m.iter()
        .map(|row| {
            row.iter()
                .zip(s)
                .fold(Big::zero(), |acc, (m, x)| k.add(&acc, &k.mul(m, x)))
        })
        .collect()
}

/// Poseidon as rows of a circuit, with chapter 4's builder. Each fifth
/// power is three multiplications (x·x, then squared, then times x once
/// more); each stirred number gets a wire of its own, one row each, so
/// that no sum grows longer than the state. Returns the hash's wire.
pub fn in_circuit(b: &mut Builder, inputs: &[Sum], name: &str) -> usize {
    let k = b.clock().clone();
    let p = params(inputs.len() + 1);
    let one = Sum::wire(0);
    let mut s: Vec<Sum> = std::iter::once(Sum::default())
        .chain(inputs.iter().cloned())
        .collect();
    let rounds = FULL + p.partial;
    for r in 0..rounds {
        for (i, x) in s.iter_mut().enumerate() {
            x.0.push((0, p.c[r * p.t + i].clone())); // + constant
        }
        let n = if is_full(p, r) { p.t } else { 1 };
        for (i, x) in s.iter_mut().take(n).enumerate() {
            let tag = format!("{name}.r{r}.{i}");
            let x2 = b.mul(x, x, &format!("{tag}^2"), "x times x");
            let x2 = Sum::wire(x2);
            let x4 = b.mul(&x2, &x2, &format!("{tag}^4"), "x^2 times x^2");
            let x5 = b.mul(&Sum::wire(x4), x, &format!("{tag}^5"), "x^4 × x");
            *x = Sum::wire(x5);
        }
        // the last round needs only the first stirred number: the hash
        let keep = if r + 1 == rounds { 1 } else { p.t };
        let mut next = Vec::new();
        for (i, row) in p.m.iter().take(keep).enumerate() {
            let mut sum = Sum::default();
            for (m, x) in row.iter().zip(&s) {
                for (w, c) in &x.0 {
                    sum.0.push((*w, k.mul(m, c)));
                }
            }
            let tag = format!("{name}.r{r}.stir{i}");
            next.push(Sum::wire(b.mul(&sum, &one, &tag, "stir")));
        }
        s = next;
    }
    s[0].0[0].0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::clock254;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn grain_gives_circomlibs_first_constants() {
        // poseidon_constants.circom, t = 3: C[0] and M[0][0], made here
        let p = params(3);
        assert_eq!(
            p.c[0].to_hex(),
            "ee9a592ba9a9518d05986d656f40c2114c4993c11bb29938d21d47304cd8e6e"
        );
        assert_eq!(
            p.m[0][0].to_hex(),
            "109b7f411ba0e4c9b2b70caf5c36a7b194be7c11ad24378bfedb68592ba8118b"
        );
        assert_eq!(p.c.len(), (8 + 57) * 3);
    }

    #[test]
    fn circomlib_test_values() {
        // circomlib 2.0.5, test/poseidoncircuit.js (POSEIDON_VECTORS)
        let cases: [(&[u64], &str); 4] = [
            (
                &[1, 2],
                "785320012077606287868479836409507245881502937609273200924\
                 9414926327459813530",
            ),
            (
                &[3, 4],
                "147632151453152005069217114896426083563948542661655726165\
                 78112107564877678998",
            ),
            (
                &[1, 2, 0, 0, 0],
                "101831722430772953199578648384066357660879766085123872057\
                 1059489595066344487",
            ),
            (
                &[3, 4, 5, 10, 23],
                "130344293098466387895355614499420218910397298475011371433\
                 63028890275222221409",
            ),
        ];
        for (ins, want) in cases {
            let ins: Vec<Big> = ins.iter().map(|&v| n(v)).collect();
            assert_eq!(hash(&ins).to_dec(), want);
        }
        // research/facts.md section 6: Poseidon([1])
        assert_eq!(
            hash(&[n(1)]).to_dec(),
            "18586133768512220936620570745912940619677854269274689475585506\
             675881198879027"
        );
    }

    #[test]
    fn the_circuit_agrees_and_counts() {
        let mut b = Builder::new(clock254());
        let x = b.private("x", 1);
        let y = b.private("y", 2);
        let before = b.r1cs.rows.len();
        let h = in_circuit(&mut b, &[Sum::wire(x), Sum::wire(y)], "h");
        assert_eq!(b.values[h], hash(&[n(1), n(2)]));
        assert!(b.r1cs.failing(&b.values).is_empty());
        // 81 fifth powers × 3, and 64 × 3 + 1 stirs
        assert_eq!(b.r1cs.rows.len() - before, 243 + 193);
    }
}
