"""Executioner (#1733), Medium NPC, 25 mm base: the headsman waiting on his scaffold, both fists on the axe.

A big man, feet planted wide, stands square to the crowd and looks down at the block through the holes of his hood.
The great bearded axe rests head down on the boards between him and them. A raven on the block caws up at him.

Body: an elliptical torso profile with a gut (`Torso`) under modelled chest, back and shoulders. Hood: the draped head and
the cowl over the shoulders are one surface (`Cowl` is a solid of revolution with a rippled, ragged hem). Wide studded belt,
long split leather apron (`Apron`, a curved sheet hung from the belt), bracers, whetstone in a loop, coin purse.

Base: scaffold boards with nails and grain, the notched block with axe cuts, a wicker basket of straw, a post with a shackle
on a chain, a coiled noose.

Townsfolk NPC; the SRD has no executioner, so the base carries the Veteran stand-in (HP 58).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops
from detailed.biped import grad, rope_ops, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.ghoul import _frame, _Seg
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.orc_warrior import AxeBlade
from detailed.undead import Tube, spline

META = {"name": "Executioner", "diam": 25.0, "size": "M", "height": 26.6, "color": (120, 98, 92)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "executioner", "armor": "leather",
        "weapons": ["greataxe"], "gear": ["whetstone", "purse", "noose", "shackle"],
        "features": ["executioner's hood", "bare arms", "studded belt", "leather apron", "scaffold", "headsman's block",
                     "wicker basket", "raven"],
        "pose": "waiting on the scaffold, both hands on the axe, its head down between his boots"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
PL = 0.55  # top of the scaffold boards above the base top
CROWN = None
pick = config.fdm_pick


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(-0.3, 2.0, 11.2), rot_matrix(4, 0, 4))  # torso frame: origin between the hips
HEAD_R = rot_matrix(14, 4, 14)  # chin down, turned a little toward the block
HEAD_C = T.p((0.1, -1.0, 12.3))
HS = 1.08
HL = Local(HEAD_C, HEAD_R, HS)

# rows: z, half-width x, half-depth y, centre y
TORSO = np.array([(-2.4, 2.6, 2.3, 0.1), (-0.6, 3.1, 2.55, 0.0), (1.2, 3.25, 2.8, -0.3), (3.0, 3.25, 2.8, -0.35), (5.0, 3.6, 2.55, -0.1),
                  (6.8, 3.85, 2.4, 0.05), (8.2, 3.3, 2.0, 0.2), (9.3, 2.0, 1.7, 0.2), (10.2, 1.6, 1.5, 0.1)])


def profile(rows):
    f = [PchipInterpolator(rows[:, 0], rows[:, i]) for i in range(1, rows.shape[1])]
    return lambda z: [p(np.clip(z, rows[0, 0], rows[-1, 0])) for p in f]


TP = profile(TORSO)


def to_t(X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), T.c)]
    return (T.R[0, i] * d[0] + T.R[1, i] * d[1] + T.R[2, i] * d[2] for i in range(3))


def polar(x, y, rx, ry):
    """Angle from the front, radius, and the radius of the ellipse at that angle."""
    th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
    return th, r, 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)


def torso_d(X, Y, Z):
    x, y, z = to_t(X, Y, Z)
    rx, ry, cy = TP(z)
    _th, r, rc = polar(x, y - cy, rx, ry)
    return smax(0.85 * (r - rc), np.maximum(TORSO[0, 0] - z, z - TORSO[-1, 0]), 0.2)


# cowl over the shoulders: z, half-width, half-depth, centre y
COWL = np.array([(5.0, 6.3, 3.2, 0.1), (6.2, 6.2, 3.15, 0.1), (7.4, 5.85, 3.0, 0.1), (8.4, 4.9, 2.7, 0.05), (9.4, 3.0, 2.3, -0.05), (10.6, 2.05, 2.1, -0.35), (11.6, 1.9, 2.0, -0.7)])
CP = profile(COWL)


def cowl_d(X, Y, Z):
    x, y, z = to_t(X, Y, Z)
    rx, ry, cy = CP(z)
    th, r, _ = polar(x, y - cy, rx, ry)
    rc = ((np.abs(np.sin(th)) / rx) ** 2.7 + (np.abs(np.cos(th)) / ry) ** 2.7) ** (-1 / 2.7)  # square enough to cover the shoulders
    low = np.clip((10.2 - z) / 3.2, 0, 1)
    rc = rc + low * (0.24 * np.sin(9 * th + 0.8 * np.sin(2 * th)) + 0.1 * np.sin(17 * th + 1.0))
    # hem: a point on the breast, higher over the arms, ragged
    hem = 6.6 - 1.5 * np.exp(-(th / 0.5) ** 2) - 1.3 * np.exp(-((np.abs(th) - math.pi) / 0.65) ** 2) + 0.2 * np.sin(9 * th + 2) + pick(0.15, 0.0) * np.sin(23 * th)
    return smax(0.8 * (r - rc), np.maximum(0.85 * (hem - z), z - COWL[-1, 0]), pick(0.3, 0.55))


def on_torso(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=5.5)
    return q, (None if q is None else grad(f, q))


# ------------------------------------------------------------------ legs
LEGS = {-1: (T.p((-1.6, 0, -0.2)), V(-3.7, 0.2, 6.9), V(-4.0, 1.7, PL + 2.05), rot_matrix(0, 0, -24)),
        1: (T.p((1.6, 0, -0.2)), V(3.1, 0.4, 6.9), V(3.5, 2.3, PL + 2.05), rot_matrix(0, 0, 30))}


def legs(f):
    """Baggy breeches tucked into tall, turned-down boots."""
    for hip, knee, ankle, R in LEGS.values():
        L = Local(ankle, R, 1.08)
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = -L.R[:, 1]
        f.add(_Seg(hip, knee, fr, [(0, 2.1, 2.1, 0), (0.35, 2.0, 2.1, 0.12), (0.75, 1.75, 1.75, 0.05), (1, 1.6, 1.6, 0)]), k=0.6)
        f.add(_Seg(knee, ankle, fr, [(0, 1.6, 1.6, 0), (0.2, 1.72, 1.75, 0), (0.42, 1.55, 1.55, -0.1), (0.6, 1.3, 1.35, -0.1), (1, 1.1, 1.15, 0)]), k=0.35)
        u = _n(np.cross(fr, sh))
        for c, ax, t0, sg, rr in ((knee, sh, 0.5, 1, 0.36), (knee, sh, 1.1, -1, 0.36), (knee, th, -0.8, 1, 0.34), (knee, th, -1.0, -1, 0.38), (knee, th, -2.1, -1, 0.34), (knee, th, -2.2, 1, 0.3)):
            aa = np.linspace(-1.3, 1.3, 11)
            fold_path(f, [c + ax * (t0 + 0.32 * a * a * (1 if t0 > 0 else -1) + 0.15 * a) for a in aa], [fr * sg * math.cos(a) + u * math.sin(a) for a in aa],
                      rr, rr * 0.55, 0.22, t_max=3.2)
        top = knee + sh * float(np.linalg.norm(ankle - knee)) * 0.45
        f.add(Union([Cone(top + sh * 0.3, L.p((0, 0.05, -0.6)), 1.5, 1.2), L.ell((0, -1.15, -1.1), (1.15, 1.9, 0.95)),
                     L.ell((0, -2.3, -1.2), (1.15, 1.15, 0.8)), L.ell((0, 0.45, -1.15), (1.03, 1.05, 0.95))], 0.4), k=0.06)
        f.add(Disc(top - sh * 0.35, top + sh * 0.85, 1.78, 1.98, 0.28), k=0.05)
        e = pick(0.28, 0.45)
        f.add(Union([Disc(L.p((0, y, -1.88 - e)), L.p((0, y, -1.88 + e)), q * 1.08, None, 0.12) for y, q in ((-2.3, 1.22), (-1.8, 1.26), (-1.3, 1.22), (-0.8, 1.1), (-0.2, 1.04), (0.45, 1.08))], 0.15), k=0.05)
        for t0, sg, rr in ((-0.7, 1, 0.3), (-1.35, 1, 0.26), (-1.1, -1, 0.26)):
            aa = np.linspace(-1.3, 1.3, 11)
            fold_path(f, [ankle + sh * (t0 + 0.2 * a * a) for a in aa], [fr * sg * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.18, t_max=2.8)
        # instep strap with a buckle
        f.add(Tube([L.p((1.22 * math.sin(a), -0.85 - 0.65 * math.cos(a), -0.45 - 0.6 * abs(math.sin(a)))) for a in np.linspace(-1.5, 1.5, 11)], [pick(0.3, 0.4)] * 11), k=0.06)
        if not config.FDM:
            for s in (-1, 1):
                f.add(L.box((s * 1.18, -0.95, -0.95), (0.2, 0.42, 0.42), 0.12), k=0.05)


# ------------------------------------------------------------------ torso, belt, apron
def body(f):
    lo = T.p((0, 0, 4)) - 8.5
    f.add(Func(torso_d, lo, lo + 17), k=0.4)
    e = lambda c, r, R=np.eye(3): Ellipsoid(T.p(c), r, T.R @ R)  # noqa: E731
    for s in (-1, 1):
        f.add(e((s * 1.75, -1.75, 5.7), (1.8, 0.95, 1.25), rot_matrix(6, -s * 10, 0)), k=0.25)  # pectorals
        f.add(e((s * 2.75, 0.8, 4.8), (1.0, 1.5, 2.4), rot_matrix(0, -s * 12, 0)), k=0.5)  # lats
        f.add(e((s * 1.5, 1.95, 6.0), (1.4, 0.7, 1.7), rot_matrix(0, s * 16, 0)), k=0.35)  # shoulder blades
        if not config.FDM:
            f.sub(e((s * 1.95, -2.75, 5.35), (0.3, 0.2, 0.3)), k=0.08)
            f.add(e((s * 1.95, -2.62, 5.35), (0.17, 0.17, 0.17)), k=0.05)
    f.sub(Tube([T.p((0, 2.6, z)) for z in (1.5, 3.5, 6.0)], [0.35, 0.3, 0.25]), k=0.35)  # spine
    for z, w in ((3.9, 2.3), (1.9, 2.4)):  # folds over and under the gut
        aa = np.linspace(-0.95, 0.95, 13)
        fold_path(f, [T.p((0, 0, z + 0.25 * math.cos(2 * a))) for a in aa], [T.R @ np.array([math.sin(a), -math.cos(a), 0]) for a in aa], 0.26, 0.14, 0.2, t_max=5)
    if not config.FDM:  # old lash scars across the back
        for z0, z1, a0, a1 in ((2.4, 4.0, 150, 196), (3.4, 5.0, 160, 215), (4.4, 2.6, 150, 205)):
            tt = np.linspace(0, 1, 12)
            fold_path(f, [T.p((0, 0, z0 + (z1 - z0) * t)) for t in tt], [T.R @ np.array([math.sin(math.radians(a0 + (a1 - a0) * t)), -math.cos(math.radians(a0 + (a1 - a0) * t)), 0]) for t in tt],
                      0.17, 0.1, 0.08, op="add", out=-0.08, t_max=5)


def apron_d(X, Y, Z):
    """Leather apron hung from the belt: a sheet round the front, slit to one side, its hem worn into scallops."""
    x, y, z = to_t(X, Y, Z)
    dep = np.clip(1.4 - z, 0, 12)
    rx, ry = 3.35 + 0.13 * dep, 3.05 + 0.03 * dep
    th, r, rc = polar(x, y + 0.2, rx, ry)
    rip = np.clip(dep / 4, 0, 1)
    rc = rc + rip * (0.3 * np.sin(5.2 * th + 0.5) + 0.12 * np.sin(11 * th))
    hem = -6.9 + 0.3 * np.sin(4 * th + 1) + 0.18 * np.sin(13 * th)
    side = (np.abs(th) - 1.12 + 0.05 * np.sin(2.1 * z)) * rc
    # the sheet is solid to the legs near the belt, a free sheet below
    t = pick(0.42, 0.75)
    sheet = np.maximum(r - rc - t, rc - t - 0.5 - r)
    slit = 0.16 + 0.05 * np.clip(-z - 1.5, 0, 6) - np.abs((th - 0.42) * rc)
    d = smax(0.8 * sheet, np.maximum(np.maximum(hem - z, z - 1.4), side), 0.18)
    if config.FDM:
        return d
    return smax(d, np.where(z < -1.5, slit, slit - (z + 1.5)), 0.1)


def belt(f):
    f.add(Func(apron_d, T.p((0, -1.5, -2.8)) - 6.5, T.p((0, -1.5, -2.8)) + 6.5), k=0.06)
    ring = [on_torso(f, a, 0.75) for a in np.linspace(0, 360, 41)]
    ring = [(q + n * 0.02, _n(n - T.R[:, 2] * (n @ T.R[:, 2]))) for q, n in ring if q is not None]
    strap(f, ring, 2.0, pick(0.5, 0.62), k=0.06)
    for z in (-0.2, 1.7):  # rolled edges
        f.add(Tube([q + n * 0.33 + T.R[:, 2] * (z - 0.75) for q, n in ring], [pick(0.25, 0.42)] * len(ring)), k=pick(0.06, 0.15))
    for i, (q, n) in enumerate(ring[:-1]):
        if 2 < i < 38 and i % 2 == 0:
            f.add(Sphere(q + n * 0.4, pick(0.34, 0.5)), k=0.04)
    q, n = ring[0]
    B = Local(q + n * 0.35, np.stack([_n(np.cross(n, T.R[:, 2])), n, T.R[:, 2]], 1))
    f.add(B.box((0, 0, 0), (1.35, pick(0.42, 0.55), 1.3), 0.22), k=0.05)
    f.sub(B.box((0, 0.6, 0), (0.95, 0.4, 0.9), 0.15), k=0.04)
    # a small skull on the buckle
    f.add(B.ell((0, 0.2, 0.18), (0.62, pick(0.5, 0.55), 0.56)), k=0.04)
    f.add(B.ell((0, 0.2, -0.42), (0.36, pick(0.42, 0.5), 0.34)), k=0.06)
    for s in (-1, 1):
        f.sub(B.sphere((s * 0.26, 0.72, 0.12), pick(0.19, 0.2)), k=0.03)
    # whetstone in a loop on the right hip
    q, n = on_torso(f, -88, 0.1)
    K = Local(q + n * 0.1, np.stack(frame(_n(T.R @ np.array([-0.1, -0.1, -1.0])), up=n), 1))
    f.add(K.box((0, 0.05, 1.0), (0.72, 0.62, 2.2), 0.22), k=0.06)
    f.sub(K.ell((0, 0.95, 1.9), (1.2, 0.42, 1.0)), k=0.1)  # worn hollow
    f.add(K.box((0, 0.05, -0.1), (0.95, 0.85, pick(0.4, 0.5)), 0.2), k=0.05)
    # purse on the left hip: his fee
    q, n = on_torso(f, 78, -0.4)
    P = Local(q + n * 0.35, np.stack(frame(UP, up=n), 1))
    f.add(Union([P.ell((0, 0, -1.3), (1.0, 0.85, 1.05)), P.cone((0, 0, -0.5), (0, 0, 0.1), 0.6, 0.5)], 0.3), k=0.08)
    f.add(Torus(P.p((0, 0, -0.35)), UP, 0.55, pick(0.24, 0.32)), k=0.05)
    f.add(P.ell((0, 0, 0.15), (0.75, 0.6, 0.36)), k=0.1)


# ------------------------------------------------------------------ axe and arms
AXD = _n(np.array([0.02, 0.05, -1.0]))  # along the haft, toward the head
EYE = V(0.35, -5.3, PL + 4.0)
FIST = {-1: EYE - AXD * 11.6, 1: EYE - AXD * 8.7}


def axe(f):
    rh = config.r_haft(0.55)
    out = _n(np.array([-1.0, -0.12, 0]) - AXD * (np.array([-1.0, -0.12, 0]) @ AXD))
    nrm = np.cross(AXD, out)
    M = np.stack([out, nrm, AXD], 1)
    M = M if np.linalg.det(M) > 0 else np.stack([out, -nrm, AXD], 1)
    butt = EYE - AXD * 13.9
    f.add(Tube([butt, EYE + AXD * 2.0], [rh, rh * 1.1]), k=0.03)
    # pommel: an iron ball on a collar
    f.add(Disc(butt + AXD * 0.5, butt + AXD * 0.05, 0.9, 0.95, 0.12), k=0.04)
    f.add(Sphere(butt - AXD * 0.45, 0.85), k=0.06)
    for t in np.arange(2.2, 6.6, pick(0.5, 0.85)):  # corded grip below the fists
        f.add(Torus(EYE - AXD * t, _n(AXD + 0.2 * out), rh + 0.03, pick(0.19, 0.28)), k=0.05)
    f.add(Local(EYE, M).box((0.05, 0, 0), (1.05, 0.95, 1.5), 0.3), k=0.1)
    for z in (-1.5, 1.5):
        f.add(Local(EYE + AXD * z, M).box((0.05, 0, 0), (1.2, 1.1, pick(0.27, 0.42)), 0.14), k=0.05)
    f.add(Local(EYE - out * 1.5, M).box((0, 0, 0), (0.7, 0.72, 0.95), 0.25), k=0.1)  # poll
    f.add(Local(EYE - out * 2.15, M).box((0, 0, 0), (0.3, 0.9, 1.15), 0.18), k=0.06)
    f.add(Cone(EYE + AXD * 1.5, V(EYE[0] - AXD[0], EYE[1], PL - 0.1), 0.62, 0.45), k=0.1)
    # a broad headsman's blade, its beard reaching up the haft
    edge = [(3.75, 4.3), (3.0, 5.35), (1.8, 6.1), (0.3, 6.5), (-1.4, 6.55), (-3.0, 6.2), (-4.5, 5.4), (-5.6, 4.2)]
    prof = [(1.25, 0.4), (1.4, 1.7), (2.3, 2.9)] + edge + [(-4.4, 3.5), (-3.0, 2.75), (-1.8, 1.75), (-1.25, 0.4)]
    f.add(AxeBlade(EYE, AXD, out, nrm, prof, pick(1.5, 1.8), pick(1.05, 1.35), 3.4, pick(0.6, 1.0), 0.22, 33), k=0.12)
    for a, b, r in ((1.2, 6.25, 0.28), (-0.8, 6.6, 0.18), (-3.4, 6.05, 0.3)):  # nicks
        f.sub(Sphere(EYE + AXD * a + out * (b + 0.1), r), k=0.03)
    # a cross pierced through the cheek
    c = EYE + out * 3.6 + AXD * -0.6
    w = pick(0.24, 0.3)
    X = Local(c, M)
    f.sub(X.box((0, 0, 0.1), (w, 1.5, 1.05), 0.08), k=0.03)
    f.sub(X.box((0, 0, 0.35), (0.72, 1.5, w), 0.08), k=0.03)
    if not config.FDM:
        for s in (-1, 1):
            q = [EYE + AXD * (a * 0.8 - 0.1) + out * (b - 1.15) + nrm * s * 0.55 for a, b in edge]
            f.sub(Tube(spline(q, 3), [0.14] * (3 * (len(q) - 1) + 1)), k=0.03)


def arms(f):
    rh = config.r_haft(0.55)
    for s, pole in ((-1, (-1.0, 0.25, -0.35)), (1, (1.0, 0.3, -0.5))):
        hand = FIST[s]
        S = T.p((s * 4.0, 0.15, 7.3))
        E, W = two_bone(S, hand + np.array([s * 0.9, 0.9, 0.0]), 5.2, 4.9, pole)
        ua, fa = _n(E - S), _n(W - E)
        inn = _n(fa - ua)
        f.add(_Seg(S, E, inn, [(0, 1.45, 1.5, 0), (0.28, 1.3, 1.4, 0.02), (0.55, 1.2, 1.45, 0.12), (0.82, 0.98, 1.05, 0.02), (1, 0.98, 0.95, -0.05)]), k=0.45)
        lat = _n(np.array([s, 0, 0.5]) - ua * (np.array([s, 0, 0.5]) @ ua))
        f.add(Ellipsoid(S + ua * 0.7 + lat * 0.4, (1.45, 1.35, 1.95), _frame(ua, lat)), k=0.25)  # deltoid
        f.add(Ellipsoid(S + ua * 2.4 - inn * 0.6, (0.85, 0.75, 1.6), _frame(ua, inn)), k=0.22)  # triceps
        f.add(Ellipsoid(S + ua * 2.95 + inn * 0.55, (0.85, 0.8, 1.4), _frame(ua, inn)), k=0.18)  # biceps
        f.add(_Seg(E, W, inn, [(0, 0.98, 0.95, 0), (0.25, 1.25, 1.15, 0.1), (0.55, 1.02, 0.92, 0.03), (0.85, 0.75, 0.7, 0), (1, 0.75, 0.68, 0)]), k=0.3)
        f.add(Ellipsoid(E - inn * 0.65, (0.42, 0.34, 0.48), _frame(_n(ua + fa), inn)), k=0.2)
        # leather bracer: rolled ends, laced along the outside
        L = float(np.linalg.norm(W - E))
        f.add(_Seg(E + fa * L * 0.4, E + fa * L * 0.9, inn, [(0, 1.3, 1.2, 0.04), (0.5, 1.1, 1.02, 0.03), (1, 0.98, 0.92, 0)]), k=0.05)
        for t, r in ((0.4, 1.22), (0.9, 0.95)):
            f.add(Torus(E + fa * L * t + inn * 0.03, fa, r, pick(0.25, 0.36)), k=0.05)
        if not config.FDM:
            sd = np.cross(fa, lat)
            for i in range(4):
                p0 = E + fa * L * (0.49 + 0.1 * i)
                ps = [f.surface_point(p0 + fa * 0.12 * g, lat + sd * 0.42 * g, t_max=2.5) for g in (-1, 0, 1)]
                if all(p is not None for p in ps):
                    f.add(Tube(ps, [0.17] * 3), k=0.04)
        f.add(Cone(W, hand + _n(W - hand) * 0.7, 0.72, 0.74), k=0.15)
        f.apply_ops(grip_ops(hand, -AXD, _n(W - hand), rh * 1.05, s=1.32))


# ------------------------------------------------------------------ hood
def hood(f):
    global CROWN
    L = HL
    f.add(Func(cowl_d, T.p((0, 0, 8.4)) - 7, T.p((0, 0, 8.4)) + 7), k=0.05)
    f.add(Union([L.ell((0, 0.15, 0.7), (2.0, 2.3, 2.1)), L.ell((0, -0.45, -0.95), (1.65, 1.75, 1.95)), L.cone((0, 0.2, -1.0), (0, 0.6, -2.6), 1.75, 1.95),
                 L.cone((0, 0.7, 2.2), (0.1, 1.7, 2.9), 1.1, 0.5)], 0.7), k=0.6)
    f.add(L.ell((0, -2.15, -0.5), (0.42, 0.5, 0.75), rot_matrix(-12, 0, 0)), k=0.4)  # nose under the cloth
    f.add(L.ell((0, -2.0, -2.0), (0.75, 0.4, 0.5)), k=0.4)  # chin
    f.sub(L.ell((0, -2.35, -1.4), (0.75, 0.25, 0.2)), k=0.3)  # cloth sucked in at the mouth
    for s in (-1, 1):
        f.add(Tube(spline([L.p((s * 0.2, -2.15, 0.62)), L.p((s * 0.85, -1.95, 0.95)), L.p((s * 1.5, -1.5, 1.0))], 4), [0.3] * 9), k=0.35)  # brow under the cloth
        # eye hole: cut right through the cloth, its edge turned and stitched, the eye deep in the dark behind it
        hole = rot_matrix(0, -s * 17, s * 20)
        E = Local(L.p((s * 0.84, -2.0, 0.08)), HEAD_R @ hole, HS)
        rim = [E.p((0.74 * math.cos(a), 0, 0.5 * math.sin(a))) for a in np.linspace(0, 2 * math.pi, 17)]
        rim = [f.surface_point(q + HEAD_R @ np.array([0, 1.2, 0]), HEAD_R @ np.array([0, -1.0, 0]), t_max=2.6) for q in rim]
        f.sub(E.ell((0, -0.1, 0), (0.66, pick(1.0, 0.8), pick(0.42, 0.44))), k=0.04)
        if not config.FDM:
            if all(q is not None for q in rim):
                f.add(Tube(rim, [0.18] * 17), k=0.08)
            f.add(E.ell((-s * 0.06, 0.5, -0.02), (0.4, 0.4, 0.4)), k=0.02)
        # creases: from the brow round the skull, from the jaw into the cowl
        for z0, z1, r in ((-0.1, 0.6, 0.24), (-1.0, -0.3, 0.26), (-1.9, -1.5, 0.28)):
            tt = np.linspace(0, 1, 11)
            fold_path(f, [L.p((0, 0, z0 + (z1 - z0) * t)) for t in tt], [HEAD_R @ np.array([s * math.sin(1.05 + 1.7 * t), -math.cos(1.05 + 1.7 * t), 0]) for t in tt], r * 0.6, r, 0.2, t_max=4)
    # seam over the crown with stitches
    ang = np.linspace(-0.1, 1.15, pick(9, 7))
    P = [f.surface_point(L.p((0, 0.2, 0.7)), HEAD_R @ np.array([0, -math.cos(a + 0.55), math.sin(a + 0.55)]), t_max=5) for a in ang]
    P = [p for p in P if p is not None]
    f.add(Tube(P, [pick(0.2, 0.3)] * len(P)), k=0.1)
    if not config.FDM:
        for i in range(1, len(P) - 1):
            f.add(Cone(P[i] - HEAD_R[:, 0] * 0.4, P[i] + HEAD_R[:, 0] * 0.4, 0.15), k=0.04)
    # cord round the neck, knotted at the side
    n = _n(HEAD_R[:, 2] + T.R[:, 2])
    c = (L.p((0, 0.25, -2.3)) + T.p((0, -0.1, 10.0))) / 2
    u, v, _ = frame(n)
    ring = [f.surface_point(c, u * math.cos(a) + v * math.sin(a), t_max=4.0) for a in np.linspace(0, 2 * math.pi, 33)]
    if all(p is not None for p in ring):
        f.add(Tube(ring, [pick(0.3, 0.42)] * len(ring)), k=0.06)
    CROWN = float(L.p((0, 0.5, 2.9))[2] - H)


# ------------------------------------------------------------------ scaffold, block, basket, post, noose
BLOCK = V(7.0, -3.6, PL)
BASKET = V(4.0, -9.1, PL)
BF = _n(np.array([BASKET[0] - BLOCK[0], BASKET[1] - BLOCK[1], 0]))  # the neck lies toward the basket


def planks(R_top, seed):
    """Boards running left to right, each with its own warp, grain, knots and a gap to the next."""
    n1, n2 = Noise2(0.55, seed), Noise2(2.6, seed + 1)
    rng = np.random.default_rng(seed)
    pitch, a = 3.35, math.radians(7)
    off = rng.uniform(-0.1, 0.1, 12)
    ends = rng.uniform(-6, 6, 12)

    def fn(X, Y, Z):
        x, y = X * math.cos(a) + Y * math.sin(a), -X * math.sin(a) + Y * math.cos(a) + 0.6
        j = np.floor(y / pitch)
        k = (j + 6).astype(int) % 12
        v = np.abs(y - (j + 0.5) * pitch) / (pitch / 2)
        ed = np.minimum((1 - v) * pitch / 2, np.abs(x - ends[k]))
        gap = np.maximum(np.clip((ed - 0.12) / 0.22, 0, 1), np.clip((np.sqrt(X * X + Y * Y) - R_top + 1.1) / 0.4, 0, 1))  # no slivers at the rim
        grain = n1(x * 0.16 + 7.1 * k, y * 1.5 + 0.35 * n2(x, y)) * 0.13
        top = H + PL + off[k] * 0.8 + pick(grain, grain * 0.7) - 0.05 * v ** 2 - pick(0.5, 0.35) * (1 - gap)
        r = np.sqrt(X * X + Y * Y)
        return np.maximum(0.75 * (Z - top - 0.0), r - R_top + 0.35 + np.clip(Z - H - 0.2, 0, 1) * 0.3)
    ops = [("add", Func(fn, V(-R_top, -R_top, -0.7), V(R_top, R_top, PL + 0.6)), 0.0)]
    for j in range(-4, 4):  # nails either side of each butt joint
        k = (j + 6) % 12
        for dx in (-0.75, 0.75):
            for dy in (-0.8, 0.8):
                x, y = ends[k] + dx, (j + 0.5) * pitch + dy - 0.6
                p = V(x * math.cos(a) - y * math.sin(a), x * math.sin(a) + y * math.cos(a), PL - 0.04)
                if math.hypot(p[0], p[1]) < R_top - 0.9:
                    ops.append(("add", Sphere(p, pick(0.3, 0.42)), 0.03))
    return ops


def block_ops():
    """Section of trunk with the bark on, a hollow for the chin, old axe cuts and an iron hoop."""
    c = BLOCK
    hgt, R0 = 5.6, 2.75
    n = Noise2(0.9, 5)

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        th, r = np.arctan2(y, x), np.sqrt(x * x + y * y)
        rr = R0 + 0.45 * np.clip(1 - z / 1.6, 0, 1) ** 2 + 0.1 * np.sin(3 * th + 1)
        top = z - hgt - 0.05 * np.sin(r * 5)  # growth rings
        bark = pick(0.17, 0.12) * np.abs(np.sin(8 * th + 0.9 * n(z * 0.7, th * 1.2))) + 0.08 * n(th * 3, z * 0.5)
        return smax((r - rr + bark) * 0.8, np.maximum(top, -z - 0.6), 0.15)
    ops = [("add", Func(fn, c - np.array([3.5, 3.5, 0.6]), c + np.array([3.5, 3.5, hgt + 0.2])), 0.0),
           ("add", Torus(c + UP * 1.75, UP, R0 + 0.05, pick(0.36, 0.45)), 0.05),
           ("sub", Ellipsoid(c + UP * (hgt + 0.55) + BF * 2.3, (2.0, 1.55, 1.75), np.stack([BF, np.cross(UP, BF), UP], 1)), 0.15)]
    if config.FDM:
        return ops
    side = np.cross(UP, BF)
    for o, l, w, z in ((0.0, 1.0, 0.2, -0.95), (-0.45, 0.8, -0.25, -0.75)):  # cuts in the hollow
        p = c + BF * (1.3 + o) + UP * (hgt + z)
        ops.append(("sub", Cone(p - side * l + BF * w, p + side * l - BF * w, 0.17), 0.04))
    for a, l in ((0.5, 1.1), (1.3, 0.8)):
        p = c - BF * 0.4 + side * 1.7 * (1 if a < 1 else -1) + UP * (hgt + 0.1)
        d = np.array([math.cos(a * 2), math.sin(a * 2), 0])
        ops.append(("sub", Cone(p - d * l, p + d * l, 0.2), 0.04))
    return ops


def basket_ops():
    c, h, r0, r1 = BASKET, 2.9, 1.55, 2.0
    nst, row = pick(9, 7), pick(0.62, 0.95)

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        th, r = np.arctan2(y, x), np.sqrt(x * x + y * y)
        j = np.floor(z / row)
        weave = pick(0.16, 0.11) * np.cos(nst * th + math.pi * j) + 0.13 * (np.sqrt(np.clip(1 - (2 * (z / row - j) - 1) ** 2, 0, 1)) - 0.6)
        rc = r0 + (r1 - r0) * np.clip(z / h, 0, 1) - 0.1 + weave
        return np.maximum((r - rc) * 0.7, np.maximum(z - h, -z - 0.5))
    ops = [("add", Func(fn, c - np.array([2.5, 2.5, 0.5]), c + np.array([2.5, 2.5, h])), 0.0),
           ("sub", Disc(c + UP * (h - pick(0.7, 0.3)), c + UP * (h + 1.5), r1 - pick(0.75, 1.0), r1 - pick(0.6, 0.85), 0.1), 0.05)]
    ring = [c + UP * h + (r1 - 0.08) * np.array([math.cos(a), math.sin(a), 0]) for a in np.linspace(0, 2 * math.pi, 33)]
    ops.append(("add", Tube(ring, [pick(0.33, 0.55)] * 33), 0.05))
    if not config.FDM:
        ops += rope_ops(ring, 0.34)
    rng = np.random.default_rng(8)
    for i in range(pick(20, 9)):  # straw, some over the rim
        a, b = rng.uniform(0, 2 * math.pi), rng.uniform(0, 2 * math.pi)
        p = c + UP * (h - pick(0.45, 0.25) + rng.uniform(0, 0.25)) + rng.uniform(0, 0.7) * np.array([math.cos(a), math.sin(a), 0])
        d = np.array([math.cos(b), math.sin(b), rng.uniform(-0.1, 0.3)])
        w = pick(0.3, 0.5)
        ops.append(("add", Cone(p - d * 0.7, p + d * 0.75, w, w), 0.06))
    return ops


def post_ops():
    """Corner post of the scaffold with a ring, a chain and an open shackle."""
    L = Local(V(-7.4, 4.9, PL), rot_matrix(0, 0, 28))
    ops = [("add", L.box((0, 0, 4.8), (1.05, 1.05, 5.4), 0.18), 0.0),
           ("add", L.box((0, 0, 0.35), (1.45, 1.45, 0.6), 0.15), 0.06),
           ("add", L.box((0, 0, 10.2), (1.35, 1.35, pick(0.4, 0.6)), 0.15), 0.05),
           ("add", Union([L.sphere((0, 0, 11.3), 1.0), L.cone((0, 0, 10.4), (0, 0, 11), 0.7)], 0.1), 0.1)]
    n = Noise2(0.5, 77)

    def grain(X, Y, Z):
        d = [X - L.c[0], Y - L.c[1]]
        x, y = L.R[0, 0] * d[0] + L.R[1, 0] * d[1], L.R[0, 1] * d[0] + L.R[1, 1] * d[1]
        return ops[0][1](X, Y, Z) + 0.12 * n(np.broadcast_to(x + y, np.broadcast(X, Y, Z).shape) * 1.6, np.broadcast_to(Z * 0.14, np.broadcast(X, Y, Z).shape))
    lo, hi = ops[0][1].bbox()
    out = [("add", Func(grain, lo - 0.1, hi + 0.1), 0.0)] + ops[1:]
    # split down the front face, iron strap with nails
    out.append(("sub", Tube([L.p((0.45, -1.15, 9.6)), L.p((0.3, -1.1, 7.6)), L.p((0.42, -1.15, 6.0))], [0.25, 0.18, 0.1]), 0.05))
    out.append(("add", L.box((0, 0, 8.3), (1.2, 1.2, 0.5), 0.12), 0.05))
    for q in ((0.6, -1.2, 8.3), (-0.6, -1.2, 8.3), (-1.2, 0.5, 8.3), (-1.2, -0.5, 8.3), (0.55, 1.2, 8.3), (-0.55, 1.2, 8.3)):
        out.append(("add", L.sphere(q, pick(0.28, 0.42)), 0.03))
    # chain down the outer front face, resting against the wood
    r = pick(0.3, 0.5)
    R0 = pick(0.62, 0.85)
    y = -1.05 - r * 0.55
    st = pick(1.0, 1.35)
    z = 7.35
    i = 0
    while z > 3.9:
        nn = np.array([0, 1.0, 0]) if i % 2 == 0 else np.array([1.0, 0.35, 0])
        out.append(("add", Torus(L.p((0, y, z)), L.R @ _n(nn), R0, r), 0.03))
        z -= st
        i += 1
    out.append(("add", Torus(L.p((0, y - 0.05, z - 0.7)), L.R @ np.array([0, 1.0, 0]), 1.25, pick(0.38, 0.52)), 0.05))  # shackle
    out.append(("add", L.box((0, y, z - 1.95), (0.5, 0.5, 0.42), 0.12), 0.05))
    return out


def noose_ops():
    c = V(5.6, 6.3, PL + 0.35)
    r = pick(0.42, 0.55)
    Q = [c + np.array([(2.55 - 0.09 * a) * math.cos(a), (2.2 - 0.08 * a) * math.sin(a), 0.32 * a / math.pi * 0.95]) for a in np.linspace(-0.5, 3.6 * math.pi, 60)]
    e = Q[-1]
    d = np.array([-0.98, 0.15, 0])
    ops = [("add", Tube(Q, [r] * len(Q)), 0.05)]
    L = [e, e + d * 0.6 + UP * 0.15, V(1.3, 7.4, PL + 0.75), V(0.2, 7.8, PL + 0.45)]
    S = spline(L, 6)
    loop = [V(-1.6 + 1.75 * math.cos(a), 8.1 + 1.25 * math.sin(a), PL + 0.35) for a in np.linspace(0, 2 * math.pi, 25)]
    ops += [("add", Tube(S, [r] * len(S)), 0.05), ("add", Tube(loop, [r] * 25), 0.05)]
    if not config.FDM:
        for P in (Q, S, loop):
            ops += rope_ops(P, r)
    a, b = np.array(L[2]), np.array(L[3])
    for t in np.linspace(0, 1, pick(6, 4)):  # the coils of the knot
        ops.append(("add", Torus(a + (b - a) * t, _n(b - a), r + 0.12, pick(0.27, 0.38)), 0.04))
    return ops


def raven_ops():
    """Raven on the back rim of the block, feet braced, beak open, throat hackles up."""
    foot = BLOCK + UP * 5.6 - BF * 1.35
    face = _n(np.array([-0.78, -0.62, 0]))
    L = Local(foot, np.stack([_n(np.cross(-face, UP)), -face, UP], 1), 1.12)
    rf = config.r_feature
    ops = [("add", L.ell((0, 0.2, 1.75), (1.0, 1.75, 1.0), rot_matrix(-28, 0, 0)), 0.0),
           ("add", L.cone((0, -0.8, 2.5), (0, -1.35, 3.5), 0.8, 0.66), 0.35),
           ("add", L.ell((0, -1.5, 3.75), (0.66, 0.82, 0.64)), 0.2),
           # beak: a heavy hooked upper half, a shorter lower, wide open
           ("add", Tube([L.p((0, -2.0, 3.9)), L.p((0, -2.75, 4.2)), L.p((0, -3.35, 4.15))], [0.42, pick(0.36, 0.5), rf(0.2)]), 0.08),
           ("add", L.cone((0, -1.95, 3.45), (0, -2.75, 3.1), pick(0.36, 0.5), rf(0.2)), 0.08),
           # tail: a wedge
           ("add", L.box((0, 2.35, 0.75), (0.5, 1.15, pick(0.3, 0.46)), 0.2, rot_matrix(-24, 0, 0)), 0.2),
           ("add", L.cone((0, 2.0, 0.95), (0, 3.65, 0.15), 0.42, pick(0.32, 0.48)), 0.1)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.85, 0.05, 1.95), (0.45, 1.35, 0.85), rot_matrix(-28, 0, 0)), 0.1)]
        for i in range(pick(5, 3)):  # folded flight feathers, crossing over the tail
            q = i / pick(4, 2)
            a = np.array([s * (1.05 - 0.1 * q), -0.3 + 0.25 * i, 2.3 - 0.75 * q])
            b = np.array([s * (0.55 + 0.1 * q), 2.9 - 0.75 * q, 0.95 - 0.35 * q])
            m = (a + b) / 2 + np.array([s * 0.22, 0, 0])
            ops.append(("add", Tube([L.p(a), L.p(m), L.p(b)], [pick(0.3, 0.42), pick(0.32, 0.45), pick(0.3, 0.42)]), pick(0.05, 0.12)))
        ops += [("add", L.sphere((s * 0.52, -1.75, 3.95), 0.17), 0.03),
                ("add", L.cone((s * 0.5, 0.1, 1.0), (s * 0.55, -0.1, 0.1), pick(0.42, 0.5), pick(0.32, 0.48)), 0.12)]
        for a in (-0.45, 0.45) if not config.FDM else (0,):
            ops.append(("add", L.cone((s * 0.55, -0.1, 0.05), (s * 0.55 + 0.75 * math.sin(a), -0.1 - 0.75 * math.cos(a), 0.0), pick(0.3, 0.45)), 0.06))
        ops.append(("add", L.cone((s * 0.55, -0.1, 0.05), (s * 0.55, 0.5, 0.0), pick(0.3, 0.45)), 0.06))
    for i in range(pick(5, 0)):  # hackles
        x = (i - 2) * 0.26
        ops.append(("add", L.cone((x, -1.45 + abs(x) * 0.4, 3.0), (x * 1.5, -1.75 + abs(x) * 0.5, 2.25), 0.25, 0.3), 0.05))
    return ops


def build(seed=1733):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(0.122)
    f = Field(V(-R, -R, -0.7), V(R, R, 31.0), h)
    legs(f)
    body(f)
    belt(f)
    hood(f)
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.3
    f.d[band] += (pick(0.03, 0.015) * Noise3(0.6, seed)(*(np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z)))).astype(np.float32)
    arms(f)
    # the hood's hem lies over the shoulders: lay it on again after the arms
    f.add(Func(cowl_d, T.p((0, 0, 8.4)) - 7, T.p((0, 0, 8.4)) + 7), k=0.03)
    axe(f)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    out, _ = textured_base(META["diam"], "earth", seed=seed)
    g = field_from_ops(planks(R_top, seed) + block_ops() + basket_ops() + post_ops() + noose_ops() + raven_ops(), h, pad=0.6)
    Xg, Yg, Zg = g.grid()
    rim = np.sqrt(Xg ** 2 + Yg ** 2) - np.where(Zg < H + 1.0, R_top - 0.05, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    out = out + g.to_manifold() + f.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hood above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/executioner.py",
#  "items": [
#   {"id": "detail:executioner", "name": "Executioner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.6, "preview": "dnd-minis/previews/detail/executioner.jpg", "hp": 58, "armor_class": 17, "challenge": 3.0, "stat_block": "Veteran (SRD 5.1)", "engraved": "HP 58 (Veteran)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["urban"],
#     "features": ["bare arms", "executioner's hood", "headsman's block", "leather apron", "raven", "scaffold", "studded belt", "wicker basket"],
#     "gear": ["noose", "purse", "shackle", "whetstone"],
#     "pose": ["waiting on the scaffold, both hands on the axe, its head down between his boots"],
#     "race": ["human"],
#     "role": ["executioner"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
