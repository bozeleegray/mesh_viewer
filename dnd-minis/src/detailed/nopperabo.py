"""Nopperabo, Medium, 25 mm base: the faceless ghost of Japanese folklore, who appears to a lone night traveller as
an ordinary person. In Lafcadio Hearn's telling a man flees one to the lantern of a soba seller, who asks "was it
anything like this?", wipes his own face, and it is as smooth as an egg.

Detail pass (modelled from scratch; it was a plain column of a robe with a pin head):
- Soba seller: he stoops toward the traveller out of a stride, neck craned, and holds his lantern up beside a head with
  ears, a jaw and a shaved pate, but no face: only the shallow dents where the eyes should be. The face has come away
  in his other hand and hangs from the fingers like a wet cloth, eyes and mouth agape.
- Dress: a kimono wrapped left over right, its edge swinging open over the leading shin, with folds pulled from the
  hip; collar bands crossing over a bare chest, a sash knotted behind, square hanging sleeves, geta on bare feet.
- Hair: combed strands gathered to a tied topknot that folds forward over the pate.
- Base (flagstone): his night stall, a chest of drawers under a plank roof with a split curtain and a steaming pot;
  in front of him the bowl the traveller dropped, noodles spilling from it, the chopsticks, and a lost sandal.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.bean_nighe import Sleeve
from detailed.canine import _n, _smoothstep
from detailed.folk import Torus
from detailed.human import fist_ops
from detailed.loft import Loft, cord, no_specks

META = {"name": "Nopperabo", "diam": 25.0, "size": "M", "height": 22.0, "color": (200, 196, 184)}
TAGS = {"category": "monster", "race": "nopperabo", "creature_type": "fey", "role": "spirit",
        "weapons": [], "gear": ["kimono", "obi", "lantern", "geta"], "armor": "none",
        "features": ["faceless", "topknot", "lantern", "face in hand", "soba stall", "spilled noodles"],
        "pose": "stooping forward, lantern raised beside its blank head, its face hanging from the other hand"}
TOP = None
HEAD, HROT, HS = np.array([0.15, -2.75, 19.0]), rot_matrix(9, 9, 8), 1.16
SH = {-1: (-2.35, -0.6, 15.9), 1: (2.3, -0.75, 16.2)}
EL = {-1: (-5.0, -1.9, 13.6), 1: (5.2, -1.7, 14.2)}
WR = {-1: (-4.5, -5.2, 15.3), 1: (5.0, -3.9, 17.4)}
WAIST, HEM = 10.7, 2.7


def A(q, H):
    return np.asarray(q, float) + (0, 0, H)


def tube(pts, rs):
    """`cord`, never thinner than 1.05 mm on FDM."""
    return cord(pts, [config.fdm_pick(r, max(r, 0.53)) for r in rs])


# ------------------------------------------------------------------ the kimono
def skirt(H):
    """Wrapped skirt from the sash to the shins: the left panel lies over the right one, and its edge swings open over the
    leading right leg. Folds run from the left hip toward the hem."""
    zs = (2.7, 4.2, 6.2, 8.4, 10.0, 11.2)
    n1 = Noise3(1.7, 31)
    at = lambda Z, v: PchipInterpolator(zs, v)(np.clip(Z, 2.7, 11.2))  # noqa: E731

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z - H)
        x = X - at(Z, (-0.1, -0.1, -0.05, 0, 0, 0))
        y = Y - at(Z, (0.75, 0.75, 0.85, 1.0, 1.0, 0.75))
        th = np.arctan2(x, -y)
        a, b = at(Z, (3.0, 2.85, 2.75, 2.7, 2.35, 2.05)), at(Z, (2.95, 2.6, 2.25, 2.05, 1.85, 1.6))
        R = 1 / np.sqrt((np.sin(th) / a) ** 2 + (np.cos(th) / b) ** 2)
        lead = np.exp(-((th + 0.62) / 0.5) ** 2)  # leading thigh, knee and shin
        R = R + lead * at(Z, (1.0, 1.05, 1.0, 0.6, 0.15, 0))
        trail = np.exp(-((th - 2.5) / 0.5) ** 2)
        R = R + trail * at(Z, (0.9, 0.7, 0.4, 0.15, 0.1, 0))
        edge = at(Z, (0.12, -0.12, -0.34, -0.42, -0.4, -0.35))  # where the upper panel ends
        g = th - edge
        over = _smoothstep(-0.05, 0.05, g) * _smoothstep(2.6, 0.6, g)
        R = R + 0.42 * over
        R = R + 0.16 * np.exp(-((g - 0.13) / 0.09) ** 2) - 0.12 * np.exp(-((g - 0.3) / 0.06) ** 2)  # its hemmed border
        f = 7 * th + 0.55 * (Z - 2.7) + 1.1 * np.sin(2 * th) + 0.6 * n1(X, Y, Z * 0.4)
        amp = at(Z, (0.52, 0.48, 0.38, 0.27, 0.18, 0.1)) * (1 - 0.75 * lead) * _smoothstep(0.35, 0.7, np.abs(g))
        R = R + amp * (1.1 - 2 * np.sqrt(np.sin(0.5 * f) ** 2 + 0.07))
        hem = HEM + 0.45 * np.sin(th * 2 + 0.6) + 0.5 * np.exp(-(g / 0.35) ** 2)
        return 0.72 * np.maximum(np.hypot(x, y) - R, np.maximum(Z - 11.1, hem - Z))

    return Func(fn, (-4.9, -4.4, H + 1.6), (4.9, 5.4, H + 11.3))


def body_ops(H):
    n1 = Noise3(0.9, 5)

    def drape(X, Y, Z):  # blousing over the sash, pulled toward the raised arm
        z = Z - H
        th = np.arctan2(X, -(Y - 0.2))
        g = np.interp(z, (11.0, 12.2, 14.0, 16.0), (0.3, 0.27, 0.17, 0.03))
        return g * (2 * np.sqrt(np.sin(4.5 * th + 0.8 * np.sin(2 * th) + 0.35 * (z - 11) * np.sin(th) + 0.5 * n1(X, Y, Z * 0.4)) ** 2 + 0.05) - 1) + 0.05 * n1(X, Y, Z * 0.6)

    t = Loft([(*A((0, 0.75, 10.4), H), 2.05, 1.65, 1.6), (*A((0, 0.65, 11.7), H), 2.15, 1.75, 1.7), (*A((0, 0.25, 13.3), H), 2.3, 1.7, 1.75),
              (*A((0, -0.35, 14.9), H), 2.4, 1.55, 1.6), (*A((0, -0.75, 16.0), H), 1.95, 1.15, 1.15), (*A((0, -1.0, 16.6), H), 1.1, 0.85, 0.85)], (0, -1.0, 0), n=20)
    ops = [("add", skirt(H), 0.0), ("add", Displace(t, drape, 0.4), 0.12)]
    for s in (-1, 1):
        ops.append(("add", cord([A((s * 0.6, -0.55, 16.5), H), A((s * 1.6, -0.6, 16.3), H), A(SH[s], H)], [0.85, 0.95, 0.95]), 0.5))

    # craned neck, its two cords
    ops.append(("add", cord([A((0, -0.8, 15.9), H), A((0.02, -1.45, 17.0), H), A((0.08, -2.1, 18.1), H)], [1.0, 0.82, 0.85]), 0.3))
    for s in (-1, 1):
        ops.append(("add", cord([A((s * 0.2, -1.95, 16.0), H), A((s * 0.55, -2.15, 17.0), H), A((s * 0.95, -2.2, 18.1), H)], [0.15, 0.2, 0.18]), 0.15))
    return ops


def sash_ops(H):
    """Sash over the wrapped kimono, knotted behind."""
    def sash(X, Y, Z):  # flat band, two turns showing as steps
        z = Z - H - 10.9 - 0.06 * X - 0.1 * np.cos(np.arctan2(X, -(Y - 0.82)))
        x, y = X / 2.42, (Y - 0.76) / 2.2
        k = np.hypot(x, y)
        d = (k - 1) * 2.2 + 0.13 * np.exp(-((z + 0.28) / 0.09) ** 2) + 0.13 * np.exp(-((z - 0.42) / 0.09) ** 2) + 0.05 * np.sin(5 * np.arctan2(x, -y) + 2 * z)
        q = np.abs(z) - 0.95
        return np.minimum(np.maximum(d, q), 0) + np.hypot(np.maximum(d + 0.15, 0), np.maximum(q + 0.15, 0)) - 0.15 * ((d + 0.15 > 0) | (q + 0.15 > 0))

    ops = [("add", Func(sash, (-2.7, -1.5, H + 9.5), (2.7, 3.2, H + 12.3)), 0.04)]
    k = A((0.35, 2.95, 11.0), H)  # shell knot behind, one end up, one hanging
    ops += [("add", Ellipsoid(k, (0.75, 0.5, 0.62), rot_matrix(0, 25, 0)), 0.1),
            ("add", Loft([(*k, 0.36, 0.45, 0.45), (*(k + (0.95, 0.25, 0.75)), 0.38, 0.75, 0.75), (*(k + (1.7, 0.3, 1.0)), 0.38, 0.8, 0.8)], (-0.4, 0, 1.0), n=8, blade=True), 0.08),
            ("add", Loft([(*k, 0.36, 0.4, 0.4), (*(k + (-0.5, 0.35, -1.0)), 0.38, 0.6, 0.6), (*(k + (-0.75, 0.4, -2.6)), 0.38, 0.75, 0.75)], (1.0, 0, 0), n=8, blade=True), 0.08)]
    return ops


def collar(f, H):
    """V of bare chest between two crossing collar bands laid on the torso; f holds the body."""
    fp = config.fdm_pick
    out = []

    def on(x, z, off):  # point on the front of the chest
        o = A((x, 0.2 - 0.045 * (z - 11) ** 1.5, z), H)
        p = f.surface_point(o, (0.12 * x, -1.0, 0.1))
        return (p if p is not None else o + (0, -1.6, 0)) + (0, -off, 0)

    for s, off in ((-1, 0.0), (1, 0.16)):  # his left band lies on top
        pts = [A((-s * 0.15, 0.3, 16.95), H), A((s * 0.65, 0.2, 17.05), H), A((s * 1.05, -0.35, 17.1), H), A((s * 1.35, -1.35, 16.45), H)]
        run = ((1.12, 15.4, 0), (0.62, 14.2, 0), (0.0, 13.1, 0), (-0.7, 12.0, -0.25), (-1.05, 11.2, -0.55))  # sinks behind the sash
        pts += [on(s * x, z, off + o) for x, z, o in (run if s > 0 else run[:3])]  # the lower one ends under the upper panel
        out.append(("add", Loft([(*p, fp(0.24, 0.36), 0.5, 0.5) for p in pts], (s * 0.8, 0, 0.6), n=26, blade=True), 0.03))
    chest = [("sub", Loft([(*(on(0, 16.0, 0.35)), 0.5, 0.45, 0.45), (*(on(0, 15.0, 0.3)), 0.42, 0.4, 0.4), (*(on(0, 14.1, 0.25)), 0.1, 0.3, 0.3)], (0, -1.0, 0), n=8), 0.15)]
    return chest + out


def leg_ops(H):
    """Bare shins and feet on geta: the right one leads, the left heel is lifted."""
    ops = []
    for s, an, yaw, pitch in ((-1, (-1.75, -1.75, 2.6), -8, 0), (1, (1.25, 2.1, 2.95), 14, 10)):
        an = np.asarray(an, float)
        M = rot_matrix(pitch, 0, yaw)
        L = Local(A((an[0], an[1], an[2] - 1.1), H), M)
        ops += [("add", tube([A(an + (0.15 * -s, 0.9 if s < 0 else -0.6, 3.4), H), A(an + (0, 0.35, 1.4), H), L.p((0, 0.35, 0.8))], [0.7, 0.66, 0.55]), 0.1),
                ("add", L.ell((0, 0.45, 0.35), (0.58, 0.7, 0.5)), 0.3), ("add", L.ell((0, -0.75, 0.3), (0.62, 1.25, 0.42)), 0.3), ("add", L.cone((0, 0.3, 0.75), (0, -0.9, 0.42), 0.45, 0.36), 0.3)]
        for i in range(5):  # toes, the big one inside
            x = -s * (0.52 - 0.27 * i)
            ops.append(("add", L.ell((x, -1.75 + 0.1 * i, 0.22), (0.21 if i else 0.27, 0.34, 0.25)), 0.04))
        ops += [("add", L.box((0, -0.45, -0.28), (0.98, 2.05, config.fdm_pick(0.34, 0.5)), 0.12), 0.04)]  # geta: sole and two teeth
        for y in (-1.15, 0.65):
            ops.append(("add", L.box((0, y, -0.95), (0.9, config.fdm_pick(0.42, 0.56), 0.75), 0.06), 0.03))
        for x in (-1, 1):  # thong
            ops.append(("add", L.cone((-s * 0.26, -1.55, 0.42), (x * 0.72, -0.1, 0.22), config.fdm_pick(0.3, 0.45)), 0.04))
    return ops


# ------------------------------------------------------------------ arms
def finger(q, r):
    return cord(q, [r + 0.05] + [r + 0.03] * (len(q) - 2) + [r])


def arm_ops(H, s):
    """Sleeved arm with the square kimono sleeve hanging from it. Returns ops."""
    sh, el, wr = A(SH[s], H), A(EL[s], H), A(WR[s], H)
    d = _n(wr - el)
    fold = Noise3(0.8, 90 + s)
    ops = [("add", Sleeve(sh, el, 1.12, 1.0, 0.14, 1.2, 1.0 + s), 0.4), ("add", Sphere(el, 0.95), 0.25),
           ("add", tube([el, el * 0.5 + wr * 0.5, wr], [0.75, 0.7, 0.5]), 0.1)]
    if s < 0:  # forearm held out: the sleeve hangs from its whole length
        rows = [(-0.05, 0.85, 0.95, 1.3), (0.2, 0.95, 0.95, 3.3), (0.5, 1.0, 0.95, 3.9), (0.72, 1.0, 0.95, 4.0)]
        pt = lambda u, z=0.0: el * (1 - u) + wr * u - (0, 0, z)  # noqa: E731
        w_ = config.fdm_pick(0.85, 0.5)
        L = Loft([(*pt(u), a, b, c) for u, a, b, c in rows], (0, 0, 1.0), n=16, cap=0.22)
        mouth = Loft([(*pt(u, 0.1), a * w_, b * w_, c * (0.4 + 0.6 * w_)) for u, a, b, c in ((0.5, 0.25, 0.3, 1.6), (0.72, 0.42, 0.4, 2.9), (1.05, 0.46, 0.45, 3.1))], (0, 0, 1.0), n=12, cap=0.3)
        w = lambda X, Y, Z: 0.17 * np.sin(4.3 * ((X - el[0]) * d[0] + (Y - el[1]) * d[1]) + 0.3 * (Z - el[2]) + 1.3 * fold(X, Y, Z * 0.6)) * _smoothstep(el[2] + 0.4, el[2] - 1.2, Z)  # noqa: E731
        ops += [("add", Displace(L, w, 0.2), 0.15), ("sub", mouth, 0.1), ("add", tube([el + d * 0.4, wr], [0.66, 0.5]), 0.05)]
    else:  # forearm raised: the sleeve has slid to the elbow and hangs from there
        a = el * 0.5 + wr * 0.5
        L = Loft([(*a, 0.85, 0.82, 0.85), (*el, 1.1, 1.0, 1.05), (*(el + (0.15, 0.2, -1.5)), 1.45, 0.95, 0.95), (*(el + (0.2, 0.4, -3.1)), 1.7, 0.85, 0.85), (*(el + (0.2, 0.5, -4.1)), 1.75, 0.8, 0.8)], (1.0, 0.25, 0.1), n=18, cap=0.6)
        w = lambda X, Y, Z: 0.19 * np.sin(4.0 * (Y * 0.95 - X * 0.3) + 0.35 * (Z - el[2]) + 1.2 * fold(X, Y, Z * 0.5)) * _smoothstep(el[2] + 0.4, el[2] - 1.0, Z)  # noqa: E731
        ops.append(("add", Displace(L, w, 0.22), 0.2))
        ops.append(("add", Torus(a + d * 0.05, d, 0.74, 0.17), 0.3))  # rolled cuff
    return ops


def lantern_ops(H):
    """Paper lantern on a short stick in his raised left fist."""
    wr = A(WR[1], H)
    c = wr + _n(wr - A(EL[1], H)) * 0.95
    ax = _n((0.12, -1.0, 0.16))
    body, det = fist_ops(c, ax, (0.75, 0.1, 0.5), 0.86, 0.34)
    r = config.r_feature(0.34)
    tip = c + ax * 2.9
    ops = body + [("add", Cone(c - ax * 1.4, tip, r, r), 0.05)] + det
    lc = tip + (0, 0, -3.4)
    ops += [("add", Cone(tip, lc + (0, 0, 2.0), r, 1.3 * r), 0.15), ("add", Sphere(tip, r * 1.25), 0.05)]

    def paper(X, Y, Z):  # bellied paper over bamboo hoops
        t = (Z - lc[2]) / 1.9
        rr = np.hypot(X - lc[0], Y - lc[1])
        p = config.fdm_pick(0.56, 0.95)
        hoop = -0.13 * np.exp(-((((Z - lc[2]) / p) % 1.0 - 0.5) / 0.17) ** 2)  # paper drawn in between the hoops
        return 0.8 * np.maximum(rr - 1.62 * (1 - 0.42 * np.minimum(np.abs(t), 1.1) ** 2.6) - hoop, np.abs(Z - lc[2]) - 1.95)

    ops.append(("add", Func(paper, lc - (1.9, 1.9, 2.0), lc + (1.9, 1.9, 2.0)), 0.0))
    for z in (-2.05, 2.05):  # lacquered rims
        ops.append(("add", Func(lambda X, Y, Z, z=z: np.maximum(np.hypot(X - lc[0], Y - lc[1]) - 1.08, np.abs(Z - lc[2] - z) - 0.27), lc + (-1.1, -1.1, z - 0.3), lc + (1.1, 1.1, z + 0.3)), 0.03))
    return ops


def face_hand_ops(H):
    """Right hand drawn down off the head, the wiped-off face hanging from its fingers. Returns (hand, face)."""
    wr = A(WR[-1], H)
    d = _n((0.22, -1.0, -0.1))
    sd = _n(np.cross((0, 0, 1.0), d))  # toward his left: the thumb side
    up = np.cross(d, sd)
    r = config.fdm_pick(0.31, 0.5)
    hand = [("add", Ellipsoid(wr + d * 0.75, (0.72, 0.42, 0.95), np.stack([sd, up, d], 1)), 0.2), ("add", tube([wr - d * 0.4, wr + d * 0.4], [0.5, 0.5]), 0.2)]
    for i, L in enumerate((0.95, 1.05, 1.0, 0.84)):
        x = 0.4 * (1.5 - i)
        q = [wr + d * 0.8 + sd * x * 0.8 + up * 0.05, wr + d * 1.55 + sd * x + up * 0.2, wr + d * (1.6 + 0.75 * L) + sd * x * 1.1 - up * 0.12, wr + d * (1.65 + 0.85 * L) + sd * x * 1.1 - up * (0.4 + 0.5 * L)]
        hand.append(("add", finger(q, r), 0.05))
    hand.append(("add", finger([wr + d * 0.35 + sd * 0.4, wr + d * 0.9 + sd * 0.95 - up * 0.2, wr + d * 1.55 + sd * 0.95 - up * 0.5, wr + d * 2.0 + sd * 0.65 - up * 0.75], r + 0.02), 0.12))
    # the face: a slack mask, stretched long, bunched where the fingers pinch it
    M = rot_matrix(-4, 5, 10)
    c = wr + d * 1.95 - up * 2.95 + sd * 0.05
    P = Local(c, M, 1.12)
    face = [("add", P.ell((0, 0.1, 0), (1.3, 0.72, 1.85)), 0.0), ("sub", P.ell((0, 0.85, -0.1), (1.0, config.fdm_pick(0.72, 0.5), 1.5)), 0.1),
            ("add", P.ell((0, 0.05, 1.7), (0.85, 0.42, 0.75)), 0.4)]
    for x in (-0.5, 0.0, 0.5):  # pinched folds
        face.append(("add", P.cone((x * 0.7, -0.15, 2.35), (x * 1.3, -0.5, 1.2), 0.2, 0.13), 0.12))
    for s in (-1, 1):
        face += [("add", P.cone((s * 0.18, -0.62, 0.98), (s * 0.95, -0.36, 0.72), 0.17, 0.13), 0.14),  # sagging brow
                 ("sub", P.ell((s * 0.53, -0.62, 0.42), (0.33, 0.55, 0.2), rot_matrix(0, s * 16, 0)), 0.06),
                 ("add", P.cone((s * 0.62, -0.5, -0.02), (s * 0.66, -0.42, -0.6), 0.16, 0.1), 0.15),  # bag under the eye
                 ("sub", P.cone((s * 0.34, -0.72, -0.35), (s * 0.66, -0.5, -0.95), 0.07, 0.08), 0.1)]
    face += [("add", P.cone((0, -0.62, 0.65), (0, -0.82, -0.12), 0.15, 0.22), 0.14), ("add", P.ell((0, -0.76, -0.2), (0.36, 0.22, 0.15)), 0.1),
             ("add", P.ell((0.02, -0.42, -0.95), (0.56, 0.3, 0.52)), 0.12), ("sub", P.ell((0.02, -0.75, -0.95), (0.32, 0.6, 0.31)), 0.07)]
    if not config.FDM:
        face.append(("add", P.cone((-0.45, 0.05, -1.55), (-0.5, 0.05, -2.2), 0.32, 0.29), 0.2))  # it runs like wax
    face.append(("add", P.cone((0.3, 0.05, -1.6), (0.32, 0.05, -2.6), config.fdm_pick(0.36, 0.48), config.fdm_pick(0.3, 0.46)), 0.25))
    return hand, face


# ------------------------------------------------------------------ head
def head_ops(H):
    """A head with everything but a face. Local frame: faces -Y, z up, origin in the middle of the skull."""
    L = Local(A(HEAD, H), HROT, HS)
    ops = [("add", L.ell((0, 0.2, 0.45), (1.36, 1.58, 1.45)), 0), ("add", L.ell((0, -0.4, -0.65), (1.1, 1.12, 1.4)), 0.6), ("add", L.ell((0, -0.85, -1.7), (0.6, 0.55, 0.42)), 0.6)]
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 0.55, -1.95, 0.05), (0.5, 0.55, 0.42)), 0.45),  # the dent where an eye should be
                ("add", L.ell((s * 1.44, 0.05, -0.2), (config.fdm_pick(0.34, 0.38), 0.5, 0.72), rot_matrix(14, 0, s * 24)), 0.08), ("sub", L.ell((s * 1.7, -0.14, -0.1), (0.16, 0.2, 0.36), rot_matrix(14, 0, s * 24)), 0.06),
                ("add", L.ell((s * 1.38, -0.12, -0.8), (0.19, 0.24, 0.24)), 0.2)]
    e = _n((0, 0.75, 1.55))  # where the hair is gathered, from the middle of the skull

    def hair(X, Y, Z):
        q = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        x, y, z = (sum(q[k] * HROT[k, i] for k in range(3)) / HS for i in range(3))
        k0 = np.sqrt((x / 1.52) ** 2 + ((y - 0.3) / 1.68) ** 2 + ((z - 0.42) / 1.58) ** 2)
        py, pz = y - 0.3, z - 0.42
        ph = np.arctan2(x, e[1] * pz - e[2] * py)  # strands run round the skull from the knot
        off = np.hypot(x, e[1] * pz - e[2] * py)
        comb = 0.08 * np.sin(18 * ph) * _smoothstep(0.35, 0.8, off)
        d = (k0 - 1) * 1.5 + comb
        pate = 0.86 - np.sqrt(x ** 2 + (np.maximum(y - (-0.2), 0) * 0.85) ** 2)  # shaved from the brow to the knot
        pate = np.where(z > 0.2, pate, -1)
        brow = -(y + 0.62 - 1.15 * _smoothstep(0.75, 0.3, z))  # temple line, running back over and behind the ear
        nape = -1.25 - z
        return HS * 0.8 * np.maximum(np.maximum(d, pate), np.maximum(brow, nape))

    ops.append(("add", Func(hair, L.c - 2.6, L.c + 2.6), 0.04))
    ops += [("add", cord([L.p(q) for q in ((0, 1.05, 1.5), (0, 1.3, 2.1), (0, 1.05, 2.5), (0, 0.4, 2.3), (0, -0.35, 1.93))], [r * HS for r in (0.42, 0.36, 0.42, 0.45, 0.33)]), 0.1),
            ("add", cord([L.p((0.44 * math.cos(q), 1.27 + 0.42 * math.sin(q), 2.02 + 0.1 * math.sin(q))) for q in np.linspace(0, 2 * math.pi, 9)], [0.17] * 9), 0.03)]
    return ops


# ------------------------------------------------------------------ the stall and what was dropped
def stall_ops(H):
    fp = config.fdm_pick
    L = Local((-5.3, 5.6, H), rot_matrix(0, 0, -24))
    ops = [("add", L.box((0, 0, 0.1), (2.75, 1.9, 0.55), 0.08), 0), ("add", L.box((0, 0, 3.4), (2.5, 1.65, 3.3), 0.08), 0.0), ("add", L.box((0, 0, 6.75), (2.8, 1.95, 0.36), 0.08), 0.03)]
    for side in (-1, 1):  # drawers front and back
        for z, hh in ((1.7, fp(0.68, 0.6)), (3.65, fp(0.68, 0.6)), (5.45, fp(0.6, 0.55))):
            for x in ((-1.17, 1.17) if z < 5 else (0,)):
                w = fp(0.88, 0.8) if z < 5 else 2.05
                ops += [("sub", L.box((x, side * 1.75, z), (w, 0.3, hh), 0.05), 0.02), ("add", L.box((x, side * 1.45, z), (w - fp(0.2, 0.0), 0.3, hh - fp(0.2, 0.0)), 0.08), 0.02),
                        ("add", L.ell((x, side * 1.8, z), (0.32, 0.28, 0.28)), 0.05)]
    p = fp(0.36, 0.55)
    for x in (-1, 1):
        ops += [("add", L.box((x * 2.3, 0, 9.6), (p, p, 3.2), 0.06), 0.03), ("add", L.box((x * 2.3, 0, 12.5), (p, 1.7, p), 0.05), 0.04)]
        ops.append(("add", L.cone((x * 2.3, 1.1, 7.0), (x * 2.3, 0.1, 9.0), fp(0.3, 0.5)), 0.05))
    R = Local(L.p((0, 0, 13.1)), L.R @ rot_matrix(12, 0, 0))  # plank roof, sloping forward
    for i in range(5):
        ops.append(("add", R.box((-2.56 + 1.28 * i, 0, 0.04 * (i % 2)), (0.66, 2.5, 0.38), 0.07), 0.0))
    for y in (-1.6, 1.6):
        ops.append(("add", R.box((0, y, 0.45), (3.3, 0.3, 0.28), 0.08), 0.03))
    n = Noise3(0.9, 77)
    for i, x in enumerate((-1.15, 1.15)):  # split curtain under the front of the roof
        w = lambda X, Y, Z: 0.16 * np.sin(3.4 * (X - L.c[0]) + 0.8 * n(X, Y, Z))  # noqa: E731
        ops.append(("add", Displace(L.box((x, -1.25, 11.4 - 0.12 * i), (1.02, fp(0.44, 0.64), 1.35), 0.12), w, 0.2), 0.04))
    ops.append(("add", L.box((0, -1.25, 12.55), (2.7, 0.42, 0.36), 0.1), 0.05))
    # pot with its lid ajar on the counter, bowls stacked beside it
    ops += [("add", L.ell((0.95, 0.1, 7.75), (1.05, 1.05, 0.85)), 0.05), ("add", L.cone((0.95, 0.1, 8.42), (0.95, 0.1, 8.5), 0.85, 0.8), 0.05), ("add", L.sphere((0.95, 0.1, 9.35), 0.36), 0.1)]
    for i in range(3):
        ops.append(("add", L.ell((-1.05, -0.1, 7.35 + 0.42 * i), (0.82, 0.82, 0.32)), 0.02))
    return ops


def bowl(c, R, r):
    """Hollow soba bowl on its foot: outer, foot, hollow. Local z is the open side."""
    L = Local(c, R)
    t = config.fdm_pick(0.34, 0.55)

    def fn(X, Y, Z):
        q = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(q[k] * R[k, i] for k in range(3)) for i in range(3))
        rho = np.sqrt(x * x + y * y + z * z)
        return np.maximum(np.maximum(rho - r, r - 2 * t - rho), z)

    return [("add", Func(fn, np.asarray(c) - r, np.asarray(c) + r), 0.0), ("add", L.cone((0, 0, -r + 0.05), (0, 0, -r - 0.12), 0.75, 0.7), 0.05)]


def dropped_ops(H):
    fp = config.fdm_pick
    g = H + 0.3
    c = np.array([5.3, -5.6, H + 1.45])
    ops = bowl(c, rot_matrix(68, 0, -41), 1.75)
    o = _n((-0.62, -0.72, 0))
    rng = np.random.default_rng(8)
    sd = np.array([-o[1], o[0], 0])
    r = fp(0.31, 0.5)
    ops.append(("add", Ellipsoid(c + o * 0.5 + (0, 0, -1.0), (1.2, 0.9, 0.55)), 0.1))
    n = fp(8, 5)
    for i in range(n):  # noodles sliding out over the stones in loose waves
        x = 2 * i / (n - 1) - 1
        q = [c + sd * x * 0.7 + (0, 0, -0.55 + 0.5 * (1 - x * x)) - o * 0.5, c + sd * x * 0.95 + o * 0.7 + (0, 0, -0.75)]
        ph, L = rng.uniform(0, 6.28), rng.uniform(3.0, 4.6)
        for u in np.linspace(0, 1, 6):
            p = c + o * (1.4 + L * u) + sd * (x * (1.25 + 1.0 * u) + 0.42 * math.sin(ph + 5.5 * u))
            q.append(np.array([p[0], p[1], g + 0.1 + 0.2 * (i % 2) * (1 - u)]))
        ops.append(("add", cord(q, [r] * len(q)), 0.02))
    for a, b in (((7.6, -5.4), (9.9, -2.6)), ((8.2, -6.0), (10.3, -3.7))):  # chopsticks
        ops.append(("add", Cone((*a, g + 0.2), (*b, g + 0.2), fp(0.3, 0.52), fp(0.34, 0.52)), 0.02))
    L = Local((-6.0, -6.7, g + 0.25), rot_matrix(6, 0, -38))  # sandal the traveller ran out of
    ops += [("add", L.ell((0, 0.75, 0), (0.85, 1.25, 0.36)), 0), ("add", L.ell((0, -0.7, 0), (0.98, 1.3, 0.36)), 0.35)]
    for x in (-1, 1):
        ops.append(("add", cord([L.p((0, -1.2, 0.28)), L.p((x * 0.45, -0.5, 0.62)), L.p((x * 0.8, 0.35, 0.2))], [fp(0.33, 0.55)] * 3), 0.05))
    return ops


def build(seed=1212):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.2, -R - 0.2, H - 0.8), (R + 0.2, R + 0.2, H + 23.2), config.vox(0.08))
    new = lambda: Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)  # noqa: E731
    X, Y, Z = f.grid()
    f.apply_ops(stall_ops(H) + dropped_ops(H))
    g = new()  # the man
    g.apply_ops(body_ops(H))
    g.apply_ops(collar(g, H))
    g.apply_ops(sash_ops(H))
    f.d = np.minimum(f.d, g.d)
    del g
    hand, face = face_hand_ops(H)
    for ops in (leg_ops(H), head_ops(H), face):
        g = new()
        g.apply_ops(ops)
        f.d = np.minimum(f.d, g.d)
        del g
    f.apply_ops(arm_ops(H, -1) + arm_ops(H, 1))
    f.apply_ops(hand)
    f.apply_ops(lantern_ops(H))
    if config.FDM:
        f.d -= 0.08  # thicker all over
    r = np.hypot(X, Y)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(r - np.where(Z < H + 0.6, R_top - 0.25, R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-3] = 1e-3  # no surface exactly through a grid point
    TOP = float(HEAD[2] + 2.75 * HS)
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.006)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = no_specks(base + m, n=200)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Top of the topknot above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nopperabo.py",
#  "items": [
#   {"id": "detail:nopperabo", "name": "Nopperabo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/nopperabo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["face in hand", "faceless", "lantern", "soba stall", "spilled noodles", "topknot"],
#     "gear": ["geta", "kimono", "lantern", "obi"],
#     "origin": ["japanese"],
#     "pose": ["stooping forward, lantern raised beside its blank head, its face hanging from the other hand"],
#     "race": ["nopperabo"],
#     "role": ["spirit"]}}
#  ]}
# ///
