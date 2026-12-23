"""Village dressing props (#475), drawn in the hand-inked style of structures.py.
Every function: NAME(cv, x, y, s, rng, rot=0.0, **kw); (x, y) = prop centre in PDF
points, s = points per grid square, rot = degrees counter-clockwise."""
import math

from reportlab.lib.colors import HexColor

from structures import (xf, xc, lrect, shape, blob, line, glow, _circle, INK, INK_SOFT, SHADOW, WOOD,
                        WOOD_DARK, WOOD_LIGHT, FIRE, FIRE_CORE, CLOTH, WALL_STONE, FLAG, FLAG_DARK,
                        CABBAGE, CABBAGE_LIGHT, SOIL)

H = HexColor
cos, sin, pi = math.cos, math.sin, math.pi


def _helpers(x, y, rot, s):
    def P(u, v):
        return xc(u, v, x, y, rot, s)

    def R(u0, v0, u1, v1):
        return xf(lrect(u0, v0, u1, v1), x, y, rot, s)
    return P, R


def _sedshadow(cv, x, y, s, L, w):
    line(cv, (x, y), (x + L * s * 0.707, y - L * s * 0.707), SHADOW, lw=w, alpha=0.22)


def woodpile(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, R(-0.42, -0.26, 0.42, 0.26), fill=None, stroke=None, shadow=0.1, s=s)
    for i in range(5):
        v = -0.2 + 0.1 * i
        shape(cv, R(-0.4, v - 0.045, 0.4, v + 0.045), fill=H("#7a5634"), lw=0.6, s=s)
        line(cv, P(-0.38, v + 0.02), P(0.38, v + 0.02), H("#9c744a"), lw=0.6)
        px, py = P(0.4, v)
        _circle(cv, px, py, 0.045 * s, fill=H("#c9a273"), stroke=INK, lw=0.5)
        _circle(cv, px, py, 0.02 * s, stroke=WOOD_DARK, lw=0.4)
    px, py = P(-0.3, 0.38)
    _circle(cv, px, py, 0.13 * s, fill=H("#c9a273"), stroke=INK, lw=0.7)
    _circle(cv, px, py, 0.08 * s, stroke=WOOD_DARK, lw=0.5)
    line(cv, P(-0.3, 0.38), P(-0.1, 0.5), WOOD_DARK, lw=1.6)
    shape(cv, xf([(-0.13, 0.46), (-0.07, 0.52), (-0.05, 0.47), (-0.1, 0.43)], x, y, rot, s),
          fill=H("#8d9096"), lw=0.5, s=s)


def laundry_line(cv, x, y, s, rng, rot=0.0, length=1.6, **kw):
    P, R = _helpers(x, y, rot, s)
    L = length
    for u in (-L / 2, L / 2):
        px, py = P(u, 0)
        _circle(cv, px, py, 0.05 * s, fill=WOOD_DARK, stroke=INK, lw=0.6)
    line(cv, P(-L / 2, 0), P(L / 2, 0), H("#e8e0cc"), lw=0.6)
    n = int(L / 0.35)
    for k in range(n):
        u = -L / 2 + 0.25 + k * 0.33
        shape(cv, R(u - 0.11, -0.12, u + 0.11, 0.02),
              fill=rng.choice(CLOTH + [H("#f2ead8"), H("#f2ead8")]), lw=0.5, shadow=0.12, s=s)


