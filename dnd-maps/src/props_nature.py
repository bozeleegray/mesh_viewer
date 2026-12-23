"""River, yard-industry and nature props (#475), drawn in the hand-inked style of
structures.py. Every function: NAME(cv, x, y, s, rng, rot=0.0, **kw); (x, y) = prop
centre in PDF points, s = points per grid square, rot = degrees counter-clockwise."""
import math

from reportlab.lib.colors import HexColor

from structures import (xf, xc, lrect, shape, blob, line, glow, _circle, INK, INK_SOFT, SHADOW, WOOD,
                        WOOD_DARK, WOOD_LIGHT, FIRE, FIRE_CORE, CLOTH, WALL_STONE, FLAG, FLAG_DARK,
                        CABBAGE, CABBAGE_LIGHT, SOIL)

H = HexColor
WHITE = H("#ffffff")
pi, cos, sin = math.pi, math.cos, math.sin


def water_wheel(cv, x, y, s, rng, rot=0.0, L=1.6, W=0.5):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    shape(cv, R(-L / 2, -W / 2, L / 2, W / 2), fill=WOOD_DARK, lw=0.9, shadow=0.15, s=s)
    u = -L / 2 + 0.08
    while u < L / 2 - 0.03:
        shape(cv, R(u - 0.03, -W / 2, u + 0.03, W / 2), fill=WOOD, lw=0.4, s=s)
        u += 0.14
    shape(cv, R(-0.05, -W / 2 - 0.12, 0.05, W / 2 + 0.12), fill=H("#4a4a4f"), lw=0.5, s=s)
    for _ in range(8):
        px, py = P(-(L / 2 + rng.uniform(0, 0.15)), rng.uniform(-W / 2, W / 2))
        blob(cv, px, py, rng.uniform(0.06, 0.12) * s, rng, WHITE, stroke=None, alpha=0.55)
    for _ in range(4):
        px, py = P(L / 2 + rng.uniform(0, 0.15), rng.uniform(-W / 2, W / 2))
        blob(cv, px, py, rng.uniform(0.06, 0.12) * s, rng, WHITE, stroke=None, alpha=0.55)


def rowboat(cv, x, y, s, rng, rot=0.0):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    hull = [(0, 0.55), (0.18, 0.35), (0.22, 0), (0.2, -0.4), (0.12, -0.5), (-0.12, -0.5),
            (-0.2, -0.4), (-0.22, 0), (-0.18, 0.35)]
    line(cv, P(-0.15, -0.55), P(-0.3, -0.9), WHITE, lw=0.8, alpha=0.45)
    line(cv, P(0.15, -0.55), P(0.3, -0.9), WHITE, lw=0.8, alpha=0.45)
    shape(cv, xf(hull, x, y, rot, s), fill=WOOD, lw=1.0, shadow=0.12, s=s)
    shape(cv, xf([(u * 0.82, v * 0.82) for u, v in hull], x, y, rot, s), fill=WOOD_DARK, lw=0.5, s=s)
    shape(cv, R(-0.18, 0.05, 0.18, 0.12), fill=WOOD_LIGHT, lw=0.4, s=s)
    shape(cv, R(-0.17, -0.3, 0.17, -0.23), fill=WOOD_LIGHT, lw=0.4, s=s)
    line(cv, P(-0.05, 0), P(-0.55, -0.15), WOOD_LIGHT, lw=1.4)
    line(cv, P(0.05, 0), P(0.55, -0.15), WOOD_LIGHT, lw=1.4)
    blob(cv, *P(-0.55, -0.15), 0.05 * s, rng, WOOD_LIGHT, lw=0.4)
    blob(cv, *P(0.55, -0.15), 0.05 * s, rng, WOOD_LIGHT, lw=0.4)


def jetty(cv, x, y, s, rng, rot=0.0, L=1.5, W=0.5):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    u = -L / 2 + 0.1
    while u <= L / 2:
        for sv in (-1, 1):
            _circle(cv, *P(u, sv * (W / 2 + 0.02)), 0.06 * s, fill=WOOD_DARK, stroke=INK, lw=0.5)
        u += 0.5
    shape(cv, R(-L / 2, -W / 2, L / 2, W / 2), fill=WOOD, lw=0.9, shadow=0.15, s=s)
    u = -L / 2 + 0.1
    while u < L / 2:
        line(cv, P(u, -W / 2), P(u, W / 2), WOOD_DARK, lw=0.5)
        if rng.random() < 0.3:
            shape(cv, R(u, -W / 2, min(u + 0.1, L / 2), W / 2), fill=WOOD_LIGHT, stroke=None, alpha=0.35, s=s)
        u += 0.1
    px, py = P(L / 2 - 0.15, W / 2 - 0.12)
    _circle(cv, px, py, 0.07 * s, stroke=H("#c9b27a"), lw=1.2)
    _circle(cv, px, py, 0.04 * s, stroke=H("#c9b27a"), lw=1.0)


