//! The answers to chapter 2's "Your turn", in code/ch02-envelopes/answers/,
//! must pass the same checks the example runs.

#[path = "../examples/ch02_yourturn.rs"]
mod yourturn;

const OPEN: &str = include_str!("../../ch02-envelopes/answers/open.txt");
const ROUNDS: &str = include_str!("../../ch02-envelopes/answers/rounds.txt");
const MAP: &str = include_str!("../../ch02-envelopes/answers/new-england.txt");
const COLOURING: &str =
    include_str!("../../ch02-envelopes/answers/new-england-colouring.txt");

fn numbers(text: &str) -> Vec<u64> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .flat_map(|l| l.split_whitespace())
        .map(|w| w.parse().unwrap())
        .collect()
}

#[test]
fn exercise_1_the_real_opening() {
    let n = numbers(OPEN)[0] as usize;
    assert!(yourturn::check_open(n).is_ok());
    let wrong = (1..=3)
        .filter(|&i| yourturn::check_open(i).is_err())
        .count();
    assert_eq!(wrong, 2);
}

#[test]
fn exercise_2_the_fewest_rounds() {
    let v = numbers(ROUNDS);
    assert!(yourturn::check_rounds(v[0] as usize, v[1]).is_ok());
    assert!(yourturn::check_rounds(v[0] as usize, v[1] - 1).is_err());
}

#[test]
fn exercise_3_a_map_of_your_own() {
    assert!(yourturn::check_map(MAP, COLOURING).is_ok());
    // The same map with one region recoloured to match a neighbour.
    let broken = COLOURING.replace("NH green", "NH red");
    assert!(yourturn::check_map(MAP, &broken).is_err());
}
