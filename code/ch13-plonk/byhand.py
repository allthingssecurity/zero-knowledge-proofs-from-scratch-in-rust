#!/usr/bin/env python3
"""Chapter 13's by-hand numbers, recomputed with Python's own arithmetic
(standard library only, no input). One line per worked step, labelled with
its section, in the order the chapter shows them. It shares no code with
mum's Rust. The gate rows follow the layout the book's research note
worked out first in Python (research/cache/scripts/plonk_prove_indep.py,
the book's own script: a PLONK for the cubic that snarkjs accepted), here
cut down to the 17-hour clock."""

R = 17          # the toy clock
W = 4           # 4 goes round in four steps: 4, 16, 13, 1
K1, K2 = 2, 3   # column b's seats are 2 × column a's, column c's 3 ×
BETA, GAMMA = 2, 3
BN254_R = 21888242871839275222246405745257275088548364400416722801658634672883004521473


def line(s):
    print(s)


def wrap(v, n=R):
    """'720 = 42 × 17 + 6, so 6' when v goes round the clock, else 'v'."""
    if 0 <= v < n:
        return str(v)
    q, rem = divmod(v, n)
    if v < 0:
        return f"{v}, so {rem}"
    return f"{v} = {q} × {n} + {rem}, so {rem}"


def inv(v):
    return pow(v, R - 2, R)


# ---- the cubic's rows ---------------------------------------------------
# wires: one, out, x, x2, x3; each row: (qL, qR, qO, qM, qC), (a, b, c)
NONE = None
CUBIC = [
    ((1, 0, 0, 0, 0), ("out", NONE, NONE)),   # the public number
    ((0, 0, -1, 1, 0), ("x", "x", "x2")),       # x · x = x2
    ((0, 0, -1, 1, 0), ("x2", "x", "x3")),      # x2 · x = x3
    ((1, 1, -1, 0, 5), ("x3", "x", "out")),     # x3 + x + 5 = out
]
QUAD = [
    ((1, 0, 0, 0, 0), ("out", NONE, NONE)),
    ((0, 0, -1, 1, 0), ("x", "x", "x2")),
    ((1, 1, -1, 0, 0), ("x2", "x", "out")),     # x2 + x = out
]


def gate(q, a, b, c):
    ql, qr, qo, qm, qc = q
    return ql * a + qr * b + qo * c + qm * a * b + qc


def columns(rows, val, size=4):
    cols = [[0] * size for _ in range(3)]
    for i, (_, wires) in enumerate(rows):
        for c, w in enumerate(wires):
            cols[c][i] = 0 if w is None else val[w]
    return cols


def hours():
    return [pow(W, i, R) for i in range(4)]


def seats():
    h = hours()
    return [h, [K1 * x % R for x in h], [K2 * x % R for x in h]]


def plan(rows, size=4):
    """Each place's next seat: the seat of the next place holding the same
    wire, round in a circle; an empty place points at its own seat."""
    s = seats()
    places = {}
    for i, (_, wires) in enumerate(rows):
        for c, w in enumerate(wires):
            if w is not None:
                places.setdefault(w, []).append((c, i))
    # in reading order: column a top to bottom, then b, then c
    out = [row[:] for row in s]
    for w, ps in places.items():
        ps.sort()
        for j, (c, i) in enumerate(ps):
            nc, ni = ps[(j + 1) % len(ps)]
            out[c][i] = s[nc][ni]
    return out, places


def running(cols, pl, beta=BETA, gamma=GAMMA):
    s = seats()
    z, steps = 1, []
    for i in range(4):
        tops = [(cols[c][i] + beta * s[c][i] + gamma) % R for c in range(3)]
        bots = [(cols[c][i] + beta * pl[c][i] + gamma) % R for c in range(3)]
        top = tops[0] * tops[1] * tops[2]
        bot = bots[0] * bots[1] * bots[2]
        if bot % R == 0:
            return None
        z = z * top * inv(bot) % R
        steps.append((tops, top, bots, bot, z))
    return steps


