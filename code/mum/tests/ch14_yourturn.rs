//! The answers to chapter 14's "Your turn", in code/ch14-membership/answers/:
//! the 4-member toy tree and member 3's path, the stubs of poll 5, and the
//! reader's club with two cheats.

#[path = "../examples/ch14_yourturn.rs"]
#[allow(dead_code)]
mod yourturn;

use mum::merkle::{Tree, climb, toy};
use yourturn::{answers, check_all};

#[test]
fn exercise_1_four_members_and_member_3s_path() {
    let leaves: Vec<u64> = [8, 2, 11, 14].iter().map(|&s| toy(s, 0)).collect();
    assert_eq!(leaves, vec![14, 13, 6, 15]);
    let t = Tree::build(leaves.clone(), |a, b| toy(*a, *b));
    assert_eq!(t.levels[1], vec![12, 15]);
    assert_eq!(*t.root(), 16);
    let p = t.path(2);
    assert_eq!(p.neighbours, vec![15, 12]);
    assert_eq!(p.right, vec![false, true]);
    assert_eq!(climb(&leaves[2], &p, |a, b| toy(*a, *b)), 16);
}

#[test]
fn exercise_2_the_stubs_of_poll_5() {
    let stubs: Vec<u64> = [8, 2, 11, 14].iter().map(|&s| toy(s, 5)).collect();
    assert_eq!(stubs, vec![5, 4, 14, 6]);
    // the arrivals 5, 14, 4, 14, 6: the fourth repeats member 3's stub
    let arrived = [5, 14, 4, 14, 6];
    let first_repeat = (1..arrived.len())
        .find(|&i| arrived[..i].contains(&arrived[i]))
        .expect("a repeat");
    assert_eq!(first_repeat, 3);
    assert_eq!(stubs.iter().position(|&s| s == 14), Some(2));
}

#[test]
fn exercise_4_the_answers_pass() {
    check_all(answers::members, answers::cheats).expect("the answers pass");
}
