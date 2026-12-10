#!/usr/bin/env python3
"""Chapter 5's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them."""

R = 21888242871839275222246405745257275088548364400416034343698204186575808495617


def bits(v, n):
    """v's n bits, lowest first."""
    return [(v >> i) & 1 for i in range(n)]


def low_first(v, n):
    """v's n bits as the book and mum print them: lowest first."""
    return " ".join(str(b) for b in bits(v, n))


# §5.1: "less than" on a clock
print(f"§5.1 a week, a 7-day clock: Monday (0) to Friday (4) is {(4 - 0) % 7} days; Friday to Monday is {(0 - 4) % 7} days")
print(f"§5.1 23-hour clock: 20 + 5 = {20 + 5} = 1 × 23 + {(20 + 5) % 23}, so {(20 + 5) % 23}")
print(f"§5.1 from 3 forward to 20: {(20 - 3) % 23} steps; from 20 forward to 3: {(3 - 20) % 23} steps")
print(f"§5.1 3 − 6 on the 23-hour clock: {(3 - 6) % 23}")

# §5.2: "this wire is 0 or 1"
for x in [0, 1, 2, 13]:
    print(f"§5.2 x = {x}: x × (x − 1) = {x} × {x - 1} = {x * (x - 1)}")
print(f"§5.2 on the 23-hour clock, 13 × 12 = {13 * 12} = 6 × 23 + {13 * 12 % 23}")

# §5.3: bits
print(f"§5.3 13 = 1 + 4 + 8; bits lowest first {low_first(13, 4)}")
print(f"§5.3 1 × 1 + 0 × 2 + 1 × 4 + 1 × 8 = {1 * 1 + 0 * 2 + 1 * 4 + 1 * 8}")
print(f"§5.3 the largest 4-bit number: 1 + 2 + 4 + 8 = {1 + 2 + 4 + 8}; there are {2 ** 4} of them, 0 to 15")
print(f"§5.3 20 in 4 bits: no; its low 4 bits, lowest first, {low_first(20, 4)} give {20 % 16}")
print(f"§5.3 a cheat's bits 13, 0, 0, 0 add up to {13 * 1}; the bit row: 13 × 12 = {13 * 12}")
print(f"§5.3 5 bits on the 23-hour clock reach 1 + 2 + 4 + 8 + 16 = {31}, past 23: "
      f"8 + 16 = 24 = 23 + 1, so bits 0 0 0 1 1 would be {24 % 23}")
print(f"§5.3 the 254-bit clock: 2^253 < r: {2 ** 253 < R}; 2^254 > r: {2 ** 254 > R}; r has {R.bit_length()} bits")
print(f"§5.3 bits(13, 4): {4} bit rows + 1 sum row = {4 + 1} rows")

# §5.4: less than
for x, y in [(3, 6), (6, 3), (5, 5)]:
    d = x + 8 - y
    print(f"§5.4 {x} < {y}? d = {x} + 8 − {y} = {d}, bits worth 1 2 4 8: {low_first(d, 4)}; "
          f"top bit {d >> 3}: answer {1 - (d >> 3)}")
print(f"§5.4 the till in coins: 5 = 4 + 1 = {4 + 1}; 11 = 8 + 2 + 1 = {8 + 2 + 1}; 8 = 8")
print(f"§5.4 3-bit numbers 0 to 7: d runs from 0 + 8 − 7 = {0 + 8 - 7} to 7 + 8 − 0 = {7 + 8 - 0}, "
      f"so 4 bits always fit")
print(f"§5.4 rows for n bits: (n + 1) bit rows + 1 sum row = n + 2; n = 3: {3 + 2}; n = 32: {32 + 2}")
d = (22 + 8 - 6) % 23
print(f"§5.4 the wrap: 22 is −1 on the 23-hour clock; 22 + 8 − 6 = {22 + 8 - 6} = 23 + {d}, "
      f"so d = {d}, bits {low_first(d, 4)}: top bit 0, '22 < 6' passes")
for x, y in [(100, 200), (200, 100)]:
    d = x + 256 - y
    print(f"§5.4 8 bits, float 2^8 = {2 ** 8}: {x} < {y}? d = {x} + 256 − {y} = {d}; "
          f"top bit (256) {d >> 8}: answer {1 - (d >> 8)}")
print(f"§5.4 156 = 4 + 8 + 16 + 128 = {4 + 8 + 16 + 128}; 356 = 256 + 100 = {256 + 100}")
print(f"§5.4 8 bits: d from 0 + 256 − 255 = {0 + 256 - 255} to 255 + 256 − 0 = {255 + 256} "
      f"= 2^9 − 1 = {2 ** 9 - 1}; 9 bit rows + 1 sum row = {9 + 1} = 8 + 2")
