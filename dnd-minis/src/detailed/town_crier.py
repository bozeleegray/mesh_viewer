"""Town Crier (#1720), Medium NPC, 25 mm base: a stout crier in full voice, the bell swung high and the news unrolled.

Chest out and chin up, he roars at the square. The bell is at the top of its swing, mouth to the sky with the clapper thrown
against its wall. The other hand holds the scroll by its rod, and the news is so long that it runs down to the cobbles and
away over them, where a pigeon has come to read it.

Clothes: a long double-breasted coat (`Coat`, an elliptical profile swept up the body) with braided edges, lapels over a
ruffled jabot, pocket flaps, a back vent and wide turned-back cuffs; stockings and buckled shoes; a tricorn, built as a
round brim folded up along three chords, over a powdered wig with side rolls and a tied queue. A baldric carries the staff
of office across his back.

Base: domed cobbles, a notice post with nailed papers, a second pigeon hunched on top of it against the noise.

Townsfolk NPC; the SRD has no town crier, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Town Crier", "diam": 25.0, "size": "M", "height": 28.0, "color": (150, 88, 78)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "town crier",
        "weapons": ["none"], "gear": ["handbell", "scroll", "staff of office", "baldric"], "armor": "none",
        "features": ["tricorn hat", "powdered wig", "buttoned coat", "jabot", "buckled shoes", "open mouth", "notice post", "pigeons", "cobblestones"],
        "pose": "shouting, bell swung high, a long scroll unrolled to the ground"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
FLOOR = 0.35
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(-0.1, -0.75, 24.0), 1.14
HEAD_R = rot_matrix(-9, 3, -10)
BELL_HAND, BELL_D = V(-7.3, -1.7, 26.4), _n((-0.34, -0.3, 0.9))
SCROLL_HAND = V(6.9, -4.7, 19.2)
SCROLL_A = math.radians(-8)
SF = np.array([math.sin(SCROLL_A), -math.cos(SCROLL_A), 0])  # the way the sheet faces and runs out
SW = np.array([math.cos(SCROLL_A), math.sin(SCROLL_A), 0])  # across the sheet
# rows: z, half-width x, half-depth y, centre x, centre y
COAT = np.array([(5.2, 5.3, 4.9, 0.0, 0.75), (8.0, 4.75, 4.4, 0.0, 0.5), (10.8, 4.3, 4.05, 0.0, 0.1), (13.2, 4.45, 4.3, 0.0, -0.2),
                 (16.0, 4.2, 3.8, 0.0, 0.05), (18.6, 4.0, 3.2, 0.0, 0.3), (20.3, 3.3, 2.6, 0.0, 0.25), (21.8, 1.9, 1.9, 0.0, 0.0)])
RX, RY, CX, CY = (PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 5))


def to_local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


def step(x, w):
    t = np.clip(x / w + 0.5, 0, 1)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ legs
def legs(f):
    """Breeches, stockings with a turned calf, buckled shoes; the left foot forward."""
    rf = config.r_feature
    for sx, hip, knee, ankle, yaw in ((-1, V(-1.9, 0.6, 10.5), V(-2.4, 0.1, 6.6), V(-2.6, 1.3, 2.0), -24),
                                      (1, V(1.9, 0.5, 10.5), V(2.2, -1.5, 6.7), V(2.3, -1.5, 2.0), 14)):
        d = _n(ankle - knee)
        L = Local(np.array([ankle[0], ankle[1], H + FLOOR - 0.08]), rot_matrix(0, 0, yaw))
        f.add(Union([Cone(hip, knee, 2.1, 1.45), Cone(knee, ankle, 1.2, 0.82), Ellipsoid(knee + (ankle - knee) * 0.38 + np.array([0, 0.35, 0]), (1.3, 1.3, 1.9))], 0.45), k=0.2)
        f.add(Torus(knee + d * 0.75, d, 1.22, rf(0.34)), k=config.fdm_pick(0.08, 0.2))  # knee band
        f.add(Union([L.cone((0, 0.1, 1.0), (0, 0.05, 1.9), 1.0, 0.95), L.ell((0, -0.95, 0.85), (1.1, 1.9, 0.85)), L.ell((0, -2.1, 0.75), (1.05, 0.95, 0.72))], 0.4), k=0.06)
        f.add(L.box((0, -1.05, 0.22), (1.0, 1.85, 0.28), 0.27), k=0.05)  # sole
        f.add(L.box((0, 0.75, 0.4), (0.92, 0.55, 0.45), 0.2), k=0.05)  # heel
        t = L.R @ rot_matrix(28, 0, 0)
        f.add(L.box((0, -0.95, 1.72), (0.72, 0.62, 0.36), 0.15, rot_matrix(28, 0, 0)), k=0.08)  # tongue and buckle
        if not config.FDM:
            f.sub(Local(L.p((0, -0.95, 1.72)), t).box((0, 0, 0.42), (0.44, 0.34, 0.2), 0.06), k=0.03)


# ------------------------------------------------------------------ coat
def lapel_edge(z):
    """Half-angle of the coat's V opening at the chest."""
    return np.interp(z, [15.2, 16.5, 19.0, 20.5], [0.0, 0.16, 0.46, 0.75])


