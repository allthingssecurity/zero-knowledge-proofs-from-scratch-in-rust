# Settings shared by the lab scripts and the chapters' run.sh files. Every
# value can be overridden from the environment, so you never need to edit this
# file:
#   BOX_MEMORY=6 ./linux-box.sh create
# Nothing here is secret. Chapter 1 needs none of this (WRITERS.md): a reader
# there has only Rust and a terminal.

# The book's root, whichever folder a script is called from (code/lab/,
# code/tools/ or code/chNN-slug/: all two levels below the root).
# bash sets BASH_SOURCE when sourced; zsh sets $0 to the sourced file.
_env_here=${BASH_SOURCE:-$0}
BOOK=${BOOK:-$(cd "$(dirname "$_env_here")/../.." && pwd)}
CODE=${CODE:-$BOOK/code}
RESULTS=${RESULTS:-$BOOK/results}
CACHE=${CACHE:-$BOOK/code/lab/cache}     # downloaded files: test vectors, .ptau (not in git)
OUT=${OUT:-$BOOK/code/lab/out}           # scratch files made by run.sh (not in git)
# A writer's git worktree has no downloads of its own (bin/, node/'s
# node_modules/, ptau/): _lab NAME then names the main checkout's lab folder.
# In a normal checkout it always answers $BOOK/code/lab.
_lab() {
  if [ ! -e "$BOOK/code/lab/$1" ]; then
    _git_common=$(git -C "$BOOK" rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)
    _main_lab=${_git_common%/.git}/code/lab
    if [ -n "$_git_common" ] && [ -e "$_main_lab/$1" ]; then echo "$_main_lab"; return; fi
  fi
  echo "$BOOK/code/lab"
}

# --- Pinned versions ---
# Mac values from results/raw/lab-probe-mac.txt (the lab probe, run once
# research/facts.md lands). Fill them in from that file, never from memory,
# and quote the same versions in "Tested on". Empty means "not probed yet".
RUST=${RUST:-1.100.1}                    # same as code/rust-toolchain.toml (stable)
LIMA_VERSION=${LIMA_VERSION:-2.2.0}      # limactl --version on the Mac (2026-12-10)
PYTHON_MIN=${PYTHON_MIN:-3.10}           # python3 for byhand.py (standard library only)

