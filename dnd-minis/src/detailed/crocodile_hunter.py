"""Crocodile Hunter (#1802), Medium NPC, 25 mm base: a swamp hunter tying a live crocodile's jaws shut.

His left boot is planted on the snout; he leans back and hauls on both ends of the rope that is wound round the jaws,
the right fist pulled up to the shoulder, the left low in front. The crocodile lies half sunk in the mud and curls right
round him: head and clawing forefoot in front, scuted back along his left side, tail lashing up out of the mud behind.

Hunter: an elliptical torso profile in a frame leaning back (`Torso`), once for the bare chest and once, grown and cut open
in front, for the crocodile-hide vest. Crocodile: `CrocHead` is one distance function with separate upper and lower jaw
profiles in a frame along the snout; the body is a tube along a spline carrying scutes and a crest.

Base: churned mud with a bow wave pushed up round the crocodile, a bitten-through boot, rushes.

Townsfolk NPC; the SRD has no crocodile hunter, so the base carries the Tribal Warrior stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, rope_ops, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Crocodile Hunter", "diam": 25.0, "size": "M", "height": 27.0, "color": (128, 112, 82)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "crocodile hunter", "armor": "none",
        "weapons": ["spear", "knife"], "gear": ["rope", "torn boot"],
        "features": ["crocodile", "crocodile-tooth hatband", "hide vest", "scars", "moustache", "mud", "rushes"],
        "pose": "one boot on a crocodile's snout, hauling the rope tight round its jaws"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
MUD = 0.45  # mud level above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(-1.2, 1.2, 10.7), rot_matrix(-22, -4, 7))  # torso frame: origin between the hips
HEAD_R = rot_matrix(10, -6, -10)  # looking down at the jaws
HEAD_C = T.p((0.0, -0.9, 12.2))
HS = 1.05

# rows: z, half-width x, half-depth y, centre y
TORSO = np.array([(-2.2, 2.3, 2.0, 0.1), (-0.4, 2.7, 2.2, 0.1), (1.8, 2.5, 1.95, 0.0), (4.0, 2.75, 2.05, -0.05), (6.0, 3.2, 2.2, -0.05),
                  (7.5, 3.15, 1.95, 0.05), (8.7, 2.05, 1.55, 0.15), (9.6, 1.35, 1.3, 0.1)])


class Torso(Func):
    """Torso in the frame T. grow offsets it; vest=True cuts it to an open-fronted waistcoat."""

    def __init__(self, grow=0.0, vest=False):
        self.g, self.vest = grow, vest
        self.f = [PchipInterpolator(TORSO[:, 0], TORSO[:, i]) for i in range(1, 4)]
        super().__init__(self._d, T.p((0, 0, 3.7)) - 7.6, T.p((0, 0, 3.7)) + 7.6)

    def _d(self, X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), T.c)]
        x, y, z0 = (T.R[0, i] * d[0] + T.R[1, i] * d[1] + T.R[2, i] * d[2] for i in range(3))
        z = np.clip(z0, TORSO[0, 0], TORSO[-1, 0])
        rx, ry, cy = (p(z) for p in self.f)
        yy = y - cy
        th, r = np.arctan2(x, -yy), np.sqrt(x * x + yy * yy)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        lo, hi = TORSO[0, 0] - z0, z0 - TORSO[-1, 0]
        if not self.vest:
            return smax(0.85 * (r - rc - self.g), np.maximum(lo, hi), 0.2)
        rc = rc + 0.3 * np.clip((2.2 - z0) / 2.5, 0, 1)  # skirt of the vest flares over the hips
        edge = 1.25 + 0.05 * np.abs(z0 - 4.5) ** 1.5 + 0.12 * np.sin(2.3 * z0)  # half-width of the front opening
        front = np.where(y < 0, edge - np.abs(x), -5.0)
        hem = -0.7 + 0.25 * np.sin(5 * th) + 0.15 * np.sin(11 * th) - z0
        return smax(smax(0.85 * (r - rc - self.g), np.maximum(hem, z0 - 8.7), 0.15), front, 0.15)


def on_torso(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=4.8)
    return q, (None if q is None else grad(f, q))


# ------------------------------------------------------------------ the crocodile's frame (the boot and the rope need it)
FWD = _n((-0.913, -0.407, -0.02))
C_R = np.stack([_n(np.cross(FWD, UP)), FWD, np.cross(_n(np.cross(FWD, UP)), FWD)], 1)
CR = Local(V(4.0, -3.7, 2.35), C_R)  # x across (+ toward the hunter), y along the snout, z up from the lip line
HEAD_Y = np.array([-3.4, 0, 2, 4, 6, 8, 9.4, 10.4, 11.1])
C_W = PchipInterpolator(HEAD_Y, [2.7, 3.15, 2.85, 2.2, 1.8, 1.6, 1.8, 1.6, 1.0])
C_T = PchipInterpolator(HEAD_Y, [2.1, 2.05, 1.75, 1.3, 1.08, 0.98, 1.2, 1.1, 0.6])
C_B = PchipInterpolator(HEAD_Y, [2.2, 2.2, 1.9, 1.6, 1.4, 1.3, 1.3, 1.2, 0.8])


def lip(y):
    """Height of the wavy lip line along the snout."""
    return 0.2 * np.sin(1.35 * y + 0.4) + 0.3 * np.clip((2.5 - y) / 3, 0, 1)


class CrocHead(Func):
    def __init__(self):
        super().__init__(self._d, CR.p((0, 4, 0)) - 9.5, CR.p((0, 4, 0)) + 9.5)

    def _d(self, X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), CR.c)]
        x, y, z = (CR.R[0, i] * d[0] + CR.R[1, i] * d[1] + CR.R[2, i] * d[2] for i in range(3))
        yy = np.clip(y, HEAD_Y[0], HEAD_Y[-1])
        w, h = C_W(yy), np.where(z > 0, C_T(yy), C_B(yy))
        r = ((np.abs(x) / w) ** 2.5 + (np.abs(z) / h) ** 2.5 + 1e-9) ** 0.4
        return smax((r - 1) * np.minimum(w, h) * 0.8, np.maximum(HEAD_Y[0] - y, y - HEAD_Y[-1]) * 0.9, 0.6)


# ------------------------------------------------------------------ legs
BOOT = CR.p((0, 4.25, 1.2))  # where the sole meets the snout
LEGS = {-1: (T.p((-1.45, 0, -0.3)), V(-4.0, -0.9, 6.9), V(-4.5, 3.0, 2.75), rot_matrix(0, 0, -28)),
        1: (T.p((1.45, -0.2, -0.3)), V(1.9, -3.7, 10.2), np.array([BOOT[0] + 0.35, BOOT[1] + 1.2, BOOT[2] + 2.2]), rot_matrix(5, 0, 6))}


def legs(f):
    """Baggy trousers bloused over tall boots: the right foot dug into the mud, the left on the snout."""
    for sx, (hip, knee, ankle, R) in LEGS.items():
        L = Local(ankle, R)  # boot frame: ankle at the origin, sole at z = -2.1, toe along -y
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = -_n(_n(hip - knee) + _n(ankle - knee))  # front of the knee
        ln = float(np.linalg.norm(ankle - knee))
        f.add(Union([Cone(hip, knee, 2.1, 1.55), Ellipsoid(knee, (1.58,) * 3), Cone(knee, knee + sh * ln * 0.42, 1.55, 1.68),
                     Ellipsoid(knee + sh * ln * 0.34 - fr * 0.3, (1.6, 1.6, 1.3), np.stack(frame(sh), 1)),
                     Ellipsoid(hip + th * 1.8 - fr * 0.4, (1.9, 1.9, 2.4), np.stack(frame(th), 1))], 0.6), k=0.7)
        # creases crossing behind and in front of the knee
        u = _n(np.cross(fr, sh))
        for c, ax, t0, sg, rr in ((knee, sh, 0.6, -1, 0.42), (knee, th, -0.9, -1, 0.42), (knee, th, -2.0, -1, 0.34), (knee, th, -3.0, -1, 0.3),
                                  (knee, th, -1.4, 1, 0.32), (knee, th, -2.5, 1, 0.28), (knee, sh, 1.2, 1, 0.32)):
            m = _n(fr * sg - ax * ((fr * sg) @ ax))
            aa = np.linspace(-1.35, 1.35, 11)
            fold_path(f, [c + ax * (t0 + 0.3 * a * a * (1 if t0 > 0 else -1)) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa],
                      rr, rr * 0.6, 0.22, t_max=3.2)
        # boot: shaft with a turned-down top, foot, sole, heel
        top = knee + sh * ln * 0.55
        f.add(Union([Cone(top, L.p((0, 0.05, -0.7)), 1.42, 1.15), L.ell((0, -1.15, -1.15), (1.12, 1.9, 0.95)),
                     L.ell((0, -2.3, -1.25), (1.1, 1.15, 0.8)), L.ell((0, 0.45, -1.2), (1.0, 1.05, 0.95))], 0.4), k=0.08)
        f.add(Disc(top - sh * 0.1, top + sh * 0.85, 1.66, 1.82, 0.25), k=0.06)
        e = config.fdm_pick(0.28, 0.45)
        f.add(Union([Disc(L.p((0, y, -1.9 - e)), L.p((0, y, -1.9 + e)), q, None, 0.12) for y, q in ((-2.25, 1.2), (-1.8, 1.24), (-1.35, 1.2), (-0.8, 1.08), (-0.2, 1.02), (0.45, 1.05))], 0.15), k=0.05)
        f.add(L.box((0, 0.78, -2.0), (1.0, 0.7, 0.42), 0.18), k=0.05)
        # ankle strap and creases over the instep
        for t0, sg, rr in ((-0.5, 1, 0.3), (-1.1, 1, 0.26), (-1.0, -1, 0.26)):
            m = _n(fr * sg - sh * ((fr * sg) @ sh))
            aa = np.linspace(-1.3, 1.3, 11)
            fold_path(f, [ankle + sh * (t0 + 0.2 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.18, t_max=2.6)
        if not config.FDM:
            f.add(Tube([L.p((1.2 * math.sin(a), -0.75 - 1.0 * math.cos(a) * 0.6, -0.55 - 0.55 * abs(math.sin(a)))) for a in np.linspace(-1.5, 1.5, 11)], [0.3] * 11), k=0.06)
            f.add(L.box((1.12, -0.75, -1.05), (0.2, 0.42, 0.42), 0.12), k=0.05)


# ------------------------------------------------------------------ torso and clothes
def clothes(f):
    f.add(Torso(), k=0.4)
    for sx in (-1, 1):  # bare chest and belly in the opening of the vest
        f.add(Ellipsoid(T.p((sx * 1.25, -1.6, 6.3)), (1.35, 0.75, 0.95), T.R), k=0.25)
        if not config.FDM:
            for z in (2.0, 3.2, 4.4):
                f.add(Ellipsoid(T.p((sx * 0.6, -1.85, z)), (0.5, 0.25, 0.48), T.R), k=0.12)
    f.sub(Cone(T.p((0, -2.45, 7.0)), T.p((0, -2.2, 1.9)), 0.24), k=0.2)
    f.add(Torso(config.fdm_pick(0.42, 0.55), vest=True), k=0.03)
    # lines of the belt and the spear's sling, taken on the smooth vest before the scutes go on
    pts = [on_torso(f, a, 0.75 + 0.1 * math.cos(math.radians(a))) for a in np.linspace(0, 360, 31)]
    lift = config.fdm_pick(0.12, 0.0)
    pts = [(q + n * lift, n) for q, n in pts if q is not None]
    # sling: from the shaft over the left shoulder, across the chest and under the right arm to the back again
    rays = np.array(spline([np.array(v, float) for v in
                            ((1.7, 0, 5.6, -0.1, 1, 0), (1.8, 0, 7.0, 0, 1, 0.3), (1.9, 0, 7.3, 0, 0.5, 0.9), (1.9, 0, 7.3, 0, -0.5, 0.9), (1.7, 0, 6.9, 0, -1, 0.1),
                             (0.9, 0, 5.7, 0, -1, 0), (-0.2, 0, 4.6, 0, -1, 0), (-1.0, 0, 3.8, -0.35, -1, 0), (-1.0, 0, 3.3, -1, -0.5, 0), (-1.0, 0, 3.1, -1, 0.3, 0), (-0.6, 0, 3.4, -0.6, 1, 0),
                             (0.4, 0, 3.9, 0, 1, 0))], 3))
    sling = [q for q in (f.surface_point(T.p(v[:3]), T.R @ _n(v[3:]), t_max=4) for v in rays) if q is not None]
    sling = [(q + grad(f, q) * lift, grad(f, q)) for q in sling]
    # crocodile-hide vest: rows of keeled scutes over the back and flanks, smaller to the front
    stp = config.fdm_pick(1.22, 1.7)
    for j, z in enumerate(np.arange(2.0, 7.6, stp)):
        for deg in np.arange(52, 310, config.fdm_pick(22, 31)):
            a = deg + (11 if j % 2 else 0)
            q, n = on_torso(f, a, z)
            if q is None:
                continue
            M = np.stack(frame(_n(T.R[:, 2] - n * (T.R[:, 2] @ n)), up=n), 1)  # x across, y out, z up
            s = 1.0 + 0.2 * math.cos(math.radians(a - 180))
            f.add(Ellipsoid(q, np.array([0.5 * s, 0.24, 0.55]) * stp / 1.22, M), k=0.06)
            if not config.FDM:
                f.add(Cone(q + n * 0.16 - M[:, 2] * 0.35, q + n * 0.2 + M[:, 2] * 0.3, 0.17), k=0.08)
    # belt with a square buckle
    strap(f, pts, 1.15, config.fdm_pick(0.36, 0.5), k=0.05)
    strap(f, sling, 0.95, config.fdm_pick(0.34, 0.5), k=0.06)
    q, n = on_torso(f, 0, 0.8)
    B = Local(q, np.stack([_n(np.cross(n, T.R[:, 2])), n, _n(T.R[:, 2] - n * (n @ T.R[:, 2]))], 1))
    f.add(B.box((0, 0.05, 0), (0.85, config.fdm_pick(0.3, 0.45), 0.8), 0.15), k=config.fdm_pick(0.03, 0.12))
    if not config.FDM:
        f.sub(B.box((0, 0.45, 0), (0.5, 0.25, 0.45), 0.08), k=0.03)
        f.add(B.box((0.1, 0.2, 0), (0.55, 0.14, 0.13), 0.08), k=0.03)
    # broad knife in a sheath on the right hip
    q, n = on_torso(f, -80, 0.6)
    K = Local(q + n * 0.45, np.stack(frame(_n(T.R @ np.array([0.1, 0.35, -1.0])), up=n), 1))
    f.add(K.box((0, 0, 1.7), (0.75, config.fdm_pick(0.42, 0.58), 2.0), 0.3), k=0.08)
    f.add(K.box((0, 0, -0.45), (0.95, config.fdm_pick(0.45, 0.6), config.fdm_pick(0.25, 0.52)), 0.15), k=0.05)
    f.add(K.cone((0, 0, -0.5), (0, 0, -2.3), 0.44, 0.52), k=0.05)
    if not config.FDM:
        for z in (-1.0, -1.5, -2.0):
            f.sub(Torus(K.p((0, 0, z)), K.R[:, 2], 0.56, 0.1), k=0.05)
    if config.FDM:
        return
    # tooth necklace on the bare chest (too fine for FDM)
    ring = []
    for a in np.linspace(-62, 62, 13):
        q, n = on_torso(f, a, 8.35 - 1.25 * math.cos(math.radians(a)) ** 3)
        ring.append((q, n))
    f.add(Tube([q + n * 0.05 for q, n in ring], [0.25] * 13), k=0.05)
    for i in (3, 4.5, 6, 7.5, 9):
        q, n = (np.asarray(ring[int(i)][k]) * (1 - i % 1) + np.asarray(ring[min(12, int(i) + 1)][k]) * (i % 1) for k in (0, 1))
        f.add(Cone(q + n * 0.12, q + n * 0.22 - T.R[:, 2] * (1.15 if i == 6 else 0.85), 0.32, config.r_feature(0.14)), k=0.05)


# ------------------------------------------------------------------ arms and rope
ARMS = {}
FISTS = {-1: V(-7.4, -1.7, 18.6), 1: V(4.5, -4.9, 15.4)}
KNOT = CR.p((0.1, 7.6, 1.45))


def arms(f):
    """Bare muscled arms with bite scars; wrapped wrists."""
    for sx, pole in ((-1, (-1.0, 0.5, -0.35)), (1, (1.0, 0.25, -0.45))):
        hand = FISTS[sx]
        S = T.p((sx * 3.3, 0.1, 7.4))
        E, W = two_bone(S, hand, 4.9, 5.0, pole)
        d, b = _n(W - E), _n(E - S)
        W = W - d * 1.1
        ARMS[sx] = (S, E, W, hand)
        inn = _n(_n(S - E) + d)  # inside of the elbow
        f.add(Union([Ellipsoid(S + b * 0.5, (1.55, 1.5, 1.85), np.stack(frame(b), 1)), Cone(S, E, 1.25, 0.92),
                     Ellipsoid(S + b * 2.7 + inn * 0.42, (1.0, 1.05, 1.45), np.stack(frame(b), 1)),
                     Ellipsoid(S + b * 2.5 - inn * 0.42, (0.95, 0.95, 1.55), np.stack(frame(b), 1)),
                     Sphere(E - inn * 0.12, 0.92), Cone(E, W, 0.95, 0.62),
                     Ellipsoid(E + d * 1.35 + inn * 0.1, (1.12, 1.05, 1.5), np.stack(frame(d), 1))], 0.25), k=0.35)
        f.add(Cone(W, hand - d * 0.35, 0.62, 0.66), k=0.15)
        for t in (0.0, 0.42, 0.84) if not config.FDM else (0.4,):  # wrist wrapping
            f.add(Disc(W - d * (t + 0.28), W - d * (t - 0.24), 0.9, 0.86, 0.15) if not config.FDM else Disc(W - d * 1.0, W + d * 0.2, 0.98, 0.95, 0.2), k=0.05)
        # scars: a crescent of tooth marks on the upper arm, long rakes down the forearm
        side = _n(np.array([sx * 0.55, -1.0, 0.25]))
        su = _n(np.cross(b, side))
        for i in range(5):
            a = -0.8 + 0.4 * i
            q = f.surface_point(S + b * (2.1 + 1.0 * math.cos(1.5 * a)), side * math.cos(a) + su * math.sin(a), t_max=3)
            if q is not None and not config.FDM:
                f.sub(Sphere(q + grad(f, q) * 0.05, 0.24), k=0.1)
        for o in (-0.42, 0.0, 0.42):
            fold_path(f, [E + d * t for t in np.linspace(0.5, 2.5, 8)], [_n(side + np.cross(d, side) * (o + 0.12 * t)) for t in np.linspace(0, 1, 8)],
                      config.fdm_pick(0.2, 0.3), 0.12, 0.08, t_max=2.4)


def rope(f):
    """Three turns round the jaws, a knot on top, and both ends hauled up to the fists, their tails hanging free."""
    r = config.fdm_pick(0.47, 0.58)
    lines = []
    for y in (6.75, 7.6, 8.45):
        w, t, b = C_W(y) + 0.12, C_T(y) + 0.12, C_B(y) + 0.1
        ring = []
        for a in np.linspace(0, 2 * math.pi, 37):
            c, s = math.cos(a), math.sin(a)
            e = (abs(c) ** 2.5 + abs(s) ** 2.5) ** -0.4
            ring.append(CR.p((w * c * e, y + 0.18 * c, (t if s > 0 else b) * s * e)))
        lines.append(ring)
    f.add(Ellipsoid(KNOT, (1.0, 1.15, 0.7), C_R), k=0.12)
    for o in (-1, 1):
        f.add(Torus(KNOT + C_R[:, 0] * 0.3 * o + UP * 0.15, _n(C_R[:, 1] + 0.7 * o * C_R[:, 0]), 0.62, r * 0.85), k=0.05)
    for sx in (-1, 1):
        h = FISTS[sx]
        ax = _n(h - KNOT)
        # dead straight from the knot to the fist: it is under load
        tail = [h, h + ax * 1.3, h + ax * 1.9 + V(sx * 0.9, -0.3, 0.1 - H), h + V(sx * 1.9, -0.7, 0.2 - H), h + V(sx * 2.2, -0.8, -1.9 - H), h + V(sx * 1.9, -0.9, -4.2 - H)]
        lines.append(list(np.linspace(KNOT, h - ax * 0.2, 14)))
        lines.append(spline(tail, 6))
        e = lines[-1][-1]
        f.add(Sphere(e, r * 1.45), k=0.08)  # whipped end
    for Q in lines:
        f.add(Tube(Q, [r * (0.95 if not config.FDM else 1.0)] * len(Q)), k=0.04)
        if not config.FDM:
            f.apply_ops(rope_ops(Q, r))
    for sx in (-1, 1):
        S, E, W, hand = ARMS[sx]
        ax = _n(hand - KNOT)
        f.apply_ops(grip_ops(hand, ax, _n(W - hand), r * 1.05, s=1.18))


# ------------------------------------------------------------------ spear on the back
def spear(f):
    a, b = T.p((3.7, 3.35, -3.0)), T.p((-3.6, 2.7, 11.1))
    d = _n(b - a)
    r = config.r_haft(0.5)
    f.add(Cone(a, b, r), k=0.05)
    f.add(Cone(a - d * 0.4, a + d * 0.6, r + 0.14), k=0.05)
    L = Local(b, np.stack(frame(d, up=T.R[:, 1]), 1))
    f.add(L.cone((0, 0, -1.6), (0, 0, 0.6), 0.68, 0.6), k=0.06)
    t = config.fdm_pick(0.42, 0.62)
    prof = PchipInterpolator([0, 0.5, 1.5, 3.2, 4.6], [0.55, 0.9, 1.15, 0.8, config.fdm_pick(0.2, 0.4)])

    def blade(X, Y, Z):
        q = [A - c for A, c in zip((X, Y, Z), L.c)]
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        w = prof(np.clip(z, 0, 4.6))
        th = t * (1.35 - 0.8 * np.clip(np.abs(x) / w, 0, 1))  # midrib to edge
        return smax(smax(np.abs(y) - th, (np.abs(x) - w) * 0.85, 0.12), np.maximum(-z, z - 4.6), 0.12)
    f.add(Func(blade, L.p((0, 0, 2.3)) - 3.2, L.p((0, 0, 2.3)) + 3.2), k=0.08)
    if not config.FDM:
        for z in (-1.3, -0.9, -0.5):
            f.add(Torus(L.p((0, 0, z)), d, 0.68, 0.16), k=0.04)
        for z in (-0.4, 0.4, 1.2):
            f.add(Torus(L.p((0, 0, z - 9.5)), d, 0.55, 0.2), k=0.05)
    # packing between the shaft and the vest, so it rests on the back
    for z in (1.5, 4.5, 7.0):
        u = (z + 3.2) / 18.6
        p = a + (b - a) * u
        f.add(Cone(p, T.p((T.R.T @ (p - T.c)) * np.array([0.9, 0, 1]) + np.array([0, 1.4, 0])), 0.55, 0.8), k=0.2)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(T.p((0, 0.1, 8.6)), L.p((0, 0.35, -1.2)), 1.55, 1.4), k=0.4)  # bull neck
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.15, age=0.0)
    f.apply_ops(body + det)
    f.add(L.ell((0, -2.7, -0.72), (0.4, 0.34, 0.32)), k=0.12)  # broken nose
    # teeth clenched with the effort
    f.add(L.ell((0, -1.75, -1.6), (1.0, 0.5, 0.62)), k=0.2)
    f.sub(L.ell((0, -2.35, -1.55), (0.78, 0.36, 0.36)), k=0.06)
    f.add(L.ell((0, -1.95, -1.55), (0.76, 0.24, 0.34)), k=0.02)
    if not config.FDM:
        f.sub(L.cone((-0.75, -2.12, -1.55), (0.75, -2.12, -1.55), 0.07), k=0.02)
        for x in (-0.45, -0.15, 0.15, 0.45):
            f.sub(L.cone((x, -2.18, -1.3), (x, -2.18, -1.8), 0.06), k=0.02)
    f.add(L.ell((0, -2.05, -2.15), (0.75, 0.42, 0.42)), k=0.15)  # jutting chin
    f.sub(L.ell((0, -2.5, -2.2), (0.1, 0.2, 0.25)), k=0.1)
    for sx in (-1, 1):
        # brows drawn down hard to the nose
        Q = spline([L.p((sx * 0.22, -2.3, 0.42)), L.p((sx * 0.75, -2.22, 0.72)), L.p((sx * 1.35, -1.75, 0.62))], 4)
        f.add(Tube(Q, np.linspace(rf(0.32), rf(0.2), len(Q))), k=0.07)
        f.add(L.ell((sx * 0.68, -1.93, 0.02), (0.42, 0.3, 0.34)), k=0.02)
        if not config.FDM:  # pouched lower lid, small dark pupil
            f.add(Tube([L.p((sx * (0.68 + 0.46 * math.sin(a)), -2.1 + 0.22 * math.sin(a) ** 2, 0.0 - 0.36 * math.cos(a))) for a in np.linspace(-1.2, 1.2, 7)], [0.12] * 7), k=0.06)
            f.sub(L.sphere((sx * 0.64, -2.3, 0.02), 0.14), k=0.03)
        # long moustache, down past the corners of the mouth and flicked out
        Q = spline([L.p((sx * 0.08, -2.5, -1.08)), L.p((sx * 0.7, -2.42, -1.12)), L.p((sx * 1.15, -2.05, -1.7)), L.p((sx * 1.3, -1.95, -2.5)), L.p((sx * 1.62, -2.0, -2.95))], 5)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.7, 1], [0.3, 0.42, 0.38, rf(0.2)])), k=0.07)
        # sideburns
        f.add(Tube([L.p((sx * 1.75, -0.45, 0.6)), L.p((sx * 1.66, -0.6, -0.5)), L.p((sx * 1.48, -0.85, -1.4))], [0.32, 0.38, rf(0.25)]), k=0.1)
    if not config.FDM:  # scar across the left cheek and brow
        f.sub(Cone(L.p((0.95, -2.1, 0.85)), L.p((1.15, -1.95, -0.95)), 0.13), k=0.05)
    # hair tied at the nape
    for i, a in enumerate(np.radians((118, 140, 160, 180, 200, 220, 242))):
        d = np.array([math.sin(a), -math.cos(a), 0])
        Q = spline([L.p(np.array([0, 0.3, 0.9]) + d * np.array([1.75, 2.0, 0])), L.p(np.array([0, 0.4, -0.4]) + d * np.array([1.75, 2.0, 0])), L.p((d[0] * 0.5, 2.0, -1.7))], 4)
        f.add(Tube(Q, [0.5] * len(Q)), k=config.fdm_pick(0.1, 0.3))
    f.add(L.ell((0, 2.1, -1.75), (0.6, 0.55, 0.42)), k=0.1)
    f.add(Tube(spline([L.p((0, 2.1, -1.8)), L.p((0.2, 2.7, -2.6)), L.p((0.6, 2.7, -3.6))], 5), np.interp(np.linspace(0, 1, 11), [0, 0.5, 1], [0.5, 0.62, rf(0.25)])), k=0.08)
    # broad hat, pulled down, one side pinned up; a band of crocodile teeth
    K = Local(L.p((0, 0.2, 1.25)), HEAD_R @ rot_matrix(-9, 4, 0), HS)
    t = config.fdm_pick(0.47, 0.66)

    def brim(X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), K.c)]
        x, y, z = ((K.R[0, i] * d[0] + K.R[1, i] * d[1] + K.R[2, i] * d[2]) / HS for i in range(3))
        a, r = np.arctan2(x, -y), np.sqrt((x / 0.98) ** 2 + (y / 1.05) ** 2)
        q = np.clip((r - 1.9) / 1.9, 0, 1.2)
        zc = q ** 1.6 * (1.0 * np.abs(np.sin(a)) ** 2 - 0.3 + 0.12 * np.sin(3 * a + 1)) + 0.05
        rim = 3.75 + 0.1 * np.sin(5 * a)
        nick = np.hypot(x - 2.9, y + 2.5) - 0.62  # a bite out of the brim
        return smax(smax((np.abs(z - zc) - t * (1 + 0.35 * q * np.abs(np.sin(a)))) * 0.8, r - rim, 0.35), -nick, 0.1) * HS
    f.add(Func(brim, K.c - 4.8, K.c + 4.8), k=0.08)
    f.add(Union([K.cone((0, 0, 0.1), (0, 0.1, 1.5), 1.98, 1.75), K.ell((0, 0.1, 1.7), (1.75, 1.95, 1.4))], 0.3), k=0.15)
    f.sub(K.ell((0, 0.0, 3.45), (0.5, 1.7, 0.85)), k=0.5)
    for sx in (-1, 1):
        f.sub(K.ell((sx * 1.75, -1.25, 2.6), (0.55, 0.8, 0.8)), k=0.45)
    f.add(Torus(K.p((0, 0, 0.62)), K.R[:, 2], 2.02 * HS, config.fdm_pick(0.3, 0.4)), k=0.1)
    n = config.fdm_pick(13, 8)
    for i in range(n):  # teeth stand up round the crown
        a = 2 * math.pi * (i + 0.5) / n
        d = np.array([math.sin(a), -math.cos(a), 0])
        f.add(K.cone(d * 2.05 + np.array([0, 0, 0.55]), d * 2.3 + np.array([0, 0, 1.45 + 0.12 * (i % 2)]), config.fdm_pick(0.42, 0.52), config.fdm_pick(0.2, 0.5)), k=0.05)
    CROWN = float(K.p((0, 0.1, 3.0))[2] - H)


# ------------------------------------------------------------------ crocodile
BODY = [V(*p) for p in ((4.2, -3.6, 2.0), (6.7, -1.9, 2.0), (8.1, 1.4, 1.9), (7.3, 5.2, 1.8), (4.4, 8.1, 1.5), (0.9, 9.3, 1.5), (-2.6, 9.4, 2.7), (-5.4, 8.5, 5.0), (-6.7, 7.3, 8.0), (-6.0, 6.7, 10.6))]
BODY_R = [2.5, 2.6, 2.75, 2.5, 2.1, 1.75, 1.45, 1.15, 0.85, config.r_haft(0.5)]


def c_surface(f, y, a):
    """Point of the skull's surface at y along the snout, a radians round from the top."""
    return f.surface_point(CR.p((0, y, 0)), C_R @ np.array([math.sin(a), 0, math.cos(a)]), t_max=4.5)