def hem_z(th):
    return 5.5 + 0.12 * np.sin(4 * th + 1) + 4.3 * np.exp(-(np.abs(th - 0.03) / 0.42) ** 2.6)


class Coat(Func):
    def __init__(self):
        super().__init__(self._d, V(-6.6, -6.0, 5.0), V(6.6, 7.0, 22.3))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, COAT[0, 0], COAT[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 1.2) / 0.8, 0, 1)
        low = np.clip((10.8 - z) / 4.5, 0, 1)
        side = np.clip(np.abs(th) - 0.5, 0, 0.5) * 2
        rc = rc + near * low * side * (0.34 * np.cos(10 * th + 0.7 * np.sin(2 * th)) + 0.12 * np.cos(5 * th))  # skirt folds
        rc = rc - near * 0.22 * np.clip(1 - np.abs(z - 10.8) / 0.28, 0, 1)  # waist seam
        # back vent
        rc = rc - near * 0.4 * np.clip(1 - np.abs(np.abs(th) - math.pi) / 0.06, 0, 1) * np.clip((10.6 - z) / 0.5, 0, 1)
        # lapped front edge, from the V down to the skirt opening
        rc = rc + near * 0.2 * step(0.1 - np.abs(th - 0.06), 0.06) * np.clip((15.0 - z) / 0.5, 0, 1) * np.clip((z - 9.0) / 0.4, 0, 1)
        # lapels: a raised flap either side of the sunken V
        e = lapel_edge(z)
        up = np.clip((z - 14.9) / 0.5, 0, 1) * np.clip((20.7 - z) / 0.3, 0, 1)
        notch = np.where(np.abs(z - 18.7) < 0.22, 0.25, 0)
        wide = np.interp(z, [15.0, 18.5, 20.5], [0.12, 0.5, 0.45]) - notch
        a = np.abs(th)
        rc = rc + near * up * (config.fdm_pick(0.42, 0.3) * step(a - e, 0.07) * step(e + wide - a, 0.07) - 0.3 * step(e - a, 0.07))
        hem = hem_z(th)
        braid = np.clip(1.3 - np.abs(z - hem - 0.45) / 0.35, 0, 1)
        rc = rc + config.fdm_pick(0.2, 0.1) * braid * near * np.clip((12 - z) / 2, 0, 1)
        hem = hem + (9.4 - hem) * np.clip((rc - config.fdm_pick(1.25, 1.9) - r) / 0.8, 0, 1)  # hollow under the skirt
        return smax(0.82 * (r - rc), np.maximum(0.6 * (hem + H - Z), Z - H - COAT[-1, 0]), 0.22)


def on_coat(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), np.array([math.sin(a), -math.cos(a), 0]), t_max=7.5)
    return q, grad(f, q)


def facing(q, n):
    """Local frame on a surface: x across, -y outward, z up."""
    n = _n(n * np.array([1, 1, 0.0]))
    return Local(q, np.stack([np.cross(-n, UP), -n, UP], 1))


def clothes(f):
    f.add(Coat(), k=0.1)
    fat = config.fdm_pick(0.0, 0.1)
    # two rows of buttons
    for z in (10.0, 11.9, 13.4, 14.9):
        for a in (-19, 24):
            q, n = on_coat(f, a, z)
            f.add(Ellipsoid(q + n * 0.05, (0.46 + fat, 0.46 + fat, 0.32 + fat), np.stack(frame(n), 1)), k=0.04)
    # pocket flaps, each with three buttons
    for a in (-74, 74):
        q, n = on_coat(f, a, 9.2)
        L = facing(q, n)
        f.add(L.box((0, 0.05, 0), (1.35, 0.42, 0.62), 0.2), k=0.06)
        if not config.FDM:
            for x in (-0.85, 0, 0.85):
                f.add(L.sphere((x, -0.36, -0.2), 0.24), k=0.04)
    for a in (168, -168):  # buttons over the back vent
        q, n = on_coat(f, a, 11.3)
        f.add(Sphere(q, 0.42 + fat), k=0.05)
    # baldric: left shoulder to right hip and up the back
    path = [(84, 19.8), (52, 18.6), (28, 17.0), (5, 15.3), (-20, 13.7), (-45, 12.5), (-75, 11.7), (-105, 11.8), (-135, 13.0), (-165, 15.2), (-195, 17.3), (-230, 19.0), (-276, 19.8)]
    t = np.linspace(0, 12, 61)
    P = [on_coat(f, a, z) for a, z in zip(np.interp(t, range(13), [p[0] for p in path]), np.interp(t, range(13), [p[1] for p in path]))]
    Q = np.array([q for q, _ in P])
    pad = np.pad(Q, ((2, 2), (0, 0)), mode="edge")
    Q = sum(pad[i:i + len(Q)] for i in range(5)) / 5  # taut leather bridges the hollows
    for dz in (-0.5, -0.17, 0.17, 0.5):
        f.add(Tube([q + n * 0.08 + UP * dz for q, (_, n) in zip(Q, P)], [0.36 + fat] * len(P)), k=0.05)
    q, n = on_coat(f, 10, 15.7)
    L = facing(q, n)  # badge of office on the strap
    u = -L.R[:, 1]
    f.add(Disc(q - u * 0.3, q + u * 0.42, 0.98), k=0.05)
    f.add(Torus(q + u * 0.42, u, config.fdm_pick(0.82, 0.7), config.fdm_pick(0.2, 0.42)), k=0.04)
    f.add(Sphere(q + u * 0.3, 0.42), k=0.05)
    # jabot: ruffles falling from the cravat
    f.add(Union([Torus(V(0, -0.3, 21.4), _n((0, -0.2, 1)), 1.65, 0.62), Torus(V(0, -0.35, 22.1), _n((0, -0.2, 1)), 1.5, 0.5)], 0.1), k=0.1)
    for i, (z, w) in enumerate(((20.6, 0.95), (19.6, 1.2), (18.5, 1.1), (17.5, 0.8))):
        q, n = on_coat(f, 0, z)
        aa = np.linspace(-1, 1, 21)
        ruf = [q + np.array([w * s, 0.32 * s * s, 0]) + n * (0.12 + config.fdm_pick(0.16, 0.05) * math.cos(9 * s + i)) - UP * (0.3 - 0.22 * s * s) for s in aa]
        f.add(Tube(ruf, [config.fdm_pick(0.36, 0.52)] * 21), k=0.06)
        f.add(Ellipsoid(q + UP * 0.15, (w * 0.95, 0.45, 0.62)), k=0.1)