def lily_pads(cv, x, y, s, rng, rot=0.0, r=0.6, water=H("#5f8faf")):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    for i in range(7):
        pu, pv = rng.uniform(-r, r) * 0.8, rng.uniform(-r, r) * 0.8
        px, py = P(pu, pv)
        pr = rng.uniform(0.06, 0.11) * s
        _circle(cv, px, py, pr, fill=H("#5f9a4c"), stroke=H("#3c6b33"), lw=0.5)
        a = rng.uniform(0, 2 * pi)
        shape(cv, [(px, py),
                   (px + pr * 1.05 * cos(a - 0.25), py + pr * 1.05 * sin(a - 0.25)),
                   (px + pr * 1.05 * cos(a + 0.25), py + pr * 1.05 * sin(a + 0.25))],
              fill=water, stroke=None, s=s)
        _circle(cv, px - 0.2 * pr, py + 0.2 * pr, 0.4 * pr, fill=H("#86b86a"))
        if i < 2:
            blob(cv, px, py, 0.035 * s, rng, H("#f2b8c6"), lw=0.3)
            _circle(cv, px, py, 0.012 * s, fill=H("#f0c419"))


def ducks(cv, x, y, s, rng, rot=0.0, n=3):
    for i in range(n):
        bx = x + rng.uniform(-0.4, 0.4) * s
        by = y + rng.uniform(-0.4, 0.4) * s
        a = rng.uniform(0, 2 * pi)
        male = (i % 2 == 0)
        body = H("#f4efe4") if male else H("#8b6b47")
        head = H("#2e6b3a") if male else H("#8b6b47")
        for da in (-0.35, 0.35):
            line(cv, (bx, by), (bx - cos(a + da) * 0.2 * s, by - sin(a + da) * 0.2 * s), WHITE, lw=0.6, alpha=0.4)
        blob(cv, bx, by, 0.07 * s, rng, body, lw=0.4, n=7)
        hx, hy = bx + cos(a) * 0.06 * s, by + sin(a) * 0.06 * s
        _circle(cv, hx, hy, 0.035 * s, fill=head, stroke=INK, lw=0.4)
        line(cv, (hx, hy), (hx + cos(a) * 0.03 * s, hy + sin(a) * 0.03 * s), H("#e39b2d"), lw=1.4)


def drying_rack(cv, x, y, s, rng, rot=0.0):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    shape(cv, R(-0.45, -0.25, 0.45, 0.05), fill=None, stroke=None, shadow=0.15, s=s)
    _circle(cv, *P(-0.4, 0), 0.04 * s, fill=WOOD_DARK, stroke=INK, lw=0.5)
    _circle(cv, *P(0.4, 0), 0.04 * s, fill=WOOD_DARK, stroke=INK, lw=0.5)
    line(cv, P(-0.4, 0), P(0.4, 0), WOOD_DARK, lw=1.5)
    for u in (-0.25, 0, 0.25):
        blob(cv, *P(u, -0.08), 0.11 * s, rng, rng.choice([H("#b08a5a"), H("#8b5a3c"), H("#c9a27a")]),
             lw=0.5, n=6, jit=0.25)


def tannery_vat(cv, x, y, s, rng, rot=0.0, liquid=None):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    liq = liquid or rng.choice([H("#7a5a2a"), H("#5b6e3a"), H("#8b3a2a")])
    _circle(cv, x + 0.06 * s, y - 0.06 * s, 0.26 * s, fill=SHADOW, alpha=0.25)
    _circle(cv, x, y, 0.25 * s, fill=WOOD, stroke=INK, lw=0.9)
    _circle(cv, x, y, 0.2 * s, fill=liq, stroke=WOOD_DARK, lw=0.5)
    for k in range(12):
        a = 2 * pi * k / 12
        line(cv, (x + cos(a) * 0.2 * s, y + sin(a) * 0.2 * s),
             (x + cos(a) * 0.25 * s, y + sin(a) * 0.25 * s), WOOD_DARK, lw=0.5)
    line(cv, P(-0.1, 0.05), P(0.3, 0.25), WOOD_LIGHT, lw=1.4)