def croc(f):
    fd = config.FDM
    Q = np.array(spline(BODY, 8))
    u = np.linspace(0, 1, len(Q))
    R = PchipInterpolator(np.linspace(0, 1, len(BODY)), BODY_R)(u)
    f.add(Tube(Q, R), k=0.0)
    f.add(CrocHead(), k=0.7)
    Tn = np.gradient(Q, axis=0)
    Tn /= np.linalg.norm(Tn, axis=1)[:, None]
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]

    def at(sv):
        p, t = (np.array([np.interp(sv, s, A[:, k]) for k in range(3)]) for A in (Q, Tn))
        t = _n(t)
        # the back keeps facing up, and faces outward where the tail stands on end
        ref = UP + 1.2 * max(0.0, t[2]) * _n(np.array([p[0], p[1], 0])) * (1 if t[2] > 0.3 else 0)
        up = _n(ref - t * (ref @ t))
        return p, t, up, np.cross(t, up), float(np.interp(sv, s, R))
    # scutes in transverse rows over neck and back, a pair of crests on the tail merging into one
    stp = config.fdm_pick(1.3, 1.75)
    for j, sv in enumerate(np.arange(2.6, s[-1] - 0.8, stp)):
        p, t, up, sd, r = at(sv)
        tail = sv > 15.5
        m = 5 if not tail else (2 if sv < 22 else 1)
        for i in range(m):
            a = (i - (m - 1) / 2) * (0.5 if not tail else 0.62)
            n = up * math.cos(a) + sd * math.sin(a)
            M = np.stack([np.cross(n, t), n, t], 1)
            if tail:
                h = (1.0 if m == 2 else 1.25) * min(1, 0.45 + r / 2.2)
                b = p + n * (r - 0.25)
                f.add(Union([Cone(b - t * 0.45, b + n * h + t * 0.35, config.fdm_pick(0.52, 0.66), config.fdm_pick(0.38, 0.6)),
                             Cone(b + t * 0.4, b + n * h + t * 0.35, config.fdm_pick(0.5, 0.66), config.fdm_pick(0.38, 0.6))], 0.15), k=0.08)
            else:
                f.add(Ellipsoid(p + n * r, np.array([r * 0.25, 0.3, stp * 0.44]), M), k=0.08)
                f.add(Cone(p + n * (r + 0.18) - t * 0.4, p + n * (r + 0.34) + t * 0.35, config.fdm_pick(0.2, 0.36)), k=0.1)
    # tail and flank scales: shallow rings and rows of small scales
    if not fd:
        for sv in np.arange(15.8, s[-1] - 1, 0.95):
            p, t, up, sd, r = at(sv)
            f.sub(Torus(p, t, r + 0.12, 0.2), k=0.08)
        for j, sv in enumerate(np.arange(3.0, 15.5, 0.8)):
            p, t, up, sd, r = at(sv)
            for g in (-1, 1):
                for i in range(3):
                    a = g * (1.33 + 0.27 * i + 0.13 * (j % 2))
                    n = up * math.cos(a) + sd * math.sin(a)
                    f.add(Ellipsoid(p + n * (r - 0.02), (0.36, 0.36, 0.36)), k=0.05)
    # ---- head
    def side_x(y, z):
        w, h = float(C_W(y)), float(C_T(y) if z > 0 else C_B(y))
        return w * (1 - min(0.98, abs(z) / h) ** 2.5) ** 0.4
    ys = np.linspace(-0.6, 10.7, 30)
    for g in (-1, 1):
        lipl = [CR.p((g * (side_x(y, lip(y)) + 0.02), y, lip(y))) for y in ys]
        f.sub(Tube(lipl, [config.fdm_pick(0.28, 0.3)] * len(lipl)), k=0.06)
        # interlocked teeth, outside the closed lips: uppers down, lowers up, the big fourth lower in its notch
        for i, y in enumerate(np.arange(1.9, 10.7, config.fdm_pick(0.72, 1.15))):
            if 6.2 < y < 9.0:
                continue  # under the rope
            up_ = i % 2 == 0
            big = 1.3 if (up_ and 4 < y < 5) or (not up_ and y > 9.0) else 1.0
            z0 = lip(y) + (0.12 if up_ else -0.12)
            z1 = z0 + (-0.95 if up_ else 0.85) * big
            f.add(Cone(CR.p((g * (side_x(y, z0) - 0.02), y, z0)), CR.p((g * (side_x(y, z1) + 0.12), y + 0.05, z1)), config.fdm_pick(0.34, 0.45) * big ** 0.5, config.fdm_pick(0.15, 0.4)), k=0.03)
        # jaw muscle, orbits, lids, rolling eye with a slit pupil, bony ridge down the snout
        f.add(CR.ell((g * 2.55, -0.6, -0.2), (0.95, 1.7, 1.35)), k=0.4)
        f.add(CR.ell((g * 1.4, 1.35, 1.7), (0.85, 1.15, 0.95), rot_matrix(0, 0, g * 10)), k=0.3)
        e = CR.p((g * 1.88, 1.6, 1.95))
        f.add(Sphere(e, 0.55), k=0.04)
        if not fd:
            f.add(CR.ell((g * 1.55, 1.5, 2.35), (0.7, 1.15, 0.36), rot_matrix(0, g * 28, 0)), k=0.15)
            f.add(CR.ell((g * 2.0, 1.55, 1.4), (0.5, 0.95, 0.3)), k=0.15)
            f.sub(CR.ell((g * 2.44, 1.68, 1.98), (0.16, 0.1, 0.36)), k=0.03)
        f.add(Tube([CR.p((g * (1.05 - 0.09 * k), 2.6 + 0.85 * k, C_T(2.6 + 0.85 * k) - 0.05)) for k in range(5)], np.linspace(0.42, 0.3, 5)), k=0.2)
        f.add(CR.ell((g * 0.5, 10.0, 1.12), (0.5, 0.62, 0.4)), k=0.2)  # nostrils
        f.sub(CR.ell((g * 0.5, 10.1, 1.52), (0.17, 0.3, 0.25)), k=0.06)
        f.add(CR.ell((g * 1.6, -1.6, 1.75), (0.75, 0.9, 0.5)), k=0.25)  # corner of the skull table
        if not fd:  # sensory pits
            rng = np.random.default_rng(5 + g)
            for _ in range(26):
                y, z = rng.uniform(2.5, 10.2), rng.uniform(-0.9, 0.75)
                if abs(z - lip(y)) > 0.32:
                    f.sub(Sphere(CR.p((g * (side_x(y, z) + 0.06), y, z)), 0.15), k=0.05)
    if not fd:  # flat plates over the skull, small scales on the cheeks
        rng = np.random.default_rng(11)
        for _ in range(70):
            y, a = rng.uniform(-2.8, 2.4), rng.uniform(-1.45, 1.45)
            if abs(a) > 0.45 and y > 0.2:
                continue
            q = c_surface(f, y, a)
            if q is not None:
                f.add(Ellipsoid(q, np.array([0.42, 0.5, 0.42]) * rng.uniform(0.75, 1.1), C_R), k=0.05)
    for y in (-2.6, -1.4):
        for x in (-0.55, 0.55):
            f.add(CR.ell((x, y, 2.05), (0.5, 0.52, 0.42)), k=0.1)
    # ---- near forefoot, clawing at the mud
    sh, el, wr = V(6.6, -2.9, 1.9), V(8.0, -4.8, 2.7), V(6.1, -6.8, 1.0)
    f.add(Union([Cone(sh, el, 1.45, 0.98), Cone(el, wr, 1.0, 0.72), Ellipsoid((el + wr) / 2, (0.95, 1.0, 0.9)), Ellipsoid(wr - UP * 0.2, (1.1, 1.0, 0.6))], 0.3), k=0.35)
    if not fd:
        for k in range(5):
            for o in (-0.5, 0.1, 0.7):
                q = f.surface_point(sh + (el - sh) * (0.35 + 0.17 * k), np.array([0.5 + o * 0.6, -0.6, 0.7 - 0.5 * o]), t_max=2.5)
                if q is not None:
                    f.add(Ellipsoid(q, (0.36, 0.36, 0.3)), k=0.05)
    for k, a in enumerate(np.radians((178, 208, 238, 268, 298)) if not fd else np.radians((180, 219, 258, 297))):
        d = np.array([math.cos(a), math.sin(a), 0])
        l = config.fdm_pick(1.65, 1.45) + 0.35 * math.sin(math.pi * k / 4)
        kn, tp = wr + d * l * 0.62 + UP * 0.18, wr + d * l * 1.15 - UP * 0.3
        f.add(Union([Cone(wr - UP * 0.1, kn, 0.45, 0.42), Cone(kn, tp, 0.42, config.fdm_pick(0.36, 0.55))], 0.05), k=0.12)
        f.add(Cone(tp, tp + d * config.fdm_pick(0.75, 0.4) - UP * 0.42, config.fdm_pick(0.34, 0.55), config.r_feature(0.16)), k=0.05)


