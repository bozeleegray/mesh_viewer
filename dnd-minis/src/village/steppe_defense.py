"""Steppe Nomad Camp (#162), batch 7: the camp's defences, built on the set kit (village/steppe_kit.py).

  steppe_eagle_tower   Eagle Lookout (#188, 1x1): four leaning legs with lashed cross-braces carry a plank
                       deck 32 mm up, with a ladder on the front. The corners of the deck hold the posts, so a
                       25 mm base fits on it: over the front posts, down, and back under the screen. Between the tall back posts hang a felt wind screen
                       and a perch bar with a hooded hunting eagle; a signal horn hangs from the bar and a
                       mast lashed to it carries a horsehair tassel and two streamers; a quiver hangs on a front post.
                       A saddle, a bedroll and a rope coil lie under the deck. Pieces: tower.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.steppe_kit import (GP, bedroll, cloud_scroll, eagle_relief, frame, grass_plate, horse_relief, quiver,
                                rope_coil, saddle)
from village.steppe_spirit import band, pole_head
from village.vkit import G, U, box, cyl, cyl_x, rod

ZD = 32.0         # top of the deck
ZBAR = ZD + 33.0  # axis of the perch bar


def _ell(c, r, rot=(0, 0, 0), n=24):
    return Manifold.sphere(1.0, config.seg(n)).scale(tuple(r)).rotate(rot).translate(tuple(c))


def _path(pts, radii, n=14):
    """Smooth tube through pts with the given radii: hulls of consecutive spheres."""
    b = [Manifold.sphere(r, config.seg(n)).translate(tuple(p)) for p, r in zip(pts, radii)]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])])


def lashing(c, axis, r, turns=3):
    """Rope lashing round a pole of radius r at c along axis: `turns` touching turns and a knot."""
    rr = fdm_pick(0.38, 0.55)
    p = rr * 1.5
    c, d = np.asarray(c, float), np.asarray(axis, float)
    d = d / np.linalg.norm(d)
    parts = []
    for i in range(turns):
        o = c + d * (i - (turns - 1) / 2) * p
        for s, k in ((-1, 0.55), (1, 0.55)):               # each turn is a bevelled ring
            a, b = o, o + d * s * rr
            m = Manifold.cylinder(rr, r + rr, r + rr * k, 20)
            th = math.degrees(math.acos(max(-1.0, min(1.0, float(d[2] * s)))))
            ph = math.degrees(math.atan2(d[1] * s, d[0] * s))
            parts.append(m.rotate((0, th, ph)).translate(tuple(a)))
    return U(parts)


def cross_lash(c, d1, d2, r):
    """Square lashing where two poles cross at c: a rope pad with two diagonal bands over the crossing."""
    d1, d2 = (np.asarray(a, float) / np.linalg.norm(a) for a in (d1, d2))
    n = np.cross(d1, d2)
    n /= np.linalg.norm(n)
    rr = fdm_pick(0.42, 0.58)
    h = r + rr * 0.8
    parts = []
    for v in (d1 + d2, d1 - d2):
        v = v / np.linalg.norm(v)
        for s in (-1, 1):
            o = np.asarray(c, float) + n * s * (h - rr * 0.6)
            parts.append(rod(o - v * r * 1.5, o + v * r * 1.5, rr, 10))
            parts += [Manifold.sphere(rr, 10).translate(tuple(o + v * r * 1.5 * e)) for e in (-1, 1)]
    parts.append(Manifold.sphere(h * 0.98, 16).translate(tuple(c)))
    return U(parts)


def hooded_eagle():
    """Hunting eagle at rest, facing -Y, its feet round a bar along X through the origin; about 12 mm from the
    bar to the crown. Leather hood with a seam and a feather knot, hooked beak, folded wings in three rows of
    feathers, wedge tail behind the bar, feathered legs, toes and two jesses."""
    g = fdm_pick(0.0, 0.18)
    P = []
    # body leaning back over the bar, breast forward
    P.append(Manifold.batch_hull([_ell((0, -0.9, 5.6), (2.3, 2.0, 2.4)), _ell((0, 0.1, 3.2), (1.8, 1.6, 1.6))]))
    P.append(Manifold.batch_hull([_ell((0, -0.8, 6.8), (1.9, 1.7, 1.5)), _ell((0, -1.1, 8.6), (1.45, 1.5, 1.2))]))
    # breast feathers: short scales in staggered rows, on the front of the breast
    for i, z in enumerate((4.0, 5.1, 6.2, 7.2)):
        n = 3 + i % 2
        for k in range(n):
            x = (k - (n - 1) / 2) * 1.05
            y = -0.9 - 2.0 * math.sqrt(max(0.0, 1 - (x / 2.3) ** 2 - ((z - 5.6) / 2.6) ** 2))
            P.append(_ell((x, y + 0.12, z), (0.5 + g, 0.36 + g, 0.72 + g), (-12, 0, 0), 12))
    # legs and feet
    for sx in (-1, 1):
        x = sx * 1.25
        P.append(Manifold.batch_hull([_ell((x, -0.4, 3.2), (0.95, 1.05, 1.0), n=16), _ell((x, -0.1, 1.3), (0.6 + g, 0.65 + g, 0.5), n=16)]))
        for dx in (-0.62, 0.0, 0.62):
            P.append(_path([(x + dx * 0.4, -0.2, 1.35), (x + dx, -1.15, 0.95), (x + dx * 1.1, -1.5, 0.0)],
                           [0.42 + g / 2, 0.42 + g / 2, 0.34 + g], 10))
        # jess: a strap from the ankle, over the bar and down in front
        P.append(_path([(x + sx * 0.75, -0.3, 1.5), (x + sx * 1.15, -1.55, 0.6), (x + sx * 1.3, -1.6, -2.4)],
                       [0.4 + g / 2, 0.42 + g / 2, 0.42 + g / 2], 10))
    # folded wings: shoulder, coverts, long primaries crossing over the tail
    for sx in (-1, 1):
        P.append(Manifold.batch_hull([_ell((sx * 2.05, -0.7, 7.1), (0.8, 1.35, 1.2), n=20),
                                      _ell((sx * 1.75, 1.0, 3.2), (0.75, 1.1, 1.6), n=20),
                                      _ell((sx * 0.75, 1.55, -0.6), (0.6, 0.55, 0.7), n=16)]))
        for row, (zt, n, L) in enumerate(((7.2, 3, 1.0), (5.9, 4, 1.2), (4.2, 4, 1.7))):
            for k in range(n):
                t = k / (n - 1)
                y = -1.7 + 2.9 * t + 0.25 * row
                x = 2.72 - 0.17 * row - 0.42 * t - max(0.0, y - 1.0) * 0.4
                P.append(_ell((sx * x, y, zt - 0.55 * t), (0.38 + g, 0.5 + g * 0.6, L), (14, 0, 0), 12))
        for k in range(3):
            P.append(_path([(sx * (2.0 - 0.35 * k), 1.5 + 0.12 * k, 3.4), (sx * (1.05 - 0.3 * k), 1.75, -0.9 - 0.9 * k)],
                           [0.55 + g / 2, 0.42 + g / 2], 10))
    # back: scales between the wings, then the tail behind the bar, its feathers stepped like roof tiles
    for i, z in enumerate((7.6, 6.4, 5.2, 4.0)):
        n = 3 - i % 2
        for k in range(n):
            P.append(_ell(((k - (n - 1) / 2) * 1.15, 0.95 + 0.17 * i - 0.12 * abs(k - (n - 1) / 2), z), (0.6 + g / 2, 0.42 + g, 0.95),
                          (8, 0, 0), 12))
    for k in (-2, -1, 1, 2, 0):
        P.append(band((k * 0.25, 1.35, 2.6), (k * 0.8, 1.72 - 0.14 * abs(k), -4.6 + 0.45 * abs(k)), 1.05, fdm_pick(0.85, 1.25), (0.1 * k, 1, 0)))
    # hooded head, set low on the shoulders: hood with flat eye panels, a stitched rim and a brow seam, a heavy
    # hooked beak, a small knot of feathers on the crown and the two braces that tie the hood
    P.append(Manifold.batch_hull([_ell((0, -1.5, 9.8), (1.5, 1.75, 1.3)), _ell((0, -2.1, 9.6), (1.15, 1.6, 0.95))]))
    P.append(_ell((0, -1.35, 8.95), (1.68, 1.8, 0.42 + g)))
    P += [_ell((sx * 1.2, -1.95, 9.8), (0.5, 0.95, 0.7), (0, 0, sx * 12), 18) for sx in (-1, 1)]
    P.append(_path([(0, -3.1, 10.45), (0, -2.2, 11.0), (0, -1.0, 11.05), (0, 0.1, 10.3)], [0.36 + g] * 4, 10))
    P.append(_path([(0, -3.2, 9.75), (0, -4.3, 9.7), (0, -4.95, 9.1), (0, -4.95, 8.45)], [0.85, 0.7, 0.5 + g / 2, 0.36 + g], 16))
    P.append(cyl(0, -1.0, 10.8, 0.6, 0.65, 14))
    for t in (-0.3, 0.3):
        P.append(_path([(0, -1.0, 11.3), (0.9 * math.sin(t), -0.4, 12.3)], [0.42, 0.4 + g / 2], 10))
    for sx in (-1, 1):
        P.append(_path([(sx * 0.6, 0.1, 9.0), (sx * 0.95, 0.75, 8.0)], [0.42 + g / 2, 0.42 + g / 2], 10))
    return U(P)


def signal_horn(c, u, L=13.0, r1=1.75):
    """Curved signal horn hung upright at c (its middle), curving in the vertical plane that holds the unit
    vector u: bell at the foot, mouthpiece at the head, two metal bands and a mouthpiece ball.
    Returns (horn, axis points, radii), bell first."""
    c, u = np.asarray(c, float), np.asarray(u, float)
    pts, rad = [], []
    for i in range(15):
        t = i / 14
        bow = 2.3 * (1 - (2 * t - 1) ** 2) - 1.1
        pts.append(c + u * bow + np.array([0, 0, L * (t - 0.5)]))
        rad.append(max(fdm_pick(0.5, 0.62), r1 * (1 - t) ** 0.8 * 0.92 + 0.42))
    m = _path(pts, rad, 20)
    ax = pts[0] - pts[1]
    ax /= np.linalg.norm(ax)
    th, ph = math.degrees(math.acos(ax[2])), math.degrees(math.atan2(ax[1], ax[0]))
    # flat-cut bell with a rim and a bore
    big = Manifold.cylinder(6, 5, 5, 24).rotate((0, th, ph)).translate(tuple(pts[0]))
    m = m - big
    m = m + Manifold.cylinder(0.9, rad[0] + 0.05, rad[0] + 0.3, 28).rotate((0, th, ph)).translate(tuple(pts[0] - ax * 0.7))
    m = m - Manifold.cylinder(2.2, 0.35, rad[0] - fdm_pick(0.6, 0.95), 24).rotate((0, th, ph)).translate(tuple(pts[0] - ax * 1.95))
    for i in (4, 9):
        d = pts[i + 1] - pts[i - 1]
        m = m + lashing(pts[i], d, rad[i] - 0.1, 2)
    m = m + Manifold.sphere(rad[-1] + 0.3, 14).translate(tuple(pts[-1]))
    return m, pts, rad


def _streamer(p, d, L, w, drop, amp, phase):
    """Cloth streamer flying from p along the horizontal unit vector d for L mm, falling drop mm, w deep, with a
    rippling path and a swallow tail."""
    p, d = np.asarray(p, float), np.asarray(d, float)
    s = np.array([-d[1], d[0], 0.0])
    t_ = fdm_pick(0.85, 1.25)
    n, nf = 20, 14                                      # the swallow tail starts at rib nf
    pts = [p + d * L * i / n + s * amp * math.sin(phase + 2.4 * math.pi * i / n) * min(1.0, i / 4)
           - np.array([0, 0, drop * (i / n) ** 1.2]) for i in range(n + 1)]

    def rib(i, lo, hi):
        e = pts[min(i + 1, n)] - pts[max(i - 1, 0)]
        nr = np.cross(e, (0, 0, 1.0))
        nr *= t_ / 2 / np.linalg.norm(nr)
        return [pts[i] + nr * a + np.array([0, 0, z]) for a in (-1, 1) for z in (lo, hi)]

    def edges(i):                                       # upper and lower strip of the cloth at rib i
        k = w / 2 * (1 - 0.1 * i / n)
        f = max(0.0, (i - nf) / (n - nf))
        return (k - (k + 0.1) * (1 - f) - 0.95 * f + 0.6 * f, k + 0.6 * f), (-k - 0.6 * f, -k + (k + 0.1) * (1 - f) + 0.95 * f - 0.6 * f)
    return U([Manifold.hull_points(np.array(rib(i, *edges(i)[j]) + rib(i + 1, *edges(i + 1)[j]))) for i in range(n) for j in (0, 1)])


def eagle_tower(seed=188):
    rng = np.random.default_rng(seed)
    hp = G / 2
    z = GP
    LR, PR = 1.15, 1.05
    B, C = 11.0, 9.7                                    # leg centres at the ground and under the deck
    parts = []

    def leg(sx, sy, h):
        f = (h - z) / (ZD - 2 - z)
        k = B + (C - B) * f
        return np.array([sx * k, sy * k, h])
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    for sx, sy in corners:
        parts.append(rod(leg(sx, sy, z - 0.3), leg(sx, sy, ZD - 1.0), LR, 16))
        parts.append(Manifold.sphere(1.0, 14).scale((1.75, 1.75, 0.9)).translate(tuple(leg(sx, sy, z)[:2]) + (z,)))   # packed earth
    # sides and back: crossed braces, lashed where they cross and at the legs; front: two tie poles for the ladder
    br = fdm_pick(0.7, 0.8)
    zl, zh = z + 3.2, ZD - 6.0
    B0, C0 = leg(1, 1, zl)[0], leg(1, 1, zh)[0]
    for (a, b) in ((1, 2), (2, 3), (3, 0)):
        p0, p1 = leg(*corners[a], zl), leg(*corners[b], zh)
        q0, q1 = leg(*corners[b], zl), leg(*corners[a], zh)
        for s, e in ((p0, p1), (q0, q1)):
            parts.append(rod(s, e, br, 12))
        t = B0 / (B0 + C0)                              # the braces cross below the middle, as the legs lean in
        c = p0 + (p1 - p0) * t
        parts.append(cross_lash(c, p1 - p0, q1 - q0, br))
    for h in (z + 9.0, z + 20.5):
        a, b = leg(-1, -1, h), leg(1, -1, h)
        parts.append(rod(a, b, br, 12))
        for sx in (-1, 1):
            parts.append(lashing(leg(sx, -1, h), leg(sx, -1, h + 1) - leg(sx, -1, h), LR, 3))
    for sx, sy in corners:
        d = leg(sx, sy, ZD) - leg(sx, sy, z)
        parts.append(lashing(leg(sx, sy, zl), d, LR, 3))
        parts.append(lashing(leg(sx, sy, zh), d, LR, 3))
    # beams under the deck, their ends showing past the legs, and the deck of split planks
    for sy in (-1, 1):
        parts.append(cyl_x(sy * C, ZD - 2.8, 1.1, -12.3, 12.3, 16))
    for sx in (-1, 0, 1):
        parts.append(rod((sx * C, -11.6 if sx else -10.0, ZD - 2.3), (sx * C, 12.2, ZD - 2.3), 0.95, 14))
    slab = box(-12.3, 12.3, -12.2, 12.3, ZD - 1.9, ZD - 0.45)
    planks, x = [], -12.5
    ws = np.array([2.9, 3.3, 2.7, 3.2, 3.0, 2.8, 3.3, 3.0])
    ws = ws * (25.0 / ws.sum())
    for w in ws:
        e0, e1 = rng.uniform(0, 0.4), rng.uniform(0, 0.4)
        planks.append(box(x + 0.16, x + w - 0.16, -12.6 + e0, 12.6 - e1, ZD - 1.7, ZD))
        for y in (-C, C):                               # peg heads, flush enough for a base to stand flat
            planks.append(cyl(x + w / 2, y, ZD - 1, 0.5, 1.12, 10))
        x += w
    knots = [cyl(-7.4, 3.0, ZD - 0.25, 0.7, 1, 14), cyl(4.3, -4.2, ZD - 0.25, 0.6, 1, 14), cyl(1.4, 6.6, ZD - 0.25, 0.55, 1, 14)]
    notch = box(-4.3, 4.3, -14, -10.3, ZD - 1.95, ZD + 2)
    parts.append(U([slab] + planks) - U(knots) - notch)
    # ladder in the notch: its stiles stop level with the deck so that a base can stand over it
    sr, yl = fdm_pick(0.75, 0.85), -11.75
    for sx in (-1, 1):
        parts.append(rod((sx * 3.1, yl, z - 0.3), (sx * 3.1, yl, ZD - 0.9), sr, 12))
        parts.append(Manifold.sphere(sr, 12).translate((sx * 3.1, yl, ZD - 0.9)))
        for h in (z + 9.0, z + 20.5, ZD - 2.8):         # lashed to the tie poles and the front beam
            yb = -C if h > ZD - 5 else leg(1, -1, h)[1]
            parts.append(box(sx * 3.1 - 0.7, sx * 3.1 + 0.7, yl - 0.4, yb, h - 0.7, h + 0.7))
            parts.append(lashing((sx * 3.1, yl, h), (0, 0, 1), sr - 0.05, 2))
    for i in range(8):
        h = z + 2.6 + i * 3.35
        parts.append(cyl_x(yl, h, fdm_pick(0.6, 0.7), -3.9, 3.9, 12))
    # corner posts on the deck: tall at the back, short in front, with knee braces along the sides
    Q = 11.5
    HF = 12.5
    for sx in (-1, 1):
        parts.append(cyl(sx * Q, Q, ZD - 1.5, PR, ZBAR + 1.6 - ZD + 1.5, 16))
        parts.append(cyl(sx * Q, Q, ZBAR + 1.6, PR, 0.7, 16, r2=0.5))
        parts.append(cyl(sx * Q, -Q, ZD - 1.5, PR, HF + 1.5, 16))
        parts.append(cyl(sx * Q, -Q, ZD + HF, PR, 0.7, 16, r2=0.5))
        for sy, hb, foot in ((1, 11.0, 7.3), (-1, 7.0, 10.2)):
            parts.append(rod((sx * 11.9, sy * Q, ZD + hb), (sx * 11.9, sy * foot, ZD - 0.5), 0.65, 12))
            # keep the turns inside the grid square: the outer sides are trimmed by the final clip
            parts.append(lashing((sx * Q, sy * Q, ZD + hb), (0, 0, 1), PR - 0.2, 3))
    # perch bar between the back posts, padded with wound leather under the eagle
    ex, YB = 3.2, 10.7
    parts.append(cyl_x(YB, ZBAR, 0.95, -12.6, 12.6, 16))
    for sx in (-1, 1):
        parts.append(cross_lash((sx * Q, (Q + YB) / 2, ZBAR), (1, 0, 0), (0, 0, 1), 0.72))
    parts += [cyl_x(YB, ZBAR, 1.2, ex - 3.4 + i * 1.36, ex - 3.4 + i * 1.36 + 1.05, 20) for i in range(5)]
    for sx in (-1, 1):                                  # knee braces under the bar
        parts.append(rod((sx * Q, Q, ZBAR - 6.0), (sx * (Q - 5.5), YB, ZBAR), 0.65, 12))
        parts.append(lashing((sx * Q, Q, ZBAR - 6.0), (0, 0, 1), PR - 0.2, 3))
    parts.append(hooded_eagle().translate((ex, YB - 0.1, ZBAR)))
    # felt wind screen between the back posts, clear of the deck so that the base edge passes under it
    yf, yb, z0, z1 = 11.05, 12.25, ZD + 4.6, ZD + 20.0
    screen = [box(-Q, Q, yf, yb, z0, z1)]
    for h in (z0 + 0.4, z1 - 0.4):
        screen.append(cyl_x((yf + yb) / 2, h, 0.9, -Q, Q, 14))
    for k in range(-3, 4):                              # rope ties over the top pole
        screen.append(lashing((k * 3.0, (yf + yb) / 2, z1 - 0.4), (1, 0, 0), 0.68, 2))
    front = frame((0, yf, (z0 + z1) / 2 + 0.3), (1, 0, 0), (0, 0, 1))
    back = frame((0, yb, (z0 + z1) / 2 + 0.3), (-1, 0, 0), (0, 0, 1))
    screen += [eagle_relief(front, 13.0), horse_relief(back, 12.0, 0.4)]
    for f, h in ((front, 0.35), (back, 0.35)):          # stitched border
        o, u, v, n = f
        for s in (-1, 1):
            c = o + v * s * 5.9 + n * (h / 2 - 0.05)
            screen.append(band(c - u * 9.4, c + u * 9.4, fdm_pick(0.7, 1.1), h + 0.1, n))
            c = o + u * s * 9.0 + n * (h / 2 - 0.05)
            screen.append(band(c - v * 5.9, c + v * 5.9, fdm_pick(0.7, 1.1), h + 0.1, n))
    parts.append(U(screen))
    # mast lashed to the bar: pole head with a horsehair tassel and two streamers
    mx, my, zm = -6.8, 9.2, ZBAR + 27.5
    parts.append(cyl(mx, my, ZBAR - 4.0, 1.05, zm - ZBAR + 4.0, 14))
    parts.append(cyl(mx, my, ZBAR - 5.0, 0.4, 1.0, 14, r2=1.05))
    parts.append(U([Manifold.batch_hull([cyl(mx, my, ZBAR + i * 1.05 - 1.5, 1.4, 0.75, 16), cyl(mx, YB, ZBAR + i * 1.05 - 1.5, 1.15, 0.75, 16)])
                    for i in range(3)]))
    parts.append(pole_head(mx, my, zm, rng))
    for h in (9.2, 13.3):
        parts.append(cyl(mx, my, zm - h, 1.45, 1.0, 16))
    parts.append(_streamer((mx, my, zm - 7.4), (1, 0.03, 0), 18.0, 2.3, 3.6, 0.9, 0.3))      # both fly over the eagle, clear of a figure
    parts.append(_streamer((mx, my, zm - 11.4), (1, -0.06, 0), 12.5, 2.2, 1.6, 0.9, 2.6))
    # signal horn hung from the bar beside the eagle, tied back to the top pole of the screen
    hc = np.array([8.6, 9.2, ZBAR - 8.4])
    horn, hp_, hr = signal_horn(hc, (1.0, 0.0, 0.0))
    sr_ = fdm_pick(0.42, 0.58)
    parts += [horn, lashing((hp_[-1][0], YB, ZBAR), (1, 0, 0), 0.8, 2)]
    parts.append(_path([hp_[-1], hp_[-1] + (0, -0.1, 1.0), (hp_[-1][0], YB - 0.9, ZBAR - 0.2)], [sr_] * 3, 10))
    parts.append(_path([hp_[4], (hp_[4][0], 11.4, z1 - 0.4)], [sr_ + 0.2] * 2, 10))
    # quiver on the left front post, in the deck corner
    s2 = math.sqrt(0.5)
    parts.append(quiver(-14.75 * s2, -14.75 * s2, ZD - 0.1, L=8.6, lean=(0, 0, 0)))
    parts.append(lashing((-(Q + 14.75 * s2) / 2, -(Q + 14.75 * s2) / 2, ZD + 6.0), (0, 0, 1), 1.55, 2))
    # scouts' gear under the deck
    gear = [saddle(-3.4, 3.6, z - fdm_pick(0.1, 0.45), ang=25.0, s_=0.95), bedroll(4.6, 5.2, z - 0.15, 7.0, 1.5, ang=72.0),
            rope_coil(4.6, -3.6, z - 0.15, r=1.9)]
    parts += gear
    keep = U(gear + [cyl(leg(sx, sy, z)[0], leg(sx, sy, z)[1], 0, 2.2, 8, 16) for sx, sy in corners] + [box(-4.6, 4.6, -13, -9.5, 0, 9)])
    plate = grass_plate(hp, hp, rng, keep, tufts=9, stones=2, trampled=((0, -5.0, 5.2, 4.2),), prints=((-9.0, -3.0, -8.0, 7.0),))
    m = U([plate] + parts) ^ box(-hp, hp, -hp, hp, 0, 300)
    return {"tower": m}


STEPPE_DEFENSE = {
    "steppe_eagle_tower": ("Eagle Lookout", (1, 1), eagle_tower),
}

eagle_tower.open_view = ((),)
eagle_tower.open_el = 40.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_defense.py",
#  "items": [
#   {"id": "village:steppe_eagle_tower", "name": "Eagle Lookout", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_eagle_tower.jpg", "function": "eagle_tower",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