# ------------------------------------------------------------------ arms
def arms(f):
    for sx, S, hand, pole in ((-1, V(-3.7, 0.2, 19.3), BELL_HAND, (-0.9, 0.5, -0.4)), (1, V(3.7, 0.2, 19.3), SCROLL_HAND, (0.9, 0.5, -1.0))):
        E, W = two_bone(S, hand, 5.0, 4.9, pole)
        d, e = _n(W - E), _n(E - S)
        wr = W - d * 1.0
        f.add(Union([Sphere(S, 1.95), Cone(S, E, 1.85, 1.4), Cone(E, wr - d * 0.6, 1.4, 1.2)], 0.5), k=0.45)
        inn = _n(_n(S - E) + d)
        u = _n(np.cross(d, inn))
        for t, r in ((0.75, 0.24), (1.6, 0.2)):  # creases in the crook of the elbow
            for ax in (d, -e):
                m = _n(inn - ax * (inn @ ax))
                f.sub(Tube([E + ax * t + (m * math.cos(a) + u * math.sin(a)) * 1.46 for a in np.linspace(-1.1, 1.1, 9)], np.interp(np.linspace(-1, 1, 9), [-1, 0, 1], [0.08, r, 0.08])), k=0.18)
        c0 = E + d * 1.7
        f.add(Disc(c0, wr - d * 0.45, 1.72, 1.98, 0.2), k=0.05)  # turned-back cuff
        if not config.FDM:
            f.sub(Disc(wr - d * 0.62, wr + d * 0.3, 1.35, 1.45), k=0.1)
        f.add(Torus(c0 + d * 0.1, d, 1.62, config.fdm_pick(0.26, 0.34)), k=0.05)  # braid
        v = _n(np.cross(d, UP) * -sx + UP * 0.2)
        for t in (0.55, 1.2):
            q = c0 + d * t + v * (1.7 + 0.14 * t)
            f.add(Sphere(q, 0.36 + config.fdm_pick(0, 0.12)), k=0.04)
        f.add(Cone(wr - d * 1.2, hand - d * 0.5, 0.95, 0.72), k=0.08)
        aa = np.linspace(0, 2 * math.pi, 41)  # shirt ruffle
        uu, vv, _ = frame(d)
        f.add(Tube([wr - d * (0.28 + 0.06 * math.sin(8 * a)) + (uu * math.cos(a) + vv * math.sin(a)) * (1.02 + 0.08 * math.cos(8 * a)) for a in aa], [config.fdm_pick(0.34, 0.5)] * 41), k=0.06)
        if sx < 0:
            f.apply_ops(grip_ops(hand, BELL_D, _n(wr - hand - BELL_D * ((wr - hand) @ BELL_D)), 0.5, s=1.15, nails=False))
        else:
            back = wr - hand
            f.apply_ops(grip_ops(hand, SW, _n(back - SW * (back @ SW) + UP * 1.2), 0.75, s=1.15, thumb_end=-1, nails=False))