# --- The referees ---
# All installed by `sh code/lab/setup.sh` into code/lab/ only (never
# globally), each download checked by SHA-256; versions from research/facts.md
# (§1, §2, §5, §6) and results/raw/lab-probe-mac.txt (`sh code/lab/probe.sh`).
LAB_BIN=${LAB_BIN:-$(_lab bin)/bin}   # circom, anvil, cast (not in git)
# snarkjs (iden3, JavaScript, GPL-3.0): Groth16 and PLONK prover and verifier
# for BN254, and the reader of .r1cs, .wtns, .zkey and .ptau files. With
# circomlib and solc-js in a local npm prefix (code/lab/node/: package.json,
# package-lock.json and .npmrc in git, node_modules/ not), installed with
# `npm ci` from the lockfile, which pins every package by its sha512.
SNARKJS_VERSION=${SNARKJS_VERSION:-0.7.6}
NODE_PREFIX=${NODE_PREFIX:-$(_lab node/node_modules)/node}
SNARKJS=${SNARKJS:-$NODE_PREFIX/node_modules/.bin/snarkjs}
# snarkjs declares no minimum Node.js; its strictest dependency
# (@noble/hashes) asks for 16 or newer. Run on 18.19.1 (Ubuntu 24.04's apt
# version) and 22 (lab probe), so 18 is the floor the book states.
NODE_MIN=${NODE_MIN:-18}                 # major version
NODE_VERSION_MAC=${NODE_VERSION_MAC:-v22.16.0}   # nvm on the Mac (lab probe)
NODE_VERSION_LINUX=${NODE_VERSION_LINUX:-v18.19.1}   # apt's nodejs on Ubuntu 24.04 (linux-box.sh create, 2026-12-10)
# circom (iden3, Rust, GPL-3.0): compiles a circuit to R1CS. The release
# binary on Apple silicon (the asset named macos-amd64 is really arm64) and on
# Linux x86_64; built with cargo from the tag on Linux arm64 and Intel Macs.
CIRCOM_REPO=${CIRCOM_REPO:-https://github.com/iden3/circom}
CIRCOM_VERSION=${CIRCOM_VERSION:-v2.2.3}
CIRCOM_SHA256_MACOS_ARM64=${CIRCOM_SHA256_MACOS_ARM64:-e006332b3fe225f11c3b87bd2debbf5d7f568d6efbde25e5a6a12cd6988c8ecb}
CIRCOM_SHA256_LINUX_AMD64=${CIRCOM_SHA256_LINUX_AMD64:-85342c7ff332d948df7c0c50ecf201e6129349aef550ce873f3c811b79fe53a3}
# circomlib (GPL-3.0): the standard circuits (Poseidon, comparators, Merkle
# helpers), from npm at this version (its include path for circom:
# -l "$CIRCOMLIB/circuits").
CIRCOMLIB_REPO=${CIRCOMLIB_REPO:-https://github.com/iden3/circomlib}
CIRCOMLIB_VERSION=${CIRCOMLIB_VERSION:-2.0.5}
CIRCOMLIB=${CIRCOMLIB:-$NODE_PREFIX/node_modules/circomlib}
# solc-js compiles the Solidity verifiers snarkjs exports. Pinned to 0.8.x:
# their pragma is `>=0.7.0 <0.9.0`, so solc 0.9 refuses them.
SOLC_VERSION=${SOLC_VERSION:-0.8.39}
SOLC_JS=${SOLC_JS:-$BOOK/code/lab/solc.cjs}   # node "$SOLC_JS" File.sol Contract
# arkworks (MIT OR Apache-2.0): BN254, pairings, Groth16 and KZG in Rust;
# dev-dependencies of code/referee only (never of mum), pinned there with
# exact versions (=0.6.0): ark-bn254, ark-ec, ark-ff, ark-groth16, ark-poly,
# ark-poly-commit, ark-serialize, ark-relations, ark-std.
ARKWORKS_VERSION=${ARKWORKS_VERSION:-0.6.0}
# The referee builds into the project's ignored target folder.
REFEREE_TARGET=${REFEREE_TARGET:-$BOOK/code/target/referee}
# A local Ethereum chain (no network, no money) to run the verifier contracts
# snarkjs exports: foundry's anvil, with cast to deploy and call. MIT/Apache.
EVM_TOOL=${EVM_TOOL:-anvil}
EVM_VERSION=${EVM_VERSION:-1.10.1}
FOUNDRY_VERSION=${FOUNDRY_VERSION:-$EVM_VERSION}
FOUNDRY_URL=${FOUNDRY_URL:-https://github.com/foundry-rs/foundry/releases/download/v$FOUNDRY_VERSION}
FOUNDRY_SHA256_DARWIN_ARM64=${FOUNDRY_SHA256_DARWIN_ARM64:-c9b7a341c64bc707d61b020f22370060640a904c6e84324881b3f9fb434b9f88}
FOUNDRY_SHA256_DARWIN_AMD64=${FOUNDRY_SHA256_DARWIN_AMD64:-5d03bb4789491171a6ad67db8283cc613cbff5710dceb1a973c2fc62a82422b7}
FOUNDRY_SHA256_LINUX_ARM64=${FOUNDRY_SHA256_LINUX_ARM64:-a040ac0f6ec0953ede57a7a130d46b43f185a5167feb69856e37ef03710b230d}
FOUNDRY_SHA256_LINUX_AMD64=${FOUNDRY_SHA256_LINUX_AMD64:-577ba5548f74748c7e75bd324a98084b8812b1a34001b5c9527c832975ad06bc}
EVM_PORT=${EVM_PORT:-8599}               # 127.0.0.1 only; the book keeps this port
EVM_RPC=${EVM_RPC:-http://127.0.0.1:$EVM_PORT}

# The lab's tools come first on PATH, so `snarkjs`, `circom`, `anvil` and
# `cast` are the pinned ones.
case ":$PATH:" in
  *":$LAB_BIN:"*) ;;
  *) PATH=$LAB_BIN:$NODE_PREFIX/node_modules/.bin:$PATH; export PATH ;;
esac
CIRCOM=${CIRCOM:-$(command -v circom || echo circom)}

# --- Test values and files: the official sources (research/facts.md) ---
# BN254 (alt_bn128) addition, scalar multiplication and pairing check:
# EIP-196 and EIP-197, and go-ethereum's precompile test vectors (16 add,
# 19 mul, 14 pairing cases; fields Input, Expected, Name, Gas, NoBenchmark),
# pinned by commit and checked by SHA-256. go-ethereum is LGPL-3.0, so the
# files are downloaded into code/lab/vectors/ (not in git), never committed.
EIP196=${EIP196:-https://eips.ethereum.org/EIPS/eip-196}
EIP197=${EIP197:-https://eips.ethereum.org/EIPS/eip-197}
GETH_COMMIT=${GETH_COMMIT:-9cdc69bd0c4f80d16492acb3a46cf6947055eab4}   # master, 2026-12-09
BN254_VECTORS_URL=${BN254_VECTORS_URL:-https://raw.githubusercontent.com/ethereum/go-ethereum/$GETH_COMMIT/core/vm/testdata/precompiles}
VECTORS_DIR=${VECTORS_DIR:-$BOOK/code/lab/vectors}
BN254_ADD_SHA256=${BN254_ADD_SHA256:-a5e6e81aceb187e41006a14583a7feebcb03060f9b9f083613271477b9091fae}
BN254_MUL_SHA256=${BN254_MUL_SHA256:-aed562c718b07d13363748b1311614b5c709b9517a230eb86e347c78bfbdae19}
BN254_PAIRING_SHA256=${BN254_PAIRING_SHA256:-1011b31345f6470ebc409b674f0f4a9318ac23e9a0fab5052aee3b77901310f1}
# Powers of tau: the Hermez ceremony's prepared files (54 contributions and a
# beacon) from the circom.info mirror the snarkjs master README links (the
# googleapis links in the 0.7.6 README are dead). 2^NN constraints at most;
# use the smallest that fits. Downloaded into code/lab/ptau/ (not in git).
PTAU_BASE_URL=${PTAU_BASE_URL:-https://circom.info}
PTAU_DIR=${PTAU_DIR:-$(_lab ptau)/ptau}
PTAU_POWERS=${PTAU_POWERS:-08 09 10 11 12 14 15}
PTAU_SHA256_08=${PTAU_SHA256_08:-f741f2ddee2875915c24db8aae90d021f51181533f1ee3b58baf64b042e91654}
PTAU_SHA256_09=${PTAU_SHA256_09:-836d469885e77f362f78c6a2285d46834a6b1a8898f0e4fe456c3ac361988c5a}
PTAU_SHA256_10=${PTAU_SHA256_10:-53d0e9d1a3576412ada39a82c8ffadd7f110c1b13de56d89b52a472ce5e5edf4}
PTAU_SHA256_11=${PTAU_SHA256_11:-6889b966c9e47248e37c7346f6d6aad81980bc7ed69aa9d55ce9e3ac5ad37f96}
PTAU_SHA256_12=${PTAU_SHA256_12:-dcf4ea473bf14b971ce5f7b7c1d6ce1c41a8ed042cdb75b65ca9178e3a3c7c17}
# Chapter 15's age proof: about 9,300 rows, so Groth16 needs 2^14 and
# PLONK 2^15 (18 MB and 38 MB). The BLAKE2b-512 hashes the Hermez ceremony
# published (snarkjs README) are, for the record:
#   14: eeefbcf7c3803b523c94112023c7ff89558f9b8e0cf5d6cdcba3ade60f168af4a181c9c21774b94fbae6c90411995f7d854d02ebd93fb66043dbb06f17a831c1
#   15: 982372c867d229c236091f767e703253249a9b432c1710b4f326306bfa2428a17b06240359606cfe4d580b10a5a1f63fbed499527069c18ae17060472969ae6e
PTAU_SHA256_14=${PTAU_SHA256_14:-489be9e5ac65d524f7b1685baac8a183c6e77924fdb73d2b8105e335f277895d}
PTAU_SHA256_15=${PTAU_SHA256_15:-3ef2ecc5b75d687048cf2d59195119b42fb07c5af639c5f283d84bfa69829e7f}
# The default: the 2^8 file, enough for the book's small circuits (the 4-by-4
# Sudoku's 136 constraints); the 9-by-9 Sudoku under PLONK needs 2^12.
PTAU_POWER=${PTAU_POWER:-08}
PTAU_URL=${PTAU_URL:-$PTAU_BASE_URL/powersOfTau28_hez_final_$PTAU_POWER.ptau}
eval "PTAU_SHA256=\${PTAU_SHA256:-\$PTAU_SHA256_$PTAU_POWER}"
PTAU=${PTAU:-$PTAU_DIR/powersOfTau28_hez_final_$PTAU_POWER.ptau}
# Poseidon: circomlib's own test values, the assertions in its test file
# (installed with circomlib, no separate download), e.g. Poseidon([1, 2]) =
# 7853200120776062878684798364095072458815029376092732009249414926327459813530.
POSEIDON_VECTORS=${POSEIDON_VECTORS:-$CIRCOMLIB/test/poseidoncircuit.js}

# --- Fixed values: every run.sh uses these, so every byte in the book repeats
# on any machine (WRITERS.md, mum: the design). Test values only. ---
FIXED_SEED=${FIXED_SEED:-20261210}       # seeds mum's test random source (cave rounds, salts, blinding)
FIXED_NOW=${FIXED_NOW:-1796860800}       # "now" where a timestamp is printed: 2026-12-10 00:00:00 UTC

# --- The Linux box: a small Lima VM standing in for a reader's Linux machine.
# Created only at verify time (VERIFY.md). ---
LIMACTL=${LIMACTL:-$(command -v limactl || echo limactl)}
BOX=${BOX:-mum-linux}
BOX_CPUS=${BOX_CPUS:-2}
BOX_MEMORY=${BOX_MEMORY:-4}              # GiB
BOX_DISK=${BOX_DISK:-10}                 # GiB: Rust, the referee's build, Node.js, snarkjs and circom
BOX_TEMPLATE=${BOX_TEMPLATE:-template:ubuntu-24.04}
