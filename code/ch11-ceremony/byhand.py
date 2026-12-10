#!/usr/bin/env python3
"""Chapter 11's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them. It shares no code with
mum's Rust: the toy pairing is chapter 8's byhand.py (one line per step of
P's walk); the ceremony's numbers, the file sizes and the counts are
worked out here."""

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





def e(a, b):
    """The hand for hidden a and b: e([a]P, [b]P) on the 67-hour curve."""
    return pairing(hide(a, 67), hide(b, 67), R, 67)


def same(a, b, c, d):
    return "equal" if e(a, b) == e(c, d) else "different"


def commas(v):
    return f"{v:,}"


def main():
    p = 67
    line(f"§11.2 the toy curve: y^2 = x^3 + x on the 67-hour clock, P = (62, 65), {R} steps")
    g1, g2 = [1, 1, 1], [1, 1]
    line(f"§11.2 the start, s = 1: G1 list {g1}, G2 list {g2}")
    people = [("Asha", 2), ("Ben", 3), ("Chen", 15)]
    for who, t in people:
        sq = t * t
        line(f"§11.2 {who}, secret {t}: multiplies by 1, {t}, {t} * {t} = {sq} = {sq // R} * 17 + {sq % R} -> {sq % R}")
        new1 = [g1[0], g1[1] * t, g1[2] * (sq % R)]
        for k, (old, v) in enumerate(zip(g1, new1)):
            if v >= R:
                line(f"§11.2   {who}: [s^{k}] {old} * {v // old if old else 0} = {v} = {v // R} * 17 + {v % R} -> {v % R}")
        g1 = [v % R for v in new1]
        g2 = [g2[0], g2[1] * t % R]
        pts = ", ".join(plain(hide(v, p)) for v in g1)
        line(f"§11.2 {who} publishes G1 [{g1[0]}], [{g1[1]}], [{g1[2]}] = {pts}; G2 [{g2[0]}], [{g2[1]}]; and [{t}]P = {plain(hide(t, p))}")
    s = 2 * 3 * 15
    line(f"§11.2 nobody knows s: 2 * 3 * 15 = {s} = {s // R} * 17 + {s % R}, so s = {s % R}")
    line(f"§11.2 the final list is chapter 10's toolbox for s = 5: [1]P = {plain(hide(1, p))}, [5]P = {plain(hide(5, p))}, [25 -> 8]P = {plain(hide(8, p))}")
    # §11.3 the checks of each step
    g1 = [1, 1, 1]
    for who, t in people:
        old = g1[1]
        new = old * t % R
        sq = new * new
        top = g1[2] * t * t % R
        line(f"§11.3 {who} step: e([{new}]P, [1]P) = {e(new, 1)} ({new} notches); e([{old}]P, [{t}]P) = {e(old, t)} ({old} * {t} = {old * t} -> {old * t % R} notches): {same(new, 1, old, t)}")
        line(f"§11.3 {who} powers: e([{new}]P, [{new}]P) = {e(new, new)} ({new} * {new} = {sq} -> {sq % R} notches); e([{top}]P, [1]P) = {e(top, 1)}: {same(new, new, top, 1)}")
        line(f"§11.3 {who} G1 and G2 agree: e([{new}]P, [1]P) = e([1]P, [{new}]P): {same(new, 1, 1, new)}")
        g1 = [1, new, top]
    # the overwriter
    line(f"§11.3 cheat: Chen publishes [1], [7], [49 -> {49 % R}] and claims 7: e([7]P, [1]P) = {e(7, 1)}; e([6]P, [7]P) = {e(6, 7)} (6 * 7 = 42 = 2 * 17 + 8 -> 8 notches): {same(7, 1, 6, 7)}")
    inv6 = pow(6, -1, R)
    line(f"§11.3 he would need [7 / 6]P: 1 / 6 = {inv6} (6 * {inv6} = {6 * inv6} = 17 + 1), 7 * {inv6} = {7 * inv6} -> {7 * inv6 % R}: [{7 * inv6 % R}]P = {plain(hide(7 * inv6 % R, p))}")
    # §11.4 the mixed check
    left, right = 1 + 2 * 5, 5 + 2 * 8
    line(f"§11.4 two lines: e([1]P, [5]P) = e([5]P, [1]P) and e([5]P, [5]P) = e([8]P, [1]P)")
    line(f"§11.4 one by one at 2^8: 510 G1 lines * 2 pairings * 122 ms (chapter 9's pairing) = {510 * 2 * 122 / 1000:.0f} s")
    line(f"§11.4 weights 1 and 2: left point 1 * 1 + 2 * 5 = {left}; right point 1 * 5 + 2 * 8 = {right} -> {right % R}")
    line(f"§11.4 left: e([{left}]P, [5]P) = {e(left, 5)} ({left} * 5 = {left * 5} = {left * 5 // R} * 17 + {left * 5 % R} notches)")
    line(f"§11.4 right: e([{right % R}]P, [1]P) = {e(right % R, 1)} ({right % R} notches): {same(left, 5, right % R, 1)}")
    # a wrong second line, [9] instead of [8]: caught unless the weight is 0
    caught = [w for w in range(R) if (5 + w * 9) % R != (1 * 5 + w * 5 * 5) % R]
    bad = 1 * 5 + 2 * 9
    line(f"§11.4 with [9]P in place of [8]P, weights 1 and 2: right point 1 * 5 + 2 * 9 = {bad} -> {bad % R}; e([{left}]P, [5]P) = {e(left, 5)} (4 notches); e([{bad % R}]P, [1]P) = {e(bad % R, 1)} ({bad % R} notches): {same(left, 5, bad % R, 1)}")
    line(f"§11.4 with [9]P in place of [8]P, weights 1 and w: left (1 + 5 * w) * 5 = 5 + 25 * w, right 5 + 9 * w, apart by 16 * w")
    line(f"§11.4 with [9]P in place of [8]P, weights 1 and w: caught for {len(caught)} of 17 choices of w")
    line(f"§11.4 mum's weights are below 2^64: a wrong line slips through about 1 time in {commas(2 ** 64)}")
    # §11.5 phase 2: delta by three people
    d = [4, 5, 2]
    line(f"§11.5 phase 2: deltas 4, 5, 2: 4 * 5 * 2 = {4 * 5 * 2} = 2 * 17 + {40 % R}, so delta = {40 % R}, chapter 10's delta")
    a_list = 10 * 8 + 10 * 5
    a_direct = 10 * 25 + 10 * 5
    line(f"§11.5 Peggy's A = 10x^2 + 10x from the list [1]P, [5]P, [8]P: 10 * 8 + 10 * 5 = {a_list} = {a_list // R} * 17 + {a_list % R} -> [{a_list % R}]P = {plain(hide(a_list, p))}")
    line(f"§11.5 the same A worked out with s = 5 in the open: 10 * 25 + 10 * 5 = {a_direct} = {a_direct // R} * 17 + {a_direct % R} -> {a_direct % R}, chapter 8's A(5)")
    line(f"§11.5 the box: 153 rows * 256 hidden powers = {153 * 256:,} big multiplications")
    # §11.6 the ceremony at real size, for 2^8 rows
    n = 256
    line(f"§11.6 points per person: (2 * 256 - 1) + 256 + 256 + 256 + 1 = {2 * n - 1} + 256 + 256 + 256 + 1 = {2 * n - 1 + 3 * n + 1:,}")
    m = 136 + 16 + 1
    line(f"§11.6 the 4-by-4 Sudoku: 136 rows + 16 public rows + 1 for the constant = {m} rows, at most 256; H needs powers up to 2 * {m} - 2 = {2 * m - 2}, at most {2 * n - 2}")
    line(f"§11.6 why not the 9-by-9: 1,702 rows need the 2^11 lists, 2,048 rows, {2048 // n} times the 256 of this run")
    run_s = 3 * (3.56 + 3.13) + 8.34 + 3 * 0.561 + 0.996
    line(f"§11.6 the run, from its own times (Asha's): 3 * (3.56 + 3.13) + 8.34 + 3 * 0.561 + 0.996 = {run_s:.1f} s, about half a minute")
    # §11.7 the forger with two of three
    line(f"§11.7 the forger knows 2 and 3: his best s is 2 * 3 = 6, the true s is 5; Chen's 15 is one of 16 numbers on the toy clock")
    r = 21888242871839275222246405745257275088548364400416034343698204186575808495617
    line(f"§11.7 on BN254 Chen's number is one of r - 1 = {r - 1} ({(r - 1).bit_length()} bits)")
    # §11.8 the box: a snarkjs-style record on the toy curve, Chen's 15, a key point [2]P
    k, x, so, sn = 2, 15, 6, 5
    kx = k * x % R
    line(f"§11.8 a toy key: g1_s = [{k}]P, g1_sx = [{k} * {x} = {k * x} -> {kx}]P; e([{kx}]P, old [{so}]P) = {e(kx, so)} ({kx} * {so} = {kx * so} = {kx * so // R} * 17 + {kx * so % R} notches); e([{k}]P, new [{sn}]P) = {e(k, sn)} ({k * sn} notches): {same(kx, so, k, sn)}")
    # §11.9 the Hermez file and why snarkjs takes 26 minutes
    line(f"§11.9 records: 54 people + 1 beacon = {54 + 1}")
    b = 2
    line(f"§11.9 a toy beacon of {b} after Chen: multiplies by 1, {b}, {b} * {b} = {b * b}; [5]P -> 5 * {b} = {5 * b}; [8]P -> 8 * {b * b} = {8 * b * b} = {8 * b * b // 17} * 17 + {8 * b * b % 17} -> {8 * b * b % 17}")
    g1pts = 2 ** 29 - 1 + 2 * 2 ** 28
    g2pts = 2 ** 28
    total = g1pts * 64 + g2pts * 128
    line(f"§11.9 the 2^28 start: {commas(g1pts)} G1 points * 64 bytes + {commas(g2pts)} G2 points * 128 bytes = {commas(total)} bytes, about {total / 10 ** 9:.0f} GB")
    snark = 26 * 60 + 30
    line(f"§11.9 snarkjs: 26 min 30 s = {snark} s (results/raw/ch11-hermez-snarkjs.txt: real 1590.12)")
    # §11.10 the file layout and sizes
    for power, sec7 in [(8, 83164), (9, 83164), (10, 83164), (11, 83164), (12, 83164)]:
        n = 2 ** power
        secs = {1: 44, 2: (2 * n - 1) * 64, 3: n * 128, 4: n * 64, 5: n * 64, 6: 128, 7: sec7,
                12: (4 * n - 1) * 64, 13: (2 * n - 1) * 128, 14: (2 * n - 1) * 64, 15: (2 * n - 1) * 64}
        size = 12 + 12 * len(secs) + sum(secs.values())
        main = 12 + 12 * 7 + sum(v for k, v in secs.items() if k <= 7)
        line(f"§11.10 2^{power}: sections {secs[2]:,} + {secs[3]:,} + {secs[4]:,} + {secs[5]:,} ...; file {size:,} bytes; without 12-15 {main:,}")
    n = 256
    later = (4 * n - 1) * 64 + (2 * n - 1) * 128 + 2 * (2 * n - 1) * 64
    line(f"§11.10 2^8, sections 12-15: 65,472 + 65,408 + 32,704 + 32,704 = {later:,} bytes")
    line(f"§11.10 a record's parts: points 64 + 128 + 64 + 64 + 128 = {64 + 128 + 64 + 64 + 128}; key 6 * 64 + 3 * 128 = {6 * 64 + 3 * 128}; hashes 216 + 64 = {216 + 64}; type and length 4 + 4 = 8")
    rec = 64 + 128 + 64 + 64 + 128 + 6 * 64 + 3 * 128 + 216 + 64 + 4 + 4
    line(f"§11.10 a record: 64 + 128 + 64 + 64 + 128 + 6 * 64 + 3 * 128 + 216 + 64 + 4 + 4 = {rec} bytes + its parameters")
    line(f"§11.10 weijie's record: {rec} + 1 + 1 + 6 = {rec + 8} bytes; the beacon's: {rec} + 2 + 2 + 32 = {rec + 36}")
    line(f"§11.10 section 7: 4 + 55 records = 83,164 bytes, {(83164 - 4) / 55:.0f} bytes a record on average")
    # §11.12 your turn: a fourth person, Dev, with secret 4
    t = 4
    s1, s2 = 5 * t % R, 8 * t * t % R
    line(f"§11.12 Dev, secret 4: [5]P -> 5 * 4 = 20 = 17 + 3 -> {s1}; [8]P -> 8 * 16 = 128 = 7 * 17 + 9 -> {s2}")
    line(f"§11.12 Dev's list: [1]P, [{s1}]P, [{s2}]P = {plain(hide(1, p))}, {plain(hide(s1, p))}, {plain(hide(s2, p))}")
    line(f"§11.12 Dev's step: e([{s1}]P, [1]P) = {e(s1, 1)}; e([5]P, [4]P) = {e(5, 4)}: {same(s1, 1, 5, 4)}")
    line(f"§11.12 Dev's powers: e([{s1}]P, [{s1}]P) = {e(s1, s1)} ({s1} * {s1} = {s1 * s1} -> {s1 * s1 % R}); e([{s2}]P, [1]P) = {e(s2, 1)}: {same(s1, s1, s2, 1)}")
    line(f"§11.12 the new s: 5 * 4 = 20 -> {s1} = 2 * 3 * 15 * 4 = {2 * 3 * 15 * 4} -> {360 % R}")
    line(f"§11.12 spot the cheat: Ben uses 3 in G1 and 4 in G2: e([6]P, [1]P) = {e(6, 1)}; e([1]P, [8]P) = {e(1, 8)}: {same(6, 1, 1, 8)}")


if __name__ == "__main__":
    main()
