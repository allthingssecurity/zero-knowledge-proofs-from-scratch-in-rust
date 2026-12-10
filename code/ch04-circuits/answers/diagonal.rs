//! Exercise 3's answer: a diagonal Sudoku also needs 1 to 9 on both long
//! diagonals. Every cell is already range-checked, so each diagonal needs
//! only "every pair differs": 9 * 8 / 2 = 36 rows, 72 for the two.

use mum::circuit::Builder;

/// `cell[i]` is the wire of cell i (0 to 80, row by row).
pub fn diagonals(b: &mut Builder, cell: &[usize]) {
    let down: Vec<usize> = (0..9).map(|i| i * 9 + i).collect(); // r1c1 .. r9c9
    let up: Vec<usize> = (0..9).map(|i| i * 9 + 8 - i).collect(); // r1c9 .. r9c1
    for (d, line) in [down, up].iter().enumerate() {
        let mut k = 0;
        for i in 0..9 {
            for j in i + 1..9 {
                let diff = b.diff(cell[line[i]], cell[line[j]]);
                let what = format!("diagonal {}: pair {}", d + 1, k + 1);
                b.not_zero(&diff, &format!("dinv[{d}][{k}]"), &what);
                k += 1;
            }
        }
    }
}
