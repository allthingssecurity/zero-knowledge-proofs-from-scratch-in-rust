#!/usr/bin/env python3
"""Chapter 14's by-hand numbers, worked again in Python: a second,
independent calculator (standard library only), so that a bug in mum's
Rust cannot both make a number and confirm it. One line per worked step,
labelled with its section.

    python3 ch14-membership/byhand.py
"""

R = 21888242871839275222246405745257275088548364400416034343698204186575808495617


def h(a, b):
    """The chapter's toy hash on the 17-hour clock (a toy: it runs
    backwards)."""
    return (3 * a + 5 * b + 7) % 17


def steps(a, b):
    big = 3 * a + 5 * b + 7
    if big < 17:
        return f"h({a}, {b}) = 3 * {a} + 5 * {b} + 7 = {big}"
    return (f"h({a}, {b}) = 3 * {a} + 5 * {b} + 7 = {big} = "
            f"{big // 17} * 17 + {big % 17}, so {big % 17}")


def inv(a, p=17):
    return pow(a, -1, p)


MEMBERS = ["Ana", "Ben", "Cleo", "Dev", "Peggy", "Femi", "Gus", "Hana"]
SECRETS = [1, 4, 13, 15, 3, 12, 5, 6]
PEGGY = 4


def tree(leaves):
    levels = [leaves]
    while len(levels[-1]) > 1:
        lv = levels[-1]
        levels.append([h(lv[i], lv[i + 1]) for i in range(0, len(lv), 2)])
    return levels


def path(levels, i):
    out = []
    for lv in levels[:-1]:
        out.append((lv[i ^ 1], i % 2 == 1))
        i //= 2
    return out


def climb(leaf, p):
    cur, trail = leaf, [leaf]
    for nb, right in p:
        cur = h(nb, cur) if right else h(cur, nb)
        trail.append(cur)
    return trail


# 14.2: the tree by hand
leaves = [h(s, 0) for s in SECRETS]
for m, s in zip(MEMBERS, SECRETS):
    print(f"§14.2 {m} secret {s}: leaf {steps(s, 0)}")
levels = tree(leaves)
for k in range(1, len(levels)):
    below = levels[k - 1]
    for i in range(0, len(below), 2):
        print(f"§14.2 level {k}: {steps(below[i], below[i + 1])}")
root = levels[-1][0]
print(f"§14.2 the root = {root}")
for n in (8, 1024, 1 << 20):
    print(f"§14.2 {n:,} members: {n.bit_length() - 1} levels, "
          f"{2 * n - 1:,} fingerprints in the tree")

# 14.3: Peggy's path, and Mallory
p = path(levels, PEGGY)
cur = leaves[PEGGY]
for lv, (nb, right) in enumerate(p):
    a, b = (nb, cur) if right else (cur, nb)
    side = "right" if right else "left"
    print(f"§14.3 level {lv}: Peggy's {cur}, neighbour {nb}, she is on the "
          f"{side}: {steps(a, b)}")
    cur = h(a, b)
print(f"§14.3 Peggy lands on {cur}; the root is {root}: {cur == root}")
print(f"§14.3 Peggy's path: neighbours {[nb for nb, _ in p]}, "
      f"sides {['right' if r else 'left' for _, r in p]}")
print(f"§14.3 the order matters: {steps(16, 9)}; but {steps(9, 16)}")
m_leaf = h(7, 0)
print(f"§14.3 Mallory secret 7: leaf {steps(7, 0)}")
trail = climb(m_leaf, p)
for lv, ((nb, right), cur) in enumerate(zip(p, trail)):
    a, b = (nb, cur) if right else (cur, nb)
    print(f"§14.3 Mallory level {lv}: {steps(a, b)}")
print(f"§14.3 Mallory's climb: {trail}, ends at {trail[-1]}, not {root}")
# forging with the toy: she needs h(14, x) = 6 at the top
need = (root - 3 * 14 - 7) % 17          # 5x = 6 - 42 - 7
print(f"§14.3 forge, top: 3 * 14 + 5 * x + 7 = {root}: 5 * x = {root} - 42 "
      f"- 7 = {root - 49}, and {root - 49} + 3 * 17 = {need}, so 5 * x = {need}")
print(f"§14.3 forge: one over 5 is {inv(5)} (5 * {inv(5)} = {5 * inv(5)} = "
      f"{5 * inv(5) // 17} * 17 + 1)")
