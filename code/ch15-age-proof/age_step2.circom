pragma circom 2.0.0;
// Chapter 15, step 2: the signature is on M = Poseidon(birthdate,
// nameHash, salt), and the birth date is before the cutoff.
// Public: the issuer's key and the cutoff. Everything else is secret.
include "eddsaposeidon.circom";
include "poseidon.circom";
include "comparators.circom";

template AgeStep2() {
    signal input Ax;          // public
    signal input Ay;          // public
    signal input cutoff;      // public
    signal input birthdate;
    signal input nameHash;
    signal input salt;
    signal input R8x;
    signal input R8y;
    signal input S;

    component m = Poseidon(3);
    m.inputs[0] <== birthdate;
    m.inputs[1] <== nameHash;
    m.inputs[2] <== salt;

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
}

component main {public [Ax, Ay, cutoff]} = AgeStep2();
