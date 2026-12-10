//! Chapter 14: the poll's ballot box. Victor, the organiser, publishes
//! the list's root and the poll's number, then takes ballots: four
//! public numbers (root, stub, poll, vote) and a PLONK proof. He never
//! learns who cast one.

use crate::plonk::{Proof, VerifyingKey, verify};
use veil::bignum::Big;

/// What happened to one ballot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Counted,
    /// the proof is about another list
    WrongRoot,
    /// the proof is for another poll
    WrongPoll,
    /// this stub has voted already
    Repeat,
    /// the proof does not check
    BadProof,
}

impl Verdict {
    pub fn says(self) -> &'static str {
        match self {
            Verdict::Counted => "counted",
            Verdict::WrongRoot => "refused: not this poll's list",
            Verdict::WrongPoll => "refused: not this poll",
            Verdict::Repeat => "refused: this stub has voted",
            Verdict::BadProof => "refused: the proof does not check",
        }
    }
}

pub struct BallotBox {
    pub root: Big,
    pub poll: Big,
    /// the stubs of the ballots counted so far
    pub seen: Vec<Big>,
    pub yes: usize,
    pub no: usize,
}

impl BallotBox {
    pub fn new(root: Big, poll: Big) -> BallotBox {
        BallotBox {
            root,
            poll,
            seen: Vec::new(),
            yes: 0,
            no: 0,
        }
    }

    /// The checks that need no pairing: the right list, the right poll,
    /// a stub not seen before. `public` is root, stub, poll, vote.
    pub fn screen(&self, public: &[Big]) -> Verdict {
        if public[0] != self.root {
            Verdict::WrongRoot
        } else if public[2] != self.poll {
            Verdict::WrongPoll
        } else if self.seen.contains(&public[1]) {
            Verdict::Repeat
        } else {
            Verdict::Counted
        }
    }

    /// Screen, check the proof, and only then keep the stub and count.
    pub fn cast(
        &mut self,
        vk: &VerifyingKey,
        public: &[Big],
        p: &Proof,
    ) -> Result<Verdict, String> {
        if public.len() != 4 {
            return Err("a ballot has four public numbers".into());
        }
        let v = self.screen(public);
        if v != Verdict::Counted {
            return Ok(v);
        }
        if !verify::verify(vk, public, p)? {
            return Ok(Verdict::BadProof);
        }
        self.seen.push(public[1].clone());
        if public[3].is_zero() {
            self.no += 1;
        } else {
            self.yes += 1; // the circuit made sure it is 0 or 1
        }
        Ok(Verdict::Counted)
    }
}
