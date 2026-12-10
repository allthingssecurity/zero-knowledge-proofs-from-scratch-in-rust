//! Chapter 15: Mia's age proof. An issuer signs a credential, a short
//! list of numbers about Mia, with EdDSA-Poseidon (eddsa.rs); the circuit
//! checks that signature, that the birth date in it is before the cutoff,
//! that Mia holds the credential's secret, and it carries the door's
//! nonce. Built in three steps, as the chapter builds it:
//!
//!   1. the signature alone, on a public message M
//!   2. M = Poseidon(birthdate, nameHash, salt), signed; birthdate < cutoff
//!   3. M = Poseidon(birthdate, nameHash, salt, Poseidon(holderSecret)),
//!      signed; birthdate < cutoff; the door's nonce as a public number
//!
//! Public numbers, in circom's order: Ax, Ay, then M (step 1) or cutoff
//! (steps 2 and 3), then the nonce (step 3).

use crate::babyjub::{self as bj, Pt};
use crate::circuit::{Builder, clock254};
use crate::eddsa::{self, Signature};
use crate::poseidon;
use crate::r1cs::Sum;
use crate::toolbox::{add, bits, equal, is_zero, less_than, number, select};
use veil::bignum::Big;

/// What the issuer signs: four numbers, hashed into one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credential {
    /// YYYYMMDD: 20070314 is 14 March 2007
    pub birthdate: u64,
    /// Poseidon of the name, so the name itself is never a wire
    pub name_hash: Big,
    /// a random number, so nobody can test guesses against M
    pub salt: Big,
    /// Poseidon(holderSecret): the card names Mia's secret, not shows it
    pub holder_id: Big,
}

/// A name as a number: its bytes read as one big number (at most 31
/// bytes, so it stays below r), then hashed.
pub fn name_hash(name: &str) -> Big {
    let bytes = name.as_bytes();
    let bytes = &bytes[..bytes.len().min(31)];
    poseidon::hash(&[Big::from_be_bytes(bytes)])
}

pub fn holder_id(secret: &Big) -> Big {
    poseidon::hash(std::slice::from_ref(secret))
}

impl Credential {
    /// M, the one number the issuer signs.
    pub fn message(&self) -> Big {
        poseidon::hash(&[
            Big::from_u64(self.birthdate),
            self.name_hash.clone(),
            self.salt.clone(),
            self.holder_id.clone(),
        ])
    }

    /// Step 2's credential has no holder: three numbers.
    pub fn message3(&self) -> Big {
        poseidon::hash(&[
            Big::from_u64(self.birthdate),
            self.name_hash.clone(),
            self.salt.clone(),
        ])
    }
}

/// Everything Mia's phone holds, and the door's numbers.
#[derive(Clone, Debug)]
pub struct Wallet {
    pub card: Credential,
    pub sig: Signature,
    pub holder_secret: Big,
    pub issuer: Pt,
}

/// A point inside a circuit: two sums of wires.
#[derive(Clone, Debug)]
pub struct PtW {
    pub x: Sum,
    pub y: Sum,
}

impl PtW {
    fn wires(x: usize, y: usize) -> PtW {
        PtW {
            x: Sum::wire(x),
            y: Sum::wire(y),
        }
    }
    /// (0, 1), the starting point, as plain numbers.
    fn zero() -> PtW {
        PtW {
            x: Sum::default(),
            y: Sum::wire(0),
        }
    }
}

fn k() -> crate::clock::Clock {
    clock254()
}

fn scale(s: &Sum, c: &Big) -> Sum {
    let k = k();
    Sum(s.0.iter().map(|(w, v)| (*w, k.mul(v, c))).collect())
}

fn lin(terms: &[(&Sum, Big)]) -> Sum {
    let mut out = Sum::default();
    for (s, c) in terms {
        out = add(&out, &scale(s, c));
    }
    out
}

fn neg(c: u64) -> Big {
    k().sub(&Big::zero(), &Big::from_u64(c))
}

fn one() -> Big {
    Big::from_u64(1)
}

/// A new wire holding top / bottom, and the row wire * bottom = top.
fn quotient(b: &mut Builder, top: &Sum, bottom: &Sum, name: &str) -> usize {
    let v = k()
        .div(&b.value(top), &b.value(bottom))
        .expect("1 ± d·t is never 0");
    let w = b.private_big(name, v);
    b.require(&Sum::wire(w), bottom, top, name);
    w
}

