#!/usr/bin/env python3
"""Chapter 6's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them.

With --referee FILE it also checks the curves mum made for Peggy's 9-by-9
Sudoku (`mum qap sudoku --save FILE`) with a second, independent
implementation in Python's whole numbers: A, B and C through every row
total, the division by Z redone, and the identity at random hours."""
import random
import sys

R = 21888242871839275222246405745257275088548364400416034343698204186575808495617
P = 17


# ---- polynomials as lists of coefficients, lowest power first ----------
def trim(a, p):
    a = [c % p for c in a]
    while a and a[-1] == 0:
        a.pop()
    return a


def ev(a, x, p):
    acc = 0
    for c in reversed(a):
        acc = (acc * x + c) % p
    return acc


def add(a, b, p):
    n = max(len(a), len(b))
    return trim([(a[i] if i < len(a) else 0) + (b[i] if i < len(b) else 0) for i in range(n)], p)


def scale(a, k, p):
    return trim([c * k for c in a], p)


def sub(a, b, p):
    return add(a, scale(b, p - 1, p), p)


def mul(a, b, p):
    if not a or not b:
        return []
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] += x * y
    return trim(out, p)


def divmod_poly(a, b, p):
    """School long division; also returns each step's (term, what was left)."""
    a = list(a)
    inv = pow(b[-1], -1, p)
    q = [0] * max(len(a) - len(b) + 1, 0)
    steps = []
    for i in range(len(q) - 1, -1, -1):
        k = a[i + len(b) - 1] * inv % p
        q[i] = k
        for j, bj in enumerate(b):
            a[i + j] = (a[i + j] - k * bj) % p
        steps.append((k, i, trim(a, p)))
    return trim(q, p), trim(a[:len(b) - 1], p), steps


def interp(xs, ys, p):
    total = []
    for j, (xj, yj) in enumerate(zip(xs, ys)):
        basis, den = [1], 1
        for k, xk in enumerate(xs):
            if k != j:
                basis = mul(basis, [-xk % p, 1], p)
                den = den * (xj - xk) % p
        total = add(total, scale(basis, yj * pow(den, -1, p), p), p)
    return total


def text(a, p=P):
    """Top power first, as the chapter writes it: 9x^2 + 6x + 3."""
    if not a:
        return "0"
    parts = []
    for i in range(len(a) - 1, -1, -1):
        c = a[i] % p
        if c == 0:
            continue
        x = "" if i == 0 else "x" if i == 1 else f"x^{i}"
        parts.append(x if (c == 1 and i > 0) else f"{c}{x}")
    return " + ".join(parts)


def show_mod(v, p=P):
    """'188 = 11 × 17 + 1', or '−6 = −6 + 17 = 11'."""
    if v < 0:
        return f"{v} + {-(v // p) * p} = {v % p}"
    if v < p:
        return f"{v}"
    return f"{v} = {v // p} × {p} + {v % p}"


def sgn(v):
    """'− 5' or '+ 6', with a real minus sign."""
    return f"− {-v}" if v < 0 else f"+ {v}"


