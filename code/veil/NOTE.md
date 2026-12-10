# veil, vendored (four modules)

This folder holds four modules of the crate `veil` 0.12.0 from the book "TLS
from Scratch in Rust" (by the same author), copied from that book's library as
the messenger book vendored it (`code/veil/` in "An Encrypted Messenger from
Scratch in Rust", which took it unchanged from the TLS book's repository at
commit 23e81a91b352, 2026-12-09). MIT licence, no dependencies.

Kept, byte for byte, with their tests:

- `src/sha256.rs`: SHA-256 (FIPS 180-4), for commitments, Fiat-Shamir and the
  Merkle tree's SHA-256 comparison;
- `src/bignum.rs`: whole numbers of any size (`Big`: add, sub, mul, divrem,
  modpow, hex and decimal), for BN254's 254-bit numbers until mum has its own
  fixed-size field arithmetic;
- `src/random.rs`: random bytes from the OS (`/dev/urandom`);
- `src/ct.rs`: the constant-time byte compare.

The only file changed is `src/lib.rs`, which declares just these four modules
(the TLS book's AES, GCM, HMAC, HKDF, X25519, RSA, ECDSA, X.509 and TLS
modules, its binaries and its examples are left out: mum does not use them).

Do not edit files here. Everything new (clock arithmetic, polynomials, curves,
pairings, Groth16, KZG, PLONK, Poseidon) is written in mum, in the chapter
that needs it. `Cargo.toml` takes edition, rust-version and licence from the
workspace (`code/Cargo.toml`), exactly as it did in the TLS book.
