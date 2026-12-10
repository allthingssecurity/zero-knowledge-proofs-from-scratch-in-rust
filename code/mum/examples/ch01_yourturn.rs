//! Chapter 1, your turn: be the cheat. Write your own layout of cards for
//! the stuck grid in `my_cheat` below, then run
//!   cargo run -q --release --example ch01_yourturn
//! to see how often Victor lets it through, against 1 in 9.
//! `--answers` runs the book's answers (code/ch01-cave/answers/) instead.

use mum::cards::{self, Layout};
use mum::seeded::Seeded;
use mum::sudoku::{CELLS, Grid};

#[path = "../../ch01-cave/answers/cheats.rs"]
mod answers;

/// The cell at row r, column c, both counted from 1: r1c1 is cell 0.
pub fn at(r: usize, c: usize) -> usize {
    (r - 1) * 9 + (c - 1)
}

/// YOUR CHEAT. You start from the stuck grid: three equal cards on every
/// cell, and two cells where no digit fits, r1c1 (it holds 7, row 1 wants
/// a 2) and r2c4 (it holds 2, row 2 wants a 7). Change the three cards on
/// any face-down cell, like this:
///     cards[at(1, 1)] = [7, 7, 2];
/// Victor deals each cell's three cards to its row, column and box, one
/// each, in an order you do not choose.
fn my_cheat(cards: &mut [[u8; 3]; CELLS]) {
    let _ = cards; // write your changes here
}

const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
const STUCK: &str = include_str!("../../ch01-cave/stuck.txt");
const SEED: u64 = 20261210;
const RUNS: u64 = 90_000;

fn try_cheat(name: &str, cheat: fn(&mut [[u8; 3]; CELLS])) {
    let puzzle = Grid::parse(PUZZLE).unwrap();
    let stuck = Layout::parse(&puzzle, STUCK).unwrap();
    let mut layout = stuck.clone();
    cheat(&mut layout.cards);
    println!("{name}");
    if layout.cards == stuck.cards {
        println!("  no cards changed yet: this is the stuck grid");
    }
    for cell in (0..CELLS).filter(|&c| layout.cards[c] != stuck.cards[c]) {
        let [a, b, c] = layout.cards[cell];
        let rc = format!("r{}c{}", cell / 9 + 1, cell % 9 + 1);
        println!("  {rc}  cards {a} {b} {c}");
        if layout.face_up[cell] {
            println!("  {rc} is a given cell: its cards lie face up, and");
            println!("  Victor sees at once that they changed. Caught.\n");
            return;
        }
        if [a, b, c].iter().any(|d| !(1..=9).contains(d)) {
            println!("  {rc}: a card shows 1 to 9 (the ace is 1).\n");
            return;
        }
    }
    let mut victor = Seeded::new(SEED);
    let mut peggy = Seeded::new(SEED + 1);
    let passed = (0..RUNS)
        .filter(|_| {
            let run = cards::run(&layout, &mut victor, &mut peggy);
            cards::failed(&run).is_empty()
        })
        .count();
    let n = passed.to_string();
    let n = match n.len() {
        4.. => format!("{},{}", &n[..n.len() - 3], &n[n.len() - 3..]),
        _ => n,
    };
    print!("  Victor deals 90,000 times: passed {n} times");
    if passed > 0 {
        print!(", 1 in {:.2}", RUNS as f64 / passed as f64);
    }
    println!(" (1 in 9 would be about 10,000)");
    let split = (0..CELLS)
        .filter(|&c| layout.cards[c].iter().any(|&d| d != layout.cards[c][0]))
        .count();
    if split > 7 {
        println!("  ({split} split cells: too many deals to count them all)\n");
        return;
    }
    let (good, all) = cards::count_deals(&layout);
    println!("  every deal counted: {good} of {all} pass");
    // good / all against 1 / 9, without fractions: compare 9 × good, all.
    let verdict = if good == 0 {
        "caught on every deal"
    } else if good == all {
        "never caught: your cards spell a solved grid, so this is no cheat"
    } else if 9 * good < all {
        "worse for you than 1 in 9"
    } else if 9 * good == all {
        "1 in 9: as good as a cheat gets (section 1.9)"
    } else {
        "better than 1 in 9? The paper says no cheat can: look again"
    };
    println!("  {verdict}\n");
}

fn main() {
    if std::env::args().any(|a| a == "--answers") {
        for (name, cheat) in answers::ALL {
            try_cheat(name, cheat);
        }
    } else {
        try_cheat("Your cheat", my_cheat);
    }
}
