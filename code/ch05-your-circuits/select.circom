pragma circom 2.2.3;
include "mux1.circom";

// circomlib's Mux1 alone (file named select so it does not include itself): "if s then c[1] else c[0]".
component main = Mux1();
