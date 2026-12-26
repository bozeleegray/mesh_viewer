"""Wagon Driver (#1851), Medium NPC, 25 mm base: a steppe woman standing on the front board of a tent wagon, leaning her
whole weight back against the reins of a team of oxen that is out of sight in front of her.

Her left boot is braced on the dash board, the right one stands back on the deck. Two reins run from each fist through
the iron rings on the dash board and down to the ring of the draught pole; the right fist also holds the stock of the ox whip, whose
lash curls out behind her.

Clothes: a wrap-over robe (`Robe`, an elliptical profile in a frame leaning back, its skirt hanging plumb) with a sash, a
felt cloak (`Cloak`, a folded shell) with a ram's-horn applique, turned-up boots, and a fur-brimmed pointed hat.

Base: plank deck, axle, one spoked wheel in its rut, the far side of the wagon riding up on a boulder, a kettle swinging from the
deck, grass and hoof prints.

Townsfolk NPC; the SRD has no wagon driver, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Wagon Driver", "diam": 25.0, "size": "M", "height": 34.0, "color": (158, 104, 74)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "wagon driver", "armor": "none",
        "weapons": ["whip"], "gear": ["reins", "water flask", "kettle"],
        "features": ["felt cloak", "fur-brimmed hat", "braids", "sash", "wagon board", "wagon wheel", "grass"],
        "pose": "leaning back on the reins, one boot braced on the wagon's dash board"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
TURF = 0.55  # mean ground level above the base top
DECK = 7.0  # top of the deck
DASH = 9.3  # top of the dash board
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(-0.3, 2.0, DECK + 10.4), rot_matrix(-20, -2, 5))  # torso frame, leaning back; origin between the hips
PLUMB = T.R.T @ np.array([0, 0, -1.0])
PLUMB = PLUMB / -PLUMB[2]  # drift of the hanging cloth in the torso frame per unit of -z
HEAD_R, HEAD_C, HS = rot_matrix(-3, 3, -9), T.p((0.0, -0.75, 11.2)), 1.0
# rows: z, half-width x, half-depth y
ROBE = np.array([(-8.0, 3.9, 3.7), (-5.5, 3.6, 3.4), (-2.5, 3.2, 2.9), (0.0, 2.85, 2.45), (1.7, 2.35, 1.95), (4.0, 2.55, 2.15), (5.6, 2.8, 2.2),
                 (7.0, 2.75, 1.85), (8.0, 1.75, 1.45), (8.9, 1.25, 1.2)])
CLOAK = np.array([(-9.5, 6.3, 6.0), (-6.0, 5.7, 5.2), (-2.0, 4.9, 4.2), (2.0, 4.3, 3.4), (5.0, 4.1, 3.05), (6.8, 3.75, 2.7), (7.9, 2.7, 2.3), (8.8, 2.0, 2.0)])


def local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) / L.s for k in range(3))


def bump(z, c, w):
    return np.exp(-((z - c) / w) ** 2)


# ------------------------------------------------------------------ robe and cloak
class Robe(Func):
    def __init__(self):
        self.f = [PchipInterpolator(ROBE[:, 0], ROBE[:, i]) for i in (1, 2)]
        super().__init__(self._d, T.p((0, 0, 0)) - 10.5, T.p((0, 0, 0)) + 10.5)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z0 = local(T, X, Y, Z)
        z = np.clip(z0, ROBE[0, 0], ROBE[-1, 0])
        dn = np.clip(-z, 0, 20)
        x, y = x - PLUMB[0] * dn, y - PLUMB[1] * dn
        rx, ry = (p(z) for p in self.f)
        th, r = np.arctan2(x, -y), np.hypot(x, y)
        near = np.clip((r - 0.8) / 0.7, 0, 1)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((0.3 - z) / 5.0, 0, 1)
        rc = rc + near * low * (0.34 * np.cos(8 * th + 0.8 * np.sin(2 * th)) + 0.14 * np.cos(3 * th + 1))
        rc = rc + near * 0.12 * np.cos(12 * th + 0.6 * z) * np.clip((z - 1.6) / 0.6, 0, 1) * np.clip((5.0 - z) / 2.6, 0, 1)  # gathers over the sash
        rc = rc + near * 0.3 * bump(z, 5.6, 1.3) * (bump(th, 0.42, 0.42) + bump(th, -0.42, 0.42))  # bust under the cloth
        hem = -6.6 + 5.0 * bump(th, 0.42, 0.6) + 0.2 * np.sin(5 * th)  # thrown up over the raised thigh
        band = np.clip((1.05 - (z - hem)) / 0.18, 0, 1)
        rc = rc + 0.15 * near * band
        return smax(0.8 * (r - rc), np.maximum(0.75 * (hem - z0), z0 - ROBE[-1, 0]), 0.22)


class Cloak(Func):
    """Felt cloak thrown back over the shoulders: a shell with deepening folds, blown to her right at the hem."""

    def __init__(self):
        self.f = [PchipInterpolator(CLOAK[:, 0], CLOAK[:, i]) for i in (1, 2)]
        self.t = config.fdm_pick(0.52, 0.82)
        self.n = Noise3(0.5, 51)
        super().__init__(self._d, T.p((0, 2, 0)) - 11.5, T.p((0, 2, 0)) + 11.5)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z0 = local(T, X, Y, Z)
        z = np.clip(z0, CLOAK[0, 0], CLOAK[-1, 0])
        dn = np.clip(-z, 0, 20)
        x, y = x - PLUMB[0] * dn + 0.012 * dn ** 2, y - PLUMB[1] * dn
        rx, ry = (p(z) for p in self.f)
        th, r = np.arctan2(x, -y), np.hypot(x, y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((5.0 - z) / 10.0, 0, 1) ** 1.2
        rc = rc + low * (0.62 * np.cos(9 * th + 0.5 * np.sin(z * 0.35)) + 0.25 * np.cos(4 * th + 0.8))
        th0 = np.interp(z, [-9.5, -3, 3, 6.4, 7.6, 8.8], [1.75, 1.85, 1.95, 1.75, 0.95, 0.7])
        edge = (th0 - np.abs(th)) * np.maximum(r, 1.0) * 0.8
        hem = -8.3 + 0.35 * np.sin(4 * th + 0.5)
        border = smax(edge, hem - z0, 0.4)
        lip = config.fdm_pick(0.14, 0.1) * np.clip((border + 0.95) / 0.15, 0, 1)  # bound edge
        sheet = np.abs(r - rc) - self.t - lip
        return smax(0.72 * sheet, smax(border, z0 - CLOAK[-1, 0], 0.3), 0.3)


def ray(f, c, deg, z, t_max=6.5):
    """Outermost surface point round the axis of the cloth (drifting plumb below the hips) and its normal."""
    a = math.radians(deg)
    dn = max(-z, 0)
    q = f.surface_point(T.p((PLUMB[0] * dn, PLUMB[1] * dn, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return None if q is None else (q, grad(f, q))


def rays(f, pts, **kw):
    return [p for p in (ray(f, None, a, z, **kw) for a, z in pts) if p is not None]


# ------------------------------------------------------------------ legs
def legs(f):
    for sx, hip, ankle, R, pole, l1, l2 in ((-1, T.p((-1.45, 0, -0.4)), V(-2.9, 3.3, DECK + 2.0), rot_matrix(0, 0, -24), (-0.35, -1, 0.1), 4.85, 4.75),
                                    (1, T.p((1.45, -0.2, -0.4)), V(1.9, -4.9, DASH + 2.0), rot_matrix(-13, 0, 6), (0.25, -0.1, 1), 5.4, 5.2)):
        knee, ankle = two_bone(hip, ankle, l1, l2, pole)
        L = Local(ankle, R)  # boot frame: ankle at the origin, sole at z = -2.05, toe along -y
        th, sh = _n(knee - hip), _n(ankle - knee)
        ln = float(np.linalg.norm(ankle - knee))
        fr = -_n(_n(hip - knee) + sh)
        f.add(Union([Cone(hip, knee, 1.9, 1.4), Sphere(knee, 1.42), Cone(knee, knee + sh * ln * 0.45, 1.4, 1.45)], 0.5), k=0.5)
        u = _n(np.cross(fr, sh))
        for ax, t0, sg, rr in ((th, -1.0, 1, 0.3), (th, -2.1, 1, 0.28), (sh, 0.9, 1, 0.28), (sh, 0.5, -1, 0.36)):
            m = _n(fr * sg - ax * ((fr * sg) @ ax))
            aa = np.linspace(-1.3, 1.3, 11)
            fold_path(f, [knee + ax * (t0 + 0.3 * a * a * (1 if t0 > 0 else -1)) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.2, t_max=3.0)
        # felt boot: shaft with a bound top, seam down the front, turned-up toe
        top = knee + sh * ln * 0.42
        f.add(Union([Cone(top, L.p((0, 0.05, -0.7)), 1.38, 1.1), L.ell((0, -1.1, -1.15), (1.08, 1.85, 0.92)), L.ell((0, -2.2, -1.2), (1.0, 1.1, 0.8)),
                     L.cone((0, -2.9, -1.2), (0, -3.6, -0.55), 0.62, config.r_haft(0.46)), L.ell((0, 0.45, -1.2), (0.98, 1.0, 0.9))], 0.35), k=0.08)
        f.add(Disc(top - sh * 0.35, top + sh * 0.55, 1.62, 1.68, 0.2), k=0.06)
        e = config.fdm_pick(0.28, 0.42)
        f.add(Union([Disc(L.p((0, y, -1.85 - e)), L.p((0, y, -1.85 + e)), q, None, 0.12) for y, q in ((-2.3, 1.05), (-1.7, 1.16), (-1.0, 1.1), (-0.2, 1.0), (0.45, 1.05))], 0.15), k=0.05)
        for t in config.fdm_pick((0.35, 0.8), (0.55,)):  # thong round the ankle
            f.add(Torus(ankle - sh * t, sh, 1.13, config.fdm_pick(0.27, 0.38)), k=0.06)


# ------------------------------------------------------------------ clothes
def clothes(f):
    f.add(Robe(), k=0.12)
    rf = config.fdm_pick
    # overlapping front edge: from the collar across to her right side and down to the sash
    front = rays(f, [(14, 8.35), (2, 7.7), (-14, 7.0), (-32, 6.4), (-50, 5.8), (-60, 5.0), (-62, 3.8), (-62, 2.6), (-62, 1.6)])
    strap(f, front, 0.95, rf(0.32, 0.45), k=0.05)
    if not config.FDM:
        for i in (2, 4, 6):  # knotted cloth buttons
            q, n = front[i]
            f.add(Sphere(q + n * 0.3, 0.36), k=0.04)
    # below the sash the overlap runs on down the skirt
    fold_path(f, [T.p((PLUMB[0] * -z, PLUMB[1] * -z, z)) for z in np.linspace(-0.3, -5.6, 14)], [T.R @ np.array([math.sin(a), -math.cos(a), 0]) for a in np.linspace(-1.08, -0.75, 14)],
              rf(0.24, 0.32), rf(0.24, 0.3), 0.08, t_max=6)
    # sash: three wound turns, a knot at her right hip, two hanging ends
    turns = []
    for z, w in ((0.35, 0.1), (0.95, -0.12), (1.55, 0.08)):
        turns.append(rays(f, [(a, z + w * math.sin(math.radians(2 * a))) for a in np.linspace(0, 360, 41)]))
    for P in turns:
        f.add(Tube([q + n * 0.02 for q, n in P], [rf(0.42, 0.46)] * len(P)), k=0.06)
    q, n = ray(f, None, -34, 0.95)
    f.add(Ellipsoid(q + n * 0.15, (0.85, 0.6, 0.75)), k=0.1)
    for s, ln in ((-0.35, 4.6), (0.65, 3.6)):
        P = [(p + m * 0.1, m) for p, m in rays(f, [(-34 + 10 * s * (1 + 0.5 * t), 0.7 - ln * t) for t in np.linspace(0, 1, 9)])]
        strap(f, P, 1.05, rf(0.42, 0.55), k=0.06)
        if not config.FDM:
            e, m = P[-1]
            for o in (-0.36, 0.0, 0.36):  # fringe
                sd = _n(np.cross(m, UP)) * o
                f.add(Cone(e + sd + m * 0.12, e + sd + m * 0.14 - UP * 0.95, 0.24, 0.2), k=0.04)
    f.add(Cloak(), k=0.06)
    cloak_details(f)
    # leather water flask on a baldric at her left hip
    P = rays(f, [(-40, 7.55), (-22, 6.9), (-4, 5.9), (14, 4.9), (32, 3.8), (48, 2.7), (58, 1.8)])
    strap(f, P, 0.8, rf(0.3, 0.42), k=0.05)
    q, n = ray(f, None, 72, -0.4)
    K = Local(q + n * 0.75, np.stack([_n(np.cross(n, UP)), n, UP], 1))
    f.add(Union([K.ell((0, 0, -0.5), (1.5, 0.95, 1.55)), K.cone((0, 0, 0.7), (0, 0, 1.6), 0.7, 0.52)], 0.45), k=0.08)
    f.add(Disc(K.p((0, 0, 1.5)), K.p((0, 0, 2.15)), 0.66, 0.6, 0.12), k=0.05)
    if not config.FDM:
        f.add(Tube([K.p((1.5 * math.sin(a), 0, -0.5 - 1.55 * math.cos(a))) for a in np.linspace(-2.4, 2.4, 25)], [0.27] * 25), k=0.05)  # welted seam
    f.add(Tube(spline([K.p((0, 0.3, 1.2)), K.p((0.2, -0.3, 2.2)), P[-1][0]], 4), [rf(0.36, 0.5)] * 9), k=0.08)


def cloak_details(f):
    rf = config.fdm_pick
    # ram's-horn scrolls appliqued on the back
    for s in (-1, 1):
        P = []
        for u in np.linspace(0, 1, 30):
            if u < 0.35:
                x, z = 0.35 + 0.3 * u, -2.6 + 14 * u
            else:
                a = (u - 0.35) / 0.65 * 1.55 * 2 * math.pi
                rr = 1.55 - 1.05 * (u - 0.35) / 0.65
                x, z = 2.0 - rr * math.cos(a), 2.3 + rr * math.sin(a)
            P.append((180 + s * math.degrees(x / 4.3), z))
        Q = rays(f, P)
        f.add(Tube([q + n * 0.03 for q, n in Q], [rf(0.33, 0.42)] * len(Q)), k=0.06)
    q, n = ray(f, None, 180, 4.7)
    f.add(Ellipsoid(q, (0.65, 0.4, 0.8)), k=0.06)
    # rolled felt collar and the cord that closes it, with a round brooch
    P = rays(f, [(a, 8.35 + 0.35 * math.cos(math.radians(a - 180))) for a in np.linspace(48, 312, 27)], t_max=4)
    f.add(Tube([q for q, _ in P], [rf(0.55, 0.6)] * len(P)), k=0.15)
    P = rays(f, [(a, 7.5) for a in np.linspace(-56, 56, 9)], t_max=4)
    f.add(Tube([q + n * 0.12 for q, n in P], [rf(0.33, 0.45)] * len(P)), k=0.05)
    q, n = ray(f, None, 0, 7.5, t_max=4)
    f.add(Disc(q - n * 0.4, q + n * 0.32, 0.82, 0.75, 0.12), k=0.04)
    f.add(Sphere(q + n * 0.3, 0.38), k=0.05)


# ------------------------------------------------------------------ arms, reins, whip
FISTS = {-1: V(-4.3, -1.6, 21.3), 1: V(3.9, -3.9, 19.6)}
RINGS = {-1: ((-3.3, -1.5)), 1: ((4.4, 6.2))}
RING_Y, RING_Z = -6.4, DASH + 0.85
POLE_END = V(0.3, -11.0, 3.3)
WHIP_D = _n((-0.36, -0.22, 0.92))


def arms(f):
    for sx, l1, l2, pole in ((-1, 4.5, 4.5, (-1.0, 0.7, -0.3)), (1, 4.6, 4.6, (1.0, 0.2, -0.6))):
        S, hand = T.p((sx * 2.75, 0.0, 6.7)), FISTS[sx]
        E, W = two_bone(S, hand, l1, l2, pole)
        d, b = _n(W - E), _n(E - S)
        W = W - d * 1.05
        f.add(Union([Sphere(S, 1.4), Cone(S, E, 1.4, 1.2), Sphere(E, 1.2), Cone(E, W, 1.2, 0.95)], 0.35), k=0.35)
        inn = _n(_n(S - E) + d)
        u = _n(np.cross(d, inn))
        for ax, t0, rr in ((b, -0.8, 0.3), (b, -1.7, 0.26), (d, 0.8, 0.3), (d, 1.7, 0.26)):  # sleeve creases
            m = _n(inn - ax * (inn @ ax))
            aa = np.linspace(-1.7, 1.7, 13)
            fold_path(f, [E + ax * (t0 + 0.2 * a * a * np.sign(t0)) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.5, 0.18, t_max=2.6)
        f.add(Disc(W - d * 1.0, W + d * 0.15, 1.12, 1.35, 0.2), k=0.06)  # turned hoof-shaped cuff
        f.add(Cone(W, hand - d * 0.3, 0.62, 0.62), k=0.12)
        ax = WHIP_D if sx < 0 else _n(hand - V(5.3, RING_Y, RING_Z))
        f.apply_ops(grip_ops(hand, ax, _n(W - hand), 0.55, s=1.08))


def reins(f):
    r = config.fdm_pick(0.44, 0.56)
    for sx in (-1, 1):
        h = FISTS[sx]
        for i, x in enumerate(RINGS[sx]):
            g = V(x, RING_Y, RING_Z)
            o = np.array([0.35 * (1 if i else -1), 0, 0])
            P = list(np.linspace(h + o * 0.4, g, 8)) + spline([g, g + np.array([(POLE_END[0] - x) * 0.12, -0.75, -0.9]), POLE_END + np.array([x * 0.06, 0, 0.3])], 6)[1:]
            f.add(Tube(P, [r] * len(P)), k=0.05)
    # spare ends of the left-hand reins, looped out of the fist
    h = FISTS[1]
    P = spline([h, h + np.array([0.5, 0.2, 1.4]), h + np.array([1.7, 0.6, 1.3]), h + np.array([2.3, 1.0, -1.0]), h + np.array([2.1, 1.0, -4.2]), h + np.array([2.6, 1.0, -6.2])], 6)
    f.add(Tube(P, [r + 0.03] * (len(P) - 1) + [r + 0.22]), k=0.06)


def whip(f):
    h = FISTS[-1]
    a, b = h - WHIP_D * 2.4, h + WHIP_D * 8.6
    r = config.r_haft(0.45)
    f.add(Cone(a, b, 0.6, r), k=0.05)
    f.add(Sphere(a, 0.82), k=0.08)
    for t in config.fdm_pick((1.5, 1.95, 2.4), (1.7, 2.5)):  # bound grip
        f.add(Torus(h + WHIP_D * t, WHIP_D, 0.52, config.fdm_pick(0.27, 0.36)), k=0.05)
    f.add(Sphere(b, 0.7), k=0.08)
    way = spline([b, b + np.array([-0.5, 1.0, 1.5]), b + np.array([-0.2, 3.6, 2.0]), b + np.array([0.5, 6.3, 0.2]), b + np.array([-0.2, 8.2, -3.3]), b + np.array([-0.8, 8.5, -6.8]),
                  b + np.array([1.0, 8.9, -9.4]), b + np.array([3.4, 9.2, -9.8])], 8)
    q = f.surface_point(T.p((0, 0, 2.0)), T.R @ _n((-0.72, 0.8, -0.1)), t_max=7.5)
    if q is not None:  # the lash falls back against the cloak
        way = spline([way[0], way[8], way[16], way[24], way[32], (way[36] + q) / 2 + np.array([-0.7, 0.9, 0.7]), q, q + np.array([0.6, 0.5, -2.0]), q + np.array([-0.3, 0.8, -4.0])], 8)
    u = np.linspace(0, 1, len(way))
    f.add(Tube(way, np.interp(u, [0, 1], [config.fdm_pick(0.52, 0.6), config.r_haft(0.45)])), k=0.06)
    if not config.FDM:  # plaited: beads crossing from side to side
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.array(way), axis=0), axis=1))]
        for i, t in enumerate(np.arange(0.5, s[-1] - 0.5, 0.62)):
            p = np.array([np.interp(t, s, np.array(way)[:, k]) for k in range(3)])
            d = _n(np.array([np.interp(t + 0.2, s, np.array(way)[:, k]) for k in range(3)]) - p)
            m = np.stack(frame(d), 1)
            f.add(Ellipsoid(p + m[:, 0] * (0.17 if i % 2 else -0.17), (0.5, 0.5, 0.42), m), k=0.04)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    fd = config.FDM
    f.add(Cone(T.p((0, 0, 7.9)), L.p((0, 0.35, -1.2)), 1.05, 1.0), k=0.3)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.74, ears=False)
    f.apply_ops(body)
    for sx in (-1, 1):  # broad, wind-burned cheeks
        f.add(L.ell((sx * 1.05, -1.55, -0.6), (0.66, 0.6, 0.5)), k=0.3)
        f.add(L.ell((sx * 0.85, -1.05, -1.5), (0.75, 0.8, 0.7)), k=0.3)
    # eyes and lids from the shared head; a shorter nose and no frown lines or nasolabial folds
    f.apply_ops([o for o in det if o[1].bbox()[0][2] > L.p((0, 0, -0.75))[2] and not isinstance(o[1], Cone)][1:])
    f.add(L.ell((0, -1.95, 0.85), (0.95, 0.32, 0.34)), k=0.25)
    for sx in (-1, 1):
        f.add(L.ell((sx * 0.66, -1.93, -0.02), (0.4, 0.33, 0.3)), k=0.03)
        if not fd:
            f.add(Tube([L.p((sx * (0.66 + 0.46 * math.sin(a)), -2.12 + 0.26 * math.sin(a) ** 2, 0.04 + 0.26 * math.cos(a))) for a in np.linspace(-1.4, 1.4, 9)], [0.13] * 9), k=0.03)  # upper lid
            f.sub(L.sphere((sx * 0.62, -2.32, -0.02), 0.13), k=0.03)
    f.add(L.cone((0, -2.1, 0.15), (0, -2.42, -0.6), 0.17, 0.24), k=0.15)
    f.add(L.ell((0, -2.42, -0.68), (0.36, 0.27, 0.22)), k=0.1)
    # mouth open, shouting to the team: lips round it, upper teeth, tongue
    f.add(L.ell((0, -1.6, -1.6), (0.95, 0.62, 0.8)), k=0.3)
    f.add(L.ell((0, -1.95, -1.55), (0.68, 0.38, 0.6)), k=0.12)
    f.sub(L.ell((0, -2.45, -1.55), (0.46, 0.55, 0.38)), k=0.06)
    if not fd:
        f.add(L.ell((0, -2.02, -1.27), (0.42, 0.18, 0.13)), k=0.02)
    f.add(L.ell((0, -1.6, -2.2), (0.55, 0.45, 0.4)), k=0.3)
    for sx in (-1, 1):  # straight brows, narrowed eyes
        Q = spline([L.p((sx * 0.32, -2.2, 0.62)), L.p((sx * 0.8, -2.08, 0.86)), L.p((sx * 1.35, -1.65, 0.62))], 4)
        f.add(Tube(Q, np.linspace(config.fdm_pick(0.18, 0.3), config.fdm_pick(0.12, 0.26), len(Q))), k=0.08)
        # hair drawn back from the temples into the braids
        Q = spline([L.p((sx * 0.5, -1.75, 1.35)), L.p((sx * 1.45, -1.15, 0.75)), L.p((sx * 1.8, -0.3, -0.5)), L.p((sx * 1.75, 0.2, -1.6))], 5)
        for o in config.fdm_pick((0.0, 0.42), (0.2,)):
            f.add(Tube([q + L.R @ np.array([0, o, 0.0]) for q in Q], [config.fdm_pick(0.34, 0.55)] * len(Q)), k=0.08)
    f.add(L.ell((0, 0.55, -0.4), (1.85, 1.95, 1.9)), k=0.2)  # hair at the back
    if not fd:
        for a in np.linspace(105, 255, 13):
            d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
            fold_path(f, [L.p((0, 0.5, z)) for z in np.linspace(0.6, -1.7, 7)], [L.R @ d] * 7, 0.16, 0.12, 0.05, t_max=3.2)
    # braids, drawn forward over the shoulders
    for sx, pts in ((1, ((1.75, 0.2, -1.5), (2.0, -0.7, -2.7))), (-1, ((-1.75, 0.2, -1.5), (-2.0, -0.7, -2.7)))):
        P = [L.p(p) for p in pts]
        tail = [(24, 7.0), (27, 5.6), (24, 4.0), (22, 2.5)] if sx > 0 else [(-26, 7.0), (-31, 5.6), (-29, 4.2), (-25, 3.0)]
        P += [q + n * 0.45 for q, n in rays(f, tail, t_max=3.3)]
        Q = np.array(spline(P, 8))
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
        at = lambda t: np.array([np.interp(t, s, Q[:, k]) for k in range(3)])
        f.add(Tube(Q, [config.fdm_pick(0.5, 0.64)] * len(Q)), k=0.1)
        for i, t in enumerate(np.arange(0.2, s[-1] - 0.7, config.fdm_pick(0.62, 0.95))):
            d = _n(at(t + 0.2) - at(t))
            out = _n(at(t) - T.p((0, 0, 5.0)))
            side = _n(np.cross(d, out)) * (1 if i % 2 else -1)
            f.add(Ellipsoid(at(t) + side * config.fdm_pick(0.27, 0.4), (0.42, 0.45, 0.66), np.stack(frame(_n(d - side * 0.7), up=out), 1)), k=0.04)
        e = at(s[-1] - 0.5)
        f.add(Sphere(e, 0.62), k=0.05)
        f.add(Cone(e, at(s[-1]) + _n(at(s[-1]) - e) * 0.7, 0.45, rf(0.36)), k=0.05)
    # hat: fur brim, quilted cone, knot on top
    K = Local(L.p((0, 0.2, 1.25)), HEAD_R @ rot_matrix(-9, 0, 0), HS)
    prof = PchipInterpolator([0, 0.8, 1.8, 2.8, 3.7, 4.3], [2.15, 2.1, 1.75, 1.15, 0.62, 0.45])

    def crown(X, Y, Z):
        x, y, z = local(K, X, Y, Z)
        y = y / 1.06
        zz = np.clip(z, 0, 4.3)
        r, a = np.hypot(x, y), np.arctan2(x, -y)
        seam = np.abs(np.sin(4 * a)) * r / 4  # distance to the nearest of eight seams
        rc = prof(zz) - config.fdm_pick(0.17, 0.12) * bump(seam, 0, 0.16) * np.clip((3.4 - z) / 0.6, 0, 1)
        return smax(0.8 * (r - rc), np.maximum(-0.3 - z, z - 4.3), 0.15) * HS
    f.add(Func(crown, K.c - 4.9, K.c + 4.9), k=0.08)
    f.add(K.sphere((0, 0, 4.45), 0.66), k=0.06)
    f.add(Torus(K.p((0, 0.05, 0.35)), K.R[:, 2], 2.2 * HS, 0.68), k=0.05)
    rng = np.random.default_rng(1851)
    for z0, n0, lift in config.fdm_pick(((0.85, 15, 0.6), (0.35, 17, 0.1), (-0.05, 15, -0.45)), ((0.35, 15, 0.0),)):  # locks of fur, brushed round and outward
        for i in range(n0):
            a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / n0 + z0
            o, tn = np.array([math.sin(a), -math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
            p = o * (2.42 - 0.25 * abs(lift)) + np.array([0, 0.05, z0])
            f.add(K.cone(p, p + o * 0.3 + tn * config.fdm_pick(0.95, 0.5) + np.array([0, 0, 0.75 * lift + rng.uniform(-0.2, 0.2)]), config.fdm_pick(0.48, 0.62), config.fdm_pick(0.22, 0.5)), k=config.fdm_pick(0.07, 0.12))
    CROWN = float(K.p((0, 0, 5.1))[2] - H)


# ------------------------------------------------------------------ wagon
WHEEL = Local(V(9.0, 0.6, 5.55), np.stack([[0, -1.0, 0], [0, 0, 1.0], [-1.0, 0, 0]], 1))  # local z is the axle, pointing inward


def plank_fn(axis_len, axis_w, width, seed, x0, x1, y0, y1, z0, z1, gap):
    """Deck of planks running along x: butted boards with rounded edges, grain and uneven sawn ends."""
    grain = Noise2(1.0, seed)
    rng = np.random.default_rng(seed)
    n = int(round((y1 - y0) / width))
    off = rng.uniform(-0.45, 0.35, n)
    lev = rng.uniform(-0.1, 0.06, n)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        i = np.clip(np.floor((Y - y0) / width), 0, n - 1).astype(int)
        v = (Y - y0) - (i + 0.5) * width
        top = z1 + H + lev[i] - gap * np.clip((np.abs(v) - width / 2 + 0.28) / 0.28, 0, 1) ** 2
        top = top + config.fdm_pick(0.09, 0.0) * grain(X * 0.22 + 7 * i, Y * 2.2)
        d = np.maximum(Z - top, z0 + H - Z)
        d = smax(d, np.maximum(x0 + off[i] - X, X - x1 + off[(i + 1) % n]), 0.15)
        return smax(d, np.abs(v) * 0 + np.maximum(y0 - Y, Y - y1), 0.15) * 0.8
    return Func(fn, V(x0 - 0.6, y0 - 0.1, z0 - 0.1), V(x1 + 0.6, y1 + 0.1, z1 + 0.3))


def wagon_ops():
    fd, pick = config.FDM, config.fdm_pick
    I = Local(V(0, 0, 0), np.eye(3))
    ops = [("add", plank_fn(0, 0, 2.45, 12, -7.0, 7.2, -6.7, 5.55, DECK - 1.25, DECK, pick(0.42, 0.35)), 0.0)]
    for x in (-5.2, 5.4):  # side sills
        ops.append(("add", I.box((x, -0.6, DECK - 1.8), (0.75, 5.9, 0.75), 0.15), 0.05))
    if not fd:
        for x in (-5.2, 5.4):  # nail heads
            for k in range(5):
                for s in (-0.6, 0.6):
                    ops.append(("add", Ellipsoid(V(x, -5.5 + 2.45 * k + s, DECK - 0.02), (0.3, 0.3, 0.17)), 0.03))
    # axle beam and axle
    ops += [("add", I.box((0.6, 0.6, 5.1), (6.6, 0.95, 0.95), 0.15), 0.06), ("add", Cone(V(6, 0.6, 5.55), V(9, 0.6, 5.55), 0.75), 0.08)]
    # dash board with a cloud scroll, end posts and the rings for the reins
    ops.append(("add", I.box((0.1, -6.35, (DECK + DASH) / 2 - 0.4), (7.0, 0.62, (DASH - DECK) / 2 + 0.4), 0.18), 0.04))
    ops.append(("add", Cone(V(-6.8, -6.35, DASH), V(7.0, -6.35, DASH), 0.72), 0.05))
    for x in (-6.9, 7.1):
        ops += [("add", I.box((x, -6.35, DASH - 1.4), (0.75, 0.8, 2.3), 0.15), 0.05), ("add", I.sphere((x, -6.35, DASH + 1.45), 0.85), 0.1)]
    zc = DECK + 0.95
    for x0, s in ((-4.4, 1), (4.6, -1)):
        for m in (-1, 1):
            P = [V(x0 + m * (0.95 + (0.75 - 0.5 * u) * math.cos(4.2 * math.pi * u / 1.6 + math.pi)), -6.98, zc + (0.75 - 0.5 * u) * math.sin(4.2 * math.pi * u / 1.6)) for u in np.linspace(0, 1, 18)]
            ops.append(("add", Tube(P, [pick(0.27, 0.36)] * 18), 0.05))
    for x in RINGS[-1] + RINGS[1]:
        ops += [("add", Torus(V(x, RING_Y, RING_Z), (0, 1, 0), 0.78, pick(0.34, 0.45)), 0.08)]
    # draught pole with its iron ring
    p0, p1 = V(0.2, -2.0, 4.8), POLE_END - np.array([0, -0.5, 0.35])
    ops += [("add", Cone(p0, p1, 0.95, 0.8), 0.08), ("add", Torus(POLE_END + np.array([0, 0.9, -0.2]), _n(p1 - p0), 0.86, pick(0.32, 0.42)), 0.05),
            ("add", Torus(POLE_END + np.array([0, 0, 0.25]), (1, 0, 0), 0.62, pick(0.36, 0.48)), 0.08), ("add", Cone(p1, V(p1[0], -10.4, 0.2), 0.62, 0.95), 0.2)]
    ops.append(("add", Cone(V(0.2, 0.4, 5.0), p0, 0.95), 0.05))
    # wheel
    W, R = WHEEL, 4.75
    prof = lambda r: np.maximum(np.abs(r - (R - 0.1)) - 0.72, 0)

    def rim(X, Y, Z):
        x, y, z = local(W, X, Y, Z)
        r, a = np.hypot(x, y), np.arctan2(y, x)
        fel = pick(0.12, 0.08) * bump(np.abs(np.sin(2.5 * a)) * R / 2.5, 0, 0.14)  # joints of the felloes
        wood = smax(np.abs(r - R + 0.35) - 0.6 + fel, np.abs(z) - 0.72 + fel, 0.12)
        tyre = smax(np.abs(r - R - 0.2) - 0.28, np.abs(z) - 0.85, 0.1)
        return np.minimum(wood, tyre)
    ops.append(("add", Func(rim, W.c - np.array([1.2, 5.6, 5.6]), W.c + np.array([1.2, 5.6, 5.6])), 0.05))
    n = pick(10, 8)
    for i in range(n):
        a = 2 * math.pi * (i + 0.5) / n
        u = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", W.cone(u * 0.8, u * (R - 0.6), pick(0.42, 0.55), pick(0.36, 0.52)), 0.08))
        if not fd:
            ops.append(("add", W.sphere(u * 2.2, 0.47), 0.1))
    ops += [("add", Disc(W.p((0, 0, 1.0)), W.p((0, 0, -1.15)), 1.3, 1.1, 0.15), 0.06), ("add", Torus(W.p((0, 0, -0.85)), W.R[:, 2], 1.12, pick(0.27, 0.36)), 0.05),
            ("add", Disc(W.p((0, 0, -1.0)), W.p((0, 0, -1.75)), 0.72, 0.6, 0.12), 0.05), ("add", W.cone((0, -0.95, -1.45), (0, 0.95, -1.45), pick(0.3, 0.45)), 0.05)]
    return ops


def boulder_ops():
    """Rock under the far side of the wagon: a few planes cut from a lump, so it reads as split stone."""
    c = V(-4.7, 1.0, 2.0)
    n1, n2 = Noise3(1.5, 31), Noise3(0.6, 32)
    rng = np.random.default_rng(3)
    cuts = [(_n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.1, 0.7)])), rng.uniform(3.1, 3.9)) for a in np.arange(0, 6.2, 0.75)]

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], (Y - c[1]) * 0.8, Z - c[2]
        d = np.sqrt(x * x + y * y + (z * 0.95) ** 2) - 4.4
        for n, o in cuts:
            d = smax(d, x * n[0] + y * n[1] + z * n[2] - o, 0.2)
        d = np.maximum(d, Z - H - 5.6)
        return 0.8 * (d + 0.14 * n1(X, Y, Z) + config.fdm_pick(0.05, 0.0) * n2(X, Y, Z))
    ops = [("add", Func(fn, c - np.array([4.8, 5.8, 4.8]), c + np.array([4.8, 5.8, 4.8])), 0.0)]
    for x, y, r in ((6.0, 8.3, 1.2), (3.2, -9.0, 0.95), (-9.3, -3.6, 1.15), (-2.0, 9.7, 0.9)):
        ops.append(("add", Ellipsoid(V(x, y, TURF + 0.1), (r, r * 0.8, r * 0.7), rot_matrix(10, 8, 40 * x)), 0.15))
    return ops


def kettle_ops():
    """Round-bellied kettle on a hook from the front corner of the deck."""
    pick = config.fdm_pick
    c = V(-5.6, -8.35, 3.0)
    K = Local(c, rot_matrix(0, -7, 197), 0.92)
    prof = PchipInterpolator([-1.7, -1.2, -0.2, 0.8, 1.4, 1.7], [1.2, 1.65, 1.95, 1.5, 0.95, 0.9])

    def pot(X, Y, Z):
        x, y, z = local(K, X, Y, Z)
        return smax((np.hypot(x, y) - prof(np.clip(z, -1.7, 1.7))) * 0.8, np.maximum(z - 1.7, -1.7 - z), 0.15)
    ops = [("add", Func(pot, c - 2.6, c + 2.6), 0.0), ("add", Torus(K.p((0, 0, 0.85)), K.R[:, 2], 1.42, pick(0.24, 0.32)), 0.06),
           ("add", K.ell((0, 0, 1.75), (1.0, 1.0, 0.42)), 0.06), ("add", K.sphere((0, 0, 2.3), pick(0.36, 0.5)), 0.08),
           ("add", Tube(spline([K.p((-1.3, 0, -0.3)), K.p((-2.3, 0, 0.1)), K.p((-2.6, 0, 1.0)), K.p((-3.1, 0, 1.5))], 5), np.linspace(0.62, pick(0.4, 0.5), 16)), 0.12)]
    top = K.p((0, 0, 3.75))
    ops.append(("add", Tube([K.p((1.35 * math.cos(a), 0, 1.15 + 2.6 * math.sin(a))) for a in np.linspace(0, math.pi, 19)], [pick(0.36, 0.5)] * 19), 0.08))
    ops.append(("add", Tube(spline([top + np.array([0, -0.45, -0.15]), top + np.array([0, -0.1, 0.35]), top + np.array([0.0, 0.7, 0.5]), V(-5.6, -6.6, 7.6)], 4), [pick(0.45, 0.55)] * 13), 0.1))
    return ops


HOOVES = [((3.4, -9.9), 8), ((-2.6, -9.6), -10), ((2.0, 8.6), 5), ((-6.4, 7.7), 20)]


def ground_ops(R_top, seed):
    """Short turf with a wheel rut and cloven hoof prints; tufts of taller grass."""
    n1, n2 = Noise2(3.2, seed), Noise2(0.7, seed + 1)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        rut = np.clip((1.35 - np.abs(x - 9.0 - 0.15 * np.sin(0.5 * y))) / 0.4, 0, 1)
        ridge = bump(np.abs(x - 9.0), 1.65, 0.4)
        h = 0.1 * n1(x, y) + 0.12 * (1 - rut) * n2(x, y) - 0.4 * rut + 0.18 * ridge
        for (a, b), deg in HOOVES:
            t = math.radians(deg)
            u, v = (x - a) * math.cos(t) + (y - b) * math.sin(t), -(x - a) * math.sin(t) + (y - b) * math.cos(t)
            for s in (-1, 1):
                e = np.sqrt(((u - s * 0.52) / 0.44) ** 2 + ((v + 0.1 * s * u) / 0.95) ** 2)
                h = h - 0.4 * np.clip((1.15 - e) / 0.4, 0, 1)
        top = H + TURF + h - 0.5 * np.clip((np.hypot(x, y) - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.75 * (Z - top), np.hypot(x, y) - R_top - 1)
    ops = [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.3)), 0.0)]
    rng = np.random.default_rng(seed)
    for x, y, s in ((-9.6, 2.9, 1.2), (-8.6, 5.9, 1.0), (-3.7, 8.4, 1.25), (0.4, 10.1, 1.0), (4.6, 7.3, 1.2), (6.6, -7.9, 1.1), (-9.9, -1.0, 0.95), (3.4, -7.6, 0.8), (8.0, 7.2, 0.8)):
        for i in range(config.fdm_pick(8, 5)):
            a = 2.4 * i + rng.uniform(0, 0.6)
            o = np.array([math.cos(a), math.sin(a), 0])
            q = 0.25 + 0.75 * (i / 8) ** 0.5
            p = V(x, y, 0.2) + o * 0.55 * q
            ht = s * rng.uniform(2.2, 3.2) * (1.15 - 0.45 * q)
            r0, r1 = config.fdm_pick(0.44, 0.58), config.fdm_pick(0.3, 0.52)
            ops.append(("add", Tube([p, p + o * 0.3 * q + UP * ht * 0.55, p + o * 1.0 * q + UP * ht], [r0, r0 * 0.95, r1]), config.fdm_pick(0.06, 0.15)))
    return ops


def clip(f, R, R_top):
    X, Y, Z = f.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    return f.to_manifold()


def build(seed=1851):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(0.134)
    f = Field(V(-R, -R, 1.0), V(R, R, 37.0), h)
    legs(f)
    clothes(f)
    arms(f)
    head(f)
    reins(f)
    whip(f)
    m = clip(f, R, R_top)
    g = field_from_ops(ground_ops(R_top, seed) + boulder_ops() + wagon_ops() + kettle_ops(), h, pad=0.6)
    out = bevel_base(META["diam"]) + clip(g, R, R_top) + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wagon_driver.py",
#  "items": [
#   {"id": "detail:wagon_driver", "name": "Wagon Driver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/wagon_driver.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["braids", "felt cloak", "fur-brimmed hat", "grass", "sash", "wagon board", "wagon wheel"],
#     "gear": ["kettle", "reins", "water flask"],
#     "pose": ["leaning back on the reins, one boot braced on the wagon's dash board"],
#     "race": ["human"],
#     "role": ["wagon driver"],
#     "weapons": ["whip"]}}
#  ]}
# ///