# ------------------------------------------------------------------ bell, scroll, staff
def bell(f):
    d = BELL_D
    p = lambda t: BELL_HAND + d * t
    f.add(Tube([p(t) for t in (-2.0, -1.4, -0.9, 0, 0.9, 1.5)], [0.72, 0.62, 0.46, 0.5, 0.46, 0.6]), k=0.05)  # turned handle
    f.add(Torus(p(1.55), d, 0.6, 0.28), k=0.05)
    L = Local(p(1.7), np.stack(frame(d), 1))
    prof = PchipInterpolator([0, 0.35, 0.9, 2.0, 3.1, 3.9, 4.4], [0.7, 1.2, 1.42, 1.58, 1.8, 2.12, 2.35])
    t = config.fdm_pick(0.72, 1.12)
    ln = 4.4

    def shell(X, Y, Z):
        x, y, z = to_local(L, X, Y, Z)
        r = np.sqrt(x * x + y * y)
        R = prof(np.clip(z, 0, ln))
        out = np.maximum((r - R) * 0.88, np.maximum(-z, z - ln))
        cav = np.maximum((r - R + t) * 0.88, 1.0 - z)
        return smax(out, -cav, 0.12)
    f.add(Func(shell, L.c - 5.2, L.c + 5.2), k=0.05)
    f.add(Torus(L.p((0, 0, ln - 0.1)), d, 2.05, config.fdm_pick(0.42, 0.58)), k=0.1)  # thick, rounded lip
    for z, r in ((0.95, 0.17), (3.0, 0.17)):  # cast bands
        f.add(Torus(L.p((0, 0, z)), d, float(prof(z)) - 0.02, r + 0.04), k=0.04)
    # clapper thrown against the wall
    s = _n(np.array([-0.5, 0.75, 0]))
    b = L.p(s * 1.12 + np.array([0, 0, 3.35]))
    f.add(Cone(L.p((0, 0, 0.8)), b, config.fdm_pick(0.36, 0.52)), k=0.1)
    f.add(Sphere(b, config.fdm_pick(0.7, 0.75)), k=0.05)


def scroll_path():
    """Centre line of the sheet as (forward, height above the base top): off the rod, down, out over the cobbles, curled up."""
    z0 = SCROLL_HAND[2] - H
    P = [(0.55, z0 + 0.1), (0.62, z0 - 1.6), (0.1, z0 - 5.0), (-0.45, z0 - 9.0), (0.1, z0 - 13.0), (0.2, 3.4), (0.75, 1.55), (1.9, 0.95), (3.1, 1.0), (4.0, 1.25),
         (4.35, 1.95), (3.95, 2.55), (3.3, 2.3)]
    return np.array(spline([np.array([a, b, 0]) for a, b in P], 5))[:, :2]


HALF_W = 2.15
_rng = np.random.default_rng(4)
END = _rng.uniform(0.7, 1.6, 31)  # where each line of writing stops
SPACES = np.stack([_rng.uniform(-1.1, -0.2, 31), _rng.uniform(0.2, 1.1, 31)], 1)


def letters():
    """OYEZ in strokes: x across the sheet, y down it."""
    h = 1.25
    G = {"O": [((0.0, 0.3), (0.0, h - 0.3)), ((0.0, h - 0.3), (0.32, h)), ((0.32, h), (0.64, h - 0.3)), ((0.64, h - 0.3), (0.64, 0.3)), ((0.64, 0.3), (0.32, 0)), ((0.32, 0), (0.0, 0.3))],
         "Y": [((0, 0), (0.33, 0.6)), ((0.66, 0), (0.33, 0.6)), ((0.33, 0.6), (0.33, h))],
         "E": [((0, 0), (0, h)), ((0, 0), (0.55, 0)), ((0, h / 2), (0.45, h / 2)), ((0, h), (0.55, h))],
         "Z": [((0, 0), (0.62, 0)), ((0.62, 0), (0, h)), ((0, h), (0.62, h))]}
    return [((a[0] + x, a[1]), (b[0] + x, b[1])) for c, x in zip("OYEZ", (-1.62, -0.76, 0.12, 0.92)) for a, b in G[c]]


OYEZ = letters()