def gravestone(cv, x, y, s, rng, rot=0.0, style=None):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    st = style if style is not None else rng.randrange(3)
    STONE = H("#a7a39b")
    if st in (0, 1):
        blob(cv, *P(0, -0.2), 0.14 * s, rng, H("#8a7a55"), stroke=None, alpha=0.5)
    if st == 0:
        shape(cv, R(-0.12, -0.04, 0.12, 0.04), fill=STONE, lw=0.7, shadow=0.1, s=s)
        for _ in range(2):
            _circle(cv, *P(rng.uniform(-0.08, 0.08), -0.15), 0.02 * s, fill=H("#f0c419"), stroke=INK, lw=0.2)
    elif st == 1:
        shape(cv, R(-0.03, -0.1, 0.03, 0.1), fill=STONE, lw=0.6, shadow=0.1, s=s)
        shape(cv, R(-0.08, 0.02, 0.08, 0.06), fill=STONE, lw=0.6, s=s)
    else:
        shape(cv, R(-0.12, -0.2, 0.12, 0.2), fill=H("#b4b0a8"), lw=0.7, shadow=0.1, s=s)
        shape(cv, R(-0.09, -0.17, 0.09, 0.17), fill=None, stroke=INK_SOFT, lw=0.4, s=s)


def stump(cv, x, y, s, rng, rot=0.0):
    _circle(cv, x + 0.05 * s, y - 0.05 * s, 0.15 * s, fill=SHADOW, alpha=0.25)
    for _ in range(3):
        a = rng.uniform(0, 2 * pi)
        line(cv, (x + cos(a) * 0.13 * s, y + sin(a) * 0.13 * s),
             (x + cos(a) * 0.21 * s, y + sin(a) * 0.21 * s), H("#6e5236"), lw=1.6)
    _circle(cv, x, y, 0.14 * s, fill=H("#8b6b47"), stroke=INK, lw=0.8)
    _circle(cv, x, y, 0.11 * s, fill=H("#c9a273"))
    _circle(cv, x, y, 0.07 * s, stroke=WOOD_DARK, lw=0.4)
    _circle(cv, x, y, 0.035 * s, stroke=WOOD_DARK, lw=0.4)


def flower_patch(cv, x, y, s, rng, rot=0.0, r=0.5):
    for _ in range(10):
        blob(cv, x + rng.uniform(-r, r) * s * 0.8, y + rng.uniform(-r, r) * s * 0.8,
             rng.uniform(0.05, 0.08) * s, rng, H("#5f8a3c"), stroke=None, alpha=0.8)
    for _ in range(14):
        _circle(cv, x + rng.uniform(-r, r) * s * 0.8, y + rng.uniform(-r, r) * s * 0.8,
                rng.uniform(0.02, 0.03) * s,
                fill=rng.choice([H("#d9534f"), H("#f0c419"), H("#f2ead8"), H("#b36bb5"), H("#7fb3d5")]),
                stroke=INK, lw=0.2)


def rocks(cv, x, y, s, rng, rot=0.0, n=3):
    for _ in range(n):
        px = x + rng.uniform(-0.25, 0.25) * s
        py = y + rng.uniform(-0.25, 0.25) * s
        rr = rng.uniform(0.06, 0.16) * s
        blob(cv, px + 0.05 * s, py - 0.05 * s, rr, rng, SHADOW, stroke=None, alpha=0.3)
        blob(cv, px, py, rr, rng, rng.choice([H("#a7a39b"), H("#8f8b83"), H("#b8b4ab")]), lw=0.7, n=7, jit=0.2)
        blob(cv, px - 0.3 * rr, py + 0.3 * rr, 0.4 * rr, rng, H("#d6d2c8"), stroke=None, alpha=0.6)


def scarecrow(cv, x, y, s, rng, rot=0.0):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    line(cv, (x, y), (x + 0.6 * s * 0.707, y - 0.6 * s * 0.707), SHADOW, lw=3, alpha=0.22)
    shape(cv, R(-0.3, -0.03, 0.3, 0.03), fill=WOOD, lw=0.5, s=s)
    shape(cv, xf([(-0.18, -0.12), (0.18, -0.12), (0.24, 0.06), (-0.24, 0.06)], x, y, rot, s),
          fill=H("#6b5a8a"), lw=0.6, s=s)
    shape(cv, R(0.03, -0.08, 0.1, -0.02), fill=H("#b08a3c"), lw=0.3, s=s)
    _circle(cv, x, y, 0.1 * s, fill=H("#7a5a2a"), stroke=INK, lw=0.6)
    _circle(cv, x, y, 0.055 * s, fill=H("#5e4426"))
    for su in (-1, 1):
        for dv in (-0.03, 0, 0.03):
            line(cv, P(su * 0.3, dv), P(su * 0.36, dv * 1.6), H("#d8b960"), lw=0.8)


