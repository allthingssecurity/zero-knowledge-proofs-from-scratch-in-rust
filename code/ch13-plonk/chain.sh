#!/bin/sh
# Chapter 13's stranger: snarkjs's PLONK verifier contract, filled in with
# mum's PLONK verification key, on a local chain (anvil on 127.0.0.1 only:
# no network, no money), as chapter 10 did for Groth16. It checks mum's
# PLONK proofs of the cubic and of Peggy's Sudoku, then the same proofs
# with one public number changed.
#   sh ch13-plonk/chain.sh
# Run from the `code` folder, after prove.sh cubic and prove.sh sudoku9.
# Needs anvil and cast (sh lab/setup.sh foundry) and solc-js (node).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
OUT="$OUT/ch13"
cd "$CODE"
command -v anvil >/dev/null || sh lab/setup.sh foundry
for c in cubic sudoku9; do
  [ -f "$OUT/$c-proof.json" ] || sh "$HERE/prove.sh" $c >/dev/null
done
if nc -z 127.0.0.1 "$EVM_PORT" 2>/dev/null; then
  echo "chain.sh: port $EVM_PORT is in use (set EVM_PORT)" >&2; exit 1
fi
anvil --host 127.0.0.1 --port "$EVM_PORT" --quiet >"$OUT/anvil.log" 2>&1 &
anvil_pid=$!
trap 'kill $anvil_pid 2>/dev/null || true' EXIT INT TERM
i=0
until cast chain-id --rpc-url "$EVM_RPC" >/dev/null 2>&1; do
  i=$((i + 1)); [ $i -lt 50 ] || { echo "anvil did not start" >&2; exit 1; }
  sleep 0.2
done
echo "local chain: anvil $FOUNDRY_VERSION on 127.0.0.1:$EVM_PORT, chain id" \
  "$(cast chain-id --rpc-url "$EVM_RPC")"
# anvil's first test account: a well-known test key, holding test coins only
from=$(cast rpc --rpc-url "$EVM_RPC" eth_accounts | node -p \
  'JSON.parse(require("fs").readFileSync(0, "utf8"))[0]')
for c in cubic sudoku9; do
  f="$OUT/$c"
  # What `snarkjs zkey export solidityverifier` does after reading a key
  # from its .zkey file: fill its template with the verification key.
  # Here the key is mum's.
  node -e '
    const fs = require("fs"), path = require("path");
    const ejs = require(path.join(process.argv[1], "node_modules", "ejs"));
    const t = fs.readFileSync(path.join(process.argv[1],
      "node_modules/snarkjs/templates/verifier_plonk.sol.ejs"), "utf8");
    const vk = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
    fs.writeFileSync(process.argv[3], ejs.render(t, vk));' \
    "$NODE_PREFIX" "$f-vk.json" "$f-Verifier.sol"
  node "$SOLC_JS" "$f-Verifier.sol" PlonkVerifier >"$f-Verifier.bin" \
    2>/dev/null
  addr=$(cast send --rpc-url "$EVM_RPC" --unlocked --from "$from" --json \
    --create "$(cat "$f-Verifier.bin")" |
    node -p 'JSON.parse(require("fs").readFileSync(0, "utf8")).contractAddress')
  # snarkjs prints the call's arguments as JSON lists; cast wants each list
  # as one argument without quotes
  args() {
    "$SNARKJS" zkey export soliditycalldata "$1" "$2" | node -e '
      // the two PLONK lists come out with no comma between them
      const s = require("fs").readFileSync(0, "utf8").trim()
        .replace("][", "],[");
      for (const a of JSON.parse("[" + s + "]"))
        console.log(JSON.stringify(a).replace(/"/g, ""));'
  }
  # the same proof, with the first public number plus 1
  node -e '
    const fs = require("fs");
    const p = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
    p[0] = (BigInt(p[0]) + 1n).toString();
    fs.writeFileSync(process.argv[2], JSON.stringify(p));' \
    "$f-public.json" "$f-wrong-public.json"
  n=$(node -p "JSON.parse(require('fs').readFileSync('$f-public.json')).length")
  sig="verifyProof(uint256[24],uint256[$n])(bool)"
  args "$f-public.json" "$f-proof.json" >"$f.args"
  args "$f-wrong-public.json" "$f-proof.json" >"$f-wrong.args"
  # shellcheck disable=SC2046 # one list per line, no spaces inside
  ok=$(cast call --rpc-url "$EVM_RPC" "$addr" "$sig" $(cat "$f.args"))
  # shellcheck disable=SC2046
  bad=$(cast call --rpc-url "$EVM_RPC" "$addr" "$sig" $(cat "$f-wrong.args"))
  # shellcheck disable=SC2046
  gas=$(cast estimate --rpc-url "$EVM_RPC" "$addr" "$sig" $(cat "$f.args"))
  echo "$c: contract at $(echo "$addr" | cut -c1-10)..., $n public number(s)"
  echo "  verifyProof(mum's proof) = $ok"
  echo "  verifyProof(mum's proof, public number 1 plus 1) = $bad"
  echo "  gas for one check (cast estimate, with the 21,000 base): $gas"
  [ "$ok" = true ] && [ "$bad" = false ]
done