print(f"§5.4 dates: 2^24 = {2 ** 24:,} < 20,081,211 < 2^25 = {2 ** 25:,}; 2^32 = {2 ** 32:,}; "
      f"99,991,231 < 2^32: {99991231 < 2 ** 32}")
for date in [20080314, 20090101]:
    d = date + 2 ** 32 - 20081211
    print(f"§5.4 born {date}: {date} − 20081211 = {date - 20081211}; d = {d:,}; "
          f"top bit (2^32) {d >> 32}: answer {1 - (d >> 32)}")
d = (R - 1 + 2 ** 32 - 20081211) % R
print(f"§5.4 born −1: d = −1 + 2^32 − 20081211 = {d:,} = 2^32 − 20,081,212: {d == 2 ** 32 - 20081212}; "
      f"below 2^32: {d < 2 ** 32}; lowest first {''.join(map(str, bits(d, 33)))}")
print(f"§5.4 the wrap, step by step: r − 1 + 2^32 = r + {2 ** 32 - 1:,}, so {(R - 1 + 2 ** 32) % R:,}; "
      f"{2 ** 32 - 1:,} − 20,081,211 = {2 ** 32 - 1 - 20081211:,}; "
      f"below 2^32 = {2 ** 32:,}: {2 ** 32 - 1 - 20081211 < 2 ** 32}; answer 1 − 0 = 1")
print(f"§5.4 Mia's circuit: 33 rows (date's bits) + 34 (less than) + 1 (answer is 1) = {33 + 34 + 1}")
print(f"§5.4 −1's low 32 bits add up to {(R - 1) % 2 ** 32}")

# §5.5: is zero
print(f"§5.5 23-hour clock: 5 × 14 = {5 * 14} = 3 × 23 + {5 * 14 % 23}, so 1/5 = {pow(5, -1, 23)}")
print(f"§5.5 x = 5: out = 1 − 5 × 14 = 1 − 1 = 0; row 2: 5 × 0 = 0")
print(f"§5.5 x = 0: inv = 0, out = 1; row 1: 0 × 0 = 0 = 1 − 1; row 2: 0 × 1 = 0")
print(f"§5.5 cheat x = 5, out = 1, inv = 0: row 1: 5 × 0 = 0 = 1 − 1, holds; row 2: 5 × 1 = {5 * 1}, not 0")
print(f"§5.5 cheat x = 0, out = 0: row 1: 0 × inv = 0, but 1 − 0 = 1")
print(f"§5.5 1/5 on the 254-bit clock starts {str(pow(5, -1, R))[:8]}")

# §5.6: select
for c in [1, 0]:
    print(f"§5.6 c = {c}: {c} × 1000 + {1 - c} × 50 = {c * 1000 + (1 - c) * 50}")
print(f"§5.6 the gap: 1000 − 50 = {1000 - 50}")
for c in [1, 0, 2]:
    print(f"§5.6 c = {c}: {c} × (1000 − 50) + 50 = {c} × 950 + 50 = {c * 950 + 50}")
print(f"§5.6 c = 2, the bit row: 2 × (2 − 1) = {2 * 1}")

# §5.7: the reader's circuits
print(f"§5.7 91 = 7 × 13 = 1 × 91: divisors {[k for k in range(1, 92) if 91 % k == 0]}")
print(f"§5.7 91 < 2^7 = {2 ** 7}; 127 × 127 = {127 * 127:,}, far below r")
print(f"§5.7 one half on the 23-hour clock: 2 × 12 = {2 * 12} = 23 + {2 * 12 % 23}, so 1/2 = {pow(2, -1, 23)}")
y = (R + 91) // 2
print(f"§5.7 y = (r + 91) / 2 = {y}")
print(f"§5.7 2 × y = r + 91, which is 91 on the clock: {2 * y % R}")
print(f"§5.7 factor: 1 (product) + 2 (not 1) + 2 × 8 (bits) = {1 + 2 + 2 * 8} rows; "
      f"wires 1 + 1 + 2 + 2 + 14 = {1 + 1 + 2 + 2 + 14}")
print(f"§5.7 cubic: x = 4: 64 + 4 + 5 = {64 + 4 + 5}; x = 3: {27 + 3 + 5}")
print(f"§5.7 x^3 + x − 30 = (x − 3)(x^2 + 3x + 10): at x = 5, {5 ** 3 + 5 - 30} = {(5 - 3) * (25 + 15 + 10)}")
print(f"§5.7 x^2 + 3x + 10 = 0 needs a square root of 9 − 40 = −31; "
      f"−31 is a square on the 254-bit clock: {pow(-31 % R, (R - 1) // 2, R) == 1}")
