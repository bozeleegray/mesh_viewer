"""Temple Abbot (#1808), Medium NPC, 25 mm base: an old abbot due to strike the wooden fish, and the cat asleep on it.

He sits on his heels on a round cushion, mallet up, the other hand held upright in greeting with his beads over it, and looks
down at the cat with one long eyebrow raised. He will wait.

Clothes: `Robe` is one distance function of elliptical rows for the torso; the patched stole over his left shoulder is relief on
it, bounded by a slanting plane. The lap is a union of thighs and spread cloth; `sleeve` hangs each wide cuff off the forearm.

Base: temple floorboards with the wooden fish drum on its own cushion, a tripod incense burner with a curl of smoke, the ringed
staff leaning on his shoulder, and what the cat left of the offering.

Townsfolk NPC; the SRD has no temple abbot, so the base carries the Priest stand-in (HP 27).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops, open_hand_ops
from detailed.biped import grad
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Temple Abbot", "diam": 25.0, "size": "M", "height": 20.0, "color": (176, 122, 62)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "abbot", "armor": "none",
        "gear": ["mallet", "prayer beads", "ringed staff", "wooden fish drum", "incense burner"],
        "features": ["shaved head", "long eyebrows", "patched stole", "sleeping cat", "round cushion", "incense smoke", "fish bones"],
        "pose": "seated on his heels, mallet lifted, waiting for the cat asleep on his drum to wake"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
A3 = lambda *a: np.array(a, float)


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(0.15, 0.75, 16.6), 1.12
HEAD_R = rot_matrix(24, 5, 10)
SEAT = V(0, 2.6, 0.1)
SEAT_R, SEAT_H = 6.1, 2.1
MALLET_HAND = V(-6.2, -0.9, 14.6)
MALLET_AX = _n(A3(0.2, -0.42, 0.9))
PRAY_HAND = V(1.0, -1.75, 10.2)
DRUM = V(1.5, -6.9, 3.25)
DRUM_RAD = A3(3.05, 2.75, 2.35)
BURNER = V(-6.5, -5.9, 0.1)
STAFF_A, STAFF_B = V(6.5, 6.3, 0.0), V(3.7, 4.6, 19.4)

# rows: z, half-width x, half-depth y, centre x, centre y
ROWS = np.array([(3.0, 3.9, 3.2, 0, 4.5), (5.0, 3.5, 2.95, 0, 4.2), (7.0, 3.2, 2.7, 0, 3.7), (9.0, 3.2, 2.5, 0, 3.2), (11.0, 3.25, 2.25, 0, 2.85),
                 (12.3, 2.9, 1.9, 0, 2.6), (13.3, 1.9, 1.5, 0.05, 2.3), (14.3, 1.25, 1.3, 0.1, 2.0)])
RX, RY, CX, CY = (PchipInterpolator(ROWS[:, 0], ROWS[:, i]) for i in range(1, 5))
SH = {-1: V(-2.75, 2.5, 12.0), 1: V(2.75, 2.5, 11.9)}


def edge(x, z):
    """Signed distance (mm, > 0 on the stole) from the upper edge of the stole, which runs from the right of the neck to the right hip."""
    return (x + 0.75) * 0.9 - (z - 13.6) * 0.42


class Robe(Func):
    def __init__(self):
        super().__init__(self._d, V(-4.7, -0.2, 2.6), V(4.7, 8.6, 14.7))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, ROWS[0, 0], ROWS[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        e = edge(X, z)
        on = np.clip(e / 0.4 + 0.5, 0, 1)
        fold = 0.13 * np.sin(2.6 * e + 0.8 * np.sin(2 * th)) * (1 - on)
        # stole: a hem along the edge, then patches with sunk seams (rows run along the edge)
        w = config.fdm_pick(1.75, 2.5)
        along = X * 0.42 + z * 0.9 + 3.0 * np.where(np.abs(th) > math.pi / 2, 1, 0)
        row = np.floor((e - 0.75) / w)
        s1 = np.abs((e - 0.75) / w - np.round((e - 0.75) / w)) * w
        q = along / (1.5 * w) + 0.5 * (row % 2)
        s2 = np.where(e > 0.75, np.abs(q - np.round(q)) * 1.5 * w, 9)
        g = config.fdm_pick(0.17, 0.3)
        seam = np.exp(-(s1 / g) ** 2) * (e > 0.3) + np.exp(-(s2 / g) ** 2)
        rc = rc + fold + on * (0.42 - config.fdm_pick(0.2, 0.22) * np.clip(seam, 0, 1))
        rc = np.where(r < 0.6, 1.0, rc)
        return smax(0.8 * (r - rc), np.maximum(H + ROWS[0, 0] - Z, Z - H - ROWS[-1, 0]), 0.3)


def on_robe(f, th, z, t_max=5.0):
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), A3(math.sin(th), -math.cos(th), 0), t_max=t_max)
    return q, grad(f, q)


class Cushion(Func):
    """Round pleated cushion standing on c, with a piped seam (see `cushion`)."""

    def __init__(self, c, R, h, n):
        self.c, self.R, self.h, self.n = c, R, h, n
        super().__init__(self._d, c - A3(R + 0.4, R + 0.4, 0.3), c + A3(R + 0.4, R + 0.4, h + 0.4))

    def _d(self, X, Y, Z):
        x, y, z = X - self.c[0], Y - self.c[1], Z - self.c[2] - self.h / 2
        r, a = np.hypot(x, y), np.arctan2(y, x)
        e = self.h * 0.45
        fade = np.clip((r - 0.35 * self.R) / (0.5 * self.R), 0, 1)
        rel = 0.16 * (np.abs(np.cos(0.5 * self.n * a)) ** 0.6 - 0.6) * fade
        q0, q1 = r - (self.R - e), np.abs(z) - (self.h / 2 - e)
        return (np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - e - rel) * 0.85


def cushion(f, c, R, h, n):
    f.add(Cushion(c, R, h, n), k=0.05)
    f.add(Torus(c + UP * h * 0.5, UP, R + 0.05, config.fdm_pick(0.24, 0.36)), k=0.06)


# ------------------------------------------------------------------ body
def lap(f):
    fp = config.fdm_pick
    hip = V(0, 4.6, 4.0)
    parts = [Ellipsoid(hip, (4.0, 3.4, 1.9)), Ellipsoid(V(0, 2.4, 2.75), (4.7, 5.2, 0.95))]
    for g in (-1, 1):
        knee = V(g * 2.75, -1.7, 3.35)
        parts += [Cone(hip + A3(g * 1.7, -0.6, 0), knee, 1.75, 1.4), Ellipsoid(V(g * 2.9, 2.2, 2.8), (1.7, 4.4, 1.1))]
    f.add(Union(parts, 0.9), k=0.6)
    # cloth pulled from the knees to the hips and sagging between the thighs
    for g in (-1, 1):
        for x0, x1, y0, y1, r in ((0.7, 1.9, 0.3, -2.4, 0.34), (1.6, 2.9, 0.4, -2.6, 0.3), (3.3, 3.7, 1.8, -1.6, 0.34), (4.2, 4.5, 4.4, -0.4, 0.36)):
            tt = np.linspace(0, 1, 11)
            P = [V(g * (x0 + (x1 - x0) * t ** 1.3), y0 + (y1 - y0) * t, 2.6) for t in tt]
            fold_path(f, P, [_n(A3(g * 0.18 * x1, -0.35 * t, 1.0)) for t in tt], r, r * 0.5, 0.2, t_max=4.0)
    for x, r in ((-0.55, 0.3), (0.5, 0.32)):
        f.add(Tube(spline([V(x * 1.3, 0.6, 3.75), V(x, -1.3, 3.35), V(x * 1.4, -2.8, 2.5)], 5), np.linspace(0.3, r + 0.1, 11)), k=0.35)
    # hem on the cushion
    P = []
    for a in np.linspace(math.radians(-128), math.radians(128), 41):
        q = f.surface_point(V(0, 2.4, 2.6), A3(math.sin(a), -math.cos(a), 0), t_max=7.0)
        if q is not None:
            P.append(q - A3(math.sin(a), -math.cos(a), 0) * 0.15 + UP * 0.12 * math.sin(9 * a))
    f.add(Tube(P, [fp(0.36, 0.5)] * len(P)), k=0.15)
    # upturned soles behind him
    for g in (-1, 1):
        L = Local(V(g * 1.35, 7.5, 2.75), rot_matrix(-8, 0, g * 14))
        f.add(Union([L.ell((0, -0.7, 0), (0.95, 1.2, 0.72)), L.ell((0, 0.45, -0.05), (1.02, 0.85, 0.55))], 0.3), k=0.1)
        for i, x in enumerate(fp((-0.8, -0.35, 0.05, 0.42, 0.78), (-0.7, 0.0, 0.7))):
            r = fp((0.36, 0.3, 0.29, 0.27, 0.25), (0.5, 0.45, 0.45))[i if g > 0 or config.FDM else i]
            f.add(L.sphere((-g * x, 1.25 - 0.08 * abs(i - 1), -0.05), r), k=0.06)


def clothes(f):
    fp = config.fdm_pick
    f.add(Robe(), k=0.35)
    # rolled edge of the stole, front and back
    for back in (0, 1):
        P = []
        for z in np.linspace(13.2, 5.2, 19):
            x = -0.75 + (z - 13.6) * 0.42 / 0.9
            c = f.surface_point(V(x, float(CY(z)), z), A3(0, 1 if back else -1, 0), t_max=5)
            if c is not None and abs(x) < RX(z) * 0.8:
                P.append(c)
        if len(P) > 3:
            f.add(Tube(P, [fp(0.32, 0.48)] * len(P)), k=0.08)
    # crossed collar of the under-robe
    for g, a1 in ((-1, 0.18), (1, -0.35)):
        P = [on_robe(f, a, z)[0] for z, a in zip(np.linspace(14.0, 11.2, 9), np.linspace(g * 1.5, a1, 9))]
        Q = spline(P, 3)
        f.add(Tube(Q, [fp(0.45, 0.58)] * len(Q)), k=0.06)
    # ring and cord that hold the stole at his left shoulder
    q, n = on_robe(f, 0.82, 10.9)
    f.add(Torus(q + n * 0.15, n, 0.72, fp(0.31, 0.48)), k=0.05)
    for dx in (-0.25, 0.3):
        e, m = on_robe(f, 0.82 + dx * 0.55, 8.6 + dx)
        f.add(Tube([q + n * 0.25 - UP * 0.6, (q + e) / 2 + n * 0.25, e + m * 0.1], [fp(0.27, 0.46)] * 3), k=0.05)
        f.add(Sphere(e + m * 0.1, fp(0.38, 0.52)), k=0.05)


def sleeve(f, E, W, drop, seed, spread=(0, 0, 0)):
    """Wide cuff hanging from the forearm E-W: a fan of tapering folds down to a hem `drop` below the arm at the wrist end."""
    fp = config.fdm_pick
    d = _n(W - E)
    tips, m = [], fp(8, 6)
    for i, t in enumerate(np.linspace(0.02, 0.86, m)):
        a = E + (W - E) * t
        ln = drop * (0.35 + 0.65 * math.sin(math.pi * min(1, 0.18 + 0.75 * t)) ) * (1 + 0.05 * math.sin(3.1 * i + seed))
        b = a - UP * ln + np.asarray(spread, float) * ln
        f.add(Tube([a, (a + b) / 2, b], [0.85, fp(0.58, 0.66), fp(0.46, 0.6)]), k=0.32)
        tips.append(b)
    f.add(Tube(spline(tips, 3), [fp(0.42, 0.56)] * (3 * (m - 1) + 1)), k=0.12)
    f.add(Cone(E, E + d * float(np.linalg.norm(W - E)) * 0.84, 1.1, 1.12), k=0.35)
    c = E + (W - E) * 0.87  # cuff mouth round the wrist
    f.add(Torus(c, d, 0.95, fp(0.34, 0.46)), k=0.12)


def arms(f):
    fp = config.fdm_pick
    # right arm: mallet up
    S = SH[-1]
    out = _n(A3(-0.55, 0.8, -0.1))
    E, W = two_bone(S, MALLET_HAND + out * 0.95 - UP * 0.4, 4.3, 4.4, (-0.7, 0.4, -1.0))
    f.add(Union([Sphere(S, 1.45), Cone(S, E, 1.4, 1.2)], 0.3), k=0.5)
    f.add(Cone(E, W, 0.85, 0.56), k=0.15)
    sleeve(f, E, W - (W - E) * 0.12, 2.6, 0.4, (0.3, 0.1, 0))
    fan = [(S + (E - S) * t, ln) for t, ln in zip(np.linspace(0.42, 1.0, 6), (2.2, 3.4, 4.3, 4.9, 5.1, 4.6))]  # the wide cuff, fallen back over the elbow
    tips = [a - UP * ln + A3(-0.05 * i, 0.12 * (i % 2), 0) for i, (a, ln) in enumerate(fan)]
    for (a, _), b in zip(fan, tips):
        f.add(Tube([a, (a + b) / 2, b], [0.9, fp(0.62, 0.7), fp(0.5, 0.62)]), k=0.3)
    f.add(Tube(spline(tips, 3), [fp(0.42, 0.56)] * 16), k=0.12)
    f.apply_ops(grip_ops(MALLET_HAND, MALLET_AX, out, 0.42, s=1.2))
    a, b = MALLET_HAND - MALLET_AX * 2.0, MALLET_HAND + MALLET_AX * 4.6
    f.add(Cone(a, b, fp(0.4, 0.52)), k=0.05)
    f.add(Sphere(a, fp(0.55, 0.62)), k=0.06)
    M = np.stack(frame(MALLET_AX), 1)
    c = b + MALLET_AX * 0.7
    f.add(Ellipsoid(c, (1.2, 1.2, 1.45), M), k=0.06)
    f.add(Torus(b - MALLET_AX * 0.5, MALLET_AX, 0.5, fp(0.3, 0.4)), k=0.06)
    if not config.FDM:  # wound cloth
        for t, r in ((-0.75, 1.03), (-0.25, 1.2), (0.3, 1.19), (0.8, 1.0)):
            f.sub(Torus(c + MALLET_AX * t, _n(MALLET_AX + M[:, 0] * 0.25), r, 0.12), k=0.05)
    # left arm: hand upright before the chest
    S = SH[1]
    E, W = two_bone(S, PRAY_HAND - UP * 1.05 + A3(0.25, 0.2, 0), 4.0, 4.3, (1.0, 0.1, -0.9))
    f.add(Union([Sphere(S, 1.4), Cone(S, E, 1.35, 1.2)], 0.3), k=0.5)
    f.add(Cone(E, W, 0.85, 0.6), k=0.15)
    sleeve(f, E, W - (W - E) * 0.1, 3.4, 1.7, (0.05, 0.0, 0))
    f.add(Cone(W, PRAY_HAND, 0.6, 0.6), k=0.15)
    f.apply_ops(open_hand_ops(PRAY_HAND, _n(A3(-0.08, -0.12, 1.0)), A3(-1.0, 0.25, 0), s=1.2, curl=0.08, spread=0.0))
    d = _n(A3(-0.08, -0.12, 1.0))
    f.add(Ellipsoid(PRAY_HAND + d * 1.35, (0.26, 0.62, 1.2), np.stack(frame(d, up=(0, 1, 0)), 1)), k=0.05)  # fills the gaps between the fingers


def beads(f):
    """String of beads over the upright hand, hanging in a loop in front of the lap."""
    fp = config.fdm_pick
    c = PRAY_HAND + A3(0, 0, fp(0.35, -0.2))
    Q = spline([c + A3(0.0, -1.0, 0.25), c + A3(-0.75, -0.75, -0.6), c + A3(-0.75, -0.55, -2.6), c + A3(-0.25, -0.7, -4.4), c + A3(0.45, -0.7, -4.4),
                c + A3(0.9, -0.55, -2.6), c + A3(0.75, -0.75, -0.6), c + A3(0.0, -1.0, 0.25)], 10)
    Q = np.array(Q)
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    f.add(Tube(list(Q), [fp(0.31, 0.42)] * len(Q)), k=0.04)
    n = int(L[-1] / fp(0.78, 1.15))
    for i in range(n):
        s = L[-1] * i / n
        p = A3(*[np.interp(s, L, Q[:, j]) for j in range(3)])
        f.add(Sphere(p, fp(0.4, 0.56)), k=0.03)
    e = c + A3(0.1, -0.75, -4.7)
    f.add(Sphere(e, fp(0.52, 0.62)), k=0.04)
    f.add(Cone(e - UP * 0.4, e - UP * 1.5 - A3(0, 0.1, 0), fp(0.3, 0.46), fp(0.46, 0.55)), k=0.05)


def staff(f):
    fp = config.fdm_pick
    d = _n(STAFF_B - STAFF_A)
    f.add(Cone(STAFF_A, STAFF_B, fp(0.46, 0.56)), k=0.05)
    f.add(Disc(STAFF_A - d * 0.2, STAFF_A + d * 1.3, 0.75, 0.62), k=0.05)
    for t in (0.35, 0.93, 0.97):
        f.add(Torus(STAFF_A + (STAFF_B - STAFF_A) * t, d, 0.5, fp(0.26, 0.36)), k=0.06)
    # finial: a pointed loop with loose rings
    x = _n(A3(1, 0.0, 0) - d * d[0])
    n = np.cross(d, x)
    at = lambda u, v: STAFF_B + x * u + d * v
    Q = spline([at(0, 0), at(-1.0, 0.45), at(-1.45, 1.6), at(-0.95, 2.7), at(0, 3.5), at(0.95, 2.7), at(1.45, 1.6), at(1.0, 0.45), at(0, 0)], 5)
    f.add(Tube(Q, [fp(0.34, 0.5)] * len(Q)), k=0.05)
    f.add(Tube([at(0, 3.4), at(0, 4.0), at(0, 4.9)], [fp(0.4, 0.5), fp(0.5, 0.56), fp(0.26, 0.45)]), k=0.05)
    f.add(Tube([at(0, 0), at(0, 1.3), at(0, 1.9)], [0.45, fp(0.42, 0.5), fp(0.3, 0.45)]), k=0.05)
    for g in (-1, 1):
        for u, v in fp(((1.45, 1.6), (1.2, 0.75)), ((1.4, 1.3),)):
            f.add(Torus(at(g * (u + 0.35), v - 0.5), _n(n + x * g * 0.3 + d * 0.15), 0.62, fp(0.3, 0.46)), k=0.04)


# ------------------------------------------------------------------ head
def head(f):
    fp, rf = config.fdm_pick, config.r_feature
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(0.05, 2.0, 13.2), L.p((0, 0.5, -1.2)), 1.2, 1.1), k=0.35)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.95, age=1.0, ears=False)
    f.apply_ops(body)
    f.add(L.ell((0, 0.35, 1.1), (1.75, 1.95, 1.55)), k=0.4)  # high domed crown
    f.apply_ops(det)
    f.add(L.ell((0, -1.8, 0.7), (1.2, 0.45, 0.5)), k=0.25)
    for sx in (-1, 1):
        up = 0.55 if sx > 0 else 0.0  # one brow raised
        f.add(L.ell((sx * 1.05, -1.6, -0.75), (0.6, 0.5, 0.48)), k=0.25)
        if not config.FDM:  # heavy upper lids: he looks down
            f.add(L.ell((sx * 0.62, -2.02, 0.12 + 0.1 * up), (0.46, 0.27, 0.26)), k=0.06)
            f.sub(Tube([L.p((sx * (0.62 + 0.38 * c), -2.28 + 0.16 * c * c, -0.14 - 0.1 * (1 - c * c))) for c in np.linspace(-1, 1, 7)], [0.11] * 7), k=0.04)
            Q = spline([L.p((sx * 0.42, -2.5, -0.85)), L.p((sx * 0.78, -2.3, -1.2)), L.p((sx * 0.8, -2.0, -1.75))], 4)
            f.sub(Tube(Q, [0.11] * len(Q)), k=0.07)
        # eyebrows: long locks that sweep out and hang past the cheeks
        for i in range(fp(3, 1)):
            o = 0.2 * i
            Q = spline([L.p((sx * 0.3, -2.2, 0.5 + 0.4 * up + 0.4 * o)), L.p((sx * 0.9, -2.15, 0.62 + 0.8 * up + 0.8 * o)), L.p((sx * (1.42 + 0.3 * o), -1.75, 0.35 + 0.8 * up + 0.5 * o)),
                        L.p((sx * (1.66 + 0.5 * o), -1.5, -0.6)), L.p((sx * (1.72 + 0.8 * o), -1.5, -1.6 + 0.4 * o)), L.p((sx * (1.6 + 1.1 * o), -1.6, -2.6 + 1.6 * o))], 5)
            f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.35, 0.75, 1], [fp(0.26, 0.5), fp(0.33, 0.58), fp(0.32, 0.55), fp(0.2, 0.46)])), k=0.06)
        # ears with long lobes
        E = Local(L.p((sx * 1.8, 0.35, -0.35)), HEAD_R @ rot_matrix(0, sx * 6, -sx * 22), HS)
        f.add(E.ell((0, 0, 0), (fp(0.34, 0.52), 0.58, 0.88)), k=0.12)
        f.add(E.ell((sx * 0.05, -0.12, -1.1), (fp(0.33, 0.5), 0.38, 0.7)), k=0.12)
        if not config.FDM:
            f.sub(E.ell((sx * 0.38, -0.05, 0.05), (0.2, 0.28, 0.46)), k=0.06)
    # a faint, patient smile and a tuft on the chin
    if not config.FDM:
        f.sub(Tube([L.p((x, -2.42 + 0.3 * x * x, -1.46 + 0.3 * x * x)) for x in np.linspace(-0.75, 0.75, 9)], [0.1] * 9), k=0.05)
        for z, w in ((1.15, 0.6), (1.5, 0.5)):  # brow lines
            P = [f.surface_point(L.p((0, 0, z)), HEAD_R @ A3(math.sin(a), -math.cos(a), 0.06 * math.cos(5 * a)), t_max=3.6) for a in np.linspace(-w, w, 9)]
            f.sub(Tube(P, [0.11] * 9), k=0.05)
        for x in (-0.68, 0, 0.68):  # ordination scars on the scalp
            for y in (-0.6, 0.1):
                p = f.surface_point(L.p((x, y, 0.8)), HEAD_R @ A3(0, -0.25, 1), t_max=3.6)
                f.sub(Sphere(p, 0.2), k=0.06)
    for x in fp((-0.7, -0.36, 0.0, 0.36, 0.7), (-0.5, 0.0, 0.5)):
        ln = 1.9 - 1.1 * abs(x)
        Q = spline([L.p((x, -2.0 + 0.3 * abs(x), -1.95 + 0.25 * abs(x))), L.p((x * 1.15, -2.3 + 0.3 * abs(x), -2.0 - 0.45 * ln)), L.p((x * 0.55 + 0.12, -2.15, -2.0 - ln))], 5)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 1], [fp(0.3, 0.52), fp(0.32, 0.55), fp(0.2, 0.42)])), k=fp(0.05, 0.25))


# ------------------------------------------------------------------ drum and cat
def drum(f):
    fp = config.fdm_pick
    cushion(f, V(DRUM[0], DRUM[1], 0.1), 3.2, 1.25, fp(18, 12))
    R = rot_matrix(0, 0, -6)
    L = Local(DRUM, R)
    a_, b_, c_ = DRUM_RAD
    e = Ellipsoid(DRUM, DRUM_RAD, R)

    def carved(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [A - c for A, c in zip((X, Y, Z), DRUM)]
        x, y, z = (sum(R[i, k] * d[i] for i in range(3)) for k in range(3))
        th = np.arctan2(x / a_, -y / b_)  # 0 at the mouth
        s, v = (np.abs(th) - 1.05) * 2.9, z  # scales start behind the gills
        p = fp(1.6, 2.0)
        best = np.zeros_like(s)
        row = np.floor(s / (0.5 * p))
        for o in (0, 1):  # overlapping round scales, the nearer row on top
            rr = row - o
            vv = (v / p + 0.5 * (rr % 2)) % 1.0 - 0.5
            q = np.hypot(s - rr * 0.5 * p, vv * p) / (0.62 * p)
            best = np.where((q < 1) & (best == 0), 0.34 * q ** 2 * np.clip((1 - q) / 0.22, 0, 1), best)
        on = np.clip(s / 0.2, 0, 1) * np.clip((1.75 - z) / 0.3, 0, 1)
        gill = 0.22 * np.exp(-((s + 0.25) / 0.22) ** 2) * np.clip((1.7 - z) / 0.4, 0, 1)
        return e(X, Y, Z) - best * on - gill
    lo, hi = e.bbox()
    f.add(Func(carved, lo - 0.3, hi + 0.3), k=0.04)
    # mouth: the sounding slot, with a lip above and below and a round hole at each end
    pt = lambda a, z, o=0.0: L.p(((a_ + o) * math.sin(a) * math.sqrt(1 - (z / c_) ** 2), -(b_ + o) * math.cos(a) * math.sqrt(1 - (z / c_) ** 2), z))
    aa = np.linspace(-0.8, 0.8, 17)
    zm = lambda a: -0.6 + 0.4 * a * a
    for dz in (0.62, -0.62):
        f.add(Tube([pt(a, zm(a) + dz * (1 - 0.35 * (a / 0.8) ** 2), -0.2) for a in aa], [fp(0.5, 0.56)] * 17), k=0.12)
    for o in np.arange(0.6, -0.65, -0.3):
        f.sub(Tube([pt(a, zm(a), o) for a in aa], [fp(0.3, 0.36)] * 17), k=0.03)
    for g in (-1, 1):
        f.sub(Cone(pt(g * 0.84, zm(0.84), 0.4), pt(g * 0.84, zm(0.84), -0.4), 0.46), k=0.06)
        p = pt(g * 0.6, 0.95)
        n = _n(p - DRUM)
        f.add(Sphere(p, 0.55), k=0.06)
        if not config.FDM:
            f.add(Torus(p + n * 0.1, n, 0.72, 0.24), k=0.06)
            f.sub(Sphere(p + n * 0.62, 0.24), k=0.05)


def cat(f):
    """Cat curled up on the drum, chin on its paw, tail hanging down over the fish's mouth."""
    fp = config.fdm_pick
    L = Local(DRUM + UP * (DRUM_RAD[2] - 0.35), rot_matrix(0, 0, -18))
    ring = lambda a, r, z: (r * math.sin(a), -r * 0.88 * math.cos(a), z)
    # spine from the neck (front left of the viewer) round the back to the rump
    aa = np.linspace(math.radians(-62), math.radians(-292), 15)
    f.add(Tube([L.p(ring(a, 1.55, 0.75 + 0.12 * math.sin(math.pi * i / 14))) for i, a in enumerate(aa)],
               np.interp(np.linspace(0, 1, 15), [0, 0.25, 0.5, 0.8, 1], [0.82, 1.02, 1.08, 1.2, 1.0])), k=0.15)
    f.add(L.ell((0, 0.1, 0.65), (1.5, 1.35, 0.85)), k=0.3)
    f.add(L.ell((1.45, -0.35, 0.85), (0.8, 1.05, 0.95), rot_matrix(0, 0, 25)), k=0.12)  # haunch
    f.add(L.cone((1.5, -1.3, 0.3), (0.45, -1.75, 0.22), fp(0.42, 0.55), fp(0.36, 0.52)), k=0.08)  # hind paw
    f.add(L.cone((-1.5, -1.2, 0.4), (-0.35, -2.25, 0.02), fp(0.42, 0.55), fp(0.38, 0.52)), k=0.08)  # forepaw under the chin
    C = Local(L.p((-0.62, -1.55, 1.15)), L.R @ rot_matrix(16, -14, -8), 1.12)
    f.add(C.ell((0, 0, 0), (0.92, 0.84, 0.76)), k=0.12)
    f.add(C.ell((0, -0.68, -0.2), (0.46, 0.36, 0.33)), k=0.1)
    f.add(C.sphere((0, -1.0, -0.06), fp(0.16, 0.25)), k=0.05)
    for g in (-1, 1):
        f.add(C.cone((g * 0.52, 0.05, 0.5), (g * 0.68, 0.0, fp(1.12, 0.85)), fp(0.42, 0.55), fp(0.24, 0.36)), k=0.06)
        if not config.FDM:
            f.sub(C.cone((g * 0.55, -0.36, 0.62), (g * 0.66, -0.26, 0.98), 0.17, 0.08), k=0.04)
            f.sub(Tube([C.p((g * (0.42 + 0.24 * c), -0.8 + 0.1 * c + 0.04 * c * c, 0.1 - 0.12 * (1 - c * c))) for c in np.linspace(-1, 1, 7)], [0.09] * 7), k=0.03)
            f.sub(C.cone((g * 0.02, -1.04, -0.28), (g * 0.3, -0.95, -0.36), 0.07), k=0.03)
    Q = spline([L.p((1.75, -1.0, 0.7)), L.p((1.9, -1.9, 0.35)), L.p((1.75, -2.6, -0.5)), L.p((1.6, -2.95, -1.4)), L.p((1.2, -3.1, -2.1)), L.p((0.6, -3.2, -2.0))], 5)
    f.add(Tube(Q, np.linspace(fp(0.44, 0.58), fp(0.35, 0.54), len(Q))), k=0.08)
    if not config.FDM:  # stripes over the back, toes
        for a in np.linspace(math.radians(-105), math.radians(-275), 8):
            d = L.R @ _n(A3(*ring(a, 1, 0)))
            c = L.p(ring(a, 1.5, 0.75))
            P = [f.surface_point(c, d * math.cos(t) + UP * math.sin(t), t_max=1.8) for t in np.linspace(0.15, 1.5, 7)]
            P = [p for p in P if p is not None]
            if len(P) > 2:
                f.sub(Tube(P, np.linspace(0.1, 0.14, len(P))), k=0.06)


