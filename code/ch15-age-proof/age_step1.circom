pragma circom 2.0.0;
// Chapter 15, step 1: only the issuer's signature. circomlib's
// EdDSAPoseidonVerifier (GPL-3.0, included, not copied) checks
// [S]B8 = R8 + [8h]A with h = Poseidon(R8x, R8y, Ax, Ay, M).
// Public: the issuer's key (Ax, Ay) and the message M.
include "eddsaposeidon.circom";

component main {public [Ax, Ay, M]} = EdDSAPoseidonVerifier();