# ------------------------------------------------------------------ base dressing
def mud_ops(R_top, seed):
    """Churned mud: pushed up round the crocodile and the boot, sliding ridges behind them."""
    n1, n2, n3 = Noise2(2.8, seed), Noise2(1.1, seed + 1), Noise2(3.6, seed + 2)
    Q = np.array(spline(BODY[:7], 5) + [CR.p((0, y, 0)) for y in np.linspace(0, 11, 9)])
    foot = LEGS[-1][2]

    def fn(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        dist = np.full(np.broadcast(X[..., :1], Y[..., :1]).shape, 99.0)
        for q in Q:
            dist = np.minimum(dist, np.hypot(X[..., :1] - q[0], Y[..., :1] - q[1]))
        h = 0.16 * n1(X[..., :1], Y[..., :1]) + 0.1 * n2(X[..., :1], Y[..., :1])
        wob = dist + 0.35 * n3(X[..., :1], Y[..., :1])
        h = h + 0.7 * np.exp(-((wob - 2.7) / 0.6) ** 2) + 0.28 * np.exp(-((wob - 4.3) / 0.45) ** 2)
        df = np.hypot((X[..., :1] - foot[0]), (Y[..., :1] - foot[1] + 1.2) * 0.75)
        h = h + 0.6 * np.exp(-((df - 2.1) / 0.55) ** 2) + 0.2 * np.exp(-((df - 3.4) / 0.45) ** 2)
        top = H + MUD + h - 0.75 * np.clip((r[..., :1] - R_top + 1.3) / 1.1, 0, 1) ** 2
        return np.maximum(0.7 * (Z - top), r - R_top - 1)
    ops = [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.9)), 0.0)]
    rng = np.random.default_rng(seed)
    for _ in range(16):  # clods thrown out
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4, 10.4)
        s = rng.uniform(0.35, 0.6)
        ops.append(("add", Ellipsoid(V(r * math.cos(a), r * math.sin(a), MUD + 0.25), (s * 1.2, s, s * 0.8)), 0.2))
    return ops