def campfire_pit(cv, x, y, s, rng, rot=0.0):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    glow(cv, x, y, 1.4 * s, alpha=0.28)
    for k in range(9):
        a = 2 * pi * k / 9
        blob(cv, x + cos(a) * 0.2 * s, y + sin(a) * 0.2 * s, 0.05 * s, rng, H("#8f8b83"), lw=0.4, n=6)
    for deg in (0, 60, 120):
        a = math.radians(deg)
        line(cv, (x - cos(a) * 0.15 * s, y - sin(a) * 0.15 * s),
             (x + cos(a) * 0.15 * s, y + sin(a) * 0.15 * s), WOOD_DARK, lw=2.4)
    blob(cv, x, y, 0.09 * s, rng, FIRE, stroke=None)
    blob(cv, x, y, 0.05 * s, rng, FIRE_CORE, stroke=None)
    _circle(cv, *P(-0.3, 0), 0.025 * s, fill=WOOD_DARK)
    _circle(cv, *P(0.3, 0), 0.025 * s, fill=WOOD_DARK)
    line(cv, P(-0.3, 0), P(0.3, 0), WOOD_DARK, lw=0.8)


def sacks(cv, x, y, s, rng, rot=0.0, n=4):
    for _ in range(n):
        px = x + rng.uniform(-0.2, 0.2) * s
        py = y + rng.uniform(-0.2, 0.2) * s
        rr = rng.uniform(0.08, 0.11) * s
        blob(cv, px + 0.04 * s, py - 0.04 * s, rr, rng, SHADOW, stroke=None, alpha=0.25)
        blob(cv, px, py, rr, rng, rng.choice([H("#d9c49a"), H("#cbb388"), H("#e2d2ab")]), lw=0.5, n=7, jit=0.15)
        _circle(cv, px, py + 0.6 * rr, 0.02 * s, fill=H("#8a6a3a"))


def lumber_stack(cv, x, y, s, rng, rot=0.0):
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    shape(cv, R(-0.45, -0.25, 0.45, 0.25), fill=None, stroke=None, shadow=0.12, s=s)
    for i in range(6):
        v = -0.21 + i * 0.075
        shape(cv, R(-0.45, v, 0.45, v + 0.07), fill=(WOOD_LIGHT if i % 2 == 0 else H("#d9b98a")), lw=0.4, s=s)
    shape(cv, R(-0.3, -0.25, -0.25, 0.25), fill=WOOD_DARK, lw=0.4, s=s)
    shape(cv, R(0.25, -0.25, 0.3, 0.25), fill=WOOD_DARK, lw=0.4, s=s)


def jars(cv, x, y, s, rng, rot=0.0, n=5):
    for _ in range(n):
        px = x + rng.uniform(-0.25, 0.25) * s
        py = y + rng.uniform(-0.25, 0.25) * s
        rr = rng.uniform(0.07, 0.11) * s
        _circle(cv, px + 0.04 * s, py - 0.04 * s, rr, fill=SHADOW, alpha=0.25)
        _circle(cv, px, py, rr, fill=rng.choice([H("#b5653a"), H("#c98a5a"), H("#8a5a3a"), H("#d9b98a")]),
                stroke=INK, lw=0.6)
        _circle(cv, px, py, 0.45 * rr, fill=H("#3a2a20"))
        blob(cv, px - 0.5 * rr, py + 0.5 * rr, 0.25 * rr, rng, WHITE, stroke=None, alpha=0.3)


def coal_pile(cv, x, y, s, rng, rot=0.0):
    blob(cv, x + 0.06 * s, y - 0.06 * s, 0.3 * s, rng, SHADOW, stroke=None, alpha=0.3)
    blob(cv, x, y, 0.3 * s, rng, H("#2f2d2b"), lw=0.7, jit=0.3)
    for _ in range(14):
        blob(cv, x + rng.uniform(-0.22, 0.22) * s, y + rng.uniform(-0.22, 0.22) * s,
             rng.uniform(0.03, 0.05) * s, rng, rng.choice([H("#3d3a37"), H("#4a4744"), H("#1f1e1d")]), stroke=None)
    for _ in range(3):
        _circle(cv, x + rng.uniform(-0.2, 0.2) * s, y + rng.uniform(-0.2, 0.2) * s, 0.012 * s, fill=H("#8a8f99"))


