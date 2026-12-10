//! The ground floor: numbers on BN254's clock of p hours (chapter 7's p),
//! the same arithmetic as chapter 3's `Clock`, with p fixed once so that
//! the floors above can write `a.mul(&b)` instead of passing the clock
//! around. Hours are veil's `Big`.
//!
//! For learning: not constant-time. Never for real secrets.

use crate::curve::BN254_P;
use std::sync::OnceLock;
use veil::bignum::Big;

/// p, read once from chapter 7's constant.
pub fn p() -> &'static Big {
    static P: OnceLock<Big> = OnceLock::new();
    P.get_or_init(|| Big::parse(BN254_P).expect("p is decimal"))
}

/// One hour of the p-hour clock, always below p.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fp(pub Big);

impl Fp {
    /// Any whole number, brought onto the clock.
    pub fn new(n: Big) -> Fp {
        Fp(n.rem(p()).expect("p is not 0"))
    }

    pub fn from_u64(n: u64) -> Fp {
        Fp::new(Big::from_u64(n))
    }

    /// A decimal number, brought onto the clock.
    pub fn dec(s: &str) -> Fp {
        Fp::new(Big::parse(s).expect("a decimal number"))
    }

    pub fn zero() -> Fp {
        Fp(Big::zero())
    }

    pub fn one() -> Fp {
        Fp::from_u64(1)
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    /// a + b: both are below p, so the sum is below 2p, and taking p away
    /// once is enough.
    pub fn add(&self, o: &Fp) -> Fp {
        let s = self.0.add(&o.0);
        if s >= *p() {
            Fp(s.sub(p()).expect("s is at least p"))
        } else {
            Fp(s)
        }
    }

    /// a - b: walk b hours back from a; add p first if b is bigger.
    pub fn sub(&self, o: &Fp) -> Fp {
        if self.0 >= o.0 {
            Fp(self.0.sub(&o.0).expect("a is at least b"))
        } else {
            Fp(self.0.add(p()).sub(&o.0).expect("a + p is more than b"))
        }
    }

    pub fn neg(&self) -> Fp {
        Fp::zero().sub(self)
    }

    pub fn mul(&self, o: &Fp) -> Fp {
        Fp::new(self.0.mul(&o.0))
    }

    pub fn square(&self) -> Fp {
        self.mul(self)
    }

    /// a^e, by veil's square-and-multiply.
    pub fn pow(&self, e: &Big) -> Fp {
        Fp(self.0.modpow(e, p()).expect("p is not 0"))
    }

    /// One over a: a^(p - 2), chapter 3's Fermat trick. None for 0.
    pub fn inv(&self) -> Option<Fp> {
        if self.is_zero() {
            return None;
        }
        Some(self.pow(&p().sub(&Big::from_u64(2)).expect("p > 2")))
    }

    pub fn to_dec(&self) -> String {
        self.0.to_dec()
    }

    /// 32 bytes, most significant first (EIP-196 and EIP-197).
    pub fn to_bytes(&self) -> [u8; 32] {
        let v = self.0.to_be_bytes(32).expect("below p fits 32 bytes");
        v.try_into().expect("32 bytes")
    }

    /// 32 bytes, most significant first; refused if not below p.
    pub fn from_bytes(b: &[u8]) -> Result<Fp, String> {
        let n = Big::from_be_bytes(b);
        if n >= *p() {
            return Err("a coordinate is not below p".into());
        }
        Ok(Fp(n))
    }
}