# ------------------------------------------------------------------ base
class Floor(Func):
    """Floorboards running away from the viewer, slightly askew, with butt joints."""

    def __init__(self, R):
        self.n1, self.n2 = Noise2(1.0, 5), Noise2(0.5, 9)
        super().__init__(self._d, V(-R, -R, -0.6), V(R, R, 1.0))

    def _d(self, X, Y, Z):
        a = math.radians(14)
        u, v = X * math.cos(a) + Y * math.sin(a), Y * math.cos(a) - X * math.sin(a)
        w = 3.3
        i = np.floor(u / w + 0.5)
        s = np.abs(u / w - i) * w
        gap = w / 2 - s
        end = np.abs((v + 5.3 * i) / 13.0 - np.round((v + 5.3 * i) / 13.0)) * 13.0
        h = 0.3 + 0.07 * np.sin(12.9 * i) + 0.05 * self.n1(u * 2.2, v * 0.22) + 0.04 * self.n2(u * 1.6, v * 0.1)
        h = h - 0.38 * np.exp(-(np.minimum(gap, end) / 0.17) ** 2)
        nail = np.hypot(np.abs(s - 0.95), end - 0.7)
        h = h - 0.14 * np.exp(-(nail / 0.2) ** 2)
        fade = np.clip((11.45 - np.hypot(X, Y)) / 0.8, 0, 1)
        return (Z - H - ((h + 0.12) * fade - 0.12)) * 0.75


