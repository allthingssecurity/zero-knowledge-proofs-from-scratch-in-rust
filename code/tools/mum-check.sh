#!/bin/sh
# Builds mum the way every chapter must leave it: formatted, no warnings,
# clippy clean, tests passing, and no dependency but the vendored veil.
# Niced, 2 jobs, so the Mac stays responsive.
#   sh code/tools/mum-check.sh            # the workspace: veil and mum
#   sh code/tools/mum-check.sh --referee  # also the referee's tests against
#                                         # arkworks (fetches its pinned crates
#                                         # once)
# veil is vendored and read only: it is built and tested, never reformatted.
set -e
CODE=$(cd "$(dirname "$0")/.." && pwd)
. "$CODE/lab/env.sh"
cd "$CODE"
nice -n 19 cargo fmt --check -p mum
RUSTFLAGS="-D warnings" nice -n 19 cargo build -q -j 2
nice -n 19 cargo clippy -q -j 2 -p mum --all-targets -- -D warnings
nice -n 19 cargo test -q -j 2
# From scratch (WRITERS.md): mum's normal dependencies are veil or nothing.
# arkworks and every other crate stay in the referee.
DEPS=$(nice -n 19 cargo tree -q -p mum -e normal --prefix none |
  sed 's/ .*//' | sort -u | grep -v -x -e mum -e veil || true)
if [ -n "$DEPS" ]; then
  echo "mum-check: mum depends on crates other than veil: $DEPS" >&2
  exit 1
fi
grep -q '^#!\[forbid(unsafe_code)\]' mum/src/lib.rs || {
  echo "mum-check: mum/src/lib.rs lost #![forbid(unsafe_code)]" >&2
  exit 1
}
echo "mum: builds clean, no dependency but veil ($(rustc --version))"
if [ "$1" = "--referee" ]; then
  cd "$CODE/referee"
  export CARGO_TARGET_DIR="$REFEREE_TARGET"
  nice -n 19 cargo fmt --check
  nice -n 19 cargo clippy -q -j 2 --all-targets -- -D warnings
  nice -n 19 cargo test -q -j 2
  echo "referee: tests pass against arkworks ${ARKWORKS_VERSION:-(not pinned yet)}"
fi
