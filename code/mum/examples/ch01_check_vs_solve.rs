//! Chapter 1: checking a filled-in Sudoku against finding one.
//!   cargo run -q --release --example ch01_check_vs_solve
//! Checking reads 27 groups of 9 cells. Solving tries digits until they fit.

use mum::sudoku::{CELLS, Grid};
use std::hint::black_box;
use std::time::Instant;

const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
const PEGGY: &str = include_str!("../../ch01-cave/peggy.txt");

/// Can digit d go in this cell? Not if its row, column or box has a d.
fn fits(g: &Grid, cell: usize, d: u8) -> bool {
    let (r, c) = (cell / 9, cell % 9);
    let (top, left) = (r / 3 * 3, c / 3 * 3);
    (0..9).all(|i| {
        g.0[r * 9 + i] != d
            && g.0[i * 9 + c] != d
            && g.0[(top + i / 3) * 9 + left + i % 3] != d
    })
}

/// The simplest solver: in the first empty cell try 1 to 9; keep a digit
/// that fits and solve the rest; if nothing fits, empty the cell and go
/// back. `tries` counts every digit written in.
fn solve(g: &mut Grid, tries: &mut u64) -> bool {
    let Some(cell) = (0..CELLS).find(|&c| g.0[c] == 0) else {
        return true; // no empty cell left: solved
    };
    for d in 1..=9 {
        if fits(g, cell, d) {
            g.0[cell] = d;
            *tries += 1;
            if solve(g, tries) {
                return true;
            }
        }
    }
    g.0[cell] = 0;
    false
}

/// Median, smallest and largest of a list of times, in microseconds.
fn spread(mut us: Vec<f64>) -> (f64, f64, f64) {
    us.sort_by(f64::total_cmp);
    (us[us.len() / 2], us[0], us[us.len() - 1])
}

fn commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn main() {
    let puzzle = Grid::parse(PUZZLE).unwrap();
    let peggy = Grid::parse(PEGGY).unwrap();
    const RUNS: usize = 11;
    const CHECKS: u32 = 100_000;

    // Checking: one check takes well under a microsecond, too short to
    // time alone, so each of the 11 timings covers 100,000 checks.
    let mut check_us = Vec::new();
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..CHECKS {
            assert!(black_box(&peggy).solves(black_box(&puzzle)));
        }
        check_us.push(start.elapsed().as_secs_f64() * 1e6 / CHECKS as f64);
    }
    let (med, min, max) = spread(check_us);
    println!("Checking Peggy's grid: 27 groups · 9 cells = 243 cells read");
    println!("  accepted; {med:.3} us per check (median of {RUNS} timings of");
    println!(
        "  {} checks each; min {min:.3}, max {max:.3})",
        commas(CHECKS.into())
    );

    // Solving: the same puzzle, from its 24 given digits.
    let mut solve_us = Vec::new();
    let mut tries = 0;
    for _ in 0..RUNS {
        let mut g = black_box(puzzle.clone());
        tries = 0;
        let start = Instant::now();
        assert!(solve(&mut g, &mut tries));
        solve_us.push(start.elapsed().as_secs_f64() * 1e6);
        assert_eq!(g, peggy);
    }
    let (smed, smin, smax) = spread(solve_us);
    println!(
        "Solving the puzzle by trying digits: {} digits written",
        commas(tries)
    );
    println!(
        "  found Peggy's grid; {:.1} ms per solve (median of {RUNS};",
        smed / 1e3
    );
    println!("  min {:.1}, max {:.1})", smin / 1e3, smax / 1e3);
    println!(
        "Solving took about {} times as long as checking",
        commas((smed / med) as u64)
    );
}