def scroll(f):
    P = scroll_path()
    t = config.fdm_pick(0.4, 0.58)
    c = np.array([SCROLL_HAND[0], SCROLL_HAND[1]])
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]

    def split(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        return (X - c[0]) * SW[0] + (Y - c[1]) * SW[1], (X - c[0]) * SF[0] + (Y - c[1]) * SF[1], Z - H

    def sheet(X, Y, Z):
        w, a, z = split(X, Y, Z)
        a = a - 0.16 * np.sin(1.25 * w + 0.35 * z) * np.clip((z - 2.5) / 3, 0, 1)  # cockled parchment
        best, s, sg = np.full(w.shape, 99.0), np.zeros(w.shape), np.ones(w.shape)
        for i in range(len(P) - 1):
            p, q = P[i], P[i + 1]
            da, dz = q - p
            L2 = da * da + dz * dz
            u = np.clip(((a - p[0]) * da + (z - p[1]) * dz) / L2, 0, 1)
            d = np.hypot(a - p[0] - u * da, z - p[1] - u * dz)
            m = d < best
            best = np.where(m, d, best)
            s = np.where(m, seg[i] + u * math.sqrt(L2), s)
            sg = np.where(m, np.sign(da * (z - p[1]) - dz * (a - p[0])), sg)  # +1 on the written face
        # the heading OYEZ and lines of uneven words, cut into the front face
        gap = config.fdm_pick(1.0, 1.7)
        g = config.fdm_pick(0.13, 0.26)
        row = np.floor((s - 5.0) / gap).astype(int)
        v = s - 5.0 - (row + 0.5) * gap
        k = np.clip(row, 0, 30)
        line = np.clip(1.5 - np.abs(v) / g, 0, 1) * (w > -1.55) * (w < END[k]) * (row >= 0) * (s < seg[-1] - 3.4)
        for q in range(config.fdm_pick(2, 0)):  # gaps between words
            line = line * (np.abs(w - SPACES[k, q]) > 0.14 * ((k % 3 != 0) | (q == 0)))
        head_ = np.full(w.shape, 9.0)
        for (ax, ay), (bx, by) in OYEZ:
            dx, dy = bx - ax, by - ay
            u = np.clip(((w - ax) * dx + (s - 3.1 - ay) * dy) / (dx * dx + dy * dy), 0, 1)
            head_ = np.minimum(head_, np.hypot(w - ax - u * dx, s - 3.1 - ay - u * dy))
        line = np.maximum(line, np.clip(1.5 - head_ / config.fdm_pick(0.13, 0.17), 0, 1))
        cut = np.where(sg > 0, line * config.fdm_pick(0.24, 0.15), 0)
        edge = np.abs(w) - HALF_W + 0.08 * np.sin(1.9 * s) + 0.05 * np.sin(5.3 * s)
        return smax(best - t + cut, edge, 0.15)
    lo = V(c[0], c[1], 0) - 5.5
    f.add(Func(sheet, np.array([lo[0], lo[1] - 1, H + 0.2]), np.array([c[0] + 5.5, c[1] + 5.5, SCROLL_HAND[2] + 1.2])), k=0.04)
    # the rod with its knobs, a few turns of parchment still on it
    h = SCROLL_HAND
    f.add(Disc(h - SW * HALF_W, h + SW * HALF_W, 0.82), k=0.05)
    f.add(Cone(h - SW * 3.0, h + SW * 3.0, 0.45), k=0.04)
    for sg in (-1, 1):
        f.add(Sphere(h + SW * 3.15 * sg, 0.66), k=0.06)
        f.add(Torus(h + SW * 2.45 * sg, SW, 0.5, 0.24), k=0.04)


def staff(f):
    a, b = V(-4.7, 5.2, 9.1), V(8.3, 2.9, 25.6)
    d = _n(b - a)
    r = config.r_haft(0.55)
    f.add(Cone(a, b, r), k=0.05)
    f.add(Cone(a - d * 0.2, a + d * 1.2, r + 0.17, r + 0.24), k=0.06)  # ferrule
    for t in (1.4, -0.2, -1.4):
        f.add(Torus(b - d * t, d, r + 0.1, 0.26), k=0.04)
    f.add(Union([Cone(b - d * 0.2, b + d * 0.7, 0.75, 1.0), Sphere(b + d * 1.5, 1.12)], 0.3), k=0.08)  # orb
    u, v, w = frame(d)
    f.add(Torus(b + d * 1.5, d, 1.06, config.fdm_pick(0.24, 0.32)), k=0.04)
    f.add(Cone(b + d * 2.3, b + d * 3.6, 0.62, config.fdm_pick(0.34, 0.52)), k=0.1)
    f.add(Sphere(b + d * 3.7, 0.55), k=0.05)
    # loops of the baldric round the shaft, and the pad they are sewn to
    for t in (0.36, 0.62):
        q = a + (b - a) * t
        f.add(Torus(q, d, r + 0.16, config.fdm_pick(0.34, 0.52)), k=0.06)
        f.add(Cone(q, q + np.array([0, -1.6, 0]), 0.62, 0.8), k=0.15)


# ------------------------------------------------------------------ head
def head(f):
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(V(0, 0.1, 21.0), L.p((0, 0.4, -1.2)), 1.75, 1.6), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.1, ears=False)
    f.apply_ops(body)
    # the eyes, wide with effort, from the kit; its closed mouth is left out
    f.apply_ops([o for o in det if o[0] == "add" and o[1].bbox()[0][2] > L.p((0, -2, -0.55))[2] - 0.05])
    f.add(L.ell((0, -1.25, -2.3), (1.35, 1.0, 0.75)), k=0.3)  # double chin
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.12, -1.6, -0.72), (0.66, 0.6, 0.55)), k=0.2)  # cheeks
        f.add(L.sphere((sx * 0.34, -2.42, -0.72), 0.27), k=0.1)
        Q = spline([L.p((sx * 0.28, -2.3, 0.5)), L.p((sx * 0.75, -2.25, 0.82)), L.p((sx * 1.3, -1.8, 0.5))], 5)  # raised brows
        f.add(Tube(Q, np.linspace(rf(0.32), rf(0.22), len(Q))), k=0.06)
    f.add(L.cone((0, -2.1, 0.15), (0, -2.65, -0.65), 0.28, 0.42), k=0.1)
    for sx in (-1, 1):  # bulging eyes with drilled pupils
        f.sub(L.ell((sx * 0.72, -2.2, 0.08), (0.46, 0.42, 0.38)), k=0.1)
        f.add(L.sphere((sx * 0.72, -1.82, 0.08), 0.4), k=0.03)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.7, -2.24, 0.1), 0.13), k=0.03)
    # roaring mouth
    f.add(L.ell((0, -1.75, -1.72), (1.12, 0.7, 0.98)), k=0.2)
    f.sub(L.ell((0, -2.4, -1.74), (0.78, 1.0, config.fdm_pick(0.68, 0.55))), k=0.1)
    if not config.FDM:
        f.add(Tube([L.p((x, -2.08 + 0.45 * x * x, -1.2 - 0.12 * x * x)) for x in np.linspace(-0.6, 0.6, 9)], [0.24] * 9), k=0.05)  # teeth
        f.add(L.ell((0, -1.75, -2.2), (0.45, 0.5, 0.24)), k=0.06)  # tongue
        for sx in (-1, 1):
            f.sub(L.cone((sx * 0.62, -2.3, -0.85), (sx * 1.22, -1.9, -1.6), 0.09), k=0.08)
    wig(f, L)
    tricorn(f, L)


