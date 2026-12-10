//! Chapter 1, your turn: the answers in code/ch01-cave/answers/ are right.

use mum::cards::{Layout, count_deals, failed, run};
use mum::seeded::Seeded;
use mum::sudoku::Grid;

#[path = "../../ch01-cave/answers/cheats.rs"]
mod cheats;

const PUZZLE: &str = include_str!("../../ch01-cave/sudoku.txt");
const STUCK: &str = include_str!("../../ch01-cave/stuck.txt");
const ANSWERS: &str = include_str!("../../ch01-cave/answers/README.md");

fn layout(cheat: fn(&mut [[u8; 3]; 81])) -> Layout {
    let puzzle = Grid::parse(PUZZLE).unwrap();
    let mut l = Layout::parse(&puzzle, STUCK).unwrap();
    cheat(&mut l.cards);
    l
}

#[test]
fn exercise_1_the_broken_step_is_the_division() {
    // The "proof" that 2 = 1, each line as (left side, right side), at
    // a = b = 3. Every true step keeps the two sides equal; the first line
    // where they differ is the broken one.
    let (a, b) = (3i64, 3i64);
    let lines = [
        (2, a * a, a * b),
        (3, a * a - b * b, a * b - b * b),
        (4, (a + b) * (a - b), b * (a - b)),
        (5, a + b, b),
        (6, 2 * b, b),
        (7, 2, 1),
    ];
    let first = lines.iter().find(|(_, l, r)| l != r).unwrap().0;
    assert_eq!(first, 5);
    assert!(ANSWERS.contains("**Line 5**"));
}

#[test]
fn exercise_1_odd_plus_even_is_odd() {
    // The answer's lines: (2m + 1) + 2n = 2(m + n) + 1, an odd number.
    for m in 0..100i64 {
        for n in 0..100i64 {
            let sum = (2 * m + 1) + 2 * n;
            assert_eq!(sum, 2 * (m + n) + 1);
            assert_eq!(sum % 2, 1);
        }
    }
}

#[test]
fn exercise_2_thirty_rounds_for_one_in_a_billion() {
    let need = (1..64).find(|&k| 1u64 << k >= 1_000_000_000).unwrap();
    assert_eq!(need, 30);
    assert!(ANSWERS.contains("**30 rounds**"));
}

#[test]
fn exercise_3_each_cheat_scores_what_the_answers_say() {
    assert_eq!(count_deals(&layout(cheats::one_split)), (0, 6));
    assert_eq!(count_deals(&layout(cheats::wrong_way)), (0, 36));
    assert_eq!(count_deals(&layout(cheats::split_two)), (4, 36));
    assert_eq!(count_deals(&layout(cheats::three_digits)), (0, 36));
}

#[test]
fn exercise_3_no_answer_beats_one_in_nine_when_played() {
    for (_, cheat) in cheats::ALL {
        let l = layout(cheat);
        let (mut v, mut p) = (Seeded::new(5), Seeded::new(6));
        let passed = (0..9_000)
            .filter(|_| failed(&run(&l, &mut v, &mut p)).is_empty())
            .count();
        // 1 in 9 of 9,000 is 1,000; a fair wobble stays well inside 1,150.
        assert!(passed <= 1_150, "{passed}");
    }
}
