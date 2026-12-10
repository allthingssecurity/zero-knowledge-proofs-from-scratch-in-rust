pragma circom 2.2.3;
include "sudoku.circom";

// Peggy's 9-by-9 Sudoku: the puzzle is public, the digits private.
component main {public [puzzle]} = Sudoku(9, 3);
