pragma circom 2.0.0;
// SHA-256 of two 256-bit numbers (512 bits in), as a Merkle tree would
// hash a pair of fingerprints: circomlib's Sha256, used, not copied.
include "sha256/sha256.circom";

template Main() {
    signal input in[512];
    signal output out[256];
    component h = Sha256(512);
    for (var i = 0; i < 512; i++) h.in[i] <== in[i];
    for (var i = 0; i < 256; i++) out[i] <== h.out[i];
}

component main = Main();