def burner(f):
    fp = config.fdm_pick
    b = BURNER
    for i in range(3):
        a = 2 * math.pi * i / 3 - math.pi / 2
        e = A3(math.cos(a), math.sin(a), 0)
        f.add(Tube([b + e * 1.45, b + e * 1.2 + UP * 0.55, b + e * 0.95 + UP * 1.3], [fp(0.4, 0.55), fp(0.36, 0.52), 0.6]), k=0.08)
    f.add(Ellipsoid(b + UP * 1.85, (1.7, 1.7, 1.05)), k=0.1)
    f.add(Disc(b + UP * 2.4, b + UP * 3.05, 1.35, 1.65, 0.12), k=0.08)
    f.add(Torus(b + UP * 2.95, UP, 1.55, fp(0.26, 0.4)), k=0.05)
    f.sub(Disc(b + UP * 2.8, b + UP * 3.6, 1.1, 1.2), k=0.05)
    f.add(Ellipsoid(b + UP * 2.6, (1.3, 1.3, 0.42)), k=0.05)  # ash
    for g in (-1, 1):
        f.add(Torus(b + A3(g * 1.75, 0, 2.95), A3(0, 1, 0), 0.5, fp(0.3, 0.46)), k=0.06)
    if not config.FDM:
        f.add(Cone(b + A3(0.45, 0.3, 2.8), b + A3(0.75, 0.55, 4.7), 0.3), k=0.05)
        f.add(Cone(b + A3(-0.45, 0.35, 2.8), b + A3(-0.8, 0.6, 4.4), 0.3), k=0.05)
    # stick and smoke in one line
    t = b + UP * 4.6
    f.add(Cone(b + UP * 2.7, t, fp(0.32, 0.55)), k=0.05)
    Q = [t]
    for u in np.linspace(0.06, 1, 32):
        a = 1.35 * 2 * math.pi * u
        r = 0.95 * math.sin(math.pi * min(1, u * 1.1 + 0.02)) * (0.45 + 0.75 * u)
        Q.append(t + A3(r * math.sin(a), 0.5 * r * (1 - math.cos(a)), 5.4 * u))
    Q += [Q[-1] + A3(-0.45, 0.1, 0.3), Q[-1] + A3(-0.85, 0.15, 0.1), Q[-1] + A3(-0.8, 0.15, -0.4)]
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.12, 0.6, 1], [fp(0.3, 0.52), fp(0.42, 0.58), fp(0.46, 0.6), fp(0.32, 0.5)])), k=0.08)