def wig(f, L):
    f.add(L.ell((0, 0.6, 0.15), (2.12, 2.2, 2.25)), k=0.12)
    n = config.fdm_pick(17, 9)
    for i in range(n):  # combed-back locks over the nape
        a = -1.75 + 3.5 * i / (n - 1)
        q = lambda b, r: L.p((r * 2.15 * math.sin(a) * math.cos(b), 0.6 + r * 2.22 * math.cos(a) * math.cos(b), 0.15 + r * 2.25 * math.sin(b)))
        Q = [q(b, 1.0) for b in np.linspace(0.5, -0.85, 8)]
        f.add(Tube(Q, [config.fdm_pick(0.31, 0.5)] * 8), k=config.fdm_pick(0.04, 0.15))
    for sx in (-1, 1):  # two horizontal rolls over each ear
        for z, y, r in ((-0.3, 0.1, 0.62), (-1.45, 0.25, 0.56)):
            a, b = L.p((sx * 2.2, y - 0.85, z)), L.p((sx * 2.3, y + 1.35, z))
            f.add(Disc(a, b, r * HS), k=0.08)
            u = _n(a - b)
            if not config.FDM:  # rolled end
                f.sub(Torus(a, u, 0.36 * HS, 0.1), k=0.03)
                for t in (0.33, 0.66):
                    f.sub(Torus(a + (b - a) * t, u, r * HS + 0.05, 0.1), k=0.05)
    # queue with its bow
    root = L.p((0, 2.6, -1.3))
    Q = spline([L.p((0, 2.0, -0.9)), root, root + np.array([0.1, 0.75, -1.6]), root + np.array([0.3, 0.7, -3.3]), root + np.array([0.55, 1.15, -4.4])], 6)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.25, 0.7, 1], [0.8, 0.62, 0.7, rf_tip()])), k=0.1)
    k = root + np.array([0, 0.45, -0.35])
    f.add(Sphere(k, 0.6), k=0.06)
    for sx in (-1, 1):
        for dz, ln in ((0.42, 1.55), (-0.75, 1.35)):
            f.add(Ellipsoid(k + np.array([sx * ln * 0.55, 0.12, dz * 0.75]), (ln * 0.62, config.fdm_pick(0.38, 0.55), 0.5), rot_matrix(0, -sx * math.degrees(math.atan2(dz, 1)), 0)), k=0.06)


def rf_tip():
    return config.fdm_pick(0.36, 0.52)


