pragma circom 2.0.0;
// The lab probe's circuit: Peggy knows x with x^3 + x + 5 == out.
// For x = 3, out = 35. Two multiplications, so two constraints that matter.
template Cubic() {
    signal input x;
    signal output out;
    signal x2;
    signal x3;
    x2 <== x * x;
    x3 <== x2 * x;
    out <== x3 + x + 5;
}
component main = Cubic();
