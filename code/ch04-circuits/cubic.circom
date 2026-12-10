pragma circom 2.2.3;

// The hand example of section 4.2: x^3 + x + 5 = out.
template Cubic() {
    signal input x;   // private: Peggy's number
    signal output out; // public: the claimed result, 35
    signal x2 <== x * x;
    signal x3 <== x2 * x;
    out <== x3 + x + 5;
}

component main = Cubic();
