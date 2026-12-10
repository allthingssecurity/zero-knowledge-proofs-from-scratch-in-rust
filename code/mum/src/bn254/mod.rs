//! BN254's pairing, built floor by floor (chapter 9): numbers on the
//! p-hour clock (`fp`), two-part numbers (`fp2`), the second family of
//! points (`g2`), six-part and twelve-part numbers (`fp6`, `fp12`), the
//! Miller loop and the final power (`pairing`), and Ethereum's published
//! pairing check (`eip197`). G1 is chapter 7's `curve`.
//!
//! For learning only: not constant-time, not audited, never for real
//! secrets.

pub mod eip197;
pub mod fp;
pub mod fp12;
pub mod fp2;
pub mod fp6;
pub mod g2;
pub mod pairing;

#[cfg(test)]
mod tests;