# ---- the referee: mum's curves for the 9-by-9 Sudoku --------------------
def referee(path):
    lines = [l.split() for l in open(path) if not l.startswith("#")]
    r = int(lines[0][1])
    n = int(lines[1][1])
    totals = [[int(v, 16) for v in l] for l in lines[2:2 + n]]
    at = 2 + n
    curves = {}
    while at < len(lines):
        name, count = lines[at][0], int(lines[at][1])
        curves[name] = [int(l[0], 16) for l in lines[at + 1:at + 1 + count]]
        at += 1 + count
    A, B, C, H = (curves[k] for k in "ABCH")
    print(f"referee: clock r = {str(r)[:8]}... ({r.bit_length()} bits), {n:,} rows; "
          f"degrees A {len(A) - 1}, B {len(B) - 1}, C {len(C) - 1}, H {len(H) - 1}")
    # 1. the interpolation: each curve goes through every row total
    for k, curve in enumerate((A, B, C)):
        ok = all(ev(curve, j + 1, r) == totals[j][k] for j in range(n))
        print(f"referee: {'ABC'[k]} goes through all {n:,} row totals: {ok}")
    # 2. the division, redone: Z built here, A × B − C divided here
    Zr = [1]
    for j in range(1, n + 1):
        Zr = mul(Zr, [-j % r, 1], r)
    top = sub(mul(A, B, r), C, r)
    Hr, rest, _ = divmod_poly(top, Zr, r)
    print(f"referee: Z has degree {len(Zr) - 1:,}; (A × B − C) / Z redone in Python: H equal to mum's: "
          f"{Hr == H}, remainder 0: {rest == []}")
    # 3. at random hours: Lagrange's formula straight from the row totals,
    # against mum's coefficients, and the identity A × B − C = H × Z
    fact = [1] * (n + 1)
    for i in range(1, n + 1):
        fact[i] = fact[i - 1] * i % r
    # the helper of row j at s: Z(s) / ((s − j) × (j − 1)! × (n − j)! × (−1)^(n − j))
    rng = random.Random(20261210)
    hits = [0, 0, 0, 0]
    tries = 300
    for _ in range(tries):
        s = rng.randrange(r)
        zs = 1
        for j in range(1, n + 1):
            zs = zs * (s - j) % r
        vals = [0, 0, 0]
        for j in range(1, n + 1):
            den = (s - j) * fact[j - 1] * fact[n - j] * (-1 if (n - j) % 2 else 1) % r
            hj = zs * pow(den, -1, r) % r
            for k in range(3):
                vals[k] = (vals[k] + totals[j - 1][k] * hj) % r
        for k, curve in enumerate((A, B, C)):
            hits[k] += ev(curve, s, r) == vals[k]
        a, b, c, h = (ev(t, s, r) for t in (A, B, C, H))
        hits[3] += (a * b - c) % r == h * zs % r
    for k in range(3):
        print(f"referee: {'ABC'[k]} at {tries} random hours equals Lagrange's formula from the totals: "
              f"{hits[k]} of {tries}")
    print(f"referee: A(s) × B(s) − C(s) = H(s) × Z(s) at {tries} random hours: {hits[3]} of {tries}")
    if hits != [tries] * 4 or Hr != H or rest:
        sys.exit("referee: mum and Python disagree")


if len(sys.argv) == 3 and sys.argv[1] == "--referee":
    referee(sys.argv[2])
    sys.exit(0)

HOURS = list(range(17))

# §6.1: one check for every row
print(f"§6.1 a random row catches a cheat with one bad row 1 time in {1701}")
n = 0
while (1700 / 1701) ** n > 2 ** -40:
    n += 1
print(f"§6.1 rounds of one random row for 1 in 2^40: {n:,}")
print(f"§6.1 errors that cancel: +5 at one row and −5 at another add up to {5 + (-5)}")

# §6.2: a line through two points
print(f"§6.2 school: rise 5 − 2 = {5 - 2}, run 2 − 1 = {2 - 1}, slope {3}; "
      f"y = 3x − 1: at 1: {3 * 1 - 1}, at 2: {3 * 2 - 1}, at 3: {3 * 3 - 1}")
line = [16, 3]
print(f"§6.2 on the 17-hour clock −1 is {-1 % P}: the line is {text(line)}")
for x in [0, 6, 12]:
    v = 3 * x - 1
    print(f"§6.2 at {x}: 3 × {x} − 1 = " + (f"{v} = {v // P} × 17 + {v % P}, so {v % P}" if v >= P else
                                          f"−1, so {v % P}"))
print(f"§6.2 the line at the hours 0..16: {' '.join(str(ev(line, x, P)) for x in HOURS)}")

print(f"§6.2 spotlights: at 1, 2 × 1 + 5 × 0 = {2 * 1 + 5 * 0}; at 2, 2 × 0 + 5 × 1 = {2 * 0 + 5 * 1}")

# §6.3: a bend through three points
print(f"§6.3 the line by helpers: (2 − x) is 1 at 1 and 0 at 2; (x − 1) is 0 at 1 and 1 at 2; "
      f"2(2 − x) + 5(x − 1) = 4 − 2x + 5x − 5 = 3x − 1")