def torn_boot_ops():
    """The last hunter's boot, standing in the mud with its toe bitten off: hollow, the upper torn in scallops."""
    L = Local(V(-8.3, -3.0, 2.2), rot_matrix(4, 10, -24))
    ops = [("add", Union([L.cone((0, 0.6, -0.8), (0, 0.8, 2.6), 1.1, 1.3), L.ell((0, -0.6, -0.95), (1.1, 1.9, 1.0))], 0.4), 0.0),
           ("add", L.box((0, -0.6, -1.8), (1.14, 2.0, config.fdm_pick(0.28, 0.45)), 0.2), 0.05),
           ("add", Torus(L.p((0, 0.8, 2.7)), L.R[:, 2], 1.12, config.fdm_pick(0.42, 0.55)), 0.08),
           ("sub", L.cone((0, 0.75, config.fdm_pick(1.9, 2.7)), (0, 0.8, 5.0), config.fdm_pick(0.55, 0.42), config.fdm_pick(0.66, 0.5)), 0.1),
           ("sub", L.ell((1.3, 0.2, 3.5), (0.55, 0.7, 0.45)), 0.2)]  # tear in the top
    for x, z, q in ((-0.75, -0.9, 0.7), (0.05, -0.35, 0.8), (0.85, -0.95, 0.7)):  # the bite
        ops.append(("sub", L.sphere((x, -2.35, z), q), 0.05))
    if not config.FDM:
        ops.append(("sub", L.ell((0, -1.7, -0.95), (0.45, 0.6, 0.35)), 0.1))
        for i in range(4):  # laces
            z = 0.1 + 0.55 * i
            ops.append(("add", L.cone((-0.4, -0.5 + 0.06 * i, z), (0.4, -0.5 + 0.06 * i, z + 0.28), 0.17), 0.04))
    return ops