def show_running(label, cols, pl):
    line(f"{label} places: a {cols[0]}, b {cols[1]}, c {cols[2]}")
    z = 1
    for i, (tops, top, bots, bot, after) in enumerate(running(cols, pl)):
        t = " × ".join(map(str, tops))
        b = " × ".join(map(str, bots))
        line(f"{label} row {i}: top {t} = {wrap(top)}; bottom {b} = {wrap(bot)}; "
             f"one over {bot % R} is {inv(bot % R)} ({bot % R} × {inv(bot % R)} = "
             f"{wrap(bot % R * inv(bot % R))}); {z} × {top % R} × {inv(bot % R)} = "
             f"{wrap(z * (top % R) * inv(bot % R))}")
        z = after
    return z


def cards(cols, pl, who):
    """Every place's top and bottom card, and which tops find no bottom."""
    s = seats()
    tops, bots = [], []
    for c in range(3):
        for i in range(4):
            tops.append((cols[c][i] + BETA * s[c][i] + GAMMA) % R)
            bots.append((cols[c][i] + BETA * pl[c][i] + GAMMA) % R)
    a0_bot = bots[0]
    c3_top = tops[11]
    if who == "Peggy":
        line(f"§13.4 Peggy: a0's bottom 1 + 2 × 5 + 3 = {a0_bot}, c3's top "
             f"1 + 2 × 5 + 3 = {c3_top}: the same card")
    line(f"§13.4 {who} tops, sorted: {sorted(tops)}")
    line(f"§13.4 {who} bottoms, sorted: {sorted(bots)}")
    left_t, left_b = list(tops), []
    for b in bots:
        if b in left_t:
            left_t.remove(b)
        else:
            left_b.append(b)
    line(f"§13.4 {who}: tops with no bottom {sorted(left_t)}, bottoms with no top "
         f"{sorted(left_b)}")


# ---- curves on the 17-hour clock, for section 13.6's toy check ----------
# A curve is its list of numbers in front of x^0, x^1, x^2, ...

def p_trim(f):
    f = [c % R for c in f]
    while len(f) > 1 and f[-1] == 0:
        f.pop()
    return f


def p_add(f, g):
    n = max(len(f), len(g))
    return p_trim([(f[i] if i < len(f) else 0) + (g[i] if i < len(g) else 0)
                   for i in range(n)])


def p_scale(k, f):
    return p_trim([k * c for c in f])


def p_mul(f, g):
    out = [0] * (len(f) + len(g) - 1)
    for i, a in enumerate(f):
        for j, b in enumerate(g):
            out[i + j] += a * b
    return p_trim(out)


def p_at(f, x):
    v = 0
    for c in reversed(f):
        v = (v * x + c) % R
    return v


def p_divmod(f, g):
    """Long division, as in chapter 12: quotient and remainder."""
    f = p_trim(f)[:]
    q = [0] * max(1, len(f) - len(g) + 1)
    lead = inv(g[-1])
    while len(f) >= len(g) and any(f):
        k = f[-1] * lead % R
        d = len(f) - len(g)
        q[d] = k
        for i, c in enumerate(g):
            f[d + i] = (f[d + i] - k * c) % R
        f = p_trim(f)
        if len(f) < len(g):
            break
    return p_trim(q), f


def p_through(ys):
    """The curve through ys at the row hours (chapter 6's helper curves)."""
    h = hours()
    out = [0]
    for i, y in enumerate(ys):
        term, den = [1], 1
        for j, hj in enumerate(h):
            if j != i:
                term = p_mul(term, [-hj, 1])
                den = den * (h[i] - hj) % R
        out = p_add(out, p_scale(y * inv(den), term))
    return out