print(f"§6.3 the line at 3 is {3 * 3 - 1}, but the third point wants 10: a bend")
print(f"§6.3 one half on the 17-hour clock: 2 × 9 = 18 = 17 + 1, so 1/2 = {pow(2, -1, P)}; "
      f"−1 = {-1 % P}, and 1/(−1) = {pow(-1 % P, -1, P)}")
print(f"§6.3 school: (x − 2)(x − 3) = x^2 − 5x + 6; (x − 1)(x − 3) = x^2 − 4x + 3; "
      f"(x − 1)(x − 2) = x^2 − 3x + 2")
print(f"§6.3 their values at their own hour: (1 − 2)(1 − 3) = {(1 - 2) * (1 - 3)}, "
      f"(2 − 1)(2 − 3) = −1, (3 − 1)(3 − 2) = {(3 - 1) * (3 - 2)}")
school = [[6, -5, 1], [3, -4, 1], [2, -3, 1]]
inv = [9, 16, 9]
helpers = []
for j, (s, k) in enumerate(zip(school, inv), 1):
    raw = [c * k for c in s]
    h = trim(raw, P)
    helpers.append(h)
    print(f"§6.3 helper {j} = {k} × (x^2 {sgn(s[1])}x + {s[0]}) = {raw[2]}x^2 {sgn(raw[1])}x + {raw[0]}: "
          f"{show_mod(raw[1])}, {show_mod(raw[0])}, {show_mod(raw[2])} -> {text(h)}")
for j, h in enumerate(helpers, 1):
    for x in (1, 2, 3):
        raw = sum(c * x ** i for i, c in enumerate(h))
        print(f"§6.3 helper {j} at {x}: " + " + ".join(f"{c} × {x ** i}" for i, c in reversed(list(enumerate(h))))
              + f" = {show_mod(raw)}, so {raw % P}")
ys = [2, 5, 10]
for power, name in [(2, "x^2"), (1, "x"), (0, "plain number")]:
    terms = [y * h[power] for y, h in zip(ys, helpers)]
    tot = sum(terms)
    print(f"§6.3 {name}: " + " + ".join(f"{y} × {h[power]}" for y, h in zip(ys, helpers))
          + f" = {' + '.join(map(str, terms))} = {show_mod(tot)}")
bend = interp([1, 2, 3], ys, P)
print(f"§6.3 the bend: {text(bend)}")
print(f"§6.3 x^2 + 1 at the hours 0..16: {' '.join(str(ev(bend, x, P)) for x in HOURS)}")
print(f"§6.3 roots: 4 × 4 + 1 = {4 * 4 + 1} = 17, so 0; 13 × 13 + 1 = {13 * 13 + 1} = 10 × 17, so 0; "
      f"all: {[x for x in HOURS if ev(bend, x, P) == 0]}")

print(f"§6.3 x^2 − 5x + 6 at 2: 4 − 10 + 6 = {4 - 10 + 6}")
print(f"§6.3 the line 3x + 16 has its root at {[x for x in HOURS if ev(line, x, P) == 0]}")

# §6.4: two curves share only a few points
q = interp([1, 2, 3], [2, 5, 11], P)
print(f"§6.4 through 2 5 11: Q = {text(q)}")
print(f"§6.4 Q at the hours 0..16: {' '.join(str(ev(q, x, P)) for x in HOURS)}")
same = [x for x in HOURS if ev(q, x, P) == ev(bend, x, P)]
print(f"§6.4 P and Q agree at {len(same)} of 17 hours: {same}; differ at {17 - len(same)}")
d = sub(q, bend, P)
print(f"§6.4 Q − P = {text(d)} = helper 3: {d == helpers[2]}; "
      f"9(x − 1)(x − 2) = 9x^2 − 27x + 18: −27 + 34 = {-27 % P}, 18 = {18 % P}")
for x in [4, 5]:
    print(f"§6.4 Q − P at {x}: 9 × ({x} − 1) × ({x} − 2) = 9 × {x - 1} × {x - 2} = {9 * (x - 1) * (x - 2)}"
          f" = {show_mod(9 * (x - 1) * (x - 2))}")