def leftovers(f):
    """Offering dish at the drum's side with the bones of a fish."""
    fp = config.fdm_pick
    c = V(7.7, -4.3, 0.2)
    f.add(Disc(c - UP * 0.3, c + UP * 1.0, 1.75, 2.3, 0.2), k=0.06)
    f.sub(Disc(c + UP * 0.8, c + UP * 1.6, 1.6, 1.8), k=0.1)
    L = Local(c + UP * 1.0, rot_matrix(0, 0, 38))
    f.add(L.cone((-1.4, 0, 0), (1.45, 0, 0.12), fp(0.33, 0.46)), k=0.04)
    f.add(L.ell((-1.65, 0, 0.1), (0.72, 0.55, fp(0.42, 0.5))), k=0.06)
    if not config.FDM:
        f.sub(L.sphere((-1.75, -0.2, 0.5), 0.17), k=0.03)
    for x in fp((-0.7, -0.1, 0.5, 1.05), (-0.35, 0.6)):
        w = 0.78 - 0.22 * (x + 0.7)
        for g in (-1, 1):
            f.add(L.cone((x, 0, 0), (x + 0.28, g * w, -0.05), fp(0.3, 0.42)), k=0.04)
    for g in (-1, 1):
        f.add(L.cone((1.4, 0, 0.12), (2.1, g * 0.55, 0.2), fp(0.3, 0.46)), k=0.05)