/// P + Q for two points on wires: ERC-2494's addition as 6 rows.
///   beta = x1·y2, gamma = y1·x2, delta = (y1 - a·x1)·(x2 + y2),
///   tau = beta·gamma, x3·(1 + d·tau) = beta + gamma,
///   y3·(1 - d·tau) = delta + a·beta - gamma
pub fn add_rows(b: &mut Builder, p: &PtW, q: &PtW, name: &str) -> PtW {
    let a = Big::from_u64(bj::A);
    let d = Big::from_u64(bj::D);
    let beta = Sum::wire(b.mul(&p.x, &q.y, &format!("{name}.beta"), "x1·y2"));
    let gamma = Sum::wire(b.mul(&p.y, &q.x, &format!("{name}.gamma"), "y1·x2"));
    let left = lin(&[(&p.y, one()), (&p.x, neg(bj::A))]);
    let right = add(&q.x, &q.y);
    let delta = Sum::wire(b.mul(&left, &right, &format!("{name}.delta"), ""));
    let tau = Sum::wire(b.mul(&beta, &gamma, &format!("{name}.tau"), ""));
    let one_w = Sum::wire(0);
    let top_x = add(&beta, &gamma);
    let bottom_x = lin(&[(&one_w, one()), (&tau, d.clone())]);
    let x3 = quotient(b, &top_x, &bottom_x, &format!("{name}.x"));
    let top_y = lin(&[(&delta, one()), (&beta, a), (&gamma, neg(1))]);
    let bottom_y = lin(&[(&one_w, one()), (&tau, k().sub(&Big::zero(), &d))]);
    let y3 = quotient(b, &top_y, &bottom_y, &format!("{name}.y"));
    PtW::wires(x3, y3)
}

/// P + C for a point C known in advance: x2 and y2 are plain numbers, so
/// beta, gamma and delta are sums and cost nothing. 3 rows.
pub fn add_fixed_rows(b: &mut Builder, p: &PtW, c: &Pt, name: &str) -> PtW {
    let k = k();
    let (cx, cy) = (&c.x, &c.y);
    let d = Big::from_u64(bj::D);
    let m = Sum::wire(b.mul(&p.x, &p.y, &format!("{name}.xy"), "x1·y1"));
    let dt = k.mul(&d, &k.mul(cx, cy)); // d·x2·y2, a plain number
    let one_w = Sum::wire(0);
    let top_x = lin(&[(&p.x, cy.clone()), (&p.y, cx.clone())]);
    let bottom_x = lin(&[(&one_w, one()), (&m, dt.clone())]);
    let x3 = quotient(b, &top_x, &bottom_x, &format!("{name}.x"));
    let ax = k.mul(&Big::from_u64(bj::A), cx);
    let top_y = lin(&[(&p.y, cy.clone()), (&p.x, k.sub(&Big::zero(), &ax))]);
    let bottom_y = lin(&[(&one_w, one()), (&m, k.sub(&Big::zero(), &dt))]);
    let y3 = quotient(b, &top_y, &bottom_y, &format!("{name}.y"));
    PtW::wires(x3, y3)
}

/// "If bit then P else Q", one select row per coordinate.
fn choose(b: &mut Builder, bit: usize, p: &PtW, q: &PtW, name: &str) -> PtW {
    let c = Sum::wire(bit);
    let x = select(b, &c, &p.x, &q.x, &format!("{name}.x"));
    let y = select(b, &c, &p.y, &q.y, &format!("{name}.y"));
    PtW::wires(x, y)
}

/// "The 254 bits of h, read as a number, are below r": without it, h and
/// h + r would both pass the bit rows (chapter 5's wrap, at the very top
/// of the clock). Split the bits into two halves of 127 and compare each
/// half with r's: high below, or high equal and low below.
fn below_r(b: &mut Builder, bitw: &[usize], name: &str) {
    let r = &k().n;
    let half = |from: usize| {
        let mut s = Sum::default();
        let mut w = one();
        for &bit in &bitw[from..from + 127] {
            s.0.push((bit, w.clone()));
            w = w.add(&w);
        }
        s
    };
    let (lo, hi) = (half(0), half(127));
    let two127 = (0..127).fold(one(), |p, _| p.add(&p));
    let (r_hi, r_lo) = r.divrem(&two127).expect("2^127 is not 0");
    let r_hi = Sum(vec![(0, r_hi)]);
    let r_lo = Sum(vec![(0, r_lo)]);
    let hi_lt = less_than(b, &hi, &r_hi, 127, &format!("{name}.hi"));
    let lo_lt = less_than(b, &lo, &r_lo, 127, &format!("{name}.lo"));
    let diff = lin(&[(&hi, one()), (&r_hi, neg(1))]);
    let same = Sum::wire(is_zero(b, &diff, &format!("{name}.same")));
    let both = b.mul(&same, &lo_lt, &format!("{name}.both"), "");
    let either = add(&hi_lt, &Sum::wire(both));
    equal(b, &either, &number(b, 1), &format!("{name} is below r"));
}

