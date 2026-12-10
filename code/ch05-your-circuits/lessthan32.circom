pragma circom 2.2.3;
include "comparators.circom";

// circomlib's LessThan(32) alone: the comparison an age check needs,
// for dates written as 8-digit numbers such as 20081211.
component main = LessThan(32);
