#!/usr/bin/env python3
"""Chapter 10's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them. It shares no code with
mum's Rust: the toy pairing is chapter 8's byhand.py (one line per step of
P's walk), and Groth16's numbers are worked out here from the rows of
chapter 6's cubic."""

O = None  # the point at infinity

# The toy curves: p -> (r, P). y^2 = x^3 + x on the p-hour clock.
TOYS = {67: (17, (62, 65))}
R = 17  # hidden numbers on the 67-hour curve count on the 17-hour clock


class Two:
    """a + b·i on the p-hour clock, with i·i = -1."""

    def __init__(self, a, b, p):
        self.a, self.b, self.p = a % p, b % p, p

    def __add__(self, o):
        o = lift(o, self.p)
        return Two(self.a + o.a, self.b + o.b, self.p)

    def __sub__(self, o):
        o = lift(o, self.p)
        return Two(self.a - o.a, self.b - o.b, self.p)

    def __neg__(self):
        return Two(-self.a, -self.b, self.p)

    def __mul__(self, o):
        o = lift(o, self.p)
        return Two(self.a * o.a - self.b * o.b, self.a * o.b + self.b * o.a, self.p)

    __rmul__ = __mul__

    def inv(self):
        n = pow(self.a * self.a + self.b * self.b, -1, self.p)
        return Two(self.a * n, -self.b * n, self.p)

    def __truediv__(self, o):
        return self * lift(o, self.p).inv()

    def __pow__(self, e):
        acc, x = Two(1, 0, self.p), self
        while e:
            if e & 1:
                acc = acc * x
            x, e = x * x, e >> 1
        return acc

    def __eq__(self, o):
        o = lift(o, self.p)
        return (self.a, self.b) == (o.a, o.b)

    def __hash__(self):
        return hash((self.a, self.b))

    def is_zero(self):
        return self.a == 0 and self.b == 0

    def __repr__(self):
        if self.b == 0:
            return str(self.a)
        if self.a == 0:
            return f"{self.b}i"
        return f"{self.a} + {self.b}i"


def lift(v, p):
    return v if isinstance(v, Two) else Two(v, 0, p)


# ---- the curve, for points whose numbers may have two parts -------------


def add(u, v, p):
    """The ruler rule on y^2 = x^3 + x; slope (3x^2 + 1) / (2y) for a tangent."""
    if u is O:
        return v
    if v is O:
        return u
    (x1, y1), (x2, y2) = u, v
    if x1 == x2 and (y1 + y2).is_zero():
        return O
    if x1 == x2:
        m = (3 * x1 * x1 + 1) / (2 * y1)
    else:
        m = (y2 - y1) / (x2 - x1)
    x3 = m * m - x1 - x2
    return (x3, m * (x1 - x3) - y1)


def mul(k, u, p):
    acc = O
    for _ in range(k):
        acc = add(acc, u, p)
    return acc


def pt(q, p):
    return O if q is O else (Two(q[0], 0, p), Two(q[1], 0, p))


def plain(q):
    return "O" if q is O else f"({q[0]}, {q[1]})"


def twin(q, p):
    return O if q is O else (-q[0], q[1] * Two(0, 1, p))


def line_value(t, q, s, p):
    """Line through t and q (tangent if equal) at s, over the upright line
    through t + q at s."""
    (xt, yt), (xs, ys) = t, s
    if q != O and t[0] == q[0] and not (t[1] == q[1] and not t[1].is_zero()):
        return xs - xt  # upright: t + q = O
    if t[0] == q[0]:
        m = (3 * xt * xt + 1) / (2 * yt)
    else:
        m = (q[1] - yt) / (q[0] - xt)
    value = ys - yt - m * (xs - xt)
    sum_ = add(t, q, p)
    return value if sum_ is O else value / (xs - sum_[0])


def walk_lines(u, s, r, p):
    """One step at a time: T = P, [2]P, ..., [r-1]P; at each step multiply
    in the line through T and P, measured at s."""
    f, t = Two(1, 0, p), u
    for _ in range(r - 1):
        f = f * line_value(t, u, s, p)
        t = add(t, u, p)
    assert t is O
    return f


