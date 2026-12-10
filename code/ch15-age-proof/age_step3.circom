pragma circom 2.0.0;
// Chapter 15, step 3: Mia's age proof. As step 2, and the card names
// Poseidon(holderSecret), which only Mia's phone knows, and the door's
// nonce is one of the public numbers, so a proof is good for one visit.
// Public, in this order: Ax, Ay, cutoff, nonce.
include "eddsaposeidon.circom";
include "poseidon.circom";
include "comparators.circom";

template AgeProof() {
    signal input Ax;          // public
    signal input Ay;          // public
    signal input cutoff;      // public
    signal input nonce;       // public
    signal input birthdate;
    signal input nameHash;
    signal input salt;
    signal input holderSecret;
    signal input R8x;
    signal input R8y;
    signal input S;

    component holder = Poseidon(1);
    holder.inputs[0] <== holderSecret;

    component m = Poseidon(4);
    m.inputs[0] <== birthdate;
    m.inputs[1] <== nameHash;
    m.inputs[2] <== salt;
    m.inputs[3] <== holder.out;

    component sig = EdDSAPoseidonVerifier();
    sig.enabled <== 1;
    sig.Ax <== Ax;
    sig.Ay <== Ay;
    sig.R8x <== R8x;
    sig.R8y <== R8y;
    sig.S <== S;
    sig.M <== m.out;

    component before = LessThan(32);
    before.in[0] <== birthdate;
    before.in[1] <== cutoff;
    before.out === 1;

    // one row that uses the nonce, so it is part of what is proved
    signal nonceSquared;
    nonceSquared <== nonce * nonce;
}

component main {public [Ax, Ay, cutoff, nonce]} = AgeProof();
