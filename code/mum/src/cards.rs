//! Peggy's Sudoku proved with playing cards on a table: Protocol 3 of
//! Gradwohl, Naor, Pinkas and Rothblum (FUN 2007; Theory of Computing
//! Systems 44, 2009), simulated.
//!
//! Peggy lays three cards on every cell: face up on the given cells, face
//! down on the others. For each cell Victor deals its three cards at random,
//! one to the cell's row packet, one to its column packet, one to its box
//! packet. Peggy shuffles each of the 27 packets without looking. Victor
//! turns them over: every packet must hold 1 to 9.

use crate::seeded::Seeded;
use crate::sudoku::{CELLS, Grid, one_to_nine, units_of};

/// The cards Peggy puts on the table: three per cell.
#[derive(Clone)]
pub struct Layout {
    pub cards: [[u8; 3]; CELLS],
    pub face_up: [bool; CELLS],
}

impl Layout {
    /// A grid written as nine lines of digits, where a cell may instead
    /// hold three different cards written in brackets, like `[772]`.
    /// The given cells must show the puzzle's digits: they lie face up.
    pub fn parse(puzzle: &Grid, text: &str) -> Result<Layout, String> {
        let mut cards = [[0u8; 3]; CELLS];
        let mut n = 0;
        let lines = text.lines().map(str::trim);
        let lines = lines.filter(|l| !l.is_empty() && !l.starts_with('#'));
        let digit = |c: char| c.to_digit(10).filter(|&d| d > 0);
        for line in lines {
            let mut chars = line.chars();
            while let Some(ch) = chars.next() {
                let three = if ch == '[' {
                    let inside: String =
                        chars.by_ref().take_while(|&c| c != ']').collect();
                    let t: Vec<u8> = inside
                        .chars()
                        .filter_map(digit)
                        .map(|d| d as u8)
                        .collect();
                    if t.len() != 3 || inside.len() != 3 {
                        return Err(format!("bad [{inside}]"));
                    }
                    [t[0], t[1], t[2]]
                } else {
                    let d = digit(ch).ok_or(format!("bad '{ch}'"))? as u8;
                    [d, d, d]
                };
                if n == CELLS {
                    return Err("more than 81 cells".into());
                }
                cards[n] = three;
                n += 1;
            }
        }
        if n != CELLS {
            return Err(format!("{n} cells, expected 81"));
        }
        let face_up = puzzle.0.map(|d| d != 0);
        for c in (0..CELLS).filter(|&c| face_up[c]) {
            if cards[c] != [puzzle.0[c]; 3] {
                return Err(format!("cell {c}: given {}", puzzle.0[c]));
            }
        }
        Ok(Layout { cards, face_up })
    }
}

/// One run of the protocol, as it lies on the table at the end.
pub struct Run {
    /// For each cell, the cards Victor dealt to its row, column and box.
    pub dealt: [[u8; 3]; CELLS],
    /// The 27 packets after Peggy's shuffle: rows 0-8, columns, boxes.
    pub packets: [[u8; 9]; 27],
}

/// Victor's coins deal the cards; Peggy's coins shuffle the packets.
pub fn run(layout: &Layout, victor: &mut Seeded, peggy: &mut Seeded) -> Run {
    let mut dealt = layout.cards;
    let mut packets = [[0u8; 9]; 27];
    let mut filled = [0usize; 27];
    for (cell, three) in dealt.iter_mut().enumerate() {
        // Victor deals the cell's three cards in a random order:
        // the first to its row, the second to its column, the third to
        // its box. Each of the 3 × 2 × 1 = 6 orders is equally likely.
        victor.shuffle(three);
        for (unit, card) in units_of(cell).into_iter().zip(*three) {
            packets[unit][filled[unit]] = card;
            filled[unit] += 1;
        }
    }
    // Peggy shuffles each packet face down, so no card can be traced
    // back to its cell.
    for p in packets.iter_mut() {
        peggy.shuffle(p);
    }
    Run { dealt, packets }
}

/// Victor's check: the units whose packet does not hold 1 to 9.
pub fn failed(run: &Run) -> Vec<usize> {
    (0..27).filter(|&u| !one_to_nine(&run.packets[u])).collect()
}

