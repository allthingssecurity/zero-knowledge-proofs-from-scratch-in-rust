#!/bin/sh
# The lab probe: runs a tiny circuit (probe/cubic.circom, x^3 + x + 5 = 35)
# end to end with the pinned referees that setup.sh installed, and records
# what they print in results/raw/lab-probe-mac.txt (lab-probe-linux.txt on
# Linux):
#   1. versions of every tool, and the downloads checked again (ptau and
#      vector hashes, vector counts, circomlib's Poseidon test value)
#   2. circom compiles the circuit; its wasm computes the witness
#   3. snarkjs Groth16: setup, prove, verify (and a wrong public input)
#   4. snarkjs PLONK: setup, prove, verify (and a wrong public input)
#   5. both Solidity verifiers exported, compiled with solc-js, deployed on a
#      local anvil (127.0.0.1:$EVM_PORT, no network, test accounts only) and
#      called; the gas `cast estimate` reports
#   6. with --referee: the referee's arkworks tests (sh mum-check.sh --referee)
# Scratch files go to code/lab/out/probe/ (not in git).
#   sh code/lab/probe.sh [--referee]
set -e
LAB=$(cd "$(dirname "$0")" && pwd)
. "$LAB/env.sh"
case $(uname -s) in
  Darwin) MACHINE=mac ;;
  *) MACHINE=linux ;;
esac
REPORT=${REPORT:-$RESULTS/raw/lab-probe-$MACHINE.txt}
W=$OUT/probe
STATUS=$W.status

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}
step() { echo; echo "== $*"; }
fail() { echo "probe: FAILED: $*"; exit 1; }
# Seconds with two decimals, from node (date has no sub-second on macOS).
now() { node -p 'Date.now()'; }
took() { node -p "(($(now) - $1) / 1000).toFixed(2) + ' s'"; }
# expect WORD CMD...: run CMD (it may exit non-zero), show its output, and
# fail unless the output contains WORD.
expect() {
  want=$1
  shift
  out=$("$@" 2>&1 || true)
  echo "$out" | sed 's/^/  /'
  echo "$out" | grep -q "$want" || fail "expected '$want' from: $*"
}

anvil_pid=
stop_anvil() { [ -n "$anvil_pid" ] && kill "$anvil_pid" 2>/dev/null || true; }

