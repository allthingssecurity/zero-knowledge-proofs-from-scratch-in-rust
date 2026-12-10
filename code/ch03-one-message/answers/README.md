# Chapter 3, your turn: answers

Try each exercise before you read its answer. `mum/tests/ch03_yourturn.rs`
checks every answer here (`cargo test -p mum`); `numbers.txt` holds the
numbers and `forgery.rs` the forgery.

## 1. A Schnorr proof by hand

On the 23-hour clock with g = 2, x = 9, r = 4, c = 5.

1. y = 2^9. Walking: 2, 4, 8, 16, 9, 18, 13, 3, 6, so y = 6.
2. t = 2^4 = 16.
3. s = r + c·x on the 11-hour clock: 4 + 5 × 9 = 4 + 45 = 49, and
   49 = 4 × 11 + 5, so s = 5.
4. Victor's check, left side: 2^5 = 32 = 23 + 9, so 9.
5. Right side: y^5 = 6^5. Since 6 = 2^9, 6^5 = 2^45, and 45 = 4 × 11 + 1,
   so 2^45 = 2^1 = 2. Then t × 2 = 16 × 2 = 32 = 23 + 9, so 9.
6. Both sides are 9: the proof passes. `-- schnorr 16 5` says right.

## 2. Two answers to one t

On the 47-hour clock with g = 2 (2^23 = 1 there, so steps live on the
23-hour clock): t = 37 was answered twice, (c, s) = (6, 8) and (11, 14).

1. s2 - s1 = 14 - 8 = 6 and c2 - c1 = 11 - 6 = 5.
2. x = 6 / 5 on the 23-hour clock. The inverse of 5: 24 is not a multiple
   of 5, 47 is not, 70 = 5 × 14 is. So 5 × 14 = 70 = 3 × 23 + 1, and
   1/5 = 14.
3. x = 6 × 14 = 84 = 3 × 23 + 15, so x = 15.
4. Check: 2^15 = 32,768 = 697 × 47 + 9, so 2^15 = 9 = y on the 47-hour
   clock. `-- rewind 15` says right.
5. The nonce: s = r + c × x, so r = s - c × x. With the first answer,
   r = 8 - 6 × 15 = 8 - 90 = -82, on the 23-hour clock of steps
   -82 + 4 × 23 = 10, so r = 10. Check: 2^10 = 1,024 = 21 × 47 + 37, so
   2^10 = 37 = t.

## 3. The forgery

`forgery.rs`. The careless server's challenge does not depend on t, so
the forger knows it before she sends anything: exactly the position of the
simulator in section 3.6. Pick any s, set t = g^s / y^c, and the check
g^s = t·y^c holds by construction. The full check rejects the same
proof, because its c is a hash of t, y and the rest, and that c is not
the one the forger built t for.