def build():
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 25.5), config.vox(config.fdm_pick(0.115, 0.142)))
    f.add(Floor(12.5), k=0)
    cushion(f, SEAT, SEAT_R, SEAT_H, config.fdm_pick(30, 20))
    lap(f)
    clothes(f)
    staff(f)
    arms(f)
    head(f)
    beads(f)
    drum(f)
    cat(f)
    burner(f)
    leftovers(f)
    if config.FDM:  # round off the thinnest edges and thicken everything a little
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.6) - 0.05
    X, Y, Z = f.grid()
    r = np.sqrt(X ** 2 + Y ** 2)
    rim = r - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    out = bevel_base(META["diam"]) + f.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the shaved head above the base top."""
    return float((HEAD_C + HEAD_R @ A3(0, 0.0, 2.6) * HS)[2] - H)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/temple_abbot.py",
#  "items": [
#   {"id": "detail:temple_abbot", "name": "Temple Abbot", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/temple_abbot.jpg", "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "urban"],
#     "features": ["fish bones", "incense smoke", "long eyebrows", "patched stole", "round cushion", "shaved head", "sleeping cat"],
#     "gear": ["incense burner", "mallet", "prayer beads", "ringed staff", "wooden fish drum"],
#     "pose": ["seated on his heels, mallet lifted, waiting for the cat asleep on his drum to wake"],
#     "race": ["human"],
#     "role": ["abbot"]}}
#  ]}
# ///
