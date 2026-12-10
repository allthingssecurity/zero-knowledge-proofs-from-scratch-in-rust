pragma circom 2.0.0;
// Poseidon of two numbers, as a Merkle tree hashes a pair of
// fingerprints: circomlib's Poseidon, used, not copied.
include "poseidon.circom";

template Main() {
    signal input in[2];
    signal output out;
    component h = Poseidon(2);
    h.inputs[0] <== in[0];
    h.inputs[1] <== in[1];
    out <== h.out;
}

component main = Main();