def toy_check(cols, pl, s=5, alpha=5, xi=2, v=3, u=6):
    """PLONK's whole proof and Victor's last equation for the cubic's table,
    on the 17-hour clock, with plain numbers standing in for the hash's.
    Every seal is written as its hidden number, the curve's value at s."""
    h = hours()
    q = [[r[0][k] for r in CUBIC] for k in range(5)]   # qL, qR, qO, qM, qC
    ql, qr, qo, qm, qc = (p_through(col) for col in q)
    pi = p_through([-35, 0, 0, 0])
    a, b, c = (p_through(col) for col in cols)
    s1, s2, s3 = (p_through(col) for col in pl)
    zs = [1] + [st[4] for st in running(cols, pl)][:3]   # before each row
    z = p_through(zs)
    zh = [-1, 0, 0, 0, 1]                                # x^4 - 1
    l1 = p_through([1, 0, 0, 0])
    x = [0, 1]
    zw = p_through(zs[1:] + zs[:1])                      # z one row along

    def f(val, seat):
        return p_add(p_add(val, p_scale(BETA, seat)), [GAMMA])
    row = p_add(p_add(p_add(p_mul(ql, a), p_mul(qr, b)),
                      p_add(p_mul(qo, c), p_mul(p_mul(qm, a), b))),
                p_add(qc, pi))
    card = p_add(p_mul(p_mul(p_mul(f(a, x), f(b, p_scale(K1, x))),
                             f(c, p_scale(K2, x))), z),
                 p_scale(-1, p_mul(p_mul(p_mul(f(a, s1), f(b, s2)),
                                         f(c, s3)), zw)))
    start = p_mul(p_add(z, [-1]), l1)
    big = p_add(p_add(row, p_scale(alpha, card)), p_scale(alpha * alpha, start))
    t, rem = p_divmod(big, zh)
    assert rem == [0], "the mixed check must divide by x^4 - 1"
    t = t + [0] * (12 - len(t))
    t1, t2, t3 = p_trim(t[0:4]), p_trim(t[4:8]), p_trim(t[8:12])
    # round 4: the six values at xi
    xw = xi * W % R
    ea, eb, ec = p_at(a, xi), p_at(b, xi), p_at(c, xi)
    es1, es2, ezw = p_at(s1, xi), p_at(s2, xi), p_at(z, xw)
    zx = (pow(xi, 4, R) - 1) % R
    l1x = p_at(l1, xi)

    def fv(val, seat):
        return (val + BETA * seat + GAMMA) % R
    r0 = (p_at(pi, xi) - alpha * alpha * l1x
          - alpha * fv(ec, 0) * fv(ea, es1) * fv(eb, es2) * ezw) % R
    zcoef = (alpha * fv(ea, xi) * fv(eb, K1 * xi) * fv(ec, K2 * xi)
             + alpha * alpha * l1x + u) % R
    d = p_add(p_add(p_add(p_scale(ea * eb, qm), p_scale(ea, ql)),
                    p_add(p_scale(eb, qr), p_scale(ec, qo))),
              p_add(qc, p_scale(zcoef, z)))
    d = p_add(d, p_scale(-alpha * BETA * fv(ea, es1) * fv(eb, es2) * ezw, s3))
    tt = p_add(p_add(t1, p_scale(pow(xi, 4, R), t2)), p_scale(pow(xi, 8, R), t3))
    d = p_add(d, p_scale(-zx, tt))
    # round 5: the two receipts
    rx = p_add(p_add(d, p_scale(-u, z)), [r0])
    assert p_at(rx, xi) == 0, "the folded check is zero at xi"
    opened = rx
    for k, (poly, val) in enumerate([(a, ea), (b, eb), (c, ec),
                                      (s1, es1), (s2, es2)], start=1):
        opened = p_add(opened, p_scale(pow(v, k, R), p_add(poly, [-val])))
    wxi, r1 = p_divmod(opened, [-xi, 1])
    wxiw, r2 = p_divmod(p_add(z, [-ezw]), [-xw, 1])
    assert r1 == [0] and r2 == [0]
    # Victor: every seal is its hidden number, the curve at s
    hid = {k: p_at(poly, s) for k, poly in
           dict(A=a, B=b, C=c, S1=s1, S2=s2, D=d, Wxi=wxi, Wxiw=wxiw).items()}
    fpt = (hid["D"] + v * hid["A"] + v ** 2 * hid["B"] + v ** 3 * hid["C"]
           + v ** 4 * hid["S1"] + v ** 5 * hid["S2"]) % R
    ept = (-r0 + v * ea + v ** 2 * eb + v ** 3 * ec + v ** 4 * es1
           + v ** 5 * es2 + u * ezw) % R
    left = (hid["Wxi"] + u * hid["Wxiw"]) * s % R
    right = (xi * hid["Wxi"] + u * xi * W * hid["Wxiw"] + fpt - ept) % R
    return dict(t=(t1, t2, t3), values=(ea, eb, ec, es1, es2, ezw), r0=r0,
                hid=hid, F=fpt, E=ept, left=left, right=right, xw=xw)


