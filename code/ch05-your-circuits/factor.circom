pragma circom 2.2.3;
include "bitify.circom";
include "comparators.circom";

// "I know two numbers whose product is 91": n = x * y, neither factor is 1,
// and both fit in 7 bits, so the product cannot wrap round the clock.
template Factor() {
    signal input n;   // public: 91
    signal input x;   // private
    signal input y;   // private
    component xbits = Num2Bits(7);
    xbits.in <== x;
    component ybits = Num2Bits(7);
    ybits.in <== y;
    component xone = IsZero();
    xone.in <== x - 1;
    xone.out === 0;   // x is not 1
    component yone = IsZero();
    yone.in <== y - 1;
    yone.out === 0;   // y is not 1
    n === x * y;
}

component main {public [n]} = Factor();
