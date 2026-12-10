// Compiles one Solidity file with the pinned solc-js (code/lab/node/) and
// prints the contract's deployment bytecode as 0x-hex on stdout; the runtime
// size goes to stderr. Used for the verifier contracts snarkjs exports.
//   node code/lab/solc.cjs Groth16Verifier.sol Groth16Verifier
// Optimizer on, 200 runs: the setting the gas numbers in the book were
// measured with.
const path = require("path");
const fs = require("fs");
const solc = require(path.join(__dirname, "node", "node_modules", "solc"));

const [file, name] = process.argv.slice(2);
if (!file || !name) {
  console.error("usage: node solc.cjs File.sol ContractName");
  process.exit(2);
}
const input = {
  language: "Solidity",
  sources: { [file]: { content: fs.readFileSync(file, "utf8") } },
  settings: {
    optimizer: { enabled: true, runs: 200 },
    outputSelection: {
      "*": { "*": ["evm.bytecode.object", "evm.deployedBytecode.object"] },
    },
  },
};
const out = JSON.parse(solc.compile(JSON.stringify(input)));
let failed = false;
for (const e of out.errors || []) {
  if (e.severity === "error") {
    console.error(e.formattedMessage);
    failed = true;
  }
}
if (failed) process.exit(1);
const c = out.contracts[file] && out.contracts[file][name];
if (!c) {
  console.error(`solc.cjs: no contract ${name} in ${file}`);
  process.exit(1);
}
console.error(
  `solc ${solc.version()}: ${name} runtime ` +
    `${c.evm.deployedBytecode.object.length / 2} bytes`,
);
console.log("0x" + c.evm.bytecode.object);
