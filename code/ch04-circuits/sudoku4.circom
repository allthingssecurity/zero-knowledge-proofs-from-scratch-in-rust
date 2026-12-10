pragma circom 2.2.3;
include "sudoku.circom";

// The 4-by-4 mini Sudoku: the puzzle is public, the digits private.
component main {public [puzzle]} = Sudoku(4, 2);
