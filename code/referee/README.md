# The referee

Tests that check mum against **arkworks** (the Rust zero-knowledge libraries:
`ark-bn254`, `ark-ec`, `ark-ff`, `ark-groth16`, `ark-poly`), one test file per
chapter that needs it (`tests/chNN_*.rs`). mum and arkworks exchange only bytes
and numbers (a point's coordinates, a proof's bytes, a pairing's value), never
shared Rust types.

This is a separate cargo workspace on purpose: arkworks is a dev-dependency
here and nowhere else, so building mum never fetches it and no mum build ever
contains it (`sh code/tools/mum-check.sh` checks that mum depends on nothing
but veil).

**Pinned:** arkworks 0.6.0, exact versions in `Cargo.toml` (`ark-bn254`,
`ark-ec`, `ark-ff`, `ark-groth16`, `ark-poly`, `ark-poly-commit`,
`ark-relations`, `ark-serialize`, `ark-snark`, `ark-std`), the same as
`ARKWORKS_VERSION` in `code/lab/env.sh`. `tests/lab_arkworks.rs` is the lab's
smoke test of arkworks itself: its pairing e(G1, G2) is not the identity and
is bilinear. The chapter tests: `tests/ch07_g1.rs` with chapter 7 (BN254's G1
points) and `tests/ch09_pairing.rs` with chapter 9 (G2, the floors and the
real pairing).

Build and run it into the project's ignored target folder:

    cd code/referee
    CARGO_TARGET_DIR=../target/referee nice -n 19 cargo test -j 2

or `sh code/tools/mum-check.sh --referee`.