def kitchen_garden(cv, x, y, s, rng, rot=0.0, w=1.6, h=0.9, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, R(-w / 2, -h / 2, w / 2, h / 2), fill=SOIL, lw=0.7, shadow=0.04, s=s)
    v = -h / 2 + 0.15
    j = 0
    while v < h / 2 - 0.1:
        line(cv, P(-w / 2 + 0.08, v - 0.06), P(w / 2 - 0.08, v - 0.06), H("#6b5033"), lw=1.0)
        u = -w / 2 + 0.12
        while u < w / 2 - 0.08:
            if rng.random() >= 0.12:
                if j % 2 == 0:
                    px, py = P(u, v)
                    _circle(cv, px, py, 0.06 * s, fill=CABBAGE, stroke=INK, lw=0.4)
                    px, py = P(u - 0.015, v + 0.015)
                    _circle(cv, px, py, 0.025 * s, fill=CABBAGE_LIGHT)
                else:
                    for a in (60, 90, 120):
                        ar = math.radians(a)
                        line(cv, P(u, v), P(u + 0.07 * cos(ar), v + 0.07 * sin(ar)),
                             H("#6f9a3c"), lw=0.7)
            u += 0.16
        v += 0.22
        j += 1
    # fence rails
    line(cv, P(-w / 2, h / 2), P(w / 2, h / 2), WOOD_DARK, lw=0.8)
    line(cv, P(w / 2, -h / 2), P(w / 2, h / 2), WOOD_DARK, lw=0.8)
    line(cv, P(-w / 2, -h / 2), P(-w / 2, h / 2), WOOD_DARK, lw=0.8)
    line(cv, P(-w / 2, -h / 2), P(-0.15, -h / 2), WOOD_DARK, lw=0.8)
    line(cv, P(0.15, -h / 2), P(w / 2, -h / 2), WOOD_DARK, lw=0.8)
    # posts
    pts = []
    n = int(round(w / 0.2))
    for i in range(n + 1):
        u = -w / 2 + i * (w / n)
        pts.append((u, h / 2))
        if not (-0.15 < u < 0.15):
            pts.append((u, -h / 2))
    m = int(round(h / 0.2))
    for i in range(1, m):
        v = -h / 2 + i * (h / m)
        pts.append((-w / 2, v))
        pts.append((w / 2, v))
    for pu, pv in pts:
        shape(cv, R(pu - 0.02, pv - 0.02, pu + 0.02, pv + 0.02), fill=WOOD_LIGHT, lw=0.4, s=s)


def bench(cv, x, y, s, rng, rot=0.0, length=0.7, **kw):
    P, R = _helpers(x, y, rot, s)
    L = length
    shape(cv, R(-L / 2, -0.07, L / 2, 0.07), fill=WOOD, lw=0.7, shadow=0.08, s=s)
    line(cv, P(-L / 2, -0.023), P(L / 2, -0.023), WOOD_DARK, lw=0.4)
    line(cv, P(-L / 2, 0.023), P(L / 2, 0.023), WOOD_DARK, lw=0.4)
    shape(cv, R(-L / 2, 0.07, L / 2, 0.11), fill=WOOD_DARK, lw=0.5, s=s)


def planter(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, R(-0.18, -0.18, 0.18, 0.18), fill=WOOD, lw=0.7, shadow=0.07, s=s)
    shape(cv, R(-0.14, -0.14, 0.14, 0.14), fill=SOIL, stroke=None, s=s)
    for _ in range(4):
        px, py = P(rng.uniform(-0.08, 0.08), rng.uniform(-0.08, 0.08))
        blob(cv, px, py, 0.07 * s, rng, H("#5f8a3c"), stroke=None)
    for _ in range(5):
        px, py = P(rng.uniform(-0.09, 0.09), rng.uniform(-0.09, 0.09))
        blob(cv, px, py, 0.05 * s, rng,
             rng.choice([H("#d9534f"), H("#f0c419"), H("#e9e4f0"), H("#b36bb5")]),
             stroke=INK, lw=0.3)


