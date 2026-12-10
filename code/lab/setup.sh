#!/bin/sh
# Installs the book's referees at their pinned versions, into code/lab/ only
# (never globally), and checks every download against its SHA-256:
#
#   node/     snarkjs, circomlib and solc-js from npm (package-lock.json
#             pins every package by its sha512)
#   bin/      circom, and foundry's anvil and cast (a local Ethereum chain
#             for the verifier contracts snarkjs exports)
#   ptau/     the Hermez powers-of-tau files 2^8 to 2^12, 2^14 and 2^15
#             (circom.info mirror; 2^14 and 2^15 are for chapter 15)
#   vectors/  go-ethereum's BN254 add, mul and pairing test vectors
#
# Every version, URL and hash comes from env.sh (research/facts.md). Safe to
# repeat: whatever is already installed and checks out is left alone.
#
#   sh code/lab/setup.sh                 # everything
#   sh code/lab/setup.sh node circom     # only some parts:
#                                        # node circom foundry ptau vectors
#
# Needs: curl, tar, Node.js $NODE_MIN or newer with npm (Mac: Homebrew, nvm
# or nodejs.org; Linux: sudo apt install nodejs npm). On a Linux arm64 or an
# Intel Mac, circom has no release binary, so it is built from its pinned tag
# with cargo (Rust through rustup; a few minutes, niced, 2 jobs).
set -e
LAB=$(cd "$(dirname "$0")" && pwd)
. "$LAB/env.sh"

OS=$(uname -s)
ARCH=$(uname -m)
case $ARCH in
  arm64 | aarch64) ARCH=arm64 ;;
  x86_64 | amd64) ARCH=amd64 ;;
  *) echo "setup: unsupported machine $ARCH (arm64 or x86_64)" >&2; exit 1 ;;
esac
case $OS in
  Darwin) PLATFORM=darwin_$ARCH ;;
  Linux) PLATFORM=linux_$ARCH ;;
  *) echo "setup: unsupported system $OS (macOS or Linux)" >&2; exit 1 ;;
esac

say() { echo "setup: $*"; }
die() { echo "setup: error: $*" >&2; exit 1; }

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

# fetch URL FILE SHA256: download unless FILE is there with the right hash;
# a file that does not match is never kept.
fetch() {
  if [ -f "$2" ] && [ "$(sha256_of "$2")" = "$3" ]; then
    say "ok      ${2#"$BOOK"/}"
    return
  fi
  mkdir -p "$(dirname "$2")"
  say "fetch   $1"
  curl -fsSL --retry 3 -o "$2.part" "$1" || {
    rm -f "$2.part"
    die "download failed: $1"
  }
  got=$(sha256_of "$2.part")
  if [ "$got" != "$3" ]; then
    rm -f "$2.part"
    die "$1: sha256 is $got, expected $3"
  fi
  mv "$2.part" "$2"
  say "ok      ${2#"$BOOK"/} (sha256 checked)"
}

# --- snarkjs, circomlib, solc-js: npm ci from the committed lockfile ---
setup_node() {
  command -v node >/dev/null 2>&1 || die "no node: install Node.js $NODE_MIN or newer"
  command -v npm >/dev/null 2>&1 || die "no npm: install npm with Node.js"
  major=$(node -p 'process.versions.node.split(".")[0]')
  [ "$major" -ge "$NODE_MIN" ] ||
    die "node $(node --version) is too old for snarkjs $SNARKJS_VERSION: $NODE_MIN or newer"
  have() {
    node -p "require('$NODE_PREFIX/node_modules/$1/package.json').version" \
      2>/dev/null
  }
  if [ "$(have snarkjs)" = "$SNARKJS_VERSION" ] &&
    [ "$(have circomlib)" = "$CIRCOMLIB_VERSION" ] &&
    [ "$(have solc)" = "$SOLC_VERSION" ]; then
    say "ok      snarkjs $SNARKJS_VERSION, circomlib $CIRCOMLIB_VERSION, solc $SOLC_VERSION"
    return
  fi
  say "npm ci  snarkjs $SNARKJS_VERSION, circomlib $CIRCOMLIB_VERSION, solc $SOLC_VERSION (node $(node --version))"
  (cd "$NODE_PREFIX" && nice -n 10 npm ci --no-audit --no-fund --loglevel=error)
}