print(f"§6.4 a random hour of 17 lands on 1 or 2 with chance 2/17; catches the change with 15/17 = "
      f"{15 / 17:.3f}")
row = [7, 5, 3, 8, 9, 2, 4, 6, 1]
cheat = [7, 7, 3, 8, 9, 2, 4, 6, 1]
pr, cr = interp(list(range(1, 10)), row, P), interp(list(range(1, 10)), cheat, P)
print(f"§6.4 Peggy's row 1 {row} and a cheat's {cheat}: degree {len(pr) - 1}; "
      f"agree at {[x for x in HOURS if ev(pr, x, P) == ev(cr, x, P)]} of the 17 hours")
print(f"§6.4 r = {R:,} ({len(str(R))} digits, {R.bit_length()} bits)")
for deg in [8, 3400]:
    print(f"§6.4 degree {deg:,}: chance at most {deg} / r = 1 in {R // deg:.2e} "
          f"(between 1 in 2^{(R // deg).bit_length() - 1} and 2^{(R // deg).bit_length()})")
print(f"§6.4 2^40 = {2 ** 40:,} (chapter 2's one in a trillion)")

print(f"§6.4 roots on the 17-hour clock: 3x + 16 {[x for x in HOURS if ev(line, x, P) == 0]}, "
      f"x^2 + 1 {[x for x in HOURS if ev(bend, x, P) == 0]}, Q − P {[x for x in HOURS if ev(d, x, P) == 0]}")
print(f"§6.4 r is about {R:.1e}; r / 3,400 is about {R / 3400:.1e}")
print(f"§6.4 a 1-in-10^8 lottery: twice in a row 1 in {10 ** 8 * 10 ** 8:.0e}, nine times 1 in "
      f"{(10 ** 8) ** 9:.0e}; 10^72 is (10^12)^6: {(10 ** 12) ** 6 == 10 ** 72}")

# §6.6: from rows to curves (the cubic on the 17-hour clock)
print(f"§6.6 x = 3: x2 = 9, x3 = 27 = 17 + {27 % P}, out = 35 = 2 × 17 + {35 % P}")
print(f"§6.6 row 3: x3 + x + 5 = 10 + 3 + 5 = 18 = 17 + {18 % P}; times 1 is 1 = out")
w = dict(one=1, out=1, x=3, x2=9, x3=10)
ta = [w["x"], w["x2"], (w["x3"] + w["x"] + 5) % P]
tb = [w["x"], w["x"], 1]
tc = [w["x2"], w["x3"], w["out"]]
print(f"§6.6 first totals {ta}, second {tb}, third {tc}")
print(f"§6.6 rows: 3 × 3 = 9; 9 × 3 = {9 * 3} = 17 + {27 % P}; 1 × 1 = 1")
curves = {}
for name, t in [("A", ta), ("B", tb), ("C", tc)]:
    for power, pname in [(2, "x^2"), (1, "x"), (0, "plain number")]:
        terms = [y * h[power] for y, h in zip(t, helpers)]
        tot = sum(terms)
        print(f"§6.6 {name}, {pname}: " + " + ".join(f"{y} × {h[power]}" for y, h in zip(t, helpers))
              + f" = {' + '.join(map(str, terms))} = {show_mod(tot)}")
    curves[name] = interp([1, 2, 3], t, P)
    print(f"§6.6 {name} = {text(curves[name])}; at 1, 2, 3: {[ev(curves[name], x, P) for x in (1, 2, 3)]}")
A, B, C = curves["A"], curves["B"], curves["C"]
for x in (1, 2, 3):
    a, b, c = ev(A, x, P), ev(B, x, P), ev(C, x, P)
    print(f"§6.6 at hour {x}: A × B − C = {a} × {b} − {c} = {a * b - c} = {(a * b - c) % P}")

# §6.7: dividing one curve by another
print(f"§6.7 numbers: 156 / 12 = {156 // 12} remainder {156 % 12}; 157 / 12 = {157 // 12} remainder {157 % 12}")
print(f"§6.7 school: (x + 2)(x + 3) = x^2 + 5x + 6; x^2 + 5x + 6 − x × (x + 2) = 3x + 6; "
      f"3x + 6 − 3 × (x + 2) = 0")
