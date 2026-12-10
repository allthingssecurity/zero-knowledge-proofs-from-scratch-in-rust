//! Schnorr's proof that Peggy knows x with y = g^x, without telling x
//! (Claus Schnorr, CRYPTO '89; written down for the web as RFC 8235).
//! Three moves: Peggy sends t = g^r, Victor sends c, Peggy sends
//! s = r + c·x; Victor checks g^s = t·y^c. Then Fiat-Shamir: a hash of
//! everything said so far plays Victor, and the proof is one message.

use crate::clock::Setting;
use crate::seeded::Seeded;
use veil::bignum::Big;
use veil::sha256::Sha256;

/// Move 1: Peggy's nonce r stays with her; she sends t = g^r.
pub fn commit(set: &Setting, r: &Big) -> Big {
    set.g_to(r)
}

/// Move 3: s = r + c·x, counted in steps (on the clock of q hours).
pub fn respond(set: &Setting, x: &Big, r: &Big, c: &Big) -> Big {
    let st = &set.steps;
    st.add(r, &st.mul(c, x))
}

/// Victor's check: g^s = t·y^c. Before it, y must be on g's walk and s
/// a number of steps (RFC 8235, section 2.2). t needs no check of its own:
/// if the equation holds, t = g^s / y^c is on the walk too.
pub fn check(set: &Setting, y: &Big, t: &Big, c: &Big, s: &Big) -> bool {
    if !set.on_walk(y) || *s >= set.steps.n {
        return false;
    }
    let h = &set.hours;
    set.g_to(s) == h.mul(t, &h.pow(y, c))
}

/// Rewinding: two answers to the same t give x away.
/// s1 - s2 = (r + c1·x) - (r + c2·x) = (c1 - c2)·x, so
/// x = (s1 - s2) / (c1 - c2), on the clock of steps.
pub fn extract(set: &Setting, a: (&Big, &Big), b: (&Big, &Big)) -> Option<Big> {
    let st = &set.steps;
    st.div(&st.sub(a.1, b.1), &st.sub(a.0, b.0))
}

/// The simulator: no x, so choose the challenge and the answer first and
/// work backwards to the opening move: t = g^s / y^c. Dividing by y^c is
/// walking c steps back, which is q - c steps forward.
pub fn simulate(set: &Setting, y: &Big, c: &Big, s: &Big) -> Big {
    let back = set.steps.sub(&Big::zero(), c);
    set.hours.mul(&set.g_to(s), &set.hours.pow(y, &back))
}

/// What the hash that plays Victor is fed. The first two are the broken
/// attempts of section 3.8; `Everything` is RFC 8235's c = H(g, t, y,
/// who, context).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hashing {
    Nothing,
    OnlyT,
    Everything,
}

/// The public facts a proof is about, besides y: who is proving (a user
/// name) and the context (in the login, the server's session number).
pub struct About<'a> {
    pub y: &'a Big,
    pub who: &'a [u8],
    pub context: &'a [u8],
}

/// Victor's challenge, from a hash. Each item goes in with its length in
/// front (4 bytes), so two different lists can never hash as the same
/// bytes (RFC 8235, section 2.3). SHA-256 gives 256 bits; on a clock with
/// fewer steps we take the remainder.
pub fn challenge(set: &Setting, how: Hashing, t: &Big, about: &About) -> Big {
    let mut h = Sha256::new();
    let mut item = |bytes: &[u8]| {
        h.update(&(bytes.len() as u32).to_be_bytes());
        h.update(bytes);
    };
    match how {
        Hashing::Nothing => {}
        Hashing::OnlyT => item(&set.hour_bytes(t)),
        Hashing::Everything => {
            item(&set.hour_bytes(&set.g));
            item(&set.hour_bytes(t));
            item(&set.hour_bytes(about.y));
            item(about.who);
            item(about.context);
        }
    }
    let c = Big::from_be_bytes(&h.finish());
    if c < set.steps.n {
        c
    } else {
        set.steps.hour(&c)
    }
}

/// A one-message proof: Peggy's opening move and her answer. Victor
/// recomputes c himself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    pub t: Big,
    pub s: Big,
}

/// Peggy, alone: the three moves with a hash in Victor's place.
pub fn prove(set: &Setting, x: &Big, r: &Big, about: &About) -> Proof {
    let t = commit(set, r);
    let c = challenge(set, Hashing::Everything, &t, about);
    let s = respond(set, x, r, &c);
    Proof { t, s }
}

/// Anyone: recompute the challenge, then Victor's check. `how` is there
/// for the broken attempts; the right choice is `Hashing::Everything`.
pub fn verify(set: &Setting, how: Hashing, p: &Proof, about: &About) -> bool {
    let c = challenge(set, how, &p.t, about);
    check(set, about.y, &p.t, &c, &p.s)
}

