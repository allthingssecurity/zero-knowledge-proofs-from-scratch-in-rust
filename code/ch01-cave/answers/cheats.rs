// Chapter 1, your turn, exercise 3: answers. Each is a `my_cheat` you can
// paste into mum/examples/ch01_yourturn.rs; `--answers` runs them all, and
// mum/tests/ch01_answers.rs checks what each one scores.
//
// The stuck grid holds 27 cards of every digit: 9 cells of each, three
// cards a cell. All 27 packets of 1 to 9 together hold 27 of every digit
// too. So a layout that changes how many 7s or 2s there are is caught on
// every deal, whatever Victor does.

/// r1c1 is cell 0; r2c4 is cell 12 (row 2 starts at cell 9).
const R1C1: usize = 0;
const R2C4: usize = 12;

/// One split cell: row 1 can now get its 2, but there are 26 sevens and
/// 28 twos on the table. Caught on every deal: 0 of 6.
pub fn one_split(cards: &mut [[u8; 3]; 81]) {
    cards[R1C1] = [7, 7, 2];
}

/// Both cells split, the wrong way round: r1c1 gets one 7 and two 2s.
/// The counts are right again, but column 1 and box 1 both need a 7 from
/// r1c1, and it has only one. Caught on every deal: 0 of 36.
pub fn wrong_way(cards: &mut [[u8; 3]; 81]) {
    cards[R1C1] = [7, 2, 2];
    cards[R2C4] = [2, 7, 7];
}

/// Section 1.9's cheat: 2 of 6 deals right on each cell, 4 of 36 in all.
/// The best a cheat can do: 1 in 9.
pub fn split_two(cards: &mut [[u8; 3]; 81]) {
    cards[R1C1] = [7, 7, 2];
    cards[R2C4] = [2, 2, 7];
}

/// A third digit on a cell: r1c1 gets 7, 2 and 5. Now there are 28 fives:
/// caught on every deal, 0 of 36.
pub fn three_digits(cards: &mut [[u8; 3]; 81]) {
    cards[R1C1] = [7, 2, 5];
    cards[R2C4] = [2, 2, 7];
}

#[allow(clippy::type_complexity)]
pub const ALL: [(&str, fn(&mut [[u8; 3]; 81])); 4] = [
    ("Answer: one split cell", one_split),
    ("Answer: two split cells, the wrong way round", wrong_way),
    ("Answer: two split cells, section 1.9", split_two),
    ("Answer: a third digit on a cell", three_digits),
];
