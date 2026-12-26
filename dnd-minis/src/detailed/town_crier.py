"""Town Crier (#1720), Medium NPC, 25 mm base: a stout man in full voice, the bell swung high and the news unrolled.

He leans back behind his belly with his chin up and his mouth wide open. The right hand swings a handbell mouth up, the
clapper thrown against its lip; the left holds out the top roller of a scroll so long that it reaches the street and
runs on over the cobbles. A dog howls along with the bell and the pigeon on the notice post is about to leave.

Clothes: tricorn over a powdered wig with side rolls and a ribboned queue, neckcloth, long frogged coat (`Coat`, an elliptical
profile swept up a leaning centre line) with deep cuffs, breeches, stockings, buckled shoes. The staff of office hangs
across the back from a baldric.

Townsfolk NPC; the SRD has no town crier, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import _voronoi_height, base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Town Crier", "diam": 25.0, "size": "M", "height": 24.6, "color": (150, 92, 84)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "town crier",
        "weapons": ["none"], "gear": ["handbell", "scroll", "staff of office", "notice post"], "armor": "none",
        "features": ["tricorn hat", "powdered wig", "frogged coat", "howling dog", "pigeon", "cobblestones"],
        "pose": "crying the news, bell swung high, a long scroll unrolled to the ground"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
FLOOR = 0.45  # cobble tops above the base top


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(0.15, 0.55, 21.0), 1.12
HEAD_R = rot_matrix(-13, 4, 12)
BELL_HAND = V(-5.7, -1.3, 22.0)
BELL_D = _n((-0.5, -0.5, 0.72))
YAW = 14.0  # the scroll faces a little to his left
SHEET = Local(V(6.05, -4.9, 0), rot_matrix(0, 0, YAW))  # x across the sheet, -y its outer face
ROLL_Z, SHEET_W = 15.2, 1.95
SCROLL_HAND = SHEET.p((-SHEET_W - 1.2, 0, ROLL_Z))
# rows: z, half-width x, half-depth y, centre x, centre y
COAT = np.array([(3.6, 5.0, 4.5, 0, 0.75), (6.5, 4.45, 4.0, 0, 0.55), (9.0, 3.95, 3.65, 0, 0.1), (11.0, 3.95, 3.8, 0, -0.2), (12.8, 3.8, 3.6, 0, -0.05),
                 (14.8, 3.55, 2.95, 0, 0.45), (16.3, 3.1, 2.3, 0, 0.75), (17.5, 2.0, 1.7, 0, 0.8), (18.6, 1.3, 1.3, 0, 0.7)])
RX, RY, CX, CY = (PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 5))


def to_local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


# ------------------------------------------------------------------ legs and shoes
def legs(f):
    for hip, knee, ankle, fwd in ((V(-1.7, 0.2, 9.0), V(-2.3, -1.3, 5.7), V(-2.5, -1.2, FLOOR + 1.7), (-0.35, -1.0)),
                                  (V(1.7, 0.5, 9.0), V(2.2, 0.2, 5.6), V(2.3, 1.5, FLOOR + 1.7), (0.4, -1.0))):
        f.add(Union([Cone(hip, knee, 2.0, 1.4)], 0.3), k=0.3)
        d = _n(ankle - knee)
        f.add(Torus(knee + d * 0.5, d, 1.02, config.fdm_pick(0.34, 0.42)), k=0.1)  # knee band of the breeches
        calf = knee + (ankle - knee) * 0.42 + np.array([0, 0.28, 0])
        f.add(Union([Cone(knee, calf, 1.05, 1.18), Cone(calf, ankle, 1.18, 0.8)], 0.3), k=0.12)
        shoe(f, ankle, fwd)


def shoe(f, ankle, fwd):
    w = _n((fwd[0], fwd[1], 0))
    L = Local(np.array([ankle[0], ankle[1], H + FLOOR - 0.12]), np.stack([np.cross(w, UP), w, UP], 1))  # y is forward
    f.apply_ops([("add", L.ell((0, 0.9, 0.95), (1.02, 2.1, 0.85)), 0.35), ("add", L.ell((0, 2.1, 0.72), (1.0, 1.05, 0.62)), 0.35),
                 ("add", L.cone((0, -0.1, 1.0), (0, 0, 2.0), 1.0, 0.92), 0.3),
                 ("add", L.box((0, 1.15, 0.24), (0.98, 2.05, 0.25), 0.15), 0.08), ("add", L.box((0, -0.45, 0.3), (0.85, 0.7, 0.5), 0.15), 0.1)])
    t = rot_matrix(-32, 0, 0)
    f.add(L.box((0, 1.0, 1.85), (0.62, 0.3, 0.85), 0.2, rot_matrix(-25, 0, 0)), k=0.1)  # tongue
    f.add(L.box((0, 1.5, 1.55), (0.85, 0.62, 0.3), 0.12, t), k=0.05)  # buckle
    if not config.FDM:
        f.sub(L.box((0, 1.6, 1.86), (0.5, 0.3, 0.2), 0.08, t), k=0.04)


# ------------------------------------------------------------------ coat
def hem_z(th):
    """Hem of the skirts: cut away from the waist in front, a vent at the back."""
    a = np.abs(th)
    z = 3.75 + 0.14 * np.sin(4 * th + 1)
    z = z + 5.6 * np.clip(1 - (a / 0.62) ** 1.5, 0, 1) ** 0.8
    return z + config.fdm_pick(3.2, 0.0) * np.clip(1 - (math.pi - a) / 0.13, 0, 1)


class Coat(Func):
    def __init__(self):
        super().__init__(self._d, V(-6.6, -6.0, 2.6), V(6.6, 6.8, 18.8))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, COAT[0, 0], COAT[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 0.8) / 0.6, 0, 1)
        low = np.clip((9.5 - z) / 5.0, 0, 1)
        side = np.clip((np.abs(th) - 0.5) / 0.5, 0, 1)
        rc = rc + near * low * side * (0.42 * np.cos(10 * th) + 0.16 * np.cos(5 * th + 1))
        # overlapping front edge, and the pull of the buttons over the belly
        rc = rc + near * 0.2 * np.clip((th + 0.05) / 0.05, 0, 1) * np.clip((0.75 - th) / 0.4, 0, 1) * np.clip((z - 8.6) / 0.5, 0, 1)
        hem = hem_z(th)
        hem = hem + (8.2 - hem) * np.clip((rc - config.fdm_pick(1.05, 2.2) - r) / 0.8, 0, 1)  # hollow under the skirts
        slope = (hem_z(np.clip(th + 0.03, -math.pi, math.pi)) - hem_z(np.clip(th - 0.03, -math.pi, math.pi))) / (0.06 * np.maximum(rc, 1))
        g = 1 / np.sqrt(1 + np.minimum(slope * slope, 60))  # the hem climbs steeply up the front edges
        rc = rc + 0.2 * np.clip((1 - np.abs((z - hem) * g - 0.55) / 0.3) * 3, 0, 1) * near * np.clip((8.6 - z) / 0.5, 0, 1)  # braid along the edge
        return smax(0.82 * (r - rc), np.maximum(0.9 * g * (hem + H - Z), Z - H - COAT[-1, 0]), 0.22)


def on_coat(f, deg, z, t_max=6.5):
    a = math.radians(deg)
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return q, grad(f, q)


def baldric_path(f, n=61):
    """Centre line of the baldric, from the left shoulder to the right hip and up the back: on the bare coat, lifted
    clear of the frogging so that it lies flat over it."""
    path = [(100, 16.7), (62, 16.1), (40, 14.9), (18, 13.2), (-6, 11.6), (-32, 10.4), (-62, 9.6), (-95, 9.3), (-130, 9.9), (-158, 11.3), (-185, 13.2), (-215, 15.2), (-245, 16.5)]
    t = np.linspace(0, len(path) - 1, n)
    a, z = (PchipInterpolator(range(len(path)), [p[i] for p in path])(t) for i in (0, 1))
    out = []
    for u, v in zip(a, z):
        q, m = on_coat(f, u, v)
        out.append(q + m * 0.34 * np.clip((50 - abs(u - 5)) / 15, 0, 1))
    return out


def clothes(f):
    f.add(Coat(), k=0.1)
    fat = config.fdm_pick(0.0, 0.1)
    strap = baldric_path(f)
    # frogging: a bar of braid with a loop at each end, a ball button in the middle
    rows = config.fdm_pick((9.4, 10.9, 12.4, 13.9, 15.3), (9.6, 11.8, 14.0))
    for z in rows:
        w = float(np.interp(z, [9, 15.4], [24, 30]))
        P = [on_coat(f, 1 + a, z + 0.25 * (a / w) ** 2)[0] for a in np.linspace(-w, w, 15)]
        f.add(Tube(P, [0.3 + fat * 1.5] * 15), k=0.04)
        for e in (P[0], P[-1]):
            f.add(Sphere(e, 0.48 + fat), k=0.05)
        q, n = on_coat(f, 1, z)
        f.add(Sphere(q + n * 0.12, 0.5 + fat), k=0.04)
    # pocket flaps with buttons, coat-tail buttons at the back of the waist
    for sx in (-1, 1):
        q, n = on_coat(f, sx * 66, 8.4)
        n = _n((n[0], n[1], 0.15))
        B = Local(q, np.stack([np.cross(UP, -n), -n, _n(np.cross(np.cross(UP, -n), -n))], 1))
        f.add(B.box((0, 0, 0), (1.35, 0.42, 0.7), 0.2), k=0.06)
        if not config.FDM:
            f.add(B.sphere((0, -0.4, -0.15 * B.R[2, 2]), 0.3), k=0.04)
        q, n = on_coat(f, 180 - sx * 24, 10.0)
        f.add(Sphere(q + n * 0.05, 0.48 + fat), k=0.05)
    # baldric carrying the staff
    for dz in (-0.4, 0.0, 0.4):
        f.add(Tube([q + UP * dz for q in strap], [0.4 + fat] * len(strap)), k=0.1)
    # neckcloth: a wrapped stock and a two-tier fall of lace
    N = V(0.1, 0.45, 18.0)
    for dz, r in ((-0.35, 1.72), (0.3, 1.66), (0.9, 1.6)):
        f.add(Torus(N + np.array([0, -0.12 * dz, dz]), _n((0, -0.15, 1)), r, config.fdm_pick(0.42, 0.6)), k=config.fdm_pick(0.12, 0.3))
    for z0, ln, w in ((15.75, 1.7, 1.25), (17.0, 1.6, 1.0)):
        q, n = on_coat(f, 0, z0)
        n = _n((0, -1, 0.35))
        u = np.array([1.0, 0, 0])
        for i in range(5):  # pleats fanning out
            s = (i - 2) / 2
            f.add(Cone(q + UP * 0.6 + n * 0.1 + u * s * w * 0.35, q - UP * (ln - 0.6 - 0.25 * abs(s)) + n * 0.3 + u * s * w, config.fdm_pick(0.34, 0.5), config.fdm_pick(0.42, 0.62)), k=config.fdm_pick(0.05, 0.2))
    # turned-down collar
    L = Local(V(0, 0.8, 17.2), np.stack(frame(_n((0, -0.12, 1)), up=(0, 1.0, 0)), 1))

    def collar(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - L.c[0], Y - L.c[1], Z - L.c[2]
        th, r = np.arctan2(x, -y), np.hypot(x / 1.12, y)
        gap = (0.52 - np.abs(th)) * r  # open at the throat
        return smax((np.abs(r - 2.3 + 0.34 * z) - config.fdm_pick(0.42, 0.72)) * 0.85, np.maximum(np.maximum(z - 1.0, -0.9 - z), gap), 0.25)
    f.add(Func(collar, L.c - 3.6, L.c + 3.6), k=0.1)


# ------------------------------------------------------------------ arms
def arms(f):
    for sx, S, hand, axis, l1, l2, pole in ((-1, V(-3.0, 0.7, 15.9), BELL_HAND, BELL_D, 4.4, 4.7, (-1.0, 0.5, -0.3)),
                                            (1, V(3.0, 0.7, 15.9), SCROLL_HAND, SHEET.R[:, 0], 4.3, 4.4, (1.0, 0.1, -0.75))):
        E0, _ = two_bone(S, hand, l1, l2, pole)
        fo = _n(hand - E0)
        out = _n(-fo + (UP * 0.9 if sx > 0 else np.array([-0.2, 0.5, 0])))  # back of the hand continues the forearm
        out = _n(out - axis * (out @ axis))
        wrist = hand + out * 0.95 - fo * 0.55
        E, W = two_bone(S, wrist, l1, l2 - 0.8, pole)
        d, e = _n(W - E), _n(E - S)
        f.add(Union([Sphere(S, 1.75), Cone(S, E, 1.7, 1.35), Cone(E, W - d * 1.6, 1.35, 1.2)], 0.35), k=0.4)
        u = _n(np.cross(e, d))
        for t, r in ((0.6, 0.2), (1.2, 0.18), (1.8, 0.15)):  # creases in the crook of the elbow
            f.sub(Torus(S + (E - S) * (1 - 0.2 * t), _n(e + u * 0.25 + d * 0.3), 1.52, r), k=0.22)
        # deep turned-back cuff with braid and buttons
        a, b = W - d * 2.5, W - d * 0.75
        f.add(Disc(a, b, 1.75, 1.6, ease=0.25), k=0.06)
        f.add(Torus(a + d * 0.3, d, 1.7, config.fdm_pick(0.22, 0.3)), k=0.05)
        if not config.FDM:
            for g in (-0.55, 0.0, 0.55):
                m = _n(np.cross(d, u) * math.cos(g * 1.4) + u * math.sin(g * 1.4))
                for sg in (1, -1):
                    f.add(Sphere(a + d * 1.05 + m * sg * 1.66, 0.3), k=0.03)
        # lace at the wrist
        for i in range(config.fdm_pick(11, 7)):
            m = 2 * math.pi * i / config.fdm_pick(11, 7)
            p1, p2, _ = frame(d)
            r = p1 * math.cos(m) + p2 * math.sin(m)
            f.add(Cone(W - d * 1.0 + r * 0.7, W - d * 0.1 + r * 1.05, config.fdm_pick(0.36, 0.55), config.fdm_pick(0.3, 0.55)), k=config.fdm_pick(0.05, 0.3))
        f.add(Cone(W - d * 1.0, W + d * 0.35, 0.85, 0.75), k=0.15)
        f.apply_ops(grip_ops(hand, axis, out, 0.6, s=1.2, thumb_end=1, nails=False))


# ------------------------------------------------------------------ bell
def bell(f):
    D = BELL_D
    f.add(Cone(BELL_HAND - D * 1.3, BELL_HAND + D * 1.5, config.r_haft(0.55), 0.6), k=0.05)
    f.add(Sphere(BELL_HAND - D * 1.75, 0.82), k=0.06)
    c = BELL_HAND + D * 1.6
    L = Local(c, np.stack(frame(D), 1))
    LN = 4.3
    prof = PchipInterpolator([0, 0.35, 0.8, 1.8, 3.0, 3.8, LN], [0.7, 1.15, 1.42, 1.62, 1.88, 2.2, 2.45])
    t = config.fdm_pick(0.72, 0.95)

    def fn(X, Y, Z):
        x, y, z = to_local(L, X, Y, Z)
        r = np.sqrt(x * x + y * y)
        zz = np.clip(z, 0, LN)
        R = prof(zz)
        for z0 in (1.05, 3.45):
            R = R + 0.13 * np.clip(1.4 - np.abs(zz - z0) / 0.16, 0, 1)
        out = smax((r - R) * 0.9, np.maximum(-z, z - LN), 0.15)
        inn = np.maximum((r - (R - t)) * 0.9, config.fdm_pick(1.3, 2.0) - z)
        return smax(out, -inn, 0.3)
    f.add(Func(fn, c - 5.2, c + 5.2), k=0.04)
    f.add(Torus(c + D * (LN - 0.12), D, 2.42, config.fdm_pick(0.4, 0.58)), k=0.1)  # rolled lip
    s = L.R @ np.array([0.0, 1.0, 0.0])
    s = s if s[2] < 0 else -s  # the clapper falls to the low side of the lip
    q = c + D * (LN + 0.1) + s * 1.25
    f.add(Cone(c + D * 0.9, q, config.r_haft(0.42)), k=0.05)
    f.add(Sphere(q, 0.85), k=0.05)


# ------------------------------------------------------------------ scroll
def sheet_curve():
    """Side view of the scroll in its frame: (y, z) from the top roller to the roll lying in the street."""
    g = FLOOR + 0.35
    P = [(0.0, ROLL_Z - 0.2), (-0.5, 13.0), (-0.75, 10.6), (-0.35, 8.0), (-0.2, 5.4), (-0.65, 3.0), (-1.1, 1.5), (-1.75, g + 0.15), (-2.7, g + 0.05), (-3.6, g + 0.35)]
    return np.array([q[:2] for q in spline([(a, b, 0) for a, b in P], 5)])


def scroll(f):
    C = sheet_curve()
    seg = np.linalg.norm(np.diff(C, axis=0), axis=1)
    acc = np.concatenate([[0], np.cumsum(seg)])
    half = config.fdm_pick(0.47, 0.7)
    rng = np.random.default_rng(1720)
    pitch = config.fdm_pick(0.95, 1.5)
    nl = int(acc[-1] / pitch)
    ragged = rng.uniform(0.55, 1.0, nl + 2)
    gaps = rng.uniform(-1.3, 1.3, (nl + 2, 2))

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = to_local(SHEET, X, Y, Z)
        y, z = np.asarray(y), np.asarray(z)
        best = np.full(X.shape, 99.0)
        s = np.zeros(X.shape)
        for i in range(len(seg)):
            (ay, az), (by, bz) = C[i], C[i + 1]
            t = np.clip(((y - ay) * (by - ay) + (z - az) * (bz - az)) / seg[i] ** 2, 0, 1)
            d = np.hypot(y - ay - t * (by - ay), z - az - t * (bz - az))
            m = d < best
            best = np.where(m, d, best)
            s = np.where(m, acc[i] + t * seg[i], s)
        # lines of writing: grooves with word gaps and ragged ends; the first is a headline
        i = np.clip(np.floor(s / pitch).astype(int), 0, nl)
        v = s - (i + 0.5) * pitch
        end = -1.55 + 3.1 * ragged[i]
        ink = np.clip(1.5 - np.abs(v) / config.fdm_pick(0.17, 0.26), 0, 1) * np.clip((end - x) / 0.12, 0, 1) * np.clip((x + 1.55) / 0.12, 0, 1)
        for j in range(2):
            ink = ink * np.clip((np.abs(x - gaps[i, j]) - 0.14) / 0.1, 0, 1)
        ink = ink * (s > 1.4) * (s < acc[-1] - 0.8)
        edge = SHEET_W + 0.05 * np.sin(3.1 * s) + 0.04 * np.sin(7.3 * s + 1)
        return smax(best - half + 0.13 * ink, np.abs(x) - edge, 0.12)
    f.add(Func(fn, V(3.0, -9.8, -0.3), V(9.4, -3.2, 16.4)), k=0.05)
    # top roller with turned knobs; the loose end rolled up in the street
    zr = ROLL_Z
    f.add(Disc(SHEET.p((-SHEET_W, 0, zr)), SHEET.p((SHEET_W, 0, zr)), 0.85), k=0.05)
    f.add(Cone(SHEET.p((-SHEET_W - 2.0, 0, zr)), SHEET.p((SHEET_W + 0.5, 0, zr)), 0.55), k=0.05)
    f.add(Sphere(SHEET.p((SHEET_W + 0.75, 0, zr)), 0.75), k=0.05)
    f.add(Sphere(SHEET.p((-SHEET_W - 2.4, 0, zr)), 0.75), k=0.05)
    c = np.array([-3.65, FLOOR + 1.1])
    f.add(Disc(SHEET.p((-SHEET_W, c[0], c[1])), SHEET.p((SHEET_W, c[0], c[1])), 1.05), k=0.06)
    f.add(Cone(SHEET.p((-SHEET_W - 0.4, c[0], c[1])), SHEET.p((SHEET_W + 0.4, c[0], c[1])), 0.55), k=0.05)
    if not config.FDM:
        for sx in (-1, 1):  # the turns of the paper seen from the end
            f.sub(Torus(SHEET.p((sx * SHEET_W, c[0], c[1])), SHEET.R[:, 0], 0.78, 0.1), k=0.03)
    # wax seal on its ribbon, on the outer face near the top
    q = SHEET.p((0.9, -0.95, 12.2))
    n = -SHEET.R[:, 1]
    for sx in (-0.35, 0.4):
        f.add(Cone(q + n * -0.1, q + SHEET.R @ np.array([sx, 0.02, -1.5]), 0.36, config.fdm_pick(0.3, 0.42)), k=0.04)
    f.add(Ellipsoid(q, (0.82, 0.82, 0.5), np.stack(frame(n), 1)), k=0.04)


# ------------------------------------------------------------------ head, wig and hat
def head(f):
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(V(0.05, 0.6, 17.6), L.p((0, 0.3, -1.2)), 1.45, 1.35), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.1, ears=False)
    f.apply_ops(body)
    for sx in (-1, 1):  # full cheeks
        f.add(L.ell((sx * 1.08, -1.5, -0.75), (0.68, 0.62, 0.6)), k=0.25)
    f.add(L.ell((0, -1.05, -2.35), (1.35, 1.1, 0.62)), k=0.3)  # double chin
    # open mouth: jaw dropped, lips as a rim, tongue and upper teeth inside
    f.add(L.ell((0, -1.7, -1.75), (0.95, 0.75, 0.95)), k=0.25)
    f.sub(L.ell((0, -2.4, -1.72), (0.68, config.fdm_pick(1.0, 0.62), config.fdm_pick(0.72, 0.62))), k=config.fdm_pick(0.1, 0.2))
    lip = [L.p((0.78 * math.sin(a), -2.32 + 0.12 * math.cos(a) ** 2 + 0.25 * math.sin(a) ** 2, -1.72 + 0.8 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 25)]
    f.add(Tube(lip, [config.fdm_pick(0.2, 0.5)] * 25), k=0.08)
    if not config.FDM:
        f.add(L.ell((0, -1.75, -2.12), (0.42, 0.5, 0.24)), k=0.06)
        f.add(L.box((0, -1.98, -1.17), (0.45, 0.2, 0.17), 0.08), k=0.03)
    # eyes screwed half shut under raised brows
    for sx in (-1, 1):
        f.sub(L.ell((sx * 0.68, -2.12, 0.05), (0.48, 0.32, 0.3)), k=0.12)
        f.add(L.sphere((sx * 0.68, -1.86, 0.02), 0.36), k=0.03)
        if not config.FDM:
            f.add(L.ell((sx * 0.68, -2.02, 0.26), (0.47, 0.22, 0.13), rot_matrix(14, sx * 10, 0)), k=0.04)
            f.add(L.ell((sx * 0.68, -2.0, -0.26), (0.42, 0.18, 0.11)), k=0.05)
            f.sub(L.sphere((sx * 0.64, -2.2, 0.0), 0.12), k=0.02)
        Q = spline([L.p((sx * 0.3, -2.25, 0.9)), L.p((sx * 0.8, -2.12, 1.0)), L.p((sx * 1.35, -1.68, 0.5))], 4)
        f.add(Tube(Q, np.linspace(rf(0.27), rf(0.22), len(Q))), k=0.06)
        f.sub(L.cone((sx * 0.55, -2.35, -0.75), (sx * 1.0, -2.05, -1.5), 0.09), k=0.08)
    # bulbous nose
    f.add(L.cone((0, -2.1, 0.15), (0, -2.6, -0.5), 0.27, 0.42), k=0.12)
    f.add(L.sphere((0, -2.68, -0.6), 0.44), k=0.08)
    for sx in (-1, 1):
        f.add(L.sphere((sx * 0.36, -2.42, -0.68), 0.25), k=0.08)
    wig(f, L)
    hat(f, L)


def wig(f, L):
    f.add(L.ell((0, 0.6, 0.1), (2.05, 2.15, 2.0)), k=0.08)
    f.add(L.ell((0, 1.1, -1.0), (1.75, 1.5, 1.3)), k=0.2)
    for sx in (-1, 1):  # two rolls over each ear, spiral ends
        for z, r in ((-0.35, 0.66), (-1.5, 0.6)):
            a, b = L.p((sx * 2.05, -0.75, z)), L.p((sx * 1.95, 1.25, z - 0.1))
            f.add(Disc(a, b, r * HS, ease=0.2), k=0.05)
            if not config.FDM:
                n = _n(b - a)
                f.sub(Torus(a, n, 0.36 * HS, 0.1), k=0.05)
                for t in (0.3, 0.55, 0.8):  # bound hair
                    f.sub(Torus(a + (b - a) * t, n, r * HS + 0.03, 0.09), k=0.05)
    if not config.FDM:  # combed back
        for i in range(9):
            a = math.radians(105 + 150 * i / 8)
            P = [L.p((2.1 * math.sin(a) * math.sqrt(1 - (z / 2.4) ** 2) * (1 - 0.15 * (z < -0.8)), 0.65 - 2.2 * math.cos(a) * math.sqrt(1 - (z / 2.4) ** 2), z + 0.1)) for z in np.linspace(1.0, -1.7, 8)]
            f.sub(Tube(P, [0.11] * 8), k=0.08)
    # queue in a ribbon
    q = spline([L.p((0, 2.3, -1.3)), L.p((0.1, 3.5, -2.1)), L.p((0.35, 4.0, -3.5)), L.p((0.2, 4.2, -5.2))], 6)
    f.add(Tube(q, np.interp(np.linspace(0, 1, len(q)), [0, 0.25, 0.8, 1], [0.8, 0.62, 0.62, 0.4])), k=0.1)
    for i in (9, 12):
        f.add(Torus(q[i], _n(q[i + 1] - q[i]), 0.55, 0.22), k=0.05)
    k = q[4]
    n = L.R @ np.array([0, 1.0, 0.2])
    f.add(Sphere(k + n * 0.55, 0.52), k=0.05)
    for sx in (-1, 1):  # bow
        x = L.R[:, 0] * sx
        f.add(Ellipsoid(k + n * 0.5 + x * 1.0 + UP * 0.2, (0.85, config.fdm_pick(0.4, 0.6), config.fdm_pick(0.55, 0.65)), L.R @ rot_matrix(0, -sx * 20, 0)), k=0.05)
        f.add(Cone(k + n * 0.5, k + n * 0.75 + x * 0.75 - UP * 1.5, config.fdm_pick(0.36, 0.55), config.fdm_pick(0.34, 0.6)), k=config.fdm_pick(0.05, 0.2))


def hat(f, L0):
    """Tricorn: a low crown and a brim turned up on three sides, a corner over the nose."""
    L = Local(L0.p((0, 0.15, 1.15)), L0.R @ rot_matrix(-3, 0, 0), HS)
    f.add(L.ell((0, 0.2, 0.2), (2.05, 2.3, 1.85)), k=0.05)
    f.add(L.cone((0, 0.2, 0.1), (0, 0.2, 0.3), 2.0), k=0.1)
    t = config.fdm_pick(0.33, 0.5)

    def brim(X, Y, Z):
        x, y, z = to_local(L, X, Y, Z)
        x, y, z = x / HS, (y / HS - 0.15) / 1.08, z / HS
        r, th = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        c = ((1 + np.cos(3 * th)) / 2) ** 1.6  # 1 at the corners, 0 midway between them
        r0, z0 = 1.8, -0.15
        r1, z1 = 2.75 + 1.75 * c, 1.95 - 1.05 * c
        # the brim runs out, then up: two segments in the (r, z) half-plane
        rm, zm = 2.45 + 0.9 * c, 0.0 + 0.1 * c
        best, tip = None, np.hypot(r - r1, z - z1)
        for (ar, az), (br, bz) in (((r0, z0), (rm, zm)), ((rm, zm), (r1, z1))):
            dr, dz = br - ar, bz - az
            u = np.clip(((r - ar) * dr + (z - az) * dz) / (dr * dr + dz * dz), 0, 1)
            d = np.hypot(r - ar - u * dr, z - az - u * dz)
            best = d if best is None else np.minimum(best, d)
        return np.minimum(best - t, tip - t - config.fdm_pick(0.12, 0.1)) * HS * 0.8  # braid along the edge
    f.add(Func(brim, L.c - 5.8, L.c + 5.8), k=0.06)
    # cockade on the left turn-up, with a feather swept back along the brim
    a = math.radians(60)
    d = L.R @ np.array([math.sin(a), -math.cos(a), 0.05])
    c = L.p((2.95 * math.sin(a), 0.15 - 2.95 * math.cos(a), 1.15))
    P = spline([c, c + L.R @ np.array([0.45, 0.9, 1.2]), c + L.R @ np.array([0.7, 2.4, 2.2]), c + L.R @ np.array([0.5, 4.0, 2.4]), c + L.R @ np.array([0.3, 5.2, 1.7])], 7)
    w = np.interp(np.linspace(0, 1, len(P)), [0, 0.35, 0.8, 1], config.fdm_pick([0.4, 0.62, 0.7, 0.45], [0.6, 0.85, 0.95, 0.6]))
    f.add(Tube(P, w), k=0.06)
    for i in range(3, config.fdm_pick(len(P) - 1, 0)):  # barbs
        tn = _n(P[i + 1] - P[i])
        for s in (-1, 1):
            b = _n(tn * 0.9 + UP * s)
            f.add(Cone(P[i], P[i] + b * w[i] * 1.75, 0.34, config.fdm_pick(0.3, 0.42)), k=config.fdm_pick(0.05, 0.2))
    f.add(Ellipsoid(c + d * 0.1, (1.0, 1.0, 0.5), np.stack(frame(d), 1)), k=0.05)
    if not config.FDM:
        for i in range(10):
            p1, p2, _ = frame(d)
            m = p1 * math.cos(i * math.pi / 5) + p2 * math.sin(i * math.pi / 5)
            f.sub(Cone(c + d * 0.62 + m * 0.4, c + d * 0.4 + m * 1.1, 0.1), k=0.05)
    f.add(Sphere(c + d * 0.5, 0.42), k=0.04)


# ------------------------------------------------------------------ staff of office
def staff(f):
    a, b = V(-5.3, 5.55, 4.6), V(6.3, 2.95, 21.6)
    d = _n(b - a)
    f.add(Cone(a, b, config.r_haft(0.5)), k=0.05)
    f.add(Cone(a - d * 0.1, a + d * 1.2, 0.68), k=0.05)  # ferrule
    L = Local(b, np.stack(frame(d), 1))
    for z, r in ((-2.4, 0.78), (-0.4, 0.85), (0.4, 1.0)):
        f.add(Disc(L.p((0, 0, z - 0.25)), L.p((0, 0, z + 0.25)), r), k=0.04)
    f.add(L.cone((0, 0, -2.0), (0, 0, -0.6), 0.62, 0.72), k=0.05)
    # crown: a band with points round an orb
    f.add(L.sphere((0, 0, 1.55), 1.05), k=0.05)
    n = config.fdm_pick(6, 5)
    for i in range(n):
        m = 2 * math.pi * i / n
        o = np.array([math.cos(m), math.sin(m), 0])
        f.add(L.cone(o * 0.95 + (0, 0, 0.6), o * 1.3 + (0, 0, 1.9), config.fdm_pick(0.38, 0.58), config.fdm_pick(0.32, 0.56)), k=config.fdm_pick(0.05, 0.2))
    f.add(L.sphere((0, 0, 2.75), 0.5), k=0.12)
    # loop of the baldric that carries it
    for t in (0.43, 0.56):
        f.add(Torus(a + (b - a) * t, d, 0.55, 0.32), k=0.08)
        q = a + (b - a) * t
        f.add(Cone(q, V(float(CX(q[2] - H)) + q[0] * 0.75, float(CY(q[2] - H)) + 1.6, q[2] - H), 0.6), k=0.2)


# ------------------------------------------------------------------ base dressing
def cobbles(R_top):
    n2 = Noise2(0.7, 12)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        top = _voronoi_height(x, y, 2.7, 17, joint=1.0, relief=0.5) + 0.03 * n2(x, y)
        top = top - 0.6 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.2)), 0.0)]


POST = np.array([7.3, 5.3])
POST_H = 13.2


def post_ops():
    """Notice post: a square oak post with a little cap, nailed papers on every side."""
    L = Local(V(POST[0], POST[1], 0), rot_matrix(0, 2.5, 24))
    W = 1.25
    n1 = Noise2(0.5, 5)

    def post(X, Y, Z):  # grain runs up the post
        x, y, z = to_local(L, X, Y, Z)
        e = np.maximum(np.abs(x), np.abs(y))
        g = config.fdm_pick(0.07, 0.04) * n1(np.asarray(x) * 1.0 + np.asarray(y) * 1.7 + 0.12 * np.sin(z * 0.8), np.asarray(z) * 0.08)
        return smax(smax(np.abs(x) - W, np.abs(y) - W, 0.25) + g, np.maximum(z - POST_H, -0.6 - z), 0.1) * 0.95 + 0 * e
    ops = [("add", Func(post, V(POST[0] - 2.6, POST[1] - 2.6, -0.6), V(POST[0] + 2.8, POST[1] + 2.6, POST_H + 0.2)), 0.0),
           ("add", L.box((0, 0, POST_H + 0.1), (1.85, 1.85, 0.42), 0.12), 0.05), ("add", L.box((0, 0, POST_H + 0.7), (1.35, 1.35, 0.35), 0.15), 0.08)]
    for i, a in enumerate((0.5, 1.7, 3.0, 4.1, 5.3)):  # kerb stones packed round the foot
        q = V(POST[0] + 2.0 * math.cos(a), POST[1] + 2.0 * math.sin(a), 0.55)
        ops.append(("add", Ellipsoid(q, (0.95, 0.75, 0.75), rot_matrix(0, 0, math.degrees(a) + 90)), 0.08))
    th = config.fdm_pick(0.34, 0.78)
    # face (yaw), across, height, half width, half height, tilt
    for yaw, x, z, w, h, tilt in ((0, -0.1, 9.6, 1.1, 1.7, 5), (0, 0.15, 5.2, 1.0, 1.35, -7), (90, 0.05, 10.4, 1.05, 1.35, -5), (90, 0.0, 6.6, 1.15, 1.75, 4), (180, 0.0, 9.4, 1.15, 1.8, -4), (180, 0.1, 5.0, 0.95, 1.2, 8), (270, 0.0, 8.4, 1.1, 1.7, 5)):
        F = Local(L.p((0, 0, 0)), L.R @ rot_matrix(0, 0, yaw))
        c = F.p((x, -W - th * 0.45, z))
        M = Local(c, F.R @ rot_matrix(0, tilt, 0))

        def paper(X, Y, Z, M=M, w=w, h=h):
            u, v, s = to_local(M, X, Y, Z)
            u, v, s = np.broadcast_arrays(u, v, s)
            v = v + config.fdm_pick(0.55, 0.15) * np.clip((-s - h + 1.0 + 0.5 * u) / 1.3, 0, 1) ** 2  # lower corner curling off the post
            ln = np.abs(((s / config.fdm_pick(0.62, 1.2)) % 1) - 0.5) * config.fdm_pick(0.62, 1.2)
            ink = np.clip(1.4 - ln / config.fdm_pick(0.12, 0.18), 0, 1) * (np.abs(u + 0.12 * np.sin(5 * s)) < w - 0.32) * (np.abs(s + 0.25) < h - 0.5)
            return smax(np.abs(v) - th + 0.12 * ink * (v < 0), np.maximum(np.abs(u) - w, np.abs(s) - h), 0.08) * 0.9
        ops.append(("add", Func(paper, c - 2.4, c + 2.4), 0.03))
        ops.append(("add", M.sphere((0, -th * 0.9, h - 0.38), config.fdm_pick(0.3, 0.48)), 0.03))  # nail
    ops += pigeon_ops(Local(L.p((0, 0, POST_H + 1.0)), rot_matrix(0, 0, 38)))
    return ops


def pigeon_ops(L):
    """Pigeon crouched to take off, wings up; it faces -y of its frame."""
    ops = []
    for sx in (-1, 1):
        ops.append(("add", L.cone((sx * 0.5, 0.1, -0.1), (sx * 0.5, 0.3, 1.1), config.fdm_pick(0.42, 0.68)), 0.1))
        ops.append(("add", L.cone((sx * 0.55, -0.7, 0.05), (sx * 0.5, 0.2, 0.05), config.fdm_pick(0.32, 0.45)), 0.08))
    ops += [("add", L.ell((0, 0.2, 1.75), (1.0, 1.65, 1.0), rot_matrix(-22, 0, 0)), 0.15), ("add", L.ell((0, -0.75, 2.05), (0.88, 0.85, 0.95)), 0.25),
            ("add", L.cone((0, -0.95, 2.6), (0, -1.15, 3.45), 0.6, 0.52), 0.25), ("add", L.sphere((0, -1.3, 3.7), 0.66), 0.12),
            ("add", L.cone((0, -1.75, 3.65), (0, -2.4, 3.45), 0.36, config.fdm_pick(0.3, 0.54)), 0.08)]
    if not config.FDM:
        for sx in (-1, 1):
            ops.append(("add", L.sphere((sx * 0.55, -1.5, 3.85), 0.17), 0.03))
            ops.append(("sub", L.cone((sx * 0.7, -1.7, 2.75), (sx * 0.2, -1.95, 2.7), 0.08), 0.05))
    for i in range(5):  # tail fan
        a = (i - 2) * 0.24
        ops.append(("add", L.cone((0, 1.2, 1.35), (math.sin(a) * 2.1, 1.2 + math.cos(a) * 1.95, 0.95 + 0.05 * abs(i - 2)), config.fdm_pick(0.45, 0.6), config.fdm_pick(0.34, 0.68)), config.fdm_pick(0.08, 0.3)))
    n = config.fdm_pick(7, 4)
    for sx in (-1, 1):  # raised wing: an arm and a fan of flight feathers
        s, w = np.array([sx * 0.75, -0.35, 2.3]), np.array([sx * 1.75, -0.75, 3.9])
        ops.append(("add", L.cone(s, w, config.fdm_pick(0.55, 0.7), config.fdm_pick(0.45, 0.65)), 0.12))
        for i in range(n):
            t = i / (n - 1)
            o = s + (w - s) * min(1.0, 0.25 + 1.0 * t)
            e = _n(np.array([sx * (0.15 + 0.4 * t), 1.0 - 0.75 * t, 0.3 + 1.0 * t]))
            ops.append(("add", L.cone(o, o + e * (1.9 + 1.0 * t), config.fdm_pick(0.42, 0.65), config.fdm_pick(0.32, 0.7)), config.fdm_pick(0.06, 0.35)))
    return ops


def dog_ops():
    """A terrier sitting back to howl with the bell."""
    L = Local(V(-6.7, -5.2, FLOOR - 0.05), rot_matrix(0, 0, 22), 0.95)
    rf = config.fdm_pick
    ops = [("add", L.ell((0, 1.1, 1.5), (1.45, 1.6, 1.5)), 0.0),  # haunches
           ("add", L.cone((0, 0.9, 2.0), (0, -0.55, 4.0), 1.3, 1.15), 0.3),
           ("add", L.cone((0, -0.55, 4.0), (0, -0.7, 5.7), 1.05, 0.85), 0.3)]
    for sx in (-1, 1):
        ops += [("add", L.ell((sx * 1.15, 0.75, 1.15), (0.7, 1.25, 1.15), rot_matrix(20, 0, 0)), 0.15),
                ("add", L.cone((sx * 1.3, -0.55, 0.4), (sx * 1.25, 0.8, 0.45), rf(0.45, 0.58), rf(0.5, 0.62)), 0.12),
                ("add", L.cone((sx * 0.65, -0.9, 3.4), (sx * 0.7, -1.15, 0.5), rf(0.6, 0.68), rf(0.46, 0.62)), 0.15),
                ("add", L.ell((sx * 0.72, -1.45, 0.36), (rf(0.52, 0.65), 0.68, rf(0.38, 0.6))), 0.1)]
    # head thrown back, jaws open to the sky
    ops += [("add", L.sphere((0, -0.75, 6.15), 1.12), 0.2),
            ("add", L.cone((0, -1.2, 6.65), (0, -1.75, 8.55), rf(0.66, 0.72), rf(0.48, 0.62)), 0.2), ("add", L.sphere((0, -1.72, 8.75), rf(0.42, 0.55)), 0.05),
            ("add", L.cone((0, -1.55, 6.2), (0, -2.75, 7.45), rf(0.48, 0.65), rf(0.38, 0.6)), 0.12)]
    for sx in (-1, 1):
        ops.append(("add", L.cone((sx * 0.75, -0.15, 6.3), (sx * 1.25, 0.95, 5.0), rf(0.5, 0.62), rf(0.38, 0.6)), rf(0.08, 0.2)))  # ears laid back
        if not config.FDM:
            ops.append(("sub", L.sphere((sx * 0.62, -1.45, 7.0), 0.17), 0.05))
    # collar and tag
    ops.append(("add", Torus(L.p((0, -0.62, 5.0)), L.R @ _n((0, -0.1, 1)), 1.0, rf(0.26, 0.34)), 0.04))
    ops.append(("add", L.sphere((0, -1.75, 4.75), rf(0.36, 0.48)), 0.05))
    # upturned stump of a tail, wiry coat
    ops.append(("add", Tube([L.p(p) for p in ((0, 2.4, 1.0), (0.1, 3.2, 1.6), (0.15, 3.35, 2.6))], [rf(0.5, 0.62), rf(0.46, 0.6), rf(0.36, 0.58)]), 0.12))
    if not config.FDM:
        rng = np.random.default_rng(6)
        for i in range(46):
            z = rng.uniform(1.6, 5.4)
            a = rng.uniform(0, 2 * math.pi)
            cy = np.interp(z, [1.5, 2.0, 4.0, 5.7], [1.1, 0.9, -0.55, -0.7])
            r = np.interp(z, [1.5, 2.6, 4.0, 5.4], [1.5, 1.3, 1.12, 0.9])
            p = np.array([r * math.sin(a), cy + r * math.cos(a), z])
            if abs(z - 5.0) < 0.55:
                continue
            ops.append(("add", L.cone(p * (0.97, 1, 1), p + (0.12 * math.sin(a), 0.12 * math.cos(a) + 0.1, -0.75), 0.26, 0.17), 0.05))
    return ops


def finish(f, extra=None):
    X, Y, Z = f.grid()
    R, _, R_top = base_dims(META["diam"])
    rim = np.sqrt(X ** 2 + Y ** 2) - (R - 0.1 if extra is None else np.where(Z < H + 1.0, R_top - 0.1, R - 0.1))
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    return f.to_manifold()


def build(seed=1720):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 30.5), config.vox(0.12))
    legs(f)
    clothes(f)
    arms(f)
    head(f)
    staff(f)
    bell(f)
    scroll(f)
    m = finish(f)
    g = field_from_ops(cobbles(R_top) + post_ops() + dog_ops(), config.vox(0.12), pad=0.6)
    out = bevel_base(META["diam"]) + finish(g, True) + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat's crown above the base top."""
    return float(HEAD_C[2] - H + (1.15 + 2.05) * HS)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_crier.py",
#  "items": [
#   {"id": "detail:town_crier", "name": "Town Crier", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.6, "preview": "dnd-minis/previews/detail/town_crier.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cobblestones", "frogged coat", "howling dog", "pigeon", "powdered wig", "tricorn hat"],
#     "gear": ["handbell", "notice post", "scroll", "staff of office"],
#     "pose": ["crying the news, bell swung high, a long scroll unrolled to the ground"],
#     "race": ["human"],
#     "role": ["town crier"]}}
#  ]}
# ///