def pairing(u, v, r, p):
    """Tate's, with the twin: lines along u's walk at v's twin, then the
    final power (p^2 - 1) / r."""
    if u is O or v is O:
        return Two(1, 0, p)
    return walk_lines(pt(u, p), twin(pt(v, p), p), r, p) ** ((p * p - 1) // r)


def curve_points(p):
    return [(x, y) for x in range(p) for y in range(p) if (y * y - x ** 3 - x) % p == 0]


def hide(k, p):
    r, g = TOYS[p]
    acc = O
    for _ in range(k % r):
        acc = add(acc, pt(g, p), p)
    return O if acc is O else (acc[0].a, acc[1].a)


def steps(q, p):
    r, _ = TOYS[p]
    return next(k for k in range(r) if hide(k, p) == q)


def line(s):
    print(s)



def inv(a):
    return pow(a % R, R - 2, R)


# Chapter 6's cubic, x^3 + x + 5 = 35, on the 17-hour clock. Wires: one,
# out (public), x, x2, x3. Rows at the hours 1, 2, 3, each (A, B, C) as
# {wire: weight}.
NAMES = ["one", "out", "x", "x2", "x3"]
ROWS = [
    ({2: 1}, {2: 1}, {3: 1}),  # x * x = x2
    ({3: 1}, {2: 1}, {4: 1}),  # x2 * x = x3
    ({4: 1, 2: 1, 0: 5}, {0: 1}, {1: 1}),  # (x3 + x + 5) * 1 = out
]
HOURS = [1, 2, 3]
S, ALPHA, BETA, GAMMA, DELTA = 5, 3, 2, 4, 6


def witness(x):
    return [1, 35 % R, x % R, x * x % R, x ** 3 % R]


def helper_at(i, s):
    """Lagrange's helper curve for row i (1 at its hour, 0 at the others),
    at the hour s: top and bottom shown."""
    top, bottom = 1, 1
    for k, h in enumerate(HOURS):
        if k != i:
            top *= s - h
            bottom *= HOURS[i] - h
    return top, bottom, top % R * inv(bottom) % R


def wires_at(s):
    at = [[0, 0, 0] for _ in NAMES]
    for i, row in enumerate(ROWS):
        li = helper_at(i, s)[2]
        for side in range(3):
            for w, k in row[side].items():
                at[w][side] = (at[w][side] + k * li) % R
    return at


def tie(a):
    return (BETA * a[0] + ALPHA * a[1] + a[2]) % R


def proof(x, m, n):
    """The numbers A, B and C hide, and their parts."""
    at = wires_at(S)
    w = witness(x)
    z = 1
    for h in HOURS:
        z = z * (S - h) % R
    a5, b5, c5 = (sum(w[j] * at[j][k] for j in range(5)) % R for k in range(3))
    h5 = (a5 * b5 - c5) * inv(z) % R
    public = (w[0] * tie(at[0]) + w[1] * tie(at[1])) * inv(GAMMA) % R
    private = (sum(w[j] * tie(at[j]) for j in (2, 3, 4)) + h5 * z) * inv(DELTA) % R
    a = (ALPHA + a5 + m * DELTA) % R
    b = (BETA + b5 + n * DELTA) % R
    c = (private + n * a + m * b - m * n * DELTA) % R
    return dict(a5=a5, b5=b5, c5=c5, h5=h5, z=z, public=public,
                private=private, a=a, b=b, c=c)


def e(a, b):
    """The hand for hidden a and b: e([a]P, [b]P) on the 67-hour curve."""
    return pairing(hide(a, 67), hide(b, 67), R, 67)


def main():
    p = 67
    line(f"§10.2 the toy curve: y^2 = x^3 + x on the 67-hour clock, P = (62, 65), {R} steps")
    for k in (1, 5, 25):
        line(f"§10.2 [{k}]P: {k} -> {k % R} on the 17-hour clock, the point {plain(hide(k, p))}")
    for k in (1, 5, 25):
        line(f"§10.2 the hour's powers in the toolbox: [s^{ {1: 0, 5: 1, 25: 2}[k] }]P = {plain(hide(k, p))}")
    line(f"§10.2 the waste: s = {S}, alpha = {ALPHA}, beta = {BETA}, gamma = {GAMMA}, delta = {DELTA}")
    for name, v in (("alpha", ALPHA), ("beta", BETA), ("gamma", GAMMA), ("delta", DELTA)):
        line(f"§10.2 [{name}]P = [{v}]P = {plain(hide(v, p))}")
    for i in range(3):
        top, bottom, v = helper_at(i, S)
        line(f"§10.3 row {i + 1}'s helper curve at 5: {top} / {bottom} -> {v}")
    at = wires_at(S)
    for j, name in enumerate(NAMES):
        a, b, c = at[j]
        line(f"§10.3 wire {name}: A_j(5) = {a}, B_j(5) = {b}, C_j(5) = {c}")
    for j, name in enumerate(NAMES):
        a, b, c = at[j]
        t = BETA * a + ALPHA * b + c
        line(f"§10.4 tie of {name}: {BETA} * {a} + {ALPHA} * {b} + {c} = {t} -> {t % R}")
    w = witness(3)
    line(f"§10.3 Peggy's wires, x = 3: {w} (35 -> 1, 27 -> 10 on the 17-hour clock)")
    pr = proof(3, 1, 2)
    a5 = " + ".join(f"{w[j]} * {at[j][0]}" for j in range(5))
    line(f"§10.3 A(5) = {a5} = {sum(w[j] * at[j][0] for j in range(5))} -> {pr['a5']}")
    line(f"§10.5 her curves at 5 (chapter 8): A {pr['a5']}, B {pr['b5']}, C {pr['c5']}, H {pr['h5']}")
    line(f"§10.5 Z(5) = 4 * 3 * 2 = 24 -> {pr['z']}")
    line(f"§10.5 A = alpha + A(5) + m * delta = 3 + 11 + 1 * 6 = 20 -> {pr['a']}")
    line(f"§10.5 B = beta + B(5) + n * delta = 2 + 8 + 2 * 6 = 22 -> {pr['b']}")
    pub_top = tie(at[0]) + 35 * tie(at[1])
    line(f"§10.5 public part: (tie of one + 35 * tie of out) / gamma = ({tie(at[0])} + 35 * {tie(at[1])}) / 4"
         f" = {pub_top} / 4 -> {pub_top % R} / 4 = {pub_top % R} * {inv(GAMMA)} -> {pr['public']}")
    ties = [w[j] * tie(at[j]) for j in (2, 3, 4)]
    top = sum(ties) + pr['h5'] * pr['z']
    line(f"§10.5 private part: (3 * {tie(at[2])} + 9 * {tie(at[3])} + 10 * {tie(at[4])} + 12 * 7) / 6"
         f" = {top} / 6 -> {top % R} * {inv(DELTA)} -> {pr['private']}")
    c_sum = pr['private'] + 2 * pr['a'] + 1 * pr['b'] - 2 * DELTA
    line(f"§10.5 C = private + n * A + m * B - m * n * delta = {pr['private']} + {2 * pr['a']} + {pr['b']} - 12"
         f" = {c_sum} -> {pr['c']}")
    for k in (pr['a'], pr['b'], pr['c']):
        line(f"§10.5 [{k}]P = {plain(hide(k, p))}")
    left = pr['a'] * pr['b']
    terms = [(ALPHA, BETA), (pr['public'], GAMMA), (pr['c'], DELTA)]
    right = sum(x * y for x, y in terms)
    line(f"§10.5 left: A * B = {pr['a']} * {pr['b']} = {left} -> {left % R}")
    line(f"§10.5 right: {' + '.join(f'{x} * {y}' for x, y in terms)} = "
         f"{' + '.join(str(x * y) for x, y in terms)} = {right} = {right // R} * 17 + {right % R} -> {right % R}")
    line(f"§10.5 e(P, P) = {e(1, 1)}")
    hl = e(pr['a'], pr['b'])
    hands = [e(x, y) for x, y in terms]
    prod = hands[0] * hands[1] * hands[2]
    line(f"§10.5 left hand e([3]P, [5]P) = {hl}")
    for (x, y), h in zip(terms, hands):
        line(f"§10.5 e([{x}]P, [{y}]P) = {h}")
    line(f"§10.5 right hand, the product: {prod}; equal: {prod == hl}")
    cheat_r = ALPHA * BETA + pr['public'] * GAMMA + 6 * DELTA
    line(f"§10.5 chapter 8's cheat: left 2 * 3 = 6, right 6 + 16 + 6 * 6 = {cheat_r} -> {cheat_r % R}"
         f"; hands {e(2, 3)} and {e(3, 2) * e(4, 4) * e(6, 6)}")
    c_needed = (6 - 6 - 16) * inv(DELTA) % R
    line(f"§10.5 the C she would need: C * 6 = 6 - 6 - 16 = -16 -> {(6 - 6 - 16) % R}; one over 6 = {inv(DELTA)}"
         f" (6 * 3 = 18 -> 1), so C = {c_needed}, a number divided by delta")
    line(f"§10.5 the cheat with C = {c_needed}: right 6 + 16 + {c_needed} * 6 = {6 + 16 + c_needed * 6}"
         f" -> {(6 + 16 + c_needed * 6) % R}, the left's 6")
    # §10.4 the check without masks: A = alpha + A(5), B = beta + B(5), C = private part
    u = proof(3, 0, 0)
    line(f"§10.4 no masks: A = 3 + 11 = {u['a']}, B = 2 + 8 = {u['b']}, C = the private part = {u['c']}")
    l0 = u['a'] * u['b']
    r0 = ALPHA * BETA + u['public'] * GAMMA + u['c'] * DELTA
    line(f"§10.4 left: {u['a']} * {u['b']} = {l0} = {l0 // R} * 17 + {l0 % R} -> {l0 % R}")
    line(f"§10.4 right: 3 * 2 + 4 * 4 + {u['c']} * 6 = 6 + 16 + {u['c'] * 6} = {r0} = {r0 // R} * 17 + {r0 % R}"
         f" -> {r0 % R}")
    ab = (ALPHA + pr['a5']) * (BETA + pr['b5'])
    line(f"§10.4 (alpha + A)(beta + B) = alpha*beta + beta*A + alpha*B + A*B: 6 + 22 + 24 + 88 = {6 + 22 + 24 + 88}"
         f" = {ab}")
    line(f"§10.4 chapter 6's check, unreduced: A(5) * B(5) = 11 * 8 = {11 * 8}; C(5) + H(5) * Z(5) = 4 + 12 * 7 = {4 + 12 * 7}")
    line(f"§10.4 (10 + 4) * (10 + 3) = 100 + 30 + 40 + 12 = {100 + 30 + 40 + 12} = {14 * 13}")
    line(f"§10.4 the product: 6 + (22 + 24 + 4) + 12 * 7 = {6 + 22 + 24 + 4 + 84}")
    line(f"§10.4 Peggy's ties: 1 * 10 + 1 * 6 + 3 * 3 + 9 * 4 + 10 * 4 = {10 + 6 + 9 + 36 + 40} -> {(10 + 6 + 9 + 36 + 40) % R}"
         f"; beta*A + alpha*B + C = 22 + 24 + 4 = 50 -> {50 % R}")
    # §10.4 box: matching terms (a * x + b = 3 * x + 5 for every x, or at x = 1 only)
    every = [(a, b) for a in range(10) for b in range(10) if all(a * x + b == 3 * x + 5 for x in range(5))]
    at1 = [(a, b) for a in range(10) for b in range(10) if a + b == 3 + 5]
    line(f"§10.4 box: a * x + b = 3 * x + 5 for every x: (a, b) = {every}; at x = 1 alone, a + b = 8: "
         f"{len(at1)} pairs from 0 to 9, (2, 6) among them: {(2, 6) in at1}")
    # §10.6 masks
    plain_a = (ALPHA + pr['a5']) % R
    line(f"§10.6 no masks: A = alpha + A(5) = 3 + 11 = 14 -> {plain_a}")
    hits = []
    for x in range(R):
        wx = witness(x)
        ax = (ALPHA + sum(wx[j] * at[j][0] for j in range(5))) % R
        if ax == plain_a:
            hits.append(x)
    line(f"§10.6 Victor's guesses x = 0..16 that give A = 14: {hits}")
    peggy = sorted((proof(3, m, n)['a'], proof(3, m, n)['b'], proof(3, m, n)['c'])
                   for m in range(R) for n in range(R))
    sim = sorted((a, b, (a * b - ALPHA * BETA - pr['public'] * GAMMA) * inv(DELTA) % R)
                 for a in range(R) for b in range(R))
    line(f"§10.6 Peggy's proofs over all masks: {len(peggy)}; the simulator's: {len(sim)}; the same: {peggy == sim}")
    line(f"§10.6 17 * 17 = {17 * 17}")
    line(f"§10.6 A = 14 + 6 * m for m = 0..16 lands on {len({(14 + 6 * m) % R for m in range(R)})} different hours")
    sc = (3 * 5 - ALPHA * BETA - pr['public'] * GAMMA)
    line(f"§10.6 the simulator, a = 3, b = 5: C = (3 * 5 - 3 * 2 - 4 * 4) / 6 = {sc} / 6 -> {sc % R} * {inv(DELTA)}"
         f" = {sc % R * inv(DELTA)} -> {sc % R * inv(DELTA) % R}: the proof (3, 5, {sc % R * inv(DELTA) % R}),"
         f" Peggy's is ({pr['a']}, {pr['b']}, {pr['c']})")
    # §10.11 sizes
    line(f"§10.11 proof: 64 + 128 + 64 = {64 + 128 + 64} bytes; x alone: 32 + 64 + 32 = {32 + 64 + 32}")
    line(f"§10.11 public numbers: cubic 1 * 32 = 32 bytes, Sudoku 81 * 32 = {81 * 32} bytes")
    line(f"§10.11 verification key, Sudoku: 64 + 3 * 128 + 82 * 64 = {64 + 3 * 128 + 82 * 64} bytes")
    line(f"§10.11 chapter 2's transcript, 59,840,066 bytes, against 256: {59840066 // 256:,} times")
    line(f"§10.11 chapter 3's proof, 512 bytes, against 256: {512 // 256} times")
    line(f"§10.9 proving key, Sudoku: 6,809 * 64 + 1,704 * 128 + 24 = {6809 * 64 + 1704 * 128 + 24:,} bytes")
    line(f"§10.9 G1 points: 3 + 1,702 + 1,702 + 1,620 + 1,782 = {3 + 1702 + 1702 + 1620 + 1782:,}")
    line(f"§10.9 rows with the public rows: 1,701 + 81 + 1 = {1701 + 82:,}")
    # §10.14 exercise 1: masks m = 2, n = 1
    q = proof(3, 2, 1)
    line(f"§10.14 exercise 1: A = 3 + 11 + 2 * 6 = 26 -> {q['a']}; B = 2 + 8 + 1 * 6 = 16 -> {q['b']}")
    line(f"§10.14 exercise 1: C = 14 + 1 * {q['a']} + 2 * {q['b']} - 2 * 1 * 6 = "
         f"{14 + q['a'] + 2 * q['b'] - 12} -> {q['c']}")
    l2 = q['a'] * q['b']
    r2 = 6 + 16 + q['c'] * DELTA
    line(f"§10.14 exercise 1: A * B = {l2} -> {l2 % R}; 6 + 16 + {q['c']} * 6 = {r2} -> {r2 % R}")


if __name__ == "__main__":
    main()