def tricorn(f, L):
    """A round brim of radius R folded up along three chords: every wall is the circle segment beyond its chord."""
    global CROWN
    K = Local(L.p((0, 0.5, 1.25)), L.R @ rot_matrix(-12, 0, 0), HS)
    R, a = 4.55, 2.45
    t = config.fdm_pick(0.36, 0.52)
    tilt = math.radians(17)
    ang = [math.radians(q) for q in (60, 180, 300)]  # outward normals of the chords, 0 is the front

    def loc(X, Y, Z):
        return tuple(q / HS for q in to_local(K, X, Y, Z))

    def brim(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = loc(X, Y, Z)
        r = np.sqrt(x * x + y * y)
        n = [x * math.sin(q) - y * math.cos(q) for q in ang]
        tri = np.maximum(np.maximum(n[0], n[1]), n[2]) - a
        droop = -0.02 * r * r
        d = smax(np.abs(z - droop) - t, np.maximum(tri, r - R), 0.15)
        for q, m in zip(ang, n):
            s = x * math.cos(q) + y * math.sin(q)
            e = m - a
            h = z * math.cos(tilt) + e * math.sin(tilt) + 0.2
            o = e * math.cos(tilt) - z * math.sin(tilt)
            o = o - 0.045 * s * s + 0.12  # bowed inwards at the middle
            seg_ = np.sqrt(s * s + (np.maximum(h, 0) + a) ** 2) - R + 0.25
            rim = np.clip(1.4 - np.abs(seg_ + 0.3) / 0.28, 0, 1) * config.fdm_pick(0.14, 0.08)  # braid along the edge
            d = np.minimum(d, smax(np.abs(o) - t - rim, np.maximum(seg_, -h - 0.3), 0.18))
        return d * HS * 0.9
    f.add(Func(brim, K.c - 6.2, K.c + 6.2), k=0.1)
    f.add(Union([K.cone((0, 0, 0.1), (0, 0, 0.8), 2.2, 2.05), K.ell((0, 0, 0.85), (2.1, 2.15, 1.15))], 0.4), k=0.15)
    # cockade on his left front wall
    q = ang[0]
    n = np.array([math.sin(q), -math.cos(q), 0])
    o = n * (a + 0.62) + np.array([0, 0, 1.35])
    w = K.R @ _n(n + np.array([0, 0, -0.3]))
    p = K.p(o)
    for i in range(config.fdm_pick(9, 5)):
        g = 2 * math.pi * i / config.fdm_pick(9, 5)
        u, v, _ = frame(w)
        f.add(Sphere(p + (u * math.cos(g) + v * math.sin(g)) * 0.68 + w * 0.05, config.fdm_pick(0.36, 0.55)), k=0.04)
    f.add(Sphere(p + w * 0.25, 0.45), k=0.04)
    CROWN = float(K.p((0, 0, 2.0))[2] - H)


# ------------------------------------------------------------------ base
def cobble_ops(R_top):
    """Domed setts in staggered rows."""
    rng = np.random.default_rng(1720)
    A, B = 3.1, 2.5
    lev = rng.uniform(-0.09, 0.09, (24, 24))
    rot = math.radians(-12)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        u, v = x * math.cos(rot) + y * math.sin(rot), -x * math.sin(rot) + y * math.cos(rot)
        v = v + 0.012 * u * u  # rows laid in a shallow arc
        j = np.floor(v / B).astype(int)
        u = u + 0.5 * A * (j % 2) + 0.25 * np.sin(2.1 * j)
        i = np.floor(u / A).astype(int)
        uu, vv = (u - (i + 0.5) * A) / (A / 2), (v - (j + 0.5) * B) / (B / 2)
        q = (np.abs(uu) ** 4 + np.abs(vv) ** 4) ** 0.25
        top = FLOOR + 0.05 + lev[i + 10, j + 10] - 0.14 * q * q - 0.4 * np.clip((q - 0.78) / 0.2, 0, 1)
        top = np.maximum(top, -0.12)
        top = top - 0.5 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.65 * (Z - H - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.0)), 0.0)]


POST = (-8.0, 5.2)
POST_YAW = -24


def post_ops():
    """Notice post: a squared timber with a board, papers nailed one over another, a cap for the pigeon."""
    L = Local(V(POST[0], POST[1], 0), rot_matrix(0, 0, POST_YAW))
    fd = config.FDM
    ops = [("add", L.box((0, 0.5, 6.3), (0.85, 0.75, 6.5), 0.15), 0.0)]
    for i, (z, w, y) in enumerate(((6.4, 2.35, 0), (8.35, 2.45, 0.06), (10.3, 2.3, -0.04))):  # three planks
        ops.append(("add", L.box((0.08 * (i - 1), -0.55 + y, z), (w, config.fdm_pick(0.42, 0.56), 0.92), 0.12, rot_matrix(0, (i - 1) * 1.5, 0)), 0.03))
        if not fd:
            for dz in (-0.35, 0.3):
                Q = [L.p((x, -0.99 + y, z + dz + 0.1 * math.sin(1.7 * x + i))) for x in np.linspace(-w + 0.2, w - 0.2, 12)]
                ops.append(("sub", Tube(Q, [0.09] * 12), 0.03))
                ops.append(("sub", Tube([q + L.R[:, 1] * 0.88 for q in Q], [0.09] * 12), 0.03))
    ops.append(("add", L.box((0, 0.05, 12.35), (1.75, 1.35, config.fdm_pick(0.42, 0.6)), 0.15), 0.05))  # cap
    papers = [(-1.05, 9.2, 1.0, 1.45, -5, 0.0), (1.1, 9.9, 0.95, 1.1, 6, 0.0), (0.5, 7.0, 1.15, 1.25, -8, 0.16)]
    for i, (x, z, w, h, a, y) in enumerate(papers):
        M = rot_matrix(0, a, 0)
        K = Local(L.p((x, -1.02 - y, z)), L.R @ M)
        ops.append(("add", K.box((0, 0, 0), (w, config.fdm_pick(0.24, 0.3), h), 0.1), 0.0))
        if not fd:
            ops.append(("add", K.cone((w - 0.35, -0.12, -h + 0.2), (w - 0.05, -0.3, -h + 0.5), config.fdm_pick(0.24, 0.42)), 0.12))  # curled corner
        ops.append(("add", K.sphere((0, -0.25, h - 0.35), config.fdm_pick(0.27, 0.45)), 0.03))  # nail
        if not fd:
            for k in range(3 if i else 4):
                zz = h - 0.85 - 0.48 * k
                if zz > -h + 0.3:
                    ops.append(("sub", K.cone((-w + 0.28, -0.27, zz), (w - 0.3 - 0.3 * (k % 2), -0.27, zz), 0.1), 0.02))
    ops += pigeon_ops(L.p((0.0, 0.1, 12.7)), POST_YAW + 40, 0.9, hunched=True)
    for a, r in ((0.6, 0.8), (2.2, 0.75), (3.9, 0.85), (5.2, 0.7)):  # wedging stones
        ops.append(("add", Ellipsoid(L.p((1.25 * math.cos(a), 0.5 + 1.2 * math.sin(a), 0.45)), (r, r * 0.8, 0.55)), 0.08))
    return ops