def rush_ops():
    ops = []
    r = config.r_haft(0.45)
    for (x, y), (dx, dy), h in (((-9.6, 1.6), (-0.6, -0.4), 9.6), ((-9.3, 3.2), (0.1, 0.5), 11.6), ((-8.4, 4.6), (-0.7, 0.7), 8.2)):
        Q = np.array(spline([V(x, y, -0.2), V(x + dx * 0.3, y + dy * 0.3, h * 0.55), V(x + dx, y + dy, h)], 6))
        ops.append(("add", Tube(Q, [r + 0.08] * len(Q)), 0.08))
        d = _n(Q[-1] - Q[-3])
        ops.append(("add", Cone(Q[-1] - d * 2.4, Q[-1] - d * 0.6, 0.78, 0.74), 0.06))
        ops.append(("add", Cone(Q[-1] - d * 0.4, Q[-1] + d * 0.5, r, config.r_feature(0.3)), 0.06))
    for (x, y), (dx, dy), h in (((-9.9, 0.6), (-0.7, -1.5), 5.0), ((-9.2, 2.4), (1.5, 0.2), 5.6), ((-8.7, 4.0), (-1.2, 0.5), 6.4)):
        Q = spline([V(x, y, -0.2), V(x + dx * 0.25, y + dy * 0.25, h * 0.6), V(x + dx * 0.7, y + dy * 0.7, h), V(x + dx, y + dy, h - 0.9)], 5)
        ops.append(("add", Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.62, 0.55, config.r_feature(0.35)])), 0.1))
    return ops