print(f"§6.7 A × B: x^4: 10 × 16 = {show_mod(160)}")
print(f"§6.7 A × B: x^3: 10 × 3 + 10 × 16 = {10 * 3} + {10 * 16} = {show_mod(190)}")
print(f"§6.7 A × B: x^2: 10 × 1 + 10 × 3 = {10 * 1} + {10 * 3} = {show_mod(40)}")
print(f"§6.7 A × B: x: 10 × 1 = 10; plain number: 0 × 1 = 0")
AB = mul(A, B, P)
print(f"§6.7 A × B = {text(AB)}")
D = sub(AB, C, P)
print(f"§6.7 minus C = {text(C)}: x^2: 6 − 12 = −6, so {(6 - 12) % P}; x: 10 − 16 = −6, so "
      f"{(10 - 16) % P}; plain: 0 − 15 = −15, so {-15 % P}")
print(f"§6.7 A × B − C = {text(D)}; at the hours 1, 2, 3: {[ev(D, x, P) for x in (1, 2, 3)]}")
print(f"§6.7 (x − 1)(x − 2) = x^2 − 2x − x + 2 = x^2 − 3x + 2; times (x − 3): x^3 − 3x^2 + 2x − 3x^2 + 9x − 6 = "
      f"x^3 − 6x^2 + 11x − 6")
Z = mul(mul([-1 % P, 1], [-2 % P, 1], P), [-3 % P, 1], P)
print(f"§6.7 on the clock −6 = {-6 % P}, 11 stays 11: Z = {text(Z)}")
H, rest, steps = divmod_poly(D, Z, P)
for k, i, left in steps:
    times = [k * c for c in Z]
    print(f"§6.7 step: {k}x^{i} times Z = " + " + ".join(f"{t}" for t in reversed(times))
          + f" (coefficients, top first) = {text(trim([0] * i + times, P))}; left: {text(left)}")
print(f"§6.7 7 × 11 = {show_mod(77)}; 11 × 11 = {show_mod(121)}")
print(f"§6.7 3 − 9 = −6, so {(3 - 9) % P}; 11 − 9 = {11 - 9}")
print(f"§6.7 H = {text(H)}, remainder {text(rest)}; H × Z = {text(mul(H, Z, P))} = A × B − C: "
      f"{mul(H, Z, P) == D}")

print(f"§6.7 eggs: x = 10 in x^2 + 5x + 6 is {10 ** 2 + 5 * 10 + 6}, x + 2 is {10 + 2}, x + 3 is {10 + 3}")
print(f"§6.7 (x − 4)(x − 13) = x^2 − 17x + 52; −17 is {-17 % P}, 52 = 3 × 17 + {52 % P}: "
      f"{text(mul([-4 % P, 1], [-13 % P, 1], P))} = x^2 + 1: {mul([-4 % P, 1], [-13 % P, 1], P) == bend}")
print(f"§6.7 grid: 10x^2 × (16x^2, 3x, 1) = {10 * 16}x^4, {10 * 3}x^3, {10 * 1}x^2; "
      f"10x × (16x^2, 3x, 1) = {10 * 16}x^3, {10 * 3}x^2, {10 * 1}x")
print(f"§6.7 degrees, 3 rows: A, B, C 2; A × B {len(AB) - 1}; Z {len(Z) - 1}; H {len(H) - 1}")

# §6.8: Victor's random hour
s = 5
a, b, c, h, z = (ev(t, s, P) for t in (A, B, C, H, Z))
print(f"§6.8 s = 5: A(5) = 10 × 25 + 10 × 5 = {show_mod(300)}")
print(f"§6.8 B(5) = 16 × 25 + 3 × 5 + 1 = {show_mod(416)}")
print(f"§6.8 C(5) = 12 × 25 + 16 × 5 + 15 = {show_mod(395)}")
print(f"§6.8 left: {a} × {b} − {c} = {show_mod(a * b - c)}")
print(f"§6.8 H(5) = 7 × 5 + 11 = {show_mod(46)}; Z(5) = (5 − 1)(5 − 2)(5 − 3) = "
      f"4 × 3 × 2 = {show_mod(24)}")
