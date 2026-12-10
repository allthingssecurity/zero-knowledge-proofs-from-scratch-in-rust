# Chapter 16, "Your turn": the answers

Try each exercise before reading on. `python3 ch16-what-goes-wrong/byhand.py`
prints the pencil answers (the lines marked §16.12), and
`mum/tests/ch16_yourturn.rs` checks the Rust answers in `mine.rs`.

## 1. Find the missing row

`is_equal` has "d times inv is 1 − out" and nothing else. With x = 3 and
y = 5, d = 3 − 5 = −2, which is 15 on the 17-hour clock. Try out = 1 and
inv = 0: 15 × 0 = 0 and 1 − 1 = 0, so the row holds, and the circuit says
"3 equals 5". In fact every out works, with inv = (1 − out) / d: 17
witnesses. The missing row is chapter 5's second one, "d times out is 0":
when d is not 0 it forces out = 0, and then inv = 1 / d. (When x equals y,
d is 0 and inv may be anything; that is harmless, because inv is only a
helper and out is forced to 1.)

## 2. Forge against a careless hash

On the toy, x' = x − shift × n × (xi − 1) = 1 − 2 × 4 × (5 − 1) = −31,
which is 3 on the 17-hour clock (−31 + 34 = 3). In Rust it is the same
formula on PLONK's clock: `forged_number` in `mine.rs`.

## 3. Write a cheat test

Leo's d is 2^32 + 9,091, so d[32] = 1 and the answer is "no". Set d[32] to
0 and d[31] to 2: 2 × 2^31 = 2^32, so the row "the bits of d add up to it"
still holds, the answer becomes 1 and "date < cutoff" holds. Only the row
"d[31] is 0 or 1" fails (2 × (2 − 1) = 2, not 0). Forget that row and Leo
is in: chapter 5's "200 < 100" at 32 bits.

Setting d[32] to 0 alone is a fine cheat test too, for a different row:
"date < cutoff" holds, and the only row that fails is "the bits of d add up
to it".
