#!/usr/bin/env python3
"""Chapter 4's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them."""
from itertools import combinations_with_replacement as multisets_of
from math import prod

R = 21888242871839275222246405745257275088548364400416034343698204186575808495617


# §4.2: x^3 + x + 5 = 35 as gates, x = 3, on the 23-hour clock
x = 3
print(f"§4.2 x × x = {x} × {x} = {x * x}")
print(f"§4.2 x2 × x = 9 × 3 = {9 * 3} = 1 × 23 + {27 % 23}, so {27 % 23}")
print(f"§4.2 x3 + x = 4 + 3 = {4 + 3}")
print(f"§4.2 + 5: 7 + 5 = {7 + 5}")
print(f"§4.2 35 = 1 × 23 + {35 % 23}, so the claim on this clock is out = 12")
print(f"§4.2 wires on the 23-hour clock (one, out, x, x2, x3): 1, 12, 3, 9, 4")
print(f"§4.2 x with x^3 + x + 5 = 12 on the 23-hour clock: "
      f"{[v for v in range(23) if (v ** 3 + v + 5) % 23 == 12]}")
print(f"§4.2 on a huge clock nothing wraps: 3 × 3 × 3 = {3 ** 3}, "
      f"27 + 3 + 5 = {27 + 3 + 5}")

# §4.3: the three rows, as weights times wires
w = {"one": 1, "out": 35, "x": 3, "x2": 9, "x3": 27}
rows = [
    ({"x": 1}, {"x": 1}, {"x2": 1}),
    ({"x2": 1}, {"x": 1}, {"x3": 1}),
    ({"x3": 1, "x": 1, "one": 5}, {"one": 1}, {"out": 1}),
]


def side(s, w):
    return sum(k * w[n] for n, k in s.items())


for i, (a, b, c) in enumerate(rows, 1):
    A, B, C = side(a, w), side(b, w), side(c, w)
    print(f"§4.3 row {i}: a = {A}, b = {B}, c = {C}; {A} × {B} = {A * B}: "
          f"{'holds' if A * B == C else 'fails'}")
print(f"§4.3 row 3, a in full: 5 × 1 + 1 × 3 + 1 × 27 = {5 * 1 + 1 * 3 + 1 * 27}")
cheat = {"one": 1, "out": 35, "x": 4, "x2": 16, "x3": 64}
for i, (a, b, c) in enumerate(rows, 1):
    A, B, C = side(a, cheat), side(b, cheat), side(c, cheat)
    print(f"§4.4 cheat x = 4, row {i}: {A} × {B} = {A * B}, c = {C}: "
          f"{'holds' if A * B == C else 'fails'}")
cheat["x3"] = 27
for i, (a, b, c) in enumerate(rows, 1):
    A, B, C = side(a, cheat), side(b, cheat), side(c, cheat)
    print(f"§4.4 cheat writes x3 = 27, row {i}: {A} × {B} = {A * B}, c = {C}: "
          f"{'holds' if A * B == C else 'fails'}")


# §4.5: the range check, (x - 1)(x - 2)(x - 3)(x - 4) = 0 on the 4-by-4 grid
def chain(x, top, n=None, low=1):
    """The running products (x - low)(x - low - 1)..., reduced mod n."""
    out, acc = [], x - low
    for k in range(low + 1, top + 1):
        prod = acc * (x - k)
        out.append((acc, x - k, prod if n is None else prod % n))
        acc = prod if n is None else prod % n
    return out


for xv in (3, 5):
    for a, b, p in chain(xv, 4):
        print(f"§4.5 x = {xv}: {a} × {b} = {p}")
print(f"§4.5 on the 12-hour clock, x = 6: 5 × 4 = 20 = 12 + 8; "
      f"8 × 3 = 24 = 2 × 12 + 0; 0 × 2 = 0: {[p for _, _, p in chain(6, 4, 12)]}")
print(f"§4.5 on the 23-hour clock, x = 6: 5 × 4 = 20; 20 × 3 = 60 = 2 × 23 + 14; "
      f"14 × 2 = 28 = 23 + 5: {[p for _, _, p in chain(6, 4, 23)]}")
print(f"§4.5 multiplications per cell: 4 × 4 grid {4 - 1}, 9 × 9 grid {9 - 1}")

# §4.6: all different
print(f"§4.6 1 + 2 + 3 + 4 = {1 + 2 + 3 + 4}; 1 + 1 + 4 + 4 = {1 + 1 + 4 + 4}")
multisets = [m for m in multisets_of(range(1, 5), 4)
             if sum(m) == 10]
print(f"§4.6 4 × 4: groups of 1 to 4 with sum 10: "
      f"{[(m, prod(m)) for m in multisets]}")