def beehives(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    for cu, cv_ in ((-0.25, 0), (0.05, 0.15), (0.25, -0.12)):
        px, py = P(cu, cv_)
        _circle(cv, px + 0.05 * s, py - 0.05 * s, 0.13 * s, fill=SHADOW, alpha=0.25)
        _circle(cv, px, py, 0.12 * s, fill=H("#d8b25a"), stroke=INK, lw=0.7)
        for rr in (0.09, 0.06, 0.03):
            _circle(cv, px, py, rr * s, stroke=H("#9c7a32"), lw=0.5)
    for _ in range(4):
        _circle(cv, x + rng.uniform(-0.3, 0.3) * s, y + rng.uniform(-0.3, 0.3) * s,
                0.012 * s, fill=INK)


def chickens(cv, x, y, s, rng, rot=0.0, n=5, **kw):
    for _ in range(10):
        _circle(cv, x + rng.uniform(-0.4, 0.4) * s, y + rng.uniform(-0.4, 0.4) * s,
                0.008 * s, fill=H("#e2c47e"))
    for _ in range(n):
        bx = x + rng.uniform(-0.4, 0.4) * s
        by = y + rng.uniform(-0.4, 0.4) * s
        col = rng.choice([H("#f4efe4"), H("#c98a4a"), H("#f4efe4")])
        a = rng.uniform(0, 2 * pi)
        blob(cv, bx, by, 0.06 * s, rng, col, lw=0.4, n=7)
        hx = bx + cos(a) * 0.06 * s
        hy = by + sin(a) * 0.06 * s
        _circle(cv, hx, hy, 0.03 * s, fill=col, stroke=INK, lw=0.4)
        line(cv, (hx, hy), (hx + cos(a) * 0.03 * s, hy + sin(a) * 0.03 * s), H("#e39b2d"), lw=1.2)
        _circle(cv, hx - sin(a) * 0.01 * s, hy + cos(a) * 0.01 * s, 0.012 * s, fill=H("#c0392b"))


def bunting(cv, x, y, s, rng, rot=0.0, length=2.0, **kw):
    P, R = _helpers(x, y, rot, s)
    L = length
    line(cv, P(-L / 2, 0), P(L / 2, 0), H("#5a4632"), lw=0.5)
    cols = CLOTH + [H("#f2ead8")]
    k = 0
    u = -L / 2 + 0.07
    while u < L / 2 - 0.04:
        shape(cv, xf([(u - 0.04, 0), (u + 0.04, 0), (u, -0.09)], x, y, rot, s),
              fill=cols[k % len(cols)], lw=0.3, s=s)
        u += 0.14
        k += 1


def signpost(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    _sedshadow(cv, x, y, s, 0.35, 3)
    _circle(cv, x, y, 0.05 * s, fill=WOOD_DARK, stroke=INK, lw=0.6)
    shape(cv, xf([(0, 0.02), (0.36, 0.02), (0.42, 0.06), (0.36, 0.1), (0, 0.1)], x, y, rot, s),
          fill=WOOD_LIGHT, lw=0.6, s=s)
    shape(cv, xf([(0, -0.02), (-0.36, -0.02), (-0.42, -0.06), (-0.36, -0.1), (0, -0.1)], x, y, rot, s),
          fill=WOOD_LIGHT, lw=0.6, s=s)
    line(cv, P(0.06, 0.06), P(0.28, 0.06), INK, lw=0.4, alpha=0.5)
    line(cv, P(-0.06, -0.06), P(-0.28, -0.06), INK, lw=0.4, alpha=0.5)


def notice_board(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    for u in (-0.33, 0.33):
        px, py = P(u, 0)
        _circle(cv, px, py, 0.035 * s, fill=WOOD_DARK, stroke=INK, lw=0.5)
    shape(cv, R(-0.35, -0.06, 0.35, 0.06), fill=WOOD_DARK, lw=0.8, shadow=0.12, s=s)
    for u in (-0.25, -0.1, 0.05, 0.2):
        shape(cv, R(u - 0.05, -0.045, u + 0.05, 0.04), fill=H("#f2ead8"), lw=0.3, s=s)


def stocks(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, R(-0.4, -0.05, -0.33, 0.05), fill=WOOD_DARK, lw=0.5, s=s)
    shape(cv, R(0.33, -0.05, 0.4, 0.05), fill=WOOD_DARK, lw=0.5, s=s)
    shape(cv, R(-0.35, -0.08, 0.35, 0.08), fill=WOOD, lw=0.8, shadow=0.1, s=s)
    line(cv, P(-0.35, 0), P(0.35, 0), WOOD_DARK, lw=0.8)
    for u, r in ((-0.2, 0.035), (0, 0.05), (0.2, 0.035)):
        px, py = P(u, 0)
        _circle(cv, px, py, r * s, fill=H("#3a2a1e"))


def hay_bale(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, R(-0.25, -0.15, 0.25, 0.15), fill=H("#d8b960"), lw=0.7, shadow=0.1, s=s)
    for _ in range(12):
        c = P(rng.uniform(-0.22, 0.22), rng.uniform(-0.12, 0.12))
        a = rng.uniform(0, pi)
        line(cv, c, (c[0] + cos(a) * 0.06 * s, c[1] + sin(a) * 0.06 * s), H("#a88a3a"), lw=0.4)
    line(cv, P(-0.12, -0.15), P(-0.12, 0.15), H("#7a5a2a"), lw=0.6)
    line(cv, P(0.12, -0.15), P(0.12, 0.15), H("#7a5a2a"), lw=0.6)


def trough(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, R(-0.4, -0.13, 0.4, 0.13), fill=WOOD, lw=0.8, shadow=0.1, s=s)
    shape(cv, R(-0.34, -0.08, 0.34, 0.08), fill=H("#5f8faf"), stroke=WOOD_DARK, lw=0.5, s=s)
    line(cv, P(-0.25, 0.03), P(0.1, 0.03), H("#ffffff"), lw=0.6, alpha=0.5)


def handcart(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    line(cv, P(0.3, -0.15), P(0.55, -0.15), WOOD_DARK, lw=1.6)
    line(cv, P(0.3, 0.15), P(0.55, 0.15), WOOD_DARK, lw=1.6)
    shape(cv, R(-0.12, -0.26, 0.12, -0.2), fill=WOOD_DARK, lw=0.6, s=s)
    shape(cv, R(-0.12, 0.2, 0.12, 0.26), fill=WOOD_DARK, lw=0.6, s=s)
    shape(cv, R(-0.3, -0.2, 0.3, 0.2), fill=WOOD, lw=0.8, shadow=0.12, s=s)
    line(cv, P(-0.1, -0.2), P(-0.1, 0.2), WOOD_DARK, lw=0.4)
    line(cv, P(0.1, -0.2), P(0.1, 0.2), WOOD_DARK, lw=0.4)
    for u, v in ((-0.15, -0.05), (0, 0.08), (0.12, -0.06)):
        blob(cv, *P(u, v), 0.08 * s, rng, H("#d9c49a"), lw=0.5)
    for _ in range(5):
        px, py = P(0.12 + rng.uniform(-0.06, 0.06), 0.1 + rng.uniform(-0.05, 0.05))
        _circle(cv, px, py, 0.03 * s, fill=H("#c0392b"), stroke=INK, lw=0.3)


def produce_crates(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    for cu, cv_ in ((-0.25, 0.0), (0.1, 0.12), (0.12, -0.2)):
        shape(cv, R(cu - 0.14, cv_ - 0.11, cu + 0.14, cv_ + 0.11), fill=WOOD_LIGHT, lw=0.6,
              shadow=0.06, s=s)
        shape(cv, R(cu - 0.11, cv_ - 0.08, cu + 0.11, cv_ + 0.08), fill=WOOD_DARK, stroke=None, s=s)
        col = rng.choice([H("#c0392b"), H("#e67e22"), CABBAGE, H("#f1c40f"), H("#8e44ad")])
        for _ in range(6):
            px, py = P(cu + rng.uniform(-0.08, 0.08), cv_ + rng.uniform(-0.05, 0.05))
            _circle(cv, px, py, 0.035 * s, fill=col, stroke=INK, lw=0.3)


def bedroll(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, R(-0.12, -0.3, 0.12, 0.3), fill=rng.choice(CLOTH), lw=0.6, shadow=0.05, s=s)
    shape(cv, R(-0.12, 0.22, 0.12, 0.3), fill=H("#e2d6b8"), lw=0.5, s=s)
    line(cv, P(-0.12, -0.1), P(0.12, -0.1), INK, lw=0.4, alpha=0.3)
    line(cv, P(-0.12, 0.05), P(0.12, 0.05), INK, lw=0.4, alpha=0.3)


def crude_tent(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    shape(cv, xf([(-0.45, -0.35), (0.45, -0.35), (0.35, 0.35), (-0.35, 0.35)], x, y, rot, s),
          fill=H("#8b6b47"), lw=0.9, shadow=0.2, s=s)
    line(cv, P(0, -0.35), P(0, 0.35), INK, lw=1.0)
    for _ in range(3):
        u0 = rng.uniform(-0.3, 0.2)
        v0 = rng.uniform(-0.25, 0.2)
        shape(cv, R(u0, v0, u0 + 0.1, v0 + 0.08), fill=H("#6e5236"), lw=0.3, s=s)
    shape(cv, xf([(-0.15, -0.35), (0.15, -0.35), (0, -0.15)], x, y, rot, s),
          fill=H("#2e2418"), lw=0.5, s=s)


def bones(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    for _ in range(5):
        c = P(rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3))
        a = rng.uniform(0, pi)
        d = (cos(a) * 0.07 * s, sin(a) * 0.07 * s)
        p0 = (c[0] - d[0], c[1] - d[1])
        p1 = (c[0] + d[0], c[1] + d[1])
        line(cv, p0, p1, H("#ece4d0"), lw=2.2)
        for p in (p0, p1):
            _circle(cv, p[0], p[1], 0.018 * s, fill=H("#ece4d0"), stroke=INK, lw=0.3)
    px, py = P(0.1, 0.15)
    _circle(cv, px, py, 0.05 * s, fill=H("#ece4d0"), stroke=INK, lw=0.5)
    for u in (0.085, 0.115):
        ex, ey = P(u, 0.16)
        _circle(cv, ex, ey, 0.012 * s, fill=INK)


def brazier(cv, x, y, s, rng, rot=0.0, **kw):
    glow(cv, x, y, 0.9 * s, alpha=0.25)
    _circle(cv, x + 0.06 * s, y - 0.06 * s, 0.15 * s, fill=SHADOW, alpha=0.25)
    _circle(cv, x, y, 0.14 * s, fill=H("#4a4a4f"), stroke=INK, lw=0.8)
    _circle(cv, x, y, 0.1 * s, fill=FIRE)
    for _ in range(3):
        blob(cv, x + rng.uniform(-0.04, 0.04) * s, y + rng.uniform(-0.04, 0.04) * s,
             0.05 * s, rng, FIRE_CORE, stroke=None)


def training_dummy(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    _sedshadow(cv, x, y, s, 0.5, 4)
    shape(cv, R(-0.22, -0.03, 0.22, 0.03), fill=WOOD, lw=0.5, s=s)
    _circle(cv, x, y, 0.05 * s, fill=WOOD_DARK, stroke=INK, lw=0.5)
    blob(cv, x, y, 0.12 * s, rng, H("#d8c49a"), lw=0.6)


def archery_target(cv, x, y, s, rng, rot=0.0, **kw):
    P, R = _helpers(x, y, rot, s)
    _sedshadow(cv, x, y, s, 0.5, 5)
    _circle(cv, x, y, 0.2 * s, fill=H("#f2ead8"), stroke=INK, lw=0.8)
    _circle(cv, x, y, 0.15 * s, fill=H("#c0392b"), stroke=INK, lw=0.3)
    _circle(cv, x, y, 0.1 * s, fill=H("#f2ead8"), stroke=INK, lw=0.3)
    _circle(cv, x, y, 0.05 * s, fill=H("#c0392b"), stroke=INK, lw=0.3)
    line(cv, P(0.03, 0.02), P(0.25, 0.12), WOOD_DARK, lw=0.8)
    line(cv, P(-0.04, -0.01), P(-0.2, 0.18), WOOD_DARK, lw=0.8)
    line(cv, P(0.25, 0.12), P(0.29, 0.14), CLOTH[0], lw=1.5)
    line(cv, P(-0.2, 0.18), P(-0.23, 0.22), CLOTH[0], lw=1.5)


PROPS = {"woodpile": woodpile, "laundry_line": laundry_line, "kitchen_garden": kitchen_garden, "bench": bench, "planter": planter, "beehives": beehives, "chickens": chickens, "bunting": bunting, "signpost": signpost, "notice_board": notice_board, "stocks": stocks, "hay_bale": hay_bale, "trough": trough, "handcart": handcart, "produce_crates": produce_crates, "bedroll": bedroll, "crude_tent": crude_tent, "bones": bones, "brazier": brazier, "training_dummy": training_dummy, "archery_target": archery_target}