def toll_barrier(cv, x, y, s, rng, rot=0.0, L=1.0):
    P = lambda u, v: xc(u, v, x, y, rot, s)
    R = lambda a, b, c, d: xf(lrect(a, b, c, d), x, y, rot, s)
    shape(cv, R(-L / 2 - 0.06, -0.06, -L / 2 + 0.06, 0.06), fill=WOOD_DARK, lw=0.7, shadow=0.1, s=s)
    for k in range(6):
        u0 = -L / 2 + k * L / 6
        shape(cv, R(u0, -0.03, u0 + L / 6, 0.03), fill=(H("#c0392b") if k % 2 == 0 else H("#f2ead8")), lw=0.4, s=s)
    blob(cv, *P(-L / 2 - 0.12, 0), 0.06 * s, rng, H("#4a4a4f"), lw=0.5)
    _circle(cv, *P(L / 2, 0), 0.04 * s, fill=WOOD_DARK, stroke=INK, lw=0.5)


def willow(cv, x, y, s, rng, rot=0.0, r=0.9):
    """Weeping willow: dark drooping fronds round a lighter crown, opaque so it reads on grass."""
    R = r * s
    blob(cv, x + 0.3 * R, y - 0.3 * R, 0.95 * R, rng, SHADOW, stroke=None, alpha=0.3, n=12)
    blob(cv, x, y, 0.95 * R, rng, H("#3f6a2e"), stroke=H("#2a4a20"), lw=0.9, n=14, jit=0.14)
    cols = [H("#4d7d36"), H("#5f8f42"), H("#6f9f4c"), H("#3f6a2e")]
    for k in range(64):                                   # hanging fronds, crown to rim
        a = 2 * pi * k / 64 + rng.uniform(-0.05, 0.05)
        r0 = rng.uniform(0.15, 0.45) * R
        r1 = rng.uniform(0.75, 0.97) * R
        line(cv, (x + cos(a) * r0, y + sin(a) * r0), (x + cos(a) * r1, y + sin(a) * r1),
             rng.choice(cols), lw=rng.uniform(1.4, 2.4))
    blob(cv, x - 0.05 * R, y + 0.05 * R, 0.42 * R, rng, H("#6f9f4c"), stroke=H("#3f6a2e"), lw=0.6, n=10)
    blob(cv, x - 0.15 * R, y + 0.15 * R, 0.2 * R, rng, H("#9cc46e"), stroke=None, alpha=0.8)


def orchard_tree(cv, x, y, s, rng, rot=0.0, fruit=H("#c0392b")):
    blob(cv, x + 0.12 * s, y - 0.12 * s, 0.38 * s, rng, SHADOW, stroke=None, alpha=0.25)
    blob(cv, x, y, 0.36 * s, rng, H("#6a9a46"), stroke=H("#3c6130"), lw=0.8, n=11, jit=0.12)
    blob(cv, x + 0.08 * s, y - 0.08 * s, 0.22 * s, rng, H("#557f38"), stroke=None, alpha=0.6)
    blob(cv, x - 0.1 * s, y + 0.1 * s, 0.14 * s, rng, H("#9cc46e"), stroke=None, alpha=0.7)
    for _ in range(7):
        _circle(cv, x + rng.uniform(-0.25, 0.25) * s, y + rng.uniform(-0.25, 0.25) * s, 0.025 * s,
                fill=fruit, stroke=INK, lw=0.25)
    _circle(cv, x, y, 0.04 * s, fill=H("#5d4630"))


PROPS = {"water_wheel": water_wheel, "rowboat": rowboat, "jetty": jetty, "lily_pads": lily_pads, "ducks": ducks, "drying_rack": drying_rack, "tannery_vat": tannery_vat, "gravestone": gravestone, "stump": stump, "flower_patch": flower_patch, "rocks": rocks, "scarecrow": scarecrow, "campfire_pit": campfire_pit, "sacks": sacks, "lumber_stack": lumber_stack, "jars": jars, "coal_pile": coal_pile, "toll_barrier": toll_barrier, "willow": willow, "orchard_tree": orchard_tree}
