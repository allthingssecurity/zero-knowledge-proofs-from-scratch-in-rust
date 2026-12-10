#!/bin/sh
# Runs inside the Linux box (linux-box.sh create|setup): the tools a reader on
# Ubuntu 24.04 installs, and nothing else. Safe to repeat. (curl is only for
# rustup; nodejs and npm only for snarkjs, a referee. circom, anvil and the
# npm packages come from each checkout's code/lab/setup.sh, like on the Mac;
# on Linux arm64 setup.sh builds circom from its pinned tag with cargo.)
set -e
sudo apt-get update -q
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends \
  curl ca-certificates build-essential git python3 xxd nodejs npm
if [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    sh -s -- -y -q --profile minimal --default-toolchain "$RUST"
fi
. "$HOME/.cargo/env"
rustup toolchain install "$RUST" --profile minimal -c rustfmt -c clippy
# snarkjs goes into each checkout's code/lab/node/ (a local npm prefix), the
# way a chapter tells the reader; nothing is installed globally here.
# The versions the chapters' "Tested on" lists quote for Linux:
. /etc/os-release && echo "os: $PRETTY_NAME ($(uname -m))"
echo "rust: $(rustc +"$RUST" --version)"
echo "python: $(python3 --version)"
echo "node: $(node --version) (npm $(npm --version))"
echo "circom, snarkjs, anvil: from code/lab/setup.sh in each checkout"