# --- circom: the release binary where there is one, else cargo at the tag ---
setup_circom() {
  if "$LAB_BIN/circom" --version 2>/dev/null | grep -q " ${CIRCOM_VERSION#v}\$"; then
    say "ok      circom ${CIRCOM_VERSION#v}"
    return
  fi
  # The release asset named macos-amd64 is an arm64 binary (research/facts.md
  # §0.5), so it serves Apple silicon only.
  case $PLATFORM in
    darwin_arm64) asset=circom-macos-amd64 sum=$CIRCOM_SHA256_MACOS_ARM64 ;;
    linux_amd64) asset=circom-linux-amd64 sum=$CIRCOM_SHA256_LINUX_AMD64 ;;
    *) asset= ;;
  esac
  if [ -n "$asset" ]; then
    fetch "$CIRCOM_REPO/releases/download/$CIRCOM_VERSION/$asset" \
      "$LAB_BIN/circom" "$sum"
    chmod +x "$LAB_BIN/circom"
  else
    command -v cargo >/dev/null 2>&1 ||
      die "no circom binary for $PLATFORM: install Rust (rustup) so cargo can build it"
    say "build   circom $CIRCOM_VERSION from $CIRCOM_REPO (cargo, a few minutes)"
    root=$LAB/cache/circom-build
    rm -rf "$root"
    CARGO_TARGET_DIR=$root/target nice -n 10 cargo install -q --locked -j 2 \
      --git "$CIRCOM_REPO" --tag "$CIRCOM_VERSION" --root "$root" circom
    mkdir -p "$LAB_BIN"
    mv "$root/bin/circom" "$LAB_BIN/circom"
    rm -rf "$root"
  fi
  "$LAB_BIN/circom" --version
}

# --- foundry: only anvil and cast from the release tarball ---
setup_foundry() {
  if "$LAB_BIN/anvil" --version 2>/dev/null | grep -q "Version: $FOUNDRY_VERSION\$" &&
    "$LAB_BIN/cast" --version 2>/dev/null | grep -q "Version: $FOUNDRY_VERSION\$"; then
    say "ok      anvil and cast $FOUNDRY_VERSION"
    return
  fi
  case $PLATFORM in
    darwin_arm64) sum=$FOUNDRY_SHA256_DARWIN_ARM64 ;;
    darwin_amd64) sum=$FOUNDRY_SHA256_DARWIN_AMD64 ;;
    linux_arm64) sum=$FOUNDRY_SHA256_LINUX_ARM64 ;;
    linux_amd64) sum=$FOUNDRY_SHA256_LINUX_AMD64 ;;
  esac
  tarball=$LAB/cache/foundry_${FOUNDRY_VERSION}_$PLATFORM.tar.gz
  fetch "$FOUNDRY_URL/foundry_v${FOUNDRY_VERSION}_$PLATFORM.tar.gz" "$tarball" "$sum"
  mkdir -p "$LAB_BIN"
  # The tarball is about 135 MB (forge, cast, anvil, chisel); the book needs
  # two of them, so the rest is never unpacked and the tarball is deleted.
  tar -xzf "$tarball" -C "$LAB_BIN" anvil cast
  rm -f "$tarball"
  "$LAB_BIN/anvil" --version | head -n 1
}

setup_ptau() {
  for p in $PTAU_POWERS; do
    eval "sum=\$PTAU_SHA256_$p"
    f=powersOfTau28_hez_final_$p.ptau
    fetch "$PTAU_BASE_URL/$f" "$PTAU_DIR/$f" "$sum"
  done
}

setup_vectors() {
  fetch "$BN254_VECTORS_URL/bn256Add.json" "$VECTORS_DIR/bn256Add.json" \
    "$BN254_ADD_SHA256"
  fetch "$BN254_VECTORS_URL/bn256ScalarMul.json" \
    "$VECTORS_DIR/bn256ScalarMul.json" "$BN254_MUL_SHA256"
  fetch "$BN254_VECTORS_URL/bn256Pairing.json" "$VECTORS_DIR/bn256Pairing.json" \
    "$BN254_PAIRING_SHA256"
}

PARTS=${*:-node circom foundry ptau vectors}
for part in $PARTS; do
  case $part in
    node | circom | foundry | ptau | vectors) "setup_$part" ;;
    *) die "unknown part '$part' (node circom foundry ptau vectors)" ;;
  esac
done
# Poseidon's test values are not a separate download: they are the
# assertions in circomlib's own test file, installed with the node part
# (POSEIDON_VECTORS in env.sh).
say "done: $(du -sh "$LAB" | cut -f 1) in code/lab"