def build(seed=1802):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(0.124)
    f = Field(V(-R, -R, -0.7), V(R, R, 31.5), h)
    legs(f)
    clothes(f)
    arms(f)
    spear(f)
    head(f)
    rope(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    c = Field(V(-R, -R, -0.7), V(R, R, 13.0), h)
    croc(c)
    Xc, Yc, Zc = c.grid()
    band = np.abs(c.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, c.d.shape)[band] for A in (Xc, Yc, Zc))
    c.d[band] += (config.fdm_pick(0.05, 0.02) * Noise3(0.55, seed)(Xb, Yb, Zb)).astype(np.float32)
    rim = np.sqrt(Xc ** 2 + Yc ** 2) - np.where(Zc < H + 1.0, R_top - 0.1, R - 0.1)
    c.d = np.maximum(np.maximum(c.d, (H - 0.6) - np.broadcast_to(Zc, c.d.shape)), rim).astype(np.float32)
    c.fill_voids()
    ground = field_from_ops(mud_ops(R_top, seed) + torn_boot_ops() + rush_ops(), h, pad=0.6)
    Xg, Yg, Zg = ground.grid()
    rim = np.sqrt(Xg ** 2 + Yg ** 2) - np.where(Zg < H + 1.0, R_top - 0.1, R - 0.1)
    ground.d = np.maximum(np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)), rim).astype(np.float32)
    ground.fill_voids()
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    out = base + ground.to_manifold() + c.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crocodile_hunter.py",
#  "items": [
#   {"id": "detail:crocodile_hunter", "name": "Crocodile Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/crocodile_hunter.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["swamp"],
#     "features": ["crocodile", "crocodile-tooth hatband", "hide vest", "moustache", "mud", "rushes", "scars"],
#     "gear": ["rope", "torn boot"],
#     "pose": ["one boot on a crocodile's snout, hauling the rope tight round its jaws"],
#     "race": ["human"],
#     "role": ["crocodile hunter"],
#     "weapons": ["knife", "spear"]}}
#  ]}
# ///
