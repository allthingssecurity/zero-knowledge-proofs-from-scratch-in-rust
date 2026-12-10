//! The cave: a ring-shaped tunnel with two passages, left and right, joined
//! at the far end by a door that opens only for the magic word (Quisquater,
//! Guillou and others, CRYPTO '89). Peggy says she knows the word; Victor
//! checks, round after round, without ever hearing it.

use crate::seeded::Seeded;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub fn from_coin(heads: bool) -> Side {
        if heads { Side::Left } else { Side::Right }
    }

    pub fn name(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
        }
    }
}

/// What happened in one round, as Victor could tell it afterwards
/// (except `went_in`, which only Peggy saw).
pub struct Round {
    pub went_in: Side,
    pub called: Side,
    pub came_out: Side,
}

impl Round {
    pub fn passed(&self) -> bool {
        self.came_out == self.called
    }
}

/// One round. Peggy walks into a passage of her choice while Victor waits
/// outside; then Victor, at the fork, calls out a side at random.
pub fn round(
    knows_word: bool,
    peggy: &mut Seeded,
    victor: &mut Seeded,
) -> Round {
    let went_in = Side::from_coin(peggy.coin());
    let called = Side::from_coin(victor.coin());
    // With the word she opens the door and walks round to the called side.
    // Without it she can only come back the way she went in.
    let came_out = if knows_word { called } else { went_in };
    Round {
        went_in,
        called,
        came_out,
    }
}

/// Up to `rounds` rounds. Victor goes home at the first failure, so the
/// game returns every round played; Peggy passed if the last one passed
/// and there were `rounds` of them.
pub fn game(
    knows_word: bool,
    rounds: usize,
    peggy: &mut Seeded,
    victor: &mut Seeded,
) -> Vec<Round> {
    let mut played = Vec::new();
    for _ in 0..rounds {
        let r = round(knows_word, peggy, victor);
        let passed = r.passed();
        played.push(r);
        if !passed {
            break;
        }
    }
    played
}

/// The round a cheating Peggy is caught in (1, 2, ...), or `None` if she
/// survives all `rounds`. The same game as above, without keeping a record,
/// so that a hundred million games take a few seconds.
pub fn caught_in(
    rounds: usize,
    peggy: &mut Seeded,
    victor: &mut Seeded,
) -> Option<usize> {
    (1..=rounds).find(|_| !round(false, peggy, victor).passed())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peggy_with_the_word_always_passes() {
        let (mut p, mut v) = (Seeded::new(1), Seeded::new(2));
        for _ in 0..1000 {
            let g = game(true, 20, &mut p, &mut v);
            assert_eq!(g.len(), 20);
            assert!(g.iter().all(Round::passed));
        }
    }

    #[test]
    fn a_cheat_passes_a_round_only_when_victor_calls_her_side() {
        let (mut p, mut v) = (Seeded::new(3), Seeded::new(4));
        for _ in 0..1000 {
            let r = round(false, &mut p, &mut v);
            assert_eq!(r.passed(), r.went_in == r.called);
        }
    }

    #[test]
    fn a_cheat_survives_one_round_about_half_the_time() {
        let (mut p, mut v) = (Seeded::new(5), Seeded::new(6));
        let n = 100_000;
        let ok = (0..n).filter(|_| caught_in(1, &mut p, &mut v).is_none());
        let ok = ok.count();
        assert!((49_000..51_000).contains(&ok), "survived {ok} of {n}");
    }
}
