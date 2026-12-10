pragma circom 2.2.3;

// Peggy's Sudoku checker, the same equations mum builds
// (mum/src/circuit.rs, `sudoku`), written in circom as a referee.
// n-by-n cells (n = 4 or 9), boxes of k-by-k (k = 2 or 3).
template Sudoku(n, k) {
    signal input puzzle[n * n]; // public: the givens, 0 for an empty cell
    signal input cell[n * n];   // private: Peggy's digits
    signal t[n * n][n - 2];     // the range checks' helper wires
    signal inv[3 * n][n * (n - 1) \ 2]; // one inverse per pair in a group

    // 1. Every cell holds 1 to n: (x - 1)(x - 2)...(x - n) = 0,
    //    n - 1 multiplications in a chain.
    for (var i = 0; i < n * n; i++) {
        t[i][0] <== (cell[i] - 1) * (cell[i] - 2);
        for (var j = 1; j < n - 2; j++) {
            t[i][j] <== t[i][j - 1] * (cell[i] - (j + 2));
        }
        t[i][n - 3] * (cell[i] - n) === 0;
    }

    // 2. In every row, column and box, every pair of cells differs:
    //    (a - b) * inv = 1 has a solution only when a - b is not 0.
    var at[n];
    var b;
    for (var g = 0; g < 3 * n; g++) {
        for (var j = 0; j < n; j++) {
            if (g < n) {
                at[j] = g * n + j;                  // row g
            } else if (g < 2 * n) {
                at[j] = j * n + (g - n);            // column g - n
            } else {
                b = g - 2 * n;                      // box b
                at[j] = (b \ k * k + j \ k) * n + (b % k) * k + j % k;
            }
        }
        var p = 0;
        for (var i = 0; i < n; i++) {
            for (var j = i + 1; j < n; j++) {
                // `<--` computes the helper value; `===` is the row.
                inv[g][p] <-- 1 / (cell[at[i]] - cell[at[j]]);
                (cell[at[i]] - cell[at[j]]) * inv[g][p] === 1;
                p++;
            }
        }
    }

    // 3. The givens: puzzle * (digit - puzzle) = 0.
    for (var i = 0; i < n * n; i++) {
        puzzle[i] * (cell[i] - puzzle[i]) === 0;
    }
}
