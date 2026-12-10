//! A 9 × 9 Sudoku: 81 cells, numbered 0 to 80 row by row, each holding a
//! digit 1 to 9 or 0 for "empty". A grid is solved when each of its 27
//! units (9 rows, 9 columns, 9 boxes of 3 × 3) holds 1 to 9 once each.

pub const CELLS: usize = 81;

/// The 27 units, as lists of cells: rows 0-8, then columns, then boxes.
pub fn units() -> [[usize; 9]; 27] {
    let mut u = [[0; 9]; 27];
    for i in 0..9 {
        for j in 0..9 {
            u[i][j] = i * 9 + j; // row i
            u[9 + i][j] = j * 9 + i; // column i
            let (top, left) = (i / 3 * 3, i % 3 * 3);
            u[18 + i][j] = (top + j / 3) * 9 + left + j % 3; // box i
        }
    }
    u
}

/// The row, column and box a cell belongs to (unit numbers as above).
pub fn units_of(cell: usize) -> [usize; 3] {
    let (r, c) = (cell / 9, cell % 9);
    [r, 9 + c, 18 + r / 3 * 3 + c / 3]
}

/// True if the nine digits are 1 to 9, each once, in any order.
pub fn one_to_nine(digits: &[u8]) -> bool {
    let mut seen = [false; 10];
    for &d in digits {
        if !(1..=9).contains(&d) || seen[d as usize] {
            return false;
        }
        seen[d as usize] = true;
    }
    digits.len() == 9
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Grid(pub [u8; CELLS]);

impl Grid {
    /// Nine lines of nine characters: a digit, or `.` for an empty cell.
    /// Lines starting with `#` are comments.
    pub fn parse(text: &str) -> Result<Grid, String> {
        let mut cells = [0u8; CELLS];
        let mut n = 0;
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            for ch in line.chars() {
                let d = match ch {
                    '.' => 0,
                    '1'..='9' => ch as u8 - b'0',
                    _ => return Err(format!("line {}: bad '{ch}'", i + 1)),
                };
                if n == CELLS {
                    return Err(format!("line {}: more than 81 cells", i + 1));
                }
                cells[n] = d;
                n += 1;
            }
        }
        if n != CELLS {
            return Err(format!("{n} cells, expected 81"));
        }
        Ok(Grid(cells))
    }

    pub fn givens(&self) -> usize {
        self.0.iter().filter(|&&d| d != 0).count()
    }

    /// Every unit holds 1 to 9.
    pub fn is_solved(&self) -> bool {
        units().iter().all(|u| one_to_nine(&u.map(|c| self.0[c])))
    }

    /// Solved, and agrees with every given digit of the puzzle.
    pub fn solves(&self, puzzle: &Grid) -> bool {
        self.is_solved()
            && (0..CELLS).all(|c| puzzle.0[c] == 0 || puzzle.0[c] == self.0[c])
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
    pub const PEGGY: &str = include_str!("../../ch01-cave/peggy.txt");

    /// How many ways the puzzle can be finished, counting up to `limit`:
    /// fill the emptiest-choice cell with each digit that fits, recursively.
    fn count_solutions(g: &mut Grid, limit: usize) -> usize {
        let mut best: Option<(usize, Vec<u8>)> = None;
        for cell in 0..CELLS {
            if g.0[cell] != 0 {
                continue;
            }
            let fits: Vec<u8> = (1..=9)
                .filter(|&d| {
                    units_of(cell)
                        .iter()
                        .all(|&u| units()[u].iter().all(|&o| g.0[o] != d))
                })
                .collect();
            if best.as_ref().is_none_or(|(_, b)| fits.len() < b.len()) {
                best = Some((cell, fits));
            }
        }
        let Some((cell, fits)) = best else {
            return 1; // no empty cell left: one solution
        };
        let mut found = 0;
        for d in fits {
            g.0[cell] = d;
            found += count_solutions(g, limit - found);
            if found >= limit {
                break;
            }
        }
        g.0[cell] = 0;
        found
    }

    #[test]
    fn units_are_rows_columns_and_boxes() {
        let u = units();
        assert_eq!(u[0], [0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(u[9], [0, 9, 18, 27, 36, 45, 54, 63, 72]);
        assert_eq!(u[18 + 4], [30, 31, 32, 39, 40, 41, 48, 49, 50]);
        assert_eq!(units_of(40), [4, 13, 22]);
    }

    #[test]
    fn the_puzzle_has_exactly_one_solution() {
        let mut p = Grid::parse(PUZZLE).unwrap();
        assert_eq!(p.givens(), 24);
        assert_eq!(count_solutions(&mut p, 2), 1);
    }

    #[test]
    fn peggy_solved_it() {
        let p = Grid::parse(PUZZLE).unwrap();
        assert!(Grid::parse(PEGGY).unwrap().solves(&p));
        assert!(!p.is_solved());
    }

    #[test]
    fn parse_rejects_junk() {
        assert!(Grid::parse("12x").is_err());
        assert!(Grid::parse("123").is_err());
    }
}