def pigeon_ops(foot, yaw, s=1.0, hunched=False):
    """Pigeon standing at `foot`, facing -Y turned by yaw; hunched: head drawn in, feathers puffed up."""
    L = Local(foot, rot_matrix(0, 0, yaw), s)
    fd = config.FDM
    tilt = rot_matrix(24 if not hunched else 32, 0, 0)
    puff = 1.13 if hunched else 1.0
    ops = []
    for sx in (-1, 1):  # legs and toes
        ops.append(("add", L.cone((sx * 0.45, 0.1, 0.1), (sx * 0.45, 0.2, 1.2), config.fdm_pick(0.42, 0.6)), 0.1))
        ops.append(("add", L.ell((sx * 0.5, -0.25, 0.12), (0.42, 0.7, config.fdm_pick(0.28, 0.5))), 0.08))
    zb = 1.55 if not hunched else 1.35
    ops.append(("add", L.ell((0, 0.1, zb), (1.08 * puff, 1.65, 1.02 * puff), np.linalg.inv(tilt)), 0.2))
    ops.append(("add", L.ell((0, -0.95, zb + 0.35), (0.88 * puff, 0.85, 0.95)), 0.3))  # breast
    hd = np.array([0, -1.35, zb + 1.95]) if not hunched else np.array([0, -1.15, zb + 1.25])
    ops.append(("add", L.cone((0, -0.95, zb + 0.6), hd, 0.72, 0.55), 0.25))
    ops.append(("add", L.sphere(hd, 0.66), 0.1))
    ops.append(("add", L.cone(hd + np.array([0, -0.45, -0.05]), hd + np.array([0, -1.1, -0.28]), config.fdm_pick(0.32, 0.55), config.fdm_pick(0.28, 0.55)), 0.06))
    for sx in (-1, 1):
        if not fd:
            ops.append(("add", L.sphere(hd + np.array([sx * 0.52, -0.25, 0.12]), config.fdm_pick(0.2, 0.3)), 0.03))
        # folded wing with two bars
        W = np.linalg.inv(tilt) @ rot_matrix(0, 0, -sx * 5)
        ops.append(("add", L.ell((sx * 0.88 * puff, 0.45, zb + 0.1), (config.fdm_pick(0.36, 0.5), 1.75, 0.75), W), 0.05))
        if not fd:
            for y in (0.7, 1.25):
                c = L.p((sx * 0.9 * puff, y, zb + 0.1 - 0.4 * (y - 0.45)))
                n = L.R @ np.array([sx, 0, 0])
                ops.append(("sub", Tube([c + n * 0.42 * s + L.R @ np.array([0, 0.25 * q * q, 0.5 * q]) * s for q in (-1, 0, 1)], [0.12] * 3), 0.04))
    ops.append(("add", L.box((0, 2.0, zb - 0.62), (0.62, 1.05, config.fdm_pick(0.34, 0.58)), 0.2, np.linalg.inv(tilt)), 0.15))  # tail
    return ops


def build(seed=1720):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 34.5), config.vox(0.12))
    legs(f)
    clothes(f)
    arms(f)
    head(f)
    staff(f)
    bell(f)
    scroll(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    g = field_from_ops(cobble_ops(R_top) + post_ops() + pigeon_ops(V(1.7, -8.6, FLOOR), 118), config.vox(0.12), pad=0.6)
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    out = bevel_base(META["diam"]) + g.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat's crown above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_crier.py",
#  "items": [
#   {"id": "detail:town_crier", "name": "Town Crier", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/town_crier.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["buckled shoes", "buttoned coat", "cobblestones", "jabot", "notice post", "open mouth", "pigeons", "powdered wig", "tricorn hat"],
#     "gear": ["baldric", "handbell", "scroll", "staff of office"],
#     "pose": ["shouting, bell swung high, a long scroll unrolled to the ground"],
#     "race": ["human"],
#     "role": ["town crier"]}}
#  ]}
# ///