/// Victor's deal counted instead of sampled: every way he can deal the
/// cells whose three cards differ (three equal cards deal the same either
/// way), and how many of those deals pass. Returns (passing, all deals).
/// Up to 7 such cells, 6^7 = 279,936 deals.
pub fn count_deals(layout: &Layout) -> (u64, u64) {
    const ORDERS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let split: Vec<usize> = (0..CELLS)
        .filter(|&c| layout.cards[c].iter().any(|&d| d != layout.cards[c][0]))
        .collect();
    assert!(split.len() <= 7, "too many split cells to count");
    let all = 6u64.pow(split.len() as u32);
    let mut passing = 0;
    for deal in 0..all {
        let mut dealt = layout.cards;
        let mut k = deal;
        for &c in &split {
            dealt[c] = ORDERS[(k % 6) as usize].map(|i| layout.cards[c][i]);
            k /= 6;
        }
        let mut packets = [[0u8; 9]; 27];
        let mut filled = [0usize; 27];
        for (cell, three) in dealt.iter().enumerate() {
            for (unit, card) in units_of(cell).into_iter().zip(*three) {
                packets[unit][filled[unit]] = card;
                filled[unit] += 1;
            }
        }
        if packets.iter().all(|p| one_to_nine(p)) {
            passing += 1;
        }
    }
    (passing, all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sudoku::tests::{PEGGY, PUZZLE};

    const STUCK: &str = include_str!("../../ch01-cave/stuck.txt");
    const SPLIT: &str = include_str!("../../ch01-cave/split.txt");

    fn layouts() -> (Layout, Layout, Layout) {
        let p = Grid::parse(PUZZLE).unwrap();
        let l = |t| Layout::parse(&p, t).unwrap();
        (l(PEGGY), l(STUCK), l(SPLIT))
    }

    #[test]
    fn peggy_with_the_solution_always_passes() {
        let (good, _, _) = layouts();
        let (mut v, mut p) = (Seeded::new(1), Seeded::new(2));
        for _ in 0..1000 {
            assert!(failed(&run(&good, &mut v, &mut p)).is_empty());
        }
    }

    #[test]
    fn equal_cards_on_a_wrong_grid_are_always_caught() {
        // Lemma 1's first step: three equal cards per cell make a grid,
        // and a wrong grid has a bad row, column or box whatever Victor
        // deals. stuck.txt has two 7s in row 1 and two 2s in row 2.
        let (_, stuck, _) = layouts();
        let (mut v, mut p) = (Seeded::new(3), Seeded::new(4));
        for _ in 0..1000 {
            assert_eq!(failed(&run(&stuck, &mut v, &mut p)), vec![0, 1]);
        }
    }

    #[test]
    fn split_cards_sit_on_two_cells_that_share_nothing() {
        let (_, _, split) = layouts();
        let odd: Vec<usize> = (0..CELLS)
            .filter(|&c| split.cards[c].iter().any(|&d| d != split.cards[c][0]))
            .collect();
        assert_eq!(odd, vec![0, 12]);
        let (a, b) = (units_of(0), units_of(12));
        assert!(a.iter().all(|u| !b.contains(u)));
    }

    #[test]
    fn counted_deals_match_the_paper() {
        // Section 1.9 by hand: 2 of 6 deals on each split cell, 4 of 36.
        let (good, stuck, split) = layouts();
        assert_eq!(count_deals(&good), (1, 1));
        assert_eq!(count_deals(&stuck), (0, 1));
        assert_eq!(count_deals(&split), (4, 36));
    }

    #[test]
    fn parse_checks_the_given_cells() {
        let p = Grid::parse(PUZZLE).unwrap();
        let mut wrong = PEGGY.replace("753892461", "753892416");
        assert!(Layout::parse(&p, &wrong).is_ok()); // no given changed
        wrong = PEGGY.replace("753892461", "735892461");
        assert!(Layout::parse(&p, &wrong).is_err()); // the given 3 moved
        assert!(Layout::parse(&p, "[77]").is_err());
    }
}