print(f"§6.8 right: {h} × {z} = {show_mod(h * z)}; equal: {(a * b - c) % P == h * z % P}")
cw = dict(one=1, out=1, x=4, x2=16, x3=64 % P)
print(f"§6.8 cheat x = 4: x2 = 16, x3 = 64 = 3 × 17 + {64 % P}; row 3: 13 + 4 + 5 = 22 = 17 + {22 % P}, "
      f"not out = 1")
cta = [4, 16, (13 + 4 + 5) % P]
ctb = [4, 4, 1]
ctc = [16, 13, 1]
cA, cB, cC = (interp([1, 2, 3], t, P) for t in (cta, ctb, ctc))
cD = sub(mul(cA, cB, P), cC, P)
cH, cR, _ = divmod_poly(cD, Z, P)
print(f"§6.8 cheat: A = {text(cA)}, B = {text(cB)}, C = {text(cC)}; H = {text(cH)}, remainder {text(cR)}")
print(f"§6.8 the remainder at the hours 0..16: {[ev(cR, x, P) for x in HOURS]}")
passes = [x for x in HOURS if (ev(cA, x, P) * ev(cB, x, P) - ev(cC, x, P) - ev(cH, x, P) * ev(Z, x, P)) % P == 0]
print(f"§6.8 the cheat passes at {passes}: {len(passes)} of 17; caught at {17 - len(passes)}")
a, b, c, h, z = (ev(t, 5, P) for t in (cA, cB, cC, cH, Z))
print(f"§6.8 cheat at s = 5: A(5) = 14 × 25 + 4 × 5 + 3 = {show_mod(14 * 25 + 20 + 3)}; "
      f"B(5) = 7 × 25 + 13 × 5 + 1 = {show_mod(7 * 25 + 65 + 1)}; C(5) = 4 × 25 + 2 × 5 + 10 = {show_mod(120)}")
print(f"§6.8 cheat at s = 5: left {a} × {b} − {c} = {show_mod(a * b - c)}; H(5) = 13 × 5 + 16 = {show_mod(81)}; "
      f"right {h} × {z} = {show_mod(h * z)}; equal: {(a * b - c) % P == h * z % P}")
print(f"§6.8 any H: A × B − C − H × Z has degree at most 4 and is not 0, so at most 4 of 17 hours")
print(f"§6.8 the degree rule: x^17 − x on the 17-hour clock is 0 at every hour: "
      f"{all((x ** 17 - x) % P == 0 for x in HOURS)}; e.g. 2^17 = {2 ** 17:,} = {2 ** 17 // P:,} × 17 + {2 ** 17 % P}")

# §6.9: Peggy's Sudoku as curves
print(f"§6.9 1,701 rows: A, B, C of degree at most 1,700; A × B up to {2 * 1700:,}; "
      f"H = {3400 - 1701:,}; Z = 1,701")
print(f"§6.9 multiplications, school way: A × B is 1,701 × 1,701 = {1701 * 1701:,}")
print(f"§6.9 the stuck grid fails 2 rows; she passes at {1701 - 2:,} of the 1,701 row hours")

# §6.10: anatomy
print(f"§6.10 Z: 1,702 coefficients × 32 = {1702 * 32:,} bytes")
print(f"§6.10 circuit curves not 0: 730 + 1,135 + 568 = {730 + 1135 + 568:,}; "
      f"× 1,701 × 32 = {(730 + 1135 + 568) * 1701 * 32:,} bytes = {(730 + 1135 + 568) * 1701 * 32 / 2 ** 20:.1f} MiB")
print(f"§6.10 wires in first sums: 1 (one) + 81 (puzzle) + 81 (digits) + 567 (range helpers) = {1 + 81 + 81 + 567}")
print(f"§6.10 second sums: 1 + 81 + 81 + 972 (inverses) = {1 + 81 + 81 + 972}; "
      f"third sums: 1 + 567 = {1 + 567}")
print(f"§6.10 Peggy's A, B, C, H: 3 × 1,701 + 1,700 = {3 * 1701 + 1700:,} × 32 = {(3 * 1701 + 1700) * 32:,} bytes; "
      f"witness 1,702 × 32 = {1702 * 32:,}")