print(f"§5.7 between: 8 (x's bits) + 2 × (8 + 1 + 1) = {8 + 2 * (8 + 1 + 1)} rows; "
      f"wires 1 + 2 + 1 + 7 + 8 + 8 = {1 + 2 + 1 + 7 + 8 + 8}")
for x in [19, 18, 120, 17, 121]:
    a = 17 + 128 - x
    b = x + 128 - 121
    ok = (a < 128) and (0 <= b < 128)
    print(f"§5.7 x = {x}: above d = 17 + 128 − {x} = {a}, below d = {x} + 128 − 121 = {b}: "
          f"{'passes' if ok else 'fails'}")

# §5.8: circom's counts
print(f"§5.8 less than 32: mum 33 + 1 = {33 + 1}; circom 33 + 3 = {33 + 3}")
print(f"§5.8 factor: mum {19}, circom 17 + 4 = {17 + 4}; between: mum {28}, circom 23 + 9 = {23 + 9}")
print(f"§5.8 between, non-linear: mum 7 + 2 × 8 = {7 + 2 * 8}, the same as circom's 23")

# §5.9: the lie
d = 200 + 256 - 100
print(f"§5.9 200 < 100? d = 200 + 256 − 100 = {d} = 256 + {d - 256}; true bits lowest first {low_first(d, 9)}")
lie = [0, 0, 1, 0, 0, 1, 1, 2, 0]
print(f"§5.9 the cheat's bits lowest first {lie}: "
      f"{' + '.join(f'{b} × {2 ** i}' for i, b in enumerate(lie) if b)} = "
      f"{sum(b << i for i, b in enumerate(lie))}")
print(f"§5.9 4 + 32 + 64 + 2 × 128 = {4 + 32 + 64 + 2 * 128}; the bit row for 2: 2 × 1 = {2 * 1}")
print(f"§5.9 rows: 9 bit rows + 1 sum + 1 answer = {9 + 1 + 1}")

# §5.10: anatomy of "between 18 and 120", x = 19
print(f"§5.10 19 = 1 + 2 + 16: bits lowest first {low_first(19, 7)}")
print(f"§5.10 above: d = 17 + 128 − 19 = {17 + 128 - 19} = 2 + 4 + 8 + 16 + 32 + 64; lowest first {low_first(126, 8)}")
print(f"§5.10 below: d = 19 + 128 − 121 = {19 + 128 - 121} = 2 + 8 + 16; lowest first {low_first(26, 8)}")
print(f"§5.10 witness: 27 × 32 = {27 * 32} bytes; Victor 3 × 32 = {3 * 32}; Peggy 24 × 32 = {24 * 32}")

# §5.12: your turn, by hand
print(f"§5.12 90 = 2 + 8 + 16 + 64: 7 bits lowest first {low_first(90, 7)}")
d = 5 + 16 - 9
print(f"§5.12 5 < 9 with 4 bits: d = 5 + 16 − 9 = {d}; lowest first {low_first(d, 5)}")
for i, b in enumerate(bits(d, 5)):
    print(f"§5.12 row {i + 1}: d[{i}] × (d[{i}] − 1) = {b} × {b - 1} = {b * (b - 1)}")
print(f"§5.12 row 6: (d[0] + 2 d[1] + 4 d[2] + 8 d[3] + 16 d[4]) × 1 = "
      f"{sum(b << i for i, b in enumerate(bits(d, 5)))} = 5 + 16 − 9")
print(f"§5.12 the answer: 1 − d[4] = {1 - (d >> 4)}; 9 < 5: d = 9 + 16 − 5 = {9 + 16 - 5}, lowest first {low_first(20, 5)}, answer {1 - (20 >> 4)}")
print(f"§5.12 7 × 7 = {7 * 7}; (−7) × (−7) = {(-7) * (-7)}; on the 254-bit clock (r − 7)^2 = {(R - 7) ** 2 % R}")
print(f"§5.12 max: 9 + 1 rows (less than, 8 bits) + 1 (select) = {9 + 1 + 1}")
for m in [1, 0, 5, 2, 3]:
    print(f"§5.12 shop: member = {m}: {m} × (80 − 100) + 100 = {m * (80 - 100) + 100}")
print(f"§5.12 square: 1 × 1 = {1 * 1}, 8 × 8 = {8 * 8}, 49 × 49 = {49 * 49:,}; 7 fits in 3 bits: "
      f"{7 < 2 ** 3}, 3 + 1 = {3 + 1} more rows")
print(f"§5.12 shop fixed: member = 5, the bit row: 5 × 4 = {5 * 4}")