def main():
    # §13.2: the cubic as rows
    val = {"one": 1, "x": 3, "x2": 9, "x3": 27, "out": 35}
    cols = columns(CUBIC, val)
    for i, (q, _) in enumerate(CUBIC):
        a, b, c = (cols[k][i] for k in range(3))
        extra = " - 35 (Victor's number)" if i == 0 else ""
        line(f"§13.2 row {i}: switches {q}, places {a}, {b}, {c}: "
             f"{q[0]}·{a} + {q[1]}·{b} + ({q[2]})·{c} + {q[3]}·{a}·{b} + {q[4]}{extra} = "
             f"{gate(q, a, b, c) - (35 if i == 0 else 0)}")
    line("§13.2 R1CS (chapter 4): 3 rows, each A·w × B·w = C·w; PLONK: 4 rows, one "
         "with the public number")
    pub, rng, diff, giv = 81, 648, 972, 81
    line(f"§13.2 Sudoku R1CS rows: {rng} range + {diff} differ + {giv} givens = "
         f"{rng + diff + giv:,}")
    line(f"§13.2 Sudoku PLONK rows: {pub} public + {rng} range + {diff} × 2 + {giv} × 2 = "
         f"{pub + rng + 2 * diff + 2 * giv:,}; padded to 2^12 = {2 ** 12:,}, "
         f"{2 ** 12 - (pub + rng + 2 * diff + 2 * giv):,} empty")
    line(f"§13.2 additions: {diff} + {giv} = {diff + giv:,}; 2^11 = {2 ** 11:,} is too few")
    # §13.3: the hours and the seats
    h = hours()
    line(f"§13.3 powers of 4 on the 17-hour clock: 4, 4 × 4 = {wrap(16)}, "
         f"16 × 4 = {wrap(64)}, 13 × 4 = {wrap(52)}: hours {h}")
    # (x - 1)(x - 16) and (x - 4)(x - 13)
    line(f"§13.3 (x - 1)(x - 16) = x^2 - 17x + 16 = x^2 + 16 = x^2 - 1; "
         f"(x - 4)(x - 13) = x^2 - 17x + 52, and {wrap(52)}: x^2 + 1")
    line("§13.3 (x^2 - 1)(x^2 + 1) = x^4 - 1: zero at every row's hour")
    for hh in h:
        assert pow(hh, 4, R) == 1
    line("§13.3 x^4 at the row hours: " + "; ".join(
        f"{hh}^4 = {wrap(hh ** 4)}" for hh in h) + ": x^4 - 1 is 0 at all four")
    s = seats()
    line(f"§13.3 seats: a {s[0]}, b = 2 × a: 2, 8, {wrap(32)}, {wrap(26)}: {s[1]}")
    line(f"§13.3 seats: c = 3 × a: 3, 12, {wrap(48)}, {wrap(39)}: {s[2]}")
    assert len(set(s[0] + s[1] + s[2])) == 12
    line("§13.3 twelve seats, all different")
    pl, places = plan(CUBIC)
    names = "abc"
    for w, ps in places.items():
        if len(ps) > 1:
            line(f"§13.3 {w}: " + ", ".join(f"{names[c]}{i} (seat {s[c][i]})" for c, i in ps))
    line(f"§13.3 the plan: a {pl[0]}, b {pl[1]}, c {pl[2]}")
    # §13.4: the running product
    line(f"§13.4 school fractions: 2/3 × 3/5 × 5/2: tops 2 × 3 × 5 = {2 * 3 * 5}, "
         f"bottoms 3 × 5 × 2 = {3 * 5 * 2}: {2 * 3 * 5} / {3 * 5 * 2} = 1; running: "
         f"1, 2/3, 2/5, 1; with 7/2 for 5/2: {2 * 3 * 7}/{3 * 5 * 2}, not 1")
    hv = {k: v % R for k, v in val.items()}
    line(f"§13.4 on the clock: {wrap(27)}; {wrap(35)}")
    hc = columns(CUBIC, hv)
    z = show_running("§13.4 Peggy", hc, pl)
    line(f"§13.4 Peggy: the running product ends at {z}")
    assert z == 1
    st = running(hc, pl)
    tops = bots = 1
    for t in st:
        tops, bots = tops * t[1] % R, bots * t[3] % R
    line(f"§13.4 all tops multiplied: {tops}; all bottoms: {bots}")
    cards(hc, pl, "Peggy")
    line(f"§13.4 the step without dividing, row 0: next × bottom = 15 × 15 = {wrap(225)}; "
         f"this × top = 1 × 4 = 4")
    # the cheat: x = 2, and 22 in row 3's b
    line(f"§13.4 cheat x = 2: 2^3 + 2 + 5 = {8 + 2 + 5}, not 35")
    line(f"§13.4 cheat rows: 2 × 2 = 4, 4 × 2 = 8, 8 + 22 - 35 + 5 = {8 + 22 - 35 + 5}")
    cv = {"one": 1, "x": 2, "x2": 4, "x3": 8, "out": 35 % R}
    cc = columns(CUBIC, cv)
    cc[1][3] = 22 % R
    line(f"§13.4 cheat: {wrap(22)}")
    for i, (q, _) in enumerate(CUBIC):
        g = gate(q, cc[0][i], cc[1][i], cc[2][i]) - (35 if i == 0 else 0)
        assert g % R == 0
    line("§13.4 cheat: every row holds on the clock")
    z = show_running("§13.4 cheat", cc, pl)
    line(f"§13.4 cheat: the running product ends at {z}, not 1")
    cards(cc, pl, "cheat")
    lucky = [(b, g) for b in range(R) for g in range(R)
             if (st := running(cc, pl, b, g)) and st[-1][4] == 1]
    zero = sum(1 for b, _ in lucky if b == 0)
    line(f"§13.4 of 17 × 17 = {R * R} choices: {zero} with beta = 0 let her through, "
         f"{len(lucky) - zero} with any other beta")
    used = sorted({v for col in cc for v in col})
    bad = sorted({(-v) % R for v in used})
    line(f"§13.4 beta = 0: every card is value + gamma; the cheat's values {used} make a "
         f"card 0 for gamma in {bad}: {len(bad)} of 17 stop at 0, {R - len(bad)} let her through")
    line(f"§13.4 the toy's chance: {len(lucky)} of {R * R}, about 1 in {R * R / len(lucky):.0f}")
    line("§13.4 for one beta, all tops minus all bottoms is a curve of gamma of degree "
         "at most 11 (the gamma^12 parts cancel): at most 11 gammas fool Victor")
    n = 4096
    chance = 3 * n / BN254_R
    line(f"§13.4 BN254 Sudoku: about 3 × {n:,} = {3 * n:,} unlucky numbers of "
         f"r = {BN254_R:.3e}: {chance:.1e}")
    # §13.5: rounds and sizes
    line(f"§13.5 the curve T: degree up to 3n + 5; for the Sudoku 3 × 4,096 + 5 = "
         f"{3 * 4096 + 5:,}: three pieces of {4096 + 1:,}, {4096 + 1:,} and {4096 + 6:,} "
         f"coefficients")
    line(f"§13.5 the setup file needs n + 6 = {4096 + 6:,} powers; Hermez 2^12 has "
         f"{2 * 4096 - 1:,}")
    line(f"§13.5 Hermez 2^8: {2 * 256 - 1} powers; between (n = 64) needs {64 + 6}; "
         f"the largest n it serves: 2^7 = 128 (needs {128 + 6}), 2^8 needs {256 + 6}")
    line(f"§13.7 FFT for n = 4,096: log n = 12 (4,096 halves 12 times to reach 1); "
         f"4,096 × 12 = {4096 * 12:,} steps instead of 4,096 × 4,096 = {4096 * 4096:,}")
    # §13.6: Victor's last equation, on the toy
    tc = toy_check(hc, pl)
    ea, eb, ec, es1, es2, ezw = tc["values"]
    line("§13.6 toy: the cubic's table, s = 5, alpha = 5, xi = 2, v = 3, u = 6 "
         "(plain numbers in place of the hash's)")
    line(f"§13.6 toy: T1, T2, T3 = {tc['t'][0]}, {tc['t'][1]}, {tc['t'][2]} "
         f"(numbers in front of x^0, x^1, ...)")
    line(f"§13.6 toy: at xi = 2: a {ea}, b {eb}, c {ec}, S1 {es1}, S2 {es2}; "
         f"the card curve at xi·4 = {tc['xw']}: {ezw}; r0 = {tc['r0']}")
    hd = tc["hid"]
    line(f"§13.6 toy: hidden numbers: A {hd['A']}, B {hd['B']}, C {hd['C']}, "
         f"D {hd['D']}, F {tc['F']}, E {tc['E']}, Wxi {hd['Wxi']}, Wxiw {hd['Wxiw']}")
    line(f"§13.6 toy: left (Wxi + 6 × Wxiw) × s = ({hd['Wxi']} + 6 × {hd['Wxiw']}) × 5 "
         f"-> {tc['left']} notches; right 2 × Wxi + 6 × 8 × Wxiw + F - E -> "
         f"{tc['right']} notches: {tc['left'] == tc['right']}")
    assert tc["left"] == tc["right"]
    bad = [col[:] for col in hc]
    bad[0][3] = (bad[0][3] + 1) % R
    try:
        toy_check(bad, pl)
        line("§13.6 toy: a wrong a3 went through")
    except AssertionError:
        line("§13.6 toy: with a3 plus 1, the mixed check does not divide by "
             "x^4 - 1: no T, no proof")
    # §13.9: sizes
    line(f"§13.9 the proof: 9 × 64 + 6 × 32 = {9 * 64} + {6 * 32} = {9 * 64 + 6 * 32} bytes; "
         f"x alone: 9 × 32 + 6 × 32 = {9 * 32 + 6 * 32}")
    line(f"§13.9 Groth16 (chapter 10): 2 × 64 + 128 = {2 * 64 + 128} bytes; "
         f"768 / 256 = {768 // 256}")
    line(f"§13.9 verification key: 8 × 64 + 128 + 32 = {8 * 64 + 128 + 32} bytes")
    line(f"§13.9 flips: 9 points × 64 = {9 * 64} point bytes, 6 × 32 = {6 * 32} number bytes")
    # §13.12: your turn, exercise 1
    qv = {"one": 1, "x": 2, "x2": 4, "out": 6}
    qc = columns(QUAD, qv)
    for i, (q, _) in enumerate(QUAD):
        a, b, c = (qc[k][i] for k in range(3))
        g = gate(q, a, b, c) - (6 if i == 0 else 0)
        line(f"§13.12 x^2 + x = 6, row {i}: switches {q}, places {a}, {b}, {c}: {g}")
    qp, _ = plan(QUAD)
    line(f"§13.12 the plan: a {qp[0]}, b {qp[1]}, c {qp[2]}")
    z = show_running("§13.12", qc, qp)
    line(f"§13.12 the running product ends at {z}")
    assert z == 1


if __name__ == "__main__":
    main()