x2 = need * inv(5) % 17
print(f"§14.3 forge: x = {need} * {inv(5)} = {need * inv(5)} = "
      f"{need * inv(5) // 17} * 17 + {x2}, so {x2}")
m1 = h(m_leaf, 9)
print(f"§14.3 forge, bottom: Mallory keeps Femi's 9: {steps(m_leaf, 9)}")
need1 = (x2 - 3 * m1 - 7) % 17
y = need1 * inv(5) % 17
print(f"§14.3 forge, middle: h({m1}, y) = {x2}: 5 * y = {x2} - "
      f"{3 * m1} - 7 = {x2 - 3 * m1 - 7}, which is {need1}; y = {need1} * "
      f"{inv(5)} = {need1 * inv(5)} = {need1 * inv(5) // 17} * 17 + {y}, so {y}")
# the same two blanks, found by counting round the clock and trying
print(f"§14.3 forge by trying, top: 3 * 14 + 7 = 49 = 2 * 17 + 15, so 15; "
      f"from 15 to {root} is {(root - 15) % 17} hours forward; 5 times what "
      f"lands on {(root - 15) % 17}? "
      + ", ".join(f"5 * {k} = {5 * k} -> {5 * k % 17}" for k in range(1, 6)))
print(f"§14.3 forge by trying, middle: 3 * {m1} + 7 = {3 * m1 + 7}; from "
      f"{3 * m1 + 7} to {x2} is {(x2 - 3 * m1 - 7) % 17} hours forward; "
      f"5 * {y} = {5 * y}, so the blank is {y}")
forged = [(9, False), (y, False), (14, True)]
print(f"§14.3 forge: Mallory's invented path {[nb for nb, _ in forged]} "
      f"climbs {climb(m_leaf, forged)}: lands on the root {root}")

# 14.4: why a special hash
SHA_PAIR, POS_PAIR = 59313, 243          # results/raw/ch14-counts.txt
print(f"§14.4 SHA-256 of a pair: {SHA_PAIR:,} rows; Poseidon of a pair: "
      f"{POS_PAIR}; {SHA_PAIR} / {POS_PAIR} = {SHA_PAIR / POS_PAIR:.0f} "
      f"times fewer")
print(f"§14.4 a 3-level climb: 3 * {SHA_PAIR:,} = {3 * SHA_PAIR:,} rows "
      f"with SHA-256; 3 * {POS_PAIR} = {3 * POS_PAIR} with Poseidon")
print(f"§14.4 a 20-level climb with SHA-256: 20 * {SHA_PAIR:,} = "
      f"{20 * SHA_PAIR:,} rows")
print(f"§14.4 SHA-256 of a pair: 2 blocks * 64 steps = 128 steps; "
      f"{SHA_PAIR:,} / 128 = {SHA_PAIR / 128:.0f} rows a step")
print(f"§14.4 a 20-level climb with Poseidon: 20 * {POS_PAIR} = "
      f"{20 * POS_PAIR:,} rows")
print(f"§14.4 without constants, (0, 0) stays (0, 0): fifth powers "
      f"({pow(0, 5, 17)}, {pow(0, 5, 17)}), stir (0, 0)")
print(f"§14.4 squaring loses: 1 * 1 = 1; 16 * 16 = 256 = "
      f"{256 // 17} * 17 + {256 % 17}, so {256 % 17}")
print(f"§14.4 2^5 on the 17-hour clock: 2 * 2 = 4, 4 * 4 = 16, 16 * 2 = 32 "
      f"= 1 * 17 + 15, so {pow(2, 5, 17)}")
# one toy round: state (0, 5), constants (1, 2), table [[2, 1], [1, 1]]
s = [0, 5]
c = [1, 2]
s = [(x + k) % 17 for x, k in zip(s, c)]
print(f"§14.4 toy round: (0, 5) plus the constants (1, 2) = ({s[0]}, {s[1]})")
a = s[1]
a2 = a * a % 17
a4 = a2 * a2 % 17
a5 = a4 * a % 17
print(f"§14.4 toy round: 1^5 = 1; {a}^5: {a} * {a} = {a * a} = "
      f"{a * a // 17} * 17 + {a2}, so {a2}; {a2} * {a2} = {a2 * a2} = "
      f"{a2 * a2 // 17} * 17 + {a4}, so {a4}; {a4} * {a} = {a4 * a} = "
      f"{a4 * a // 17} * 17 + {a5}, so {a5}")