/// The rows that check [S]B8 = R8 + [8·h]A, h = Poseidon(R8, A, M), as
/// circomlib's EdDSAPoseidonVerifier does: S below l, h's bits unique,
/// 8·A not the starting point.
pub fn signature_rows(b: &mut Builder, a: &PtW, r8: &PtW, s: &Sum, m: &Sum) {
    // [S]B8: S's 251 bits pick which of the fixed 2^i·B8 to add
    let s_bits = bits(b, s, 251, "S");
    let l = Sum(vec![(0, bj::l().clone())]);
    let s_lt_l = less_than(b, s, &l, 251, "S<l");
    equal(b, &s_lt_l, &number(b, 1), "S is below l");
    let mut left = PtW::zero();
    for (i, (&bit, c)) in s_bits.iter().zip(bj::b8_doublings()).enumerate() {
        let tried = add_fixed_rows(b, &left, c, &format!("SB8.{i}+"));
        left = choose(b, bit, &tried, &left, &format!("SB8.{i}"));
    }
    // 8·A: three doublings
    let mut a8 = a.clone();
    for i in 0..3 {
        a8 = add_rows(b, &a8, &a8, &format!("A.dbl{i}"));
    }
    b.not_zero(&a8.x, "8A.x.inv", "8A is not the starting point");
    // h, and its 254 bits, unique
    let hin = [&r8.x, &r8.y, &a.x, &a.y, m].map(|s| (*s).clone());
    let h = Sum::wire(poseidon::in_circuit(b, &hin, "h"));
    let h_bits = bits(b, &h, 254, "h");
    below_r(b, &h_bits, "h");
    // [h](8A): double the base at every bit, add it when the bit is 1
    let mut acc = PtW::zero();
    let mut base = a8;
    for (i, &bit) in h_bits.iter().enumerate() {
        let tried = add_rows(b, &acc, &base, &format!("h8A.{i}+"));
        acc = choose(b, bit, &tried, &acc, &format!("h8A.{i}"));
        if i + 1 < h_bits.len() {
            base = add_rows(b, &base, &base, &format!("h8A.base{i}"));
        }
    }
    let right = add_rows(b, r8, &acc, "R8+h8A");
    equal(b, &left.x, &right.x, "SB8 = R8 + h8A (x)");
    equal(b, &left.y, &right.y, "SB8 = R8 + h8A (y)");
}

/// The circuit's numbers, before any wire.
#[derive(Clone, Debug)]
pub struct Inputs {
    pub issuer: Pt,
    pub cutoff: u64,
    pub nonce: Big,
    pub card: Credential,
    pub holder_secret: Big,
    pub sig: Signature,
    /// step 1 only: the message, public
    pub m: Big,
}

fn private_pt(b: &mut Builder, p: &Pt, name: &str) -> PtW {
    let x = b.private_big(&format!("{name}x"), p.x.clone());
    let y = b.private_big(&format!("{name}y"), p.y.clone());
    PtW::wires(x, y)
}

/// The date gadget of chapter 5 (`claims::born_before`), on this circuit's
/// wires: the date's 32 bits, then less-than, then "the answer is 1".
fn born_before(b: &mut Builder, date: &Sum, cutoff: &Sum) {
    bits(b, date, 32, "date");
    let before = less_than(b, date, cutoff, 32, "d");
    equal(b, &before, &number(b, 1), "date < cutoff");
}

/// The circuit of step 1, 2 or 3, with every wire's value.
pub fn circuit(step: u8, v: &Inputs) -> Builder {
    let mut b = Builder::new(clock254());
    let ax = b.public_big("Ax", v.issuer.x.clone());
    let ay = b.public_big("Ay", v.issuer.y.clone());
    let a = PtW::wires(ax, ay);
    if step == 1 {
        let m = Sum::wire(b.public_big("M", v.m.clone()));
        let r8 = private_pt(&mut b, &v.sig.r8, "R8");
        let s = Sum::wire(b.private_big("S", v.sig.s.clone()));
        signature_rows(&mut b, &a, &r8, &s, &m);
        return b;
    }
    let cutoff = Sum::wire(b.public("cutoff", v.cutoff));
    let nonce = (step == 3).then(|| b.public_big("nonce", v.nonce.clone()));
    let date = Sum::wire(b.private("birthdate", v.card.birthdate));
    let name = Sum::wire(b.private_big("nameHash", v.card.name_hash.clone()));
    let salt = Sum::wire(b.private_big("salt", v.card.salt.clone()));
    let mut fields = vec![date.clone(), name, salt];
    if step == 3 {
        let secret = b.private_big("holderSecret", v.holder_secret.clone());
        let id = poseidon::in_circuit(&mut b, &[Sum::wire(secret)], "holder");
        fields.push(Sum::wire(id));
    }
    let r8 = private_pt(&mut b, &v.sig.r8, "R8");
    let s = Sum::wire(b.private_big("S", v.sig.s.clone()));
    let m = Sum::wire(poseidon::in_circuit(&mut b, &fields, "M"));
    signature_rows(&mut b, &a, &r8, &s, &m);
    born_before(&mut b, &date, &cutoff);
    if let Some(nonce) = nonce {
        let n = Sum::wire(nonce);
        b.mul(&n, &n, "nonce^2", "the door's nonce, in a row");
    }
    b
}

