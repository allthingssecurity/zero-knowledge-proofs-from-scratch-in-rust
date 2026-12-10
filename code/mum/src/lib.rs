//! mum: zero-knowledge proofs built from scratch, one chapter at a time.
//! "Keep mum": Peggy proves she knows something without telling it.
//!
//! For learning only: not constant-time, not audited, never for real
//! secrets.

#![forbid(unsafe_code)]

pub mod age;
pub mod babyjub;
pub mod bn254;
pub mod cards;
pub mod cave;
pub mod ceremony;
pub mod circom;
pub mod circuit;
pub mod claims;
pub mod clock;
pub mod colouring;
pub mod commit;
pub mod curve;
pub mod eddsa;
pub mod eip196;
pub mod flaws;
pub mod groth16;
pub mod json;
pub mod keyfiles;
pub mod kzg;
pub mod login;
pub mod merkle;
pub mod phase2;
pub mod plonk;
pub mod poll;
pub mod poly;
pub mod poseidon;
pub mod ptau;
pub mod qap;
pub mod r1cs;
pub mod schnorr;
pub mod seeded;
pub mod sudoku;
pub mod toolbox;
pub mod toypairing;

/// The library's version: `0.N.0` at the tag `chNN`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
