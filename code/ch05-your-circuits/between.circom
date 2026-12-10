pragma circom 2.2.3;
include "bitify.circom";
include "comparators.circom";

// "My secret number is between lo and hi": x fits in 7 bits, lo - 1 < x
// and x < hi + 1, with circomlib's Num2Bits and LessThan.
template Between() {
    signal input lo;  // public: 18
    signal input hi;  // public: 120
    signal input x;   // private
    component xbits = Num2Bits(7);
    xbits.in <== x;
    component above = LessThan(7);
    above.in[0] <== lo - 1;
    above.in[1] <== x;
    above.out === 1;
    component below = LessThan(7);
    below.in[0] <== x;
    below.in[1] <== hi + 1;
    below.out === 1;
}

component main {public [lo, hi]} = Between();