/// The public numbers a proof of step 3 carries: Ax, Ay, cutoff, nonce.
pub fn public3(issuer: &Pt, cutoff: u64, nonce: &Big) -> Vec<Big> {
    vec![
        issuer.x.clone(),
        issuer.y.clone(),
        Big::from_u64(cutoff),
        nonce.clone(),
    ]
}

/// What the door decides before it looks at the proof's points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Ok,
    WrongIssuer,
    WrongCutoff,
    StaleNonce,
}

impl Screen {
    pub fn says(self) -> &'static str {
        match self {
            Screen::Ok => "issuer, cutoff and nonce are the door's",
            Screen::WrongIssuer => "refused: not an issuer this door trusts",
            Screen::WrongCutoff => "refused: not today's cutoff",
            Screen::StaleNonce => "refused: not the nonce this door just gave",
        }
    }
}

/// The door: the issuer key it trusts, today's cutoff, and the nonce it
/// handed out a moment ago (used once).
pub struct Door {
    pub issuer: Pt,
    pub cutoff: u64,
    pub nonce: Big,
}

impl Door {
    pub fn screen(&self, public: &[Big]) -> Screen {
        let issuer = [&self.issuer.x, &self.issuer.y];
        if public.len() != 4 || public[..2] != issuer.map(Big::clone) {
            Screen::WrongIssuer
        } else if public[2] != Big::from_u64(self.cutoff) {
            Screen::WrongCutoff
        } else if public[3] != self.nonce {
            Screen::StaleNonce
        } else {
            Screen::Ok
        }
    }
}

/// The issuer signs a card (step 3's M).
pub fn issue(issuer_secret: &Big, card: &Credential) -> Signature {
    eddsa::sign(issuer_secret, &card.message())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mia() -> Inputs {
        let issuer_secret = Big::from_u64(20261210);
        let secret = Big::from_u64(4242);
        let card = Credential {
            birthdate: 20070314,
            name_hash: name_hash("Mia"),
            salt: Big::from_u64(777),
            holder_id: holder_id(&secret),
        };
        let sig = issue(&issuer_secret, &card);
        Inputs {
            issuer: eddsa::public_key(&issuer_secret),
            cutoff: 20081211,
            nonce: Big::from_u64(5),
            m: card.message(),
            card,
            holder_secret: secret,
            sig,
        }
    }

    #[test]
    fn poseidon_three_and_four_inputs_match_circomlibjs() {
        // circomlibjs 0.1.7, poseidon([1, 2, 3]) and poseidon([1, 2, 3, 4])
        let n = |v| Big::from_u64(v);
        assert_eq!(
            poseidon::hash(&[n(1), n(2), n(3)]).to_dec(),
            "6542985608222806190361240322586112750744169038454362455181422\
             643027100751666"
        );
        assert_eq!(
            poseidon::hash(&[n(1), n(2), n(3), n(4)]).to_dec(),
            "1882138315726979379543845568149524603640268700166567061875426\
             3018637548127333"
        );
    }

    #[test]
    fn mias_proof_holds_and_cheats_fail() {
        let v = mia();
        let b = circuit(3, &v);
        assert!(b.r1cs.failing(&b.values).is_empty());
        // too young
        let mut young = v.clone();
        young.card.birthdate = 20090302;
        young.sig = issue(&Big::from_u64(20261210), &young.card);
        let b = circuit(3, &young);
        assert_eq!(b.r1cs.failing(&b.values).len(), 1);
        // edited date, old signature
        let mut edited = young.clone();
        edited.card.birthdate = 20070302;
        let b = circuit(3, &edited);
        assert!(!b.r1cs.failing(&b.values).is_empty());
        // someone else's secret
        let mut thief = v.clone();
        thief.holder_secret = Big::from_u64(99);
        let b = circuit(3, &thief);
        assert!(!b.r1cs.failing(&b.values).is_empty());
    }
}
