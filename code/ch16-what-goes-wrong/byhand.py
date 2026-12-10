#!/usr/bin/env python3
"""Chapter 16's by-hand numbers, worked again in Python (standard library
only), one line per step, in the order the chapter shows them. A second
calculator: it shares no code with mum's Rust.

    python3 ch16-what-goes-wrong/byhand.py
"""

P = 17  # the 17-hour clock


def inv(a, p=P):
    return pow(a, -1, p)


# §16.1 the survey's tally (Chaliasos and co-authors, USENIX Security 2024)
total, circuit, under = 141, 99, 95
print(f"§16.1 {circuit} of {total} bugs in circuits; {under} of those "
      f"{circuit} under-constrained = {100 * under / circuit:.0f} %")
print(f"§16.1 {under} of {circuit}: {circuit - under} circuit bugs of other kinds")

# §16.2 Leo: 7,630 rows, one forgotten
print("§16.2 Leo's circuit: 7,630 rows, 7,629 hold; forget 1: 7,629 of 7,629")

# §16.3 the mini Sudoku's range check on an empty cell, d = 0
d = 0
t1 = (d - 1) * (d - 2)
t2 = t1 * (d - 3)
t3 = t2 * (d - 4)
print(f"§16.3 d = 0: (0 - 1) × (0 - 2) = {t1}")
print(f"§16.3 {t1} × (0 - 3) = {t2}")
print(f"§16.3 {t2} × (0 - 4) = {t3}, not 0: the last row fails")
print(f"§16.3 rows: 136 - 3 = {136 - 3}")
print(f"§16.3 rows a cell: 3; 16 cells: {16 * 3} range rows")

# §16.4 the second-witness search, "x fits in 2 bits" on the 17-hour clock
print(f"§16.4 one over 2 on the 17-hour clock: {inv(2)} "
      f"(2 × {inv(2)} = {2 * inv(2)} = 17 + 1)")
tries = 17 * 17 * 17
print(f"§16.4 tries: 17 × 17 × 17 = {tries:,}")
for forget in (False, True):
    accepted, most = 0, 0
    for x in range(P):
        found = [(b0, b1) for b0 in range(P) for b1 in range(P)
                 if (b0 + 2 * b1) % P == x and b0 * (b0 - 1) % P == 0
                 and (forget or b1 * (b1 - 1) % P == 0)]
        accepted += bool(found)
        most = max(most, len(found))
        if x in (3, 5):
            print(f"§16.4 forget b1's row: {forget}; x = {x}: {found}")
    print(f"§16.4 forget b1's row: {forget}; x with a witness: {accepted} of "
          f"17; most witnesses for one x: {most}")
print(f"§16.4 x = 3, b[0] = 0: b[1] = 3 × {inv(2)} = {3 * inv(2)} "
      f"= {3 * inv(2) // P} × 17 + {3 * inv(2) % P}")
print(f"§16.4 check: 0 + 2 × 10 = 20 = 17 + {20 - 17}")
print(f"§16.4 x = 5, b[0] = 1: b[1] = (5 - 1) × {inv(2)} = {4 * inv(2)} "
      f"-> {4 * inv(2) % P}; b[0] = 0: 5 × {inv(2)} = {5 * inv(2)} -> "
      f"{5 * inv(2) % P}")

# §16.5 the leaked point, on chapter 10's toy (s = 5, alpha 3, beta 2,
# gamma 4, delta 6; the cubic's ties: one 10, out 6, x 3, x2 4, x3 4)
alpha, beta, gamma, delta = 3, 2, 4, 6
tie_one, tie_out = 10, 6
print(f"§16.5 the leaked number: tie of out / delta = {tie_out} / {delta} "
      f"= {tie_out * inv(delta) % P}")
