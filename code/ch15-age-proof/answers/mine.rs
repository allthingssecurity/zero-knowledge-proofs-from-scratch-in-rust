// The answers to chapter 15's Rust exercises (mum/examples/ch15_yourturn.rs
// includes this file; mum/tests/ch15_yourturn.rs checks it).

/// Exercise 2: Sam, born 20 June 1995, 31 on 10 December 2026.
pub fn card() -> (u64, &'static str) {
    (19950620, "Sam")
}

/// Exercise 3: 21 or older on 10 December 2026 means born on or before
/// 10 December 2005, so "born before 11 December 2005".
pub fn cutoff_over_21() -> u64 {
    20051211
}