impl Proof {
    /// t, then s, each at its full width: 256 + 256 bytes on RFC 7919's
    /// clock.
    pub fn to_bytes(&self, set: &Setting) -> Vec<u8> {
        let mut out = set.hour_bytes(&self.t);
        out.extend(set.step_bytes(&self.s));
        out
    }

    /// The reverse of `to_bytes`; `None` if the length is wrong.
    pub fn from_bytes(set: &Setting, bytes: &[u8]) -> Option<Proof> {
        let n = set.hours.n.bits().div_ceil(8);
        if bytes.len() != n + set.steps.n.bits().div_ceil(8) {
            return None;
        }
        Some(Proof {
            t: Big::from_be_bytes(&bytes[..n]),
            s: Big::from_be_bytes(&bytes[n..]),
        })
    }
}

/// The short form (RFC 8235, section 4): send c instead of t. Victor
/// rebuilds t = g^s / y^c and checks that hashing it gives c back.
pub fn verify_short(set: &Setting, c: &Big, s: &Big, about: &About) -> bool {
    if !set.on_walk(about.y) || *s >= set.steps.n {
        return false;
    }
    let t = simulate(set, about.y, c, s);
    challenge(set, Hashing::Everything, &t, about) == *c
}

/// A nonce from seeded coins, so the book's runs repeat exactly: 64 bits
/// more than q has, then the remainder, so every number of steps is about
/// equally likely. Whoever knows the seed knows r, and with r, x
/// (x = (s - r) / c): fine for the book, never for a secret.
pub fn seeded_nonce(set: &Setting, coins: &mut Seeded) -> Big {
    let words = set.steps.n.bits().div_ceil(64) + 1;
    let limbs = (0..words).map(|_| coins.next_u64()).collect();
    set.steps.hour(&Big::from_limbs(limbs))
}

/// A nonce nobody can predict, from the operating system through veil.
pub fn fresh_nonce(set: &Setting) -> std::io::Result<Big> {
    let len = set.steps.n.bits().div_ceil(8) + 8;
    let bytes = veil::random::random_bytes(len)?;
    Ok(set.steps.hour(&Big::from_be_bytes(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn by_hand_on_the_23_hour_clock() {
        // Section 3.4: x = 7, y = 13, r = 5, t = 9, c = 3, s = 4.
        let set = Setting::tiny();
        let (x, r) = (n(7), n(5));
        let y = set.g_to(&x);
        assert_eq!(y, n(13));
        let t = commit(&set, &r);
        assert_eq!(t, n(9));
        let s = respond(&set, &x, &r, &n(3));
        assert_eq!(s, n(4));
        assert!(check(&set, &y, &t, &n(3), &s));
        assert!(!check(&set, &y, &t, &n(3), &n(5)));
        // Section 3.5: a second challenge to the same t gives x away.
        let s2 = respond(&set, &x, &r, &n(8));
        assert_eq!(s2, n(6));
        assert_eq!(extract(&set, (&n(8), &s2), (&n(3), &s)), Some(x));
        // Section 3.6: the simulator's (t, c, s) = (16, 6, 2) passes.
        let fake = simulate(&set, &y, &n(6), &n(2));
        assert_eq!(fake, n(16));
        assert!(check(&set, &y, &fake, &n(6), &n(2)));
    }

    #[test]
    fn real_and_simulated_triples_are_the_same_121() {
        let set = Setting::tiny();
        let y = set.g_to(&n(7));
        let (mut real, mut fake) = (Vec::new(), Vec::new());
        for a in 0..11 {
            for c in 0..11 {
                let t = commit(&set, &n(a));
                real.push((t.clone(), c, respond(&set, &n(7), &n(a), &n(c))));
                fake.push((simulate(&set, &y, &n(c), &n(a)), c, n(a)));
            }
        }
        let key = |v: &(Big, u64, Big)| (v.0.to_dec(), v.1, v.2.to_dec());
        real.sort_by_key(key);
        fake.sort_by_key(key);
        assert_eq!(real, fake);
    }

    #[test]
    fn one_message_at_real_size() {
        let set = Setting::ffdhe2048();
        let mut coins = Seeded::new(1);
        let x = seeded_nonce(&set, &mut coins);
        let y = set.g_to(&x);
        let about = About {
            y: &y,
            who: b"peggy",
            context: b"session 1",
        };
        let r = seeded_nonce(&set, &mut coins);
        let p = prove(&set, &x, &r, &about);
        assert!(verify(&set, Hashing::Everything, &p, &about));
        let bytes = p.to_bytes(&set);
        assert_eq!(bytes.len(), 512);
        assert_eq!(Proof::from_bytes(&set, &bytes), Some(p.clone()));
        let c = challenge(&set, Hashing::Everything, &p.t, &about);
        assert!(verify_short(&set, &c, &p.s, &about));
        let other = About {
            context: b"session 2",
            ..about
        };
        assert!(!verify(&set, Hashing::Everything, &p, &other));
    }
}