outputs = sorted({(x ** 3 + x + 5) % P for x in range(P)})
print(f"§16.5 x^3 + x + 5 on the 17-hour clock takes: {outputs}")
print(f"§16.5 36 = 2 × 17 + {36 % P}: {36 % P in outputs} (no x gives it)")
A, B, C = 3, 5, 13  # Peggy's masked proof, chapter 10
pub35 = (tie_one + 35 * tie_out) * inv(gamma) % P
pub36_top = (tie_one + 36 * tie_out)
pub36 = pub36_top * inv(gamma) % P
print(f"§16.5 Peggy's proof (3, 5, 13); her public part for 35: {pub35}")
print(f"§16.5 public part for 36: ({tie_one} + 36 × {tie_out}) / 4 = "
      f"{pub36_top} / 4; {pub36_top} = {pub36_top // P} × 17 + "
      f"{pub36_top % P}; {pub36_top % P} × {inv(4)} = "
      f"{pub36_top % P * inv(4)} -> {pub36}")
Cf = (C - (36 - 35) * (tie_out * inv(delta))) % P
print(f"§16.5 forged C = 13 - (36 - 35) × 1 = {Cf}")
left = A * B % P
right_raw = alpha * beta + pub36 * gamma + Cf * delta
print(f"§16.5 left: 3 × 5 = {A * B}")
print(f"§16.5 right: 3 × 2 + {pub36} × 4 + {Cf} × 6 = {alpha * beta} + "
      f"{pub36 * gamma} + {Cf * delta} = {right_raw} = {right_raw // P} × 17"
      f" + {right_raw % P}")
print(f"§16.5 balanced: {left == right_raw % P}")
print(f"§16.5 without the leak, old C = 13: right = 6 + 56 + 78 = "
      f"{6 + 56 + 78} -> {(6 + 56 + 78) % P}, not {left}")

# §16.6 the weak transcript, on the cubic's toy (n = 4 rows, the 17-hour
# clock; x = 35, which is 1)
n, xi, shift, x = 4, 2, 3, 35 % P
zh = (xi ** n - 1) % P
l1 = zh * inv(n * (xi - 1)) % P
print(f"§16.6 Z(xi) = 2^4 - 1 = {zh}; L1(xi) = {zh} / (4 × 1) = {zh} × "
      f"{inv(4)} = {zh * inv(4)} -> {l1}")
print(f"§16.6 Z(xi) / L1(xi) = n × (xi - 1) = {n * (xi - 1)}")
xf = (x - shift * n * (xi - 1)) % P
print(f"§16.6 forged: 1 - 3 × 4 × (2 - 1) = {x - shift * n * (xi - 1)} "
      f"-> {xf}")
print(f"§16.6 check: PI moves by -(6 - 1) × {l1} = {-(xf - x) * l1} -> "
      f"{-(xf - x) * l1 % P}; shift × Z(xi) = 3 × {zh} = {shift * zh} -> "
      f"{shift * zh % P}")
# the toy's forged claim happens to have an answer, which the forger never used
answers = [w for w in range(P) if (w ** 3 + w + 5) % P == xf]
print(f"§16.6 x^3 + x + 5 = {xf} on the clock: x = {answers}; "
      f"6^3 + 6 + 5 = {6 ** 3 + 6 + 5} -> {(6 ** 3 + 6 + 5) % P}")
# the box: (x^n - 1) / (x - 1) = 1 + x + ... + x^(n-1), which is n at x = 1
print(f"§16.6 the box: (x^4 - 1) / (x - 1) at hour 1 = 1 + 1 + 1 + 1 = "
      f"{sum(1 ** k for k in range(n))} = n; at hour 2: {zh} / "
      f"({n} × (2 - 1))")

# §16.9 homemade against shipped (chapter 15's runs)
print(f"§16.9 Mia's Groth16 proof: mum 78.13 s, snarkjs 0.48 s: "
      f"{78.13 / 0.48:.0f} times")

# §16.12 your turn, exercise 2 by hand: shift 2, xi = 5
n, xi, shift, x = 4, 5, 2, 1
print(f"§16.12 1 - 2 × 4 × (5 - 1) = {x - shift * n * (xi - 1)} -> "
      f"{(x - shift * n * (xi - 1)) % P}")
# exercise 3: Leo's d
d = 20090302 + 2 ** 32 - 20081211
print(f"§16.12 Leo's d = 20090302 + 2^32 - 20081211 = {d:,} = 2^32 + "
      f"{d - 2 ** 32:,}")
print(f"§16.12 2 × 2^31 = {2 * 2 ** 31:,} = 2^32")