assert a5 == pow(a, 5, 17)
s = [pow(s[0], 5, 17), a5]
st = [(2 * s[0] + s[1]) % 17, (s[0] + s[1]) % 17]
print(f"§14.4 toy round: stir (2 * {s[0]} + {s[1]}, {s[0]} + {s[1]}) = "
      f"({st[0]}, {st[1]})")
fifth = sorted(pow(x, 5, 17) for x in range(17))
square = sorted(set(pow(x, 2, 17) for x in range(17)))
print(f"§14.4 x^5 on the 17-hour clock hits every hour: "
      f"{fifth == list(range(17))}; x^2 hits only {len(square)} of 17")
print(f"§14.4 on BN254's clock: r - 1 = 5k + {(R - 1) % 5}, "
      f"3k + {(R - 1) % 3}: x^5 reshuffles, x^3 does not")
print("§14.4 Poseidon of two: 8 full rounds * 3 + 57 partial * 1 = "
      f"{8 * 3 + 57} fifth powers; * 3 rows = {(8 * 3 + 57) * 3}")
print("§14.4 Poseidon of one: 8 * 2 + 56 * 1 = "
      f"{8 * 2 + 56} fifth powers; * 3 rows = {(8 * 2 + 56) * 3}")

# 14.5: the circuit's rows (mum's builder, results/raw/ch14-rows.txt)
leaf_rows, pair_rows = 216 + 127, 243 + 193
level = 1 + 1 + pair_rows
total = leaf_rows + 3 * level + 1 + (pair_rows + 1) + 1
print(f"§14.5 mum: leaf {leaf_rows} = 216 fifth-power rows + 127 stirs; "
      f"a pair {pair_rows} = 243 + 193")
print(f"§14.5 mum: one level = 1 + 1 + {pair_rows} = {level}; three = "
      f"{3 * level:,}")
print(f"§14.5 mum: {leaf_rows} + {3 * level:,} + 1 + {pair_rows + 1} + 1 = "
      f"{total:,} R1CS rows")
print(f"§14.5 circom: 1,195 + 1,298 = {1195 + 1298:,} R1CS rows")

# 14.5: the switch, left = cur + side * (neighbour - cur), on Peggy's climb
for lv, (nb, right) in enumerate(p):
    cur_ = climb(leaves[PEGGY], p)[lv]
    side = 1 if right else 0
    left = cur_ + side * (nb - cur_)
    print(f"§14.5 level {lv}: side {side}: left = {cur_} + {side} * ({nb} - "
          f"{cur_}) = {left}; right = {cur_} + {nb} - {left} = "
          f"{cur_ + nb - left}")

# 14.6: stubs
for who, sec, poll in [("Peggy", 3, 3), ("Peggy", 3, 3), ("Ana", 1, 3),
                       ("Peggy", 3, 4)]:
    print(f"§14.6 {who} in poll {poll}: {steps(sec, poll)}")
stubs3 = [h(sec, 3) for sec in SECRETS]
print(f"§14.6 the toy runs back from Peggy's leaf: 3 * secret + 7 = 16, so "
      f"3 * secret = 9, secret = {9 * inv(3) % 17} (3 * 3 = 9)")
print(f"§14.6 every member's stub in poll 3: {stubs3}, all different: "
      f"{len(set(stubs3)) == 8}")

# 14.11: Your turn, the pencil answers
yt = [8, 2, 11, 14]
yl = [h(x, 0) for x in yt]
for i, x in enumerate(yt):
    print(f"§14.11 member {i + 1}: leaf {steps(x, 0)}")
ylv = tree(yl)
print(f"§14.11 level 1: {steps(yl[0], yl[1])}; {steps(yl[2], yl[3])}")
print(f"§14.11 root: {steps(ylv[1][0], ylv[1][1])}")
yp = path(ylv, 2)
print(f"§14.11 member 3's path: neighbours {[nb for nb, _ in yp]}, sides "
      f"{['right' if r else 'left' for _, r in yp]}; climbs "
      f"{climb(yl[2], yp)}")
for i, x in enumerate(yt):
    print(f"§14.11 member {i + 1}'s stub in poll 5: {steps(x, 5)}")
arrived = [5, 14, 4, 14, 6]
seen, verdicts = set(), []
for st5 in arrived:
    verdicts.append("refused" if st5 in seen else "counted")
    seen.add(st5)
print(f"§14.11 stubs as they arrive {arrived}: {verdicts}")