print(f"§4.6 4 × 4: sum 10 and product 24: {[m for m in multisets if prod(m) == 24]}")
print(f"§4.6 9 × 9: 1 + 2 + ... + 9 = {sum(range(1, 10))}; nine 5s: {9 * 5}")
fake = (1, 2, 4, 4, 4, 5, 7, 9, 9)
print(f"§4.6 9 × 9: 1 × 2 × ... × 9 = {prod(range(1, 10))}")
print(f"§4.6 {fake}: sum {sum(fake)}, product {prod(fake)}")
nines = [m for m in multisets_of(range(1, 10), 9)
         if sum(m) == 45 and prod(m) == 362880]
print(f"§4.6 9 × 9: groups of 1 to 9 with sum 45 and product 362,880: {len(nines)}: {nines}")
print(f"§4.6 on the 23-hour clock: (3 - 1) × inv = 1: inv = {pow(2, -1, 23)} "
      f"(2 × 12 = 24 = 23 + 1)")
print(f"§4.6 (3 - 3) × inv = 0 × inv = 0 for every inv, never 1")
print(f"§4.6 pairs in a group: 4 × 3 / 2 = {4 * 3 // 2}; 9 × 8 / 2 = {9 * 8 // 2}")
print(f"§4.6 on the 254-bit clock, 1/2 = {pow(2, -1, R)} = (r + 1) / 2: "
      f"{pow(2, -1, R) == (R + 1) // 2}")

# §4.7: the givens, p x (s - p) = 0
for p, s in ((0, 7), (3, 3), (3, 4)):
    print(f"§4.7 puzzle {p}, digit {s}: {p} × ({s} - {p}) = {p * (s - p)}")

# §4.8: counting
print(f"§4.8 4 × 4: 16 × 3 = {16 * 3}; 12 × 6 = {12 * 6}; 16 × 1 = 16; "
      f"total {16 * 3 + 12 * 6 + 16}")
print(f"§4.8 9 × 9: 81 × 8 = {81 * 8}; 27 × 36 = {27 * 36}; 81 × 1 = 81; "
      f"total {81 * 8 + 27 * 36 + 81}")
print(f"§4.8 wires 4 × 4: 1 + 16 + 16 + 16 × 2 + 72 = {1 + 16 + 16 + 16 * 2 + 72}")
print(f"§4.8 wires 9 × 9: 1 + 81 + 81 + 81 × 7 + 972 = {1 + 81 + 81 + 81 * 7 + 972}")
print(f"§4.8 r has {R.bit_length()} bits: {R}")
print(f"§4.8 pairs counted in two groups: 972 - 810 = {972 - 810}; "
      f"each pair once: {81 * 8 + 810 + 81}")

# §4.9: the wrong grids
print(f"§4.9 stuck grid: (7 - 7) × 0 = 0, not 1")
print(f"§4.9 swapped grid: given 2, digit 1: 2 × (1 - 2) = {2 * (1 - 2)}; "
      f"given 1, digit 2: 1 × (2 - 1) = {1 * (2 - 1)}")
print(f"§4.9 swapped grid: givens that are 1 or 2: 3 ones + 2 twos = 5")
for a, b, p in chain(0, 9):
    print(f"§4.9 empty cell, x = 0: {a} × {b} = {p}")

# §4.11: anatomy
print(f"§4.11 witness: 1,702 × 32 = {1702 * 32} bytes = {1702 * 32 / 1024:.1f} KiB")
print(f"§4.11 Victor knows 1 + 81 = 82 values: 82 × 32 = {82 * 32} bytes")
print(f"§4.11 Peggy's alone: 81 + 567 + 972 = {81 + 567 + 972}; × 32 = {1620 * 32} bytes")
print(f"§4.11 2^253 < r < 2^254: {2 ** 253 < R < 2 ** 254}; 254 bits fit in "
      f"{(254 + 7) // 8} bytes")
print(f"§4.11 r1c1 changed: 6 range rows + 3 groups × 8 pairs = {6 + 3 * 8} rows")

# §4.13 Your turn, exercise 1: x x y = 91, x one of 2 to 7, x = 7, y = 13
print(f"§4.13 7 × 13 = {7 * 13}")
for a, b, p in chain(7, 7, low=2):
    print(f"§4.13 x = 7: {a} × {b} = {p}")
# exercise 2 (b): x = 1
for a, b, p in chain(1, 7, low=2):
    print(f"§4.13 x = 1: {a} × {b} = {p}")
print(f"§4.13 exercise 3: 2 diagonals × 36 pairs = {2 * 36} rows")
