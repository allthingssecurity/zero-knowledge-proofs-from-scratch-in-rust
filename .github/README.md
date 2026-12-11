# Zero-Knowledge Proofs from Scratch in Rust: the code

This is the code for the book **Zero-Knowledge Proofs from Scratch in Rust**. The book starts in a cave, with
Peggy proving she knows the way through a magic door without showing it, and ends with Mia proving she is over 18
from a signed ID card while showing nothing else. On the way it builds `mum`, a small zero-knowledge proof library
written from scratch: clock (field) arithmetic, polynomials, the BN254 curve and its pairing, Groth16, a
powers-of-tau ceremony, KZG commitments, PLONK, Poseidon, membership proofs, EdDSA on Baby Jubjub, and the age
proof. Every chapter also shows real failures (a forgotten row in a circuit, a leaked setup point, a careless
Fiat-Shamir hash) running against real verifiers.

mum is in `code/mum`, and `code/veil` holds the SHA-256 and big-number code from the book TLS from Scratch in Rust,
copied in unchanged. `code/referee` holds the tests that check mum against arkworks. Each chapter's code is a git
tag `chNN` (`ch01` to `ch16`), and each chapter has a folder `code/chNN-*` with a README, the chapter's answers,
`byhand.py` (every number the chapter works by hand, in plain Python) and a `run.sh` that rebuilds mum, repeats
every run in the chapter and checks the results. Every chapter ran on a Mac and on Linux; `results/raw/` holds the
outputs the book quotes.

## Getting started

What you need, on macOS or Linux (the book's "Before you start" section walks through each step from zero):

- **Build tools with a C linker**: on a Mac, Apple's Command Line Tools (`xcode-select --install`); on Ubuntu or
  Debian, `sudo apt install build-essential`. Rust needs the linker `cc` for every build.
- **git**: from the Command Line Tools on a Mac, `sudo apt install git` on Linux.
- **Rust through rustup** (https://rustup.rs): `code/rust-toolchain.toml` pins Rust 1.100.1, and rustup installs
  it the first time cargo runs in `code/`.
- **Node.js 18 or newer with npm, from chapter 4 on**: for the referees `code/lab/setup.sh` installs.

Then:

```
git clone https://github.com/allthingssecurity/zero-knowledge-proofs-from-scratch-in-rust
cd zero-knowledge-proofs-from-scratch-in-rust
git checkout ch01
cd code
cargo run -q --release -- cave
```

`code/rust-toolchain.toml` pins the Rust version, and rustup installs it the first time cargo runs. Chapters 1 to
3 need nothing else. From chapter 4 on, the outside referees (snarkjs, circom, circomlib, the Hermez
powers-of-tau files and the published BN254 test values) are installed into `code/lab/` only, at pinned versions
and checked against their hashes, by:

```
sh code/lab/setup.sh
```

It needs Node.js and npm. Each chapter's README lists what its commands need.

## A warning

mum was written to teach how zero-knowledge proofs work. It is slow on purpose (it adds one point at a time so you
can read it), it is not constant-time, and it has not been reviewed for security; chapter 16 shows the kinds of
mistakes that break real systems. Do not use it to protect anything real; use an audited library and have your
circuits reviewed.

## License

The code in this repository is under the MIT License (see `LICENSE`). The referees it runs (snarkjs, circom and
circomlib, all GPL-3.0) are downloaded by `code/lab/setup.sh` and are not part of this repository; the `.circom`
files here include circomlib's circuits by name and copy none of them. arkworks, used by `code/referee`, is under
MIT or Apache-2.0. The book's text is not part of this repository and is not covered by this license.