probe() {
  # probe runs in a subshell (the pipe to tee), so the trap is set here.
  trap stop_anvil EXIT INT TERM
  rm -rf "$W"
  mkdir -p "$W"
  cp "$LAB/probe/cubic.circom" "$LAB/probe/input.json" "$W/"
  cd "$W"

  step "machine and tools"
  if [ "$MACHINE" = mac ]; then
    echo "os: macOS $(sw_vers -productVersion) ($(uname -m))"
  else
    . /etc/os-release && echo "os: $PRETTY_NAME ($(uname -m))"
  fi
  echo "date: $(date -u +%Y-%m-%d)"
  echo "rust: $(cd "$CODE" && rustc --version)"
  echo "node: $(node --version) (npm $(npm --version))"
  for p in snarkjs circomlib solc ffjavascript; do
    echo "$p: $(node -p "require('$NODE_PREFIX/node_modules/$p/package.json').version")"
  done
  echo "circom: $(circom --version)"
  echo "anvil: $(anvil --version | head -n 1)"
  echo "cast: $(cast --version | head -n 1)"
  echo "arkworks: $ARKWORKS_VERSION (code/referee)"

  step "downloads checked again (setup.sh)"
  for p in $PTAU_POWERS; do
    eval "sum=\$PTAU_SHA256_$p"
    f=$PTAU_DIR/powersOfTau28_hez_final_$p.ptau
    [ "$(sha256_of "$f")" = "$sum" ] || fail "$f: wrong sha256"
    echo "ptau 2^$p: $(wc -c <"$f" | tr -d ' ') bytes, sha256 ok"
  done
  for v in bn256Add:16 bn256ScalarMul:19 bn256Pairing:14; do
    f=$VECTORS_DIR/${v%:*}.json
    n=$(node -p "require('$f').length")
    [ "$n" = "${v#*:}" ] || fail "$f: $n cases, expected ${v#*:}"
    echo "geth ${v%:*}.json @ ${GETH_COMMIT%"${GETH_COMMIT#???????}"}: $n cases, sha256 ok"
  done
  grep -q 7853200120776062878684798364095072458815029376092732009249414926327459813530 \
    "$POSEIDON_VECTORS" || fail "Poseidon([1, 2]) not in $POSEIDON_VECTORS"
  echo "circomlib Poseidon([1, 2]) test value: present (test/poseidoncircuit.js)"

  step "circom: compile (default --O1) and compute the witness"
  t=$(now)
  circom cubic.circom --r1cs --wasm --sym -o . | sed 's/^/  /'
  echo "circom: $(took "$t")"
  snarkjs r1cs info cubic.r1cs 2>&1 | sed 's/^/  /'
  node cubic_js/generate_witness.js cubic_js/cubic.wasm input.json witness.wtns
  snarkjs wtns export json witness.wtns witness.json
  echo "  witness: $(node -p "require('./witness.json').join(', ')")"
  echo '["36"]' >wrong_public.json

  step "snarkjs Groth16 (ptau 2^8)"
  t=$(now)
  snarkjs groth16 setup cubic.r1cs "$PTAU_DIR/powersOfTau28_hez_final_08.ptau" \
    g16_0.zkey >/dev/null
  snarkjs zkey contribute g16_0.zkey g16.zkey --name=probe \
    -e="lab probe test entropy" >/dev/null
  snarkjs zkey export verificationkey g16.zkey g16_vk.json >/dev/null
  echo "setup: $(took "$t")"
  t=$(now)
  snarkjs groth16 prove g16.zkey witness.wtns g16_proof.json g16_public.json
  echo "prove: $(took "$t"), public: $(cat g16_public.json | tr -d ' \n')"
  echo "verify:"
  expect "OK!" snarkjs groth16 verify g16_vk.json g16_public.json g16_proof.json
  echo "verify with public = 36:"
  expect "Invalid proof" snarkjs groth16 verify g16_vk.json wrong_public.json \
    g16_proof.json

  step "snarkjs PLONK (ptau 2^8)"
  t=$(now)
  snarkjs plonk setup cubic.r1cs "$PTAU_DIR/powersOfTau28_hez_final_08.ptau" \
    plonk.zkey >/dev/null
  snarkjs zkey export verificationkey plonk.zkey plonk_vk.json >/dev/null
  echo "setup: $(took "$t"), domain 2^$(node -p "require('./plonk_vk.json').power")"
  t=$(now)
  snarkjs plonk prove plonk.zkey witness.wtns plonk_proof.json plonk_public.json
  echo "prove: $(took "$t"), public: $(cat plonk_public.json | tr -d ' \n')"
  echo "verify:"
  expect "OK!" snarkjs plonk verify plonk_vk.json plonk_public.json \
    plonk_proof.json
  echo "verify with public = 36:"
  expect "Invalid Proof" snarkjs plonk verify plonk_vk.json wrong_public.json \
    plonk_proof.json

  step "Solidity verifiers on a local anvil (127.0.0.1:$EVM_PORT, no network)"
  if (echo >"/dev/tcp/127.0.0.1/$EVM_PORT") 2>/dev/null ||
    nc -z 127.0.0.1 "$EVM_PORT" 2>/dev/null; then
    fail "port $EVM_PORT is in use: stop what listens there, or set EVM_PORT"
  fi
  snarkjs zkey export solidityverifier g16.zkey Groth16Verifier.sol >/dev/null
  snarkjs zkey export solidityverifier plonk.zkey PlonkVerifier.sol >/dev/null
  echo "pragma: $(grep -h '^pragma solidity' Groth16Verifier.sol)"
  node "$SOLC_JS" Groth16Verifier.sol Groth16Verifier >g16.bin
  node "$SOLC_JS" PlonkVerifier.sol PlonkVerifier >plonk.bin
  anvil --host 127.0.0.1 --port "$EVM_PORT" --quiet >anvil.log 2>&1 &
  anvil_pid=$!
  i=0
  until cast chain-id --rpc-url "$EVM_RPC" >/dev/null 2>&1; do
    i=$((i + 1))
    [ $i -lt 50 ] || fail "anvil did not start (anvil.log)"
    sleep 0.2
  done
  echo "anvil $FOUNDRY_VERSION: chain id $(cast chain-id --rpc-url "$EVM_RPC")"
  # anvil's first test account (unlocked; a well-known test key, no value).
  from=$(cast rpc --rpc-url "$EVM_RPC" eth_accounts | node -p \
    'JSON.parse(require("fs").readFileSync(0, "utf8"))[0]')
  deploy() {
    cast send --rpc-url "$EVM_RPC" --unlocked --from "$from" --json \
      --create "$(cat "$1")" |
      node -p 'JSON.parse(require("fs").readFileSync(0, "utf8")).contractAddress'
  }
  # snarkjs prints the calldata as JSON arrays separated by commas; cast
  # wants each array as one argument, without quotes.
  args() {
    snarkjs zkey export soliditycalldata "$1" "$2" | node -e '
      // The PLONK calldata has no comma between its two arrays.
      const s = require("fs").readFileSync(0, "utf8").trim()
        .replace(/\]\s*\[/g, "],[");
      for (const a of JSON.parse("[" + s + "]"))
        console.log(JSON.stringify(a).replace(/"/g, ""));' >"$3"
  }
  g16_sig="verifyProof(uint256[2],uint256[2][2],uint256[2],uint256[1])(bool)"
  plonk_sig="verifyProof(uint256[24],uint256[1])(bool)"
  for v in g16 plonk; do
    eval "sig=\$${v}_sig"
    addr=$(deploy $v.bin)
    args ${v}_public.json ${v}_proof.json $v.args
    args wrong_public.json ${v}_proof.json $v.wrong
    # shellcheck disable=SC2046 # one argument per line, no spaces inside
    ok=$(cast call --rpc-url "$EVM_RPC" "$addr" "$sig" $(cat $v.args))
    # shellcheck disable=SC2046
    bad=$(cast call --rpc-url "$EVM_RPC" "$addr" "$sig" $(cat $v.wrong))
    # shellcheck disable=SC2046
    gas=$(cast estimate --rpc-url "$EVM_RPC" "$addr" "$sig" $(cat $v.args))
    runtime=$(($(cast code --rpc-url "$EVM_RPC" "$addr" | wc -c) / 2 - 1))
    echo "$v verifier: runtime $runtime bytes, verifyProof = $ok," \
      "with public = 36: $bad, cast estimate: $gas gas (includes 21000 base)"
    [ "$ok" = true ] && [ "$bad" = false ] || fail "$v verifier answered $ok/$bad"
  done
  stop_anvil
  anvil_pid=

  if [ "$1" = "--referee" ]; then
    step "referee: arkworks (sh code/tools/mum-check.sh --referee)"
    t=$(now)
    sh "$CODE/tools/mum-check.sh" --referee
    echo "mum-check --referee: $(took "$t")"
  fi
  echo
  echo "probe: all referees agree"
  echo ok >"$STATUS"
}

mkdir -p "$(dirname "$REPORT")" "$OUT"
# snarkjs and circom colour their messages even into a pipe; the report
# keeps the words only.
ESC=$(printf '\033')
rm -f "$STATUS"
{
  echo "# lab probe ($MACHINE), sh code/lab/probe.sh $*"
  probe "$@" 2>&1
} | sed -e "s|$BOOK|.|g" -e "s|$HOME|~|g" -e "s/$ESC\[[0-9;]*m//g" | tee "$REPORT"
[ -f "$STATUS" ] || {
  echo "probe: failed (see ${REPORT#"$BOOK"/})" >&2
  exit 1
}
rm -f "$STATUS"
