# Chapter 14, "Your turn": the answers

Try each exercise before reading on. `python3 ch14-membership/byhand.py`
prints the pencil answers (the lines marked §14.11), and
`mum/tests/ch14_yourturn.rs` checks exercises 1, 2 and 4. Every number in
exercises 1 and 2 is on the 17-hour clock with the chapter's toy hash,
h(a, b) = 3 × a + 5 × b + 7.

## 1. A tree of four, and member 3's path

The leaves, h(secret, 0) = 3 × secret + 7:

| member | secret | leaf |
|--------|--------|------------------------------------------|
| 1      | 8      | 3 × 8 + 7 = 31 = 1 × 17 + 14, so 14      |
| 2      | 2      | 3 × 2 + 7 = 13                           |
| 3      | 11     | 3 × 11 + 7 = 40 = 2 × 17 + 6, so 6       |
| 4      | 14     | 3 × 14 + 7 = 49 = 2 × 17 + 15, so 15     |

Level 1:

- members 1 and 2: h(14, 13) = 42 + 65 + 7 = 114 = 6 × 17 + 12, so 12;
- members 3 and 4: h(6, 15) = 18 + 75 + 7 = 100 = 5 × 17 + 15, so 15.

The root: h(12, 15) = 36 + 75 + 7 = 118 = 6 × 17 + 16, so **16**.

Member 3's path: her neighbour at level 0 is member 4's leaf, 15, and she
is on the left; at level 1 her neighbour is 12 (the pair of members 1 and
2), and she is on the right. So the path is **15, 12** with the sides
**left, right**. The climb: h(6, 15) = 15, then h(12, 15) = 16, the root.

## 2. The stubs of poll 5, and the double vote

Each stub is h(secret, 5) = 3 × secret + 25 + 7:

| member | stub                                      |
|--------|-------------------------------------------|
| 1      | 24 + 25 + 7 = 56 = 3 × 17 + 5, so 5       |
| 2      | 6 + 25 + 7 = 38 = 2 × 17 + 4, so 4        |
| 3      | 33 + 25 + 7 = 65 = 3 × 17 + 14, so 14     |
| 4      | 42 + 25 + 7 = 74 = 4 × 17 + 6, so 6       |

The stubs arrive as 5, 14, 4, 14, 6. Victor counts 5, 14 and 4, and
refuses the **fourth ballot**: 14 is already kept. You can say it was
**member 3**, because you know the secrets and can work out each stub.
Victor cannot: he has only the stubs, and with Poseidon (not the toy) he
cannot work back from a leaf to a secret to match them.

## 3. A bigger club in circom

`counts.sh` compiles both (results/raw/ch14-counts.txt):

| tree | members | rows with a multiplication | rows without |
|------|---------|----------------------------|--------------|
| `Membership(3)` | 8 | 1,195 | 1,298 |
| `Membership(4)` | 16 | 1,440 | 1,573 |
| `Membership(10)` | 1,024 | 2,910 | 3,223 |

Each level adds 1,440 − 1,195 = 245 rows with a multiplication: 243 for
Poseidon of the pair, 1 for "side is 0 or 1" and 1 for the select. From 3
levels to 10 is 7 levels, and 7 × 245 = 1,715 = 2,910 − 1,195. With PLONK,
mum's count (section 14.5) is 3,535 rows for 16 members, which still fits
the Hermez 2^12 file (4,096 rows), and 7,369 for 1,024 members, which needs
the 2^13 file (8,192 rows). The tree grows by one level each time the club
doubles, so the cost grows with the number of levels, not the members.

## 4. Your own poll, and two cheats

`mine.rs` takes exercise 1's club (secrets 8, 2, 11, 14) and two cheats,
both refused, for different reasons:

1. **Member 3 votes again**, the other way. Her secret, path and rows are
   all fine, so her prover would make a proof; but her stub for poll 5 is
   the same as before, and Victor's box has kept it: "refused: this stub
   has voted".
2. **A newcomer makes her own list.** With secret 99 she builds the club's
   tree with her leaf in member 1's place, and proves membership of that.
   Every row holds; the root is not the club's: "refused: not this poll's
   list".

Other cheats work too, each refused for its own reason: a member's ballot
with the wrong poll number ("not this poll"), a stub made up at random
(its row "the stub" fails, so no proof), an outsider borrowing a member's
path (the row "the root" fails), or a vote of 2 (the row "the vote is 0 or
1" fails). What no cheat can do is get a second vote counted: every way to
a fresh stub needs a fresh secret, and every fresh secret needs a leaf on
the club's list.