print(f"§6.10 the five numbers at one hour: 5 × 32 = {5 * 32} bytes")
one_A = scale(helpers[2], 5, P)
print(f"§6.10 the wire one's first curve: 5 × helper 3 = {text(one_A)}")
print(f"§6.10 x's first curve: helper 1 + helper 3 = {text(add(helpers[0], helpers[2], P))}")
print(f"§6.10 x's second curve: helper 1 + helper 2 = {text(add(helpers[0], helpers[1], P))}")
combo = add(add(add(scale(one_A, 1, P), scale(add(helpers[0], helpers[2], P), 3, P), P),
                scale(helpers[1], 9, P), P), scale(helpers[2], 10, P), P)
print(f"§6.10 1 × (11x^2 + x + 5) + 3 × (x^2 + 13x + 4) + 9 × helper 2 + 10 × helper 3 = {text(combo)} = A: "
      f"{combo == A}")

# §6.11: the wall
print(f"§6.11 cell i's range rows are 8i + 1 to 8i + 8: cell 0 at row 1, cell 80 at row {8 * 80 + 1}")
print(f"§6.11 the first range row's first total is digit − 1: A(1) = 6 means r1c1 holds {6 + 1}")

inv7 = pow(7, -1, P)
lh = (ev(cA, 5, P) * ev(cB, 5, P) - ev(cC, 5, P)) % P
fh = lh * inv7 % P
print(f"§6.11 small clock: the cheat's left side at 5 is {lh}, Z(5) = {ev(Z, 5, P)}; one seventh is {inv7} "
      f"(7 × 5 = 35 = 2 × 17 + {35 % P}); H = 13 × 5 = {show_mod(13 * inv7)}")
print(f"§6.11 Victor at 5: 14 × 7 = {show_mod(fh * 7)}, left {lh}: {fh * 7 % P == lh}")
l6 = (ev(cA, 6, P) * ev(cB, 6, P) - ev(cC, 6, P)) % P
print(f"§6.11 at 6: A(6) = {ev(cA, 6, P)}, B(6) = {ev(cB, 6, P)}, C(6) = {ev(cC, 6, P)}; left {l6}, Z(6) = {ev(Z, 6, P)}, 14 × 9 = {show_mod(fh * ev(Z, 6, P))}: caught {fh * ev(Z, 6, P) % P != l6}")
print(f"§6.11 Victor reads x off A: A(1) = 10 + 10 = {show_mod(20)}; {ev(A, 1, P)}")

# §6.12: your turn
p13 = 13
h13 = [interp([1, 2, 3], [1 if k == j else 0 for k in range(3)], p13) for j in range(3)]
print(f"§6.12 1. 13-hour clock: 1/2 = {pow(2, -1, p13)} (2 × 7 = 14 = 13 + 1), −1 = {-1 % p13}; helpers "
      + ", ".join(text(h, p13) for h in h13))
ans1 = interp([1, 2, 3], [3, 7, 0], p13)
print(f"§6.12 1. through (1, 3), (2, 7), (3, 0): {text(ans1, p13)}; at 1, 2, 3: "
      f"{[ev(ans1, x, p13) for x in (1, 2, 3)]}")
pp, qq = [1, 3, 1], [7, 2]
agree = [x for x in HOURS if ev(pp, x, P) == ev(qq, x, P)]
print(f"§6.12 2. x^2 + 3x + 1 and 2x + 7 agree at {agree}: P − Q = x^2 + x − 6 = (x + 3)(x − 2); "
      f"P(2) = {ev(pp, 2, P)}, P(14) = {ev(pp, 14, P)}, Q(14) = {ev(qq, 14, P)}")
qd, rd, _ = divmod_poly([2, 0, 0, 1], [-3 % P, 1], P)
print(f"§6.12 3. (x^3 + 2) / (x − 3): quotient {text(qd)}, remainder {text(rd)}; "
      f"3^3 + 2 = 29 = 17 + {29 % P}; x^3 + c is divisible when c = −27 = {-27 % P}")
print(f"§6.12 4. between 18 and 120: 28 rows; Z degree 28; A, B, C at most 27; H at most 26")


