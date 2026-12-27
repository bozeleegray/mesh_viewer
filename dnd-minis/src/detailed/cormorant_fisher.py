"""Cormorant Fisher (#1815), Medium NPC, 25 mm base: a night fisher in his punt, calling in a cormorant with its throat full.

He stands braced in the boat with his left foot up on the foredeck, the leashes held high in his left fist, and leans out over
the side to take the bird by the neck: it has landed on the gunwale, wings still up, with a fish too big for the ring round its
throat. A second cormorant swims in with its own catch on the other side; the iron fire basket burns on its pole over the bow.

Boat: one distance function (`Hull`) in a frame along the keel. Straw skirt: a radius table (`Skirt`) thrown over the legs, so
the straw drapes on the raised thigh. Birds: `bird` builds both from the neck path and the wing points.

Townsfolk NPC; the SRD has no cormorant fisher, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator, RegularGridInterpolator
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, rope_ops
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.fisherman import fish_ops
from detailed.folk import Torus, basket_ops
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Cormorant Fisher", "diam": 25.0, "size": "M", "height": 26.0, "color": (92, 104, 118)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "cormorant fisher", "armor": "none",
        "weapons": ["knife"], "gear": ["leashes", "fire basket", "fish basket", "boat"],
        "features": ["cormorants", "straw skirt", "headcloth", "goatee", "straw sandals", "fish", "flames"],
        "pose": "foot up on the bow of a punt, leashes held high, reaching over the side for a cormorant with a full throat"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
WATER = 0.5  # water level above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


# ------------------------------------------------------------------ boat frame: s along the keel to the bow, v to port, z up
YAW = math.radians(20)
KEEL = np.array([math.sin(YAW), -math.cos(YAW), 0])
PORT = np.array([math.cos(YAW), math.sin(YAW), 0])
HS_ = np.array([-10.6, -7, -3, 1, 4, 7, 9.5, 11.7])
HALF = PchipInterpolator(HS_, [3.7, 4.6, 5.1, 5.1, 4.6, 3.35, 1.9, 0.55])
TOP = PchipInterpolator(HS_, [3.7, 3.3, 3.1, 3.1, 3.3, 3.9, 4.7, 5.9])
FLOOR, DECK = 1.3, 5.2  # floor boards; the foredeck starts at s = DECK


def B(s, v, z):
    return V(0, 0, z) + KEEL * s + PORT * v


class Hull(Func):
    def __init__(self):
        super().__init__(self._d, V(-13, -13, -0.7), V(13, 13, 7))

    def _d(self, X, Y, Z):
        s, v, z = X * KEEL[0] + Y * KEEL[1], X * PORT[0] + Y * PORT[1], Z - H
        sc = np.clip(s, HS_[0], HS_[-1])
        w, t = HALF(sc), TOP(sc)
        q = np.clip(z / t, 0, 1)
        side = np.abs(v) - w * (0.8 + 0.2 * q)
        lap = 0.0 if config.FDM else -0.2 * (np.exp(-((q - 0.4) / 0.05) ** 2) + np.exp(-((q - 0.68) / 0.05) ** 2))  # plank seams
        out = smax(0.9 * (side - lap), np.maximum(z - t, np.maximum(HS_[0] - s, s - HS_[-1] + 0.6 * (1 - q))), 0.15)
        wall = config.fdm_pick(0.95, 1.15)
        hold = np.maximum(np.maximum(0.9 * (side + wall), HS_[0] + wall - s), np.maximum(s - DECK, FLOOR - z))
        deck = np.maximum(np.maximum(0.9 * (side + wall * 0.7), DECK + 0.3 - s), t - 0.35 - z)  # deck sunk inside the rail
        out = smax(out, -hold, 0.1)
        if not config.FDM:
            gap = np.abs((v + 0.6) % 1.45 - 0.72) - 0.1  # seams of the floor and deck boards
            groove = np.maximum(gap, np.where(s < DECK, FLOOR - 0.22, t - 0.57) - z)
            inside = np.maximum(side + wall, HS_[0] + wall - s)
            out = np.maximum(out, -np.maximum(groove, inside))
        return smax(out, -deck, 0.08)


def boat(f):
    f.add(Hull(), k=0.0)
    r = config.fdm_pick(0.42, 0.55)
    ss = np.linspace(HS_[0] + 0.3, HS_[-1] - 0.2, 26)
    for g in (-1, 1):  # rubbing strake under the rail
        f.add(Tube([B(s, g * (HALF(s) - 0.05), TOP(s) - 0.25) for s in ss], [r] * len(ss)), k=0.08)
    f.add(Tube([B(HS_[0] + 0.3, v, TOP(HS_[0]) - 0.2) for v in (-3.6, 0, 3.6)], [r * 1.1] * 3), k=0.08)
    f.add(Tube([B(11.3, 0, 0.3), B(11.5, 0, 3.6), B(11.6, 0, 6.6)], [0.6, 0.62, 0.7]), k=0.12)  # stem post
    f.add(Tube([B(DECK + 0.1, v, TOP(DECK) - 0.45) for v in (-3.9, 0, 3.9)], [0.5] * 3), k=0.1)  # deck beam
    for s in (-5.2, -1.4, 2.6):  # frames
        for g in (-1, 1):
            f.add(Tube([B(s, g * (HALF(s) * 0.8 - 1.2), FLOOR), B(s, g * (HALF(s) * 0.86 - 0.8), FLOOR + 0.6), B(s, g * (HALF(s) - 0.95), TOP(s) - 0.4)], [0.45] * 3), k=0.1)


# ------------------------------------------------------------------ man: frames
T = Local(V(-0.3, 1.5, 11.4), rot_matrix(13, -13, -8))  # torso frame, origin between the hips: leaning out to his right and forward
HEAD_R = rot_matrix(16, -8, -30)  # looking down at the bird
HEAD_C = T.p((-0.1, -0.75, 11.9))
HS = 1.05
TORSO = np.array([(-2.2, 2.35, 2.0, 0.1), (-0.4, 2.6, 2.15, 0.1), (1.8, 2.45, 1.95, 0.0), (4.0, 2.7, 2.05, -0.05), (6.0, 3.05, 2.15, -0.05),
                  (7.4, 2.95, 1.9, 0.05), (8.6, 1.95, 1.5, 0.15), (9.4, 1.35, 1.3, 0.1)])


class Torso(Func):
    """Jacketed torso in the frame T: a superposed elliptical profile."""

    def __init__(self, grow=0.0):
        self.g = grow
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
        return smax(0.85 * (r - rc - self.g), np.maximum(TORSO[0, 0] - z0, z0 - TORSO[-1, 0]), 0.2)


def on_torso(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=4.8)
    return q, (None if q is None else grad(f, q))


# ------------------------------------------------------------------ legs
DECK_Z = float(TOP(6.6)) - 0.35
_dk = B(6.3, 1.0, DECK_Z + 1.75)
LEGS = {-1: (T.p((-1.4, 0, -0.3)), None, V(-2.0, 2.3, FLOOR + 1.75), rot_matrix(0, 0, -32)),
        1: (T.p((1.4, -0.2, -0.3)), None, _dk + V(0, 1.1, -H), rot_matrix(0, 0, 14))}


def legs(f):
    """Close-fitting leggings, cross-tied at the calf; bare feet in straw sandals."""
    for sx, (hip, _k, ankle, R) in LEGS.items():
        knee, ankle = two_bone(hip, ankle, 5.0, 5.1, (0.25 * sx, -1.0, 0.25))
        L = Local(ankle, R)  # foot frame: sole at z = -1.75, toes along -y
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = -_n(_n(hip - knee) + _n(ankle - knee) + 1e-3 * UP)
        f.add(Union([Cone(hip, knee, 1.95, 1.3), Sphere(knee, 1.36), Cone(knee, ankle, 1.22, 0.78),
                     Ellipsoid(knee + sh * 1.7 - fr * 0.42, (1.12, 1.12, 1.6), np.stack(frame(sh), 1))], 0.45), k=0.5)
        u = _n(np.cross(fr, sh))
        for t0, sg, rr in ((0.7, -1, 0.3), (0.1, 1, 0.24), (1.3, 1, 0.24)):
            m = _n(fr * sg - sh * ((fr * sg) @ sh))
            aa = np.linspace(-1.2, 1.2, 9)
            fold_path(f, [knee + sh * (t0 + 0.3 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.18, t_max=2.6)
        # gaiter ties
        n = config.fdm_pick(3, 2)
        for i in range(n):
            c = knee + sh * (1.6 + 2.7 * i / n)
            f.add(Torus(c - fr * 0.18, _n(sh + 0.25 * (-1) ** i * u), 1.22 - 0.13 * i * 3 / n, config.fdm_pick(0.3, 0.42)), k=0.08)
        # foot
        f.add(Union([L.ell((0, 0.35, -0.8), (0.72, 0.85, 0.8)), L.ell((0, -0.9, -0.95), (0.82, 1.5, 0.62)), L.ell((0, -1.9, -1.15), (0.95, 0.8, 0.45))], 0.4), k=0.25)
        nt = config.fdm_pick(5, 3)
        for i in range(nt):
            x = (i / (nt - 1) - 0.5) * 1.55
            big = 1.25 if i == (0 if sx > 0 else nt - 1) else 1.0
            f.add(L.cone((x * 0.9, -2.2, -1.15), (x, -2.85 + 0.35 * abs(x + sx * 0.6), -1.25), config.fdm_pick(0.24, 0.36) * big), k=0.07)
        # straw sandal: a thick braided sole and straps
        e = config.fdm_pick(0.3, 0.45)
        f.add(Union([L.ell((0, y, -1.62), (q, 0.95, e)) for y, q in ((-2.3, 1.12), (-1.3, 1.15), (-0.3, 0.98), (0.6, 0.95))], 0.2), k=0.05)
        for a, b, c in (((-1.0, -0.8, -1.4), (0, -1.75, -0.45), (1.0, -0.8, -1.4)), ((-0.9, 0.3, -1.3), (0, -0.75, 0.1), (0.9, 0.3, -1.3))):
            f.add(Tube(spline([L.p(a), L.p(b), L.p(c)], 6), [config.fdm_pick(0.35, 0.48)] * 13), k=0.06)


# ------------------------------------------------------------------ straw skirt
class Skirt(Func):
    """Two tiers of straw hung from the waist. The radius is tabulated round the waist axis, pushed out by the legs under it."""

    def __init__(self, f, tier, seed):
        self.c = T.p((0, 0, 0))[:2]
        self.zt = T.p((0, 0, 1.0))[2]
        self.zb = H + (6.4 if tier == 0 else 8.9)
        zz, aa = np.linspace(self.zb - 0.6, self.zt, 24), np.linspace(-math.pi, math.pi, 73)
        R = np.zeros((73, 24))
        ax = T.R[:, 2] / T.R[2, 2]
        for j, z in enumerate(zz):
            c = T.c + ax * (z - T.c[2]) if z > T.c[2] else np.r_[self.c, z]
            t = np.clip((self.zt - z) / (self.zt - H - 6.0), 0, 1)
            for i, a in enumerate(aa):
                q = f.surface_point(c, (math.sin(a), -math.cos(a), 0), t_max=5.6)
                r = 0 if q is None else math.hypot(*(q - c)[:2])
                R[i, j] = max(2.7 + 1.55 * t ** 0.8, min(r + 0.3, 5.3)) + (0.45 if tier else 0)
        R = np.concatenate([R[:-1], R[:-1], R[:-1]])
        R = gaussian_filter(R, (2.2, 1.2))[72:145]
        self.tab = RegularGridInterpolator((aa, zz), R, bounds_error=False, fill_value=None)
        self.ax, self.n = ax, config.fdm_pick(32, 18)
        rng = np.random.default_rng(seed)
        k = self.n + 1
        self.jit, self.hem, self.dep = rng.uniform(-0.35, 0.35, k), rng.uniform(-0.55, 0.65, k), rng.uniform(-0.12, 0.12, k)
        m = np.array([6.8, 6.8, 0])
        super().__init__(self._d, np.r_[self.c, self.zb - 0.8] - m, np.r_[self.c, self.zt + 0.2] + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        up = np.maximum(Z - T.c[2], 0)
        x, y = X - self.c[0] - self.ax[0] * up, Y - self.c[1] - self.ax[1] * up
        a, r = np.arctan2(x, -y), np.hypot(x, y)
        R = self.tab(np.stack([a, np.clip(Z, self.zb - 0.6, self.zt)], -1))
        drop = np.clip((self.zt - Z) / (self.zt - self.zb), 0, 1)
        u = (a / (2 * math.pi) + 0.5) * self.n + 0.35 * np.sin(1.3 * Z + 3 * a) * drop  # strands wander a little
        i = np.clip(np.floor(u).astype(int), 0, self.n)
        s = np.abs(np.sin(math.pi * u))
        amp = config.fdm_pick(0.3, 0.38)
        d = 0.75 * (r - R - amp * (s ** 0.7 - 0.6) * (0.4 + 0.6 * drop) - self.dep[i] * drop)
        edge = np.clip((r - R + 1.7) / 0.9, 0, 1)  # ragged only along the rim: inside, the skirt is solid with a flat underside
        hem = self.zb + 0.75 * (1 - edge) + edge * (self.hem[i] * config.fdm_pick(0.9, 0.5) + 0.45 * (1 - s)) - Z
        return smax(d, np.maximum(0.8 * hem, Z - self.zt), 0.12)


# ------------------------------------------------------------------ jacket
def clothes(f):
    fd = config.FDM
    f.add(Torso(0.2), k=0.4)
    f.add(T.ell((0, 0.9, 6.0), (2.5, 1.5, 2.2)), k=0.5)  # shoulder blades under the cloth
    # creases pulled from the waist to the raised arm, and bunched over the bent side
    for a0, z0, a1, z1, r in ((-15, 1.6, 55, 6.0, 0.3), (10, 1.5, 75, 4.6, 0.28), (-75, 2.0, -20, 3.0, 0.32), (-85, 3.2, -35, 4.3, 0.3),
                              (150, 1.7, 110, 5.5, 0.3), (185, 1.8, 135, 6.4, 0.3), (215, 1.8, 262, 3.2, 0.32), (205, 3.6, 250, 4.8, 0.26)):
        tt = np.linspace(0, 1, 12)
        aa = np.radians(a0 + (a1 - a0) * tt)
        fold_path(f, [T.p((0, 0, z0 + (z1 - z0) * t + 0.5 * math.sin(math.pi * t))) for t in tt], [T.R @ np.array([math.sin(a), -math.cos(a), 0]) for a in aa],
                  r, r * 0.5, 0.22, t_max=4.6)
    # skin in the neck opening, then the crossed collar: his left side over the right
    f.add(T.ell((0, -1.2, 7.7), (1.0, 0.75, 1.3)), k=0.2)
    for sg, a1 in ((-1, 24), (1, -30)):
        rays = [((0, 0.3, 8.1), (sg * -0.1, 1.0, 0.8)), ((sg * 0.4, 0.3, 8.1), (sg * 0.6, 1.0, 0.8)), ((sg * 0.9, 0.0, 8.0), (sg * 1.0, 0.0, 0.8)), ((sg * 0.9, -0.2, 7.6), (sg * 0.75, -0.8, 0.6))]
        rays += [((0, 0, z), (math.sin(math.radians(a)), -math.cos(math.radians(a)), 0)) for z, a in zip(np.linspace(7.2, 1.3, 9), np.linspace(sg * 36, a1, 9))]
        pts = [q for q in (f.surface_point(T.p(c), T.R @ _n(np.array(d, float)), t_max=4) for c, d in rays) if q is not None]
        Q = spline([q - grad(f, q) * 0.12 for q in pts], 4)
        f.add(Tube(Q, [config.fdm_pick(0.52, 0.66)] * len(Q)), k=0.05)
    if not fd:  # running stitches of the patch on the back
        q, n = on_torso(f, 205, 5.3)
        P = Local(q, np.stack(frame(n, up=T.R[:, 2]), 1) @ rot_matrix(0, 0, 8))
        for i in range(16):
            t = i / 4.0
            c = [(-1 + 2 * (t % 1), -1), (1, -1 + 2 * (t % 1)), (1 - 2 * (t % 1), 1), (-1, 1 - 2 * (t % 1))][int(t)]
            p = f.surface_point(P.p((c[0], c[1], -1.0)), n, t_max=2.5)
            if p is not None:
                f.sub(Sphere(p + n * 0.05, 0.19), k=0.05)


def belt(f):
    """Straw rope round the waist holding the skirt, knotted at the front, and a gutting knife at the back."""
    r = config.fdm_pick(0.46, 0.6)
    pts = []
    for a in np.linspace(0, 360, 37):
        q, n = on_torso(f, a, 1.15)
        if q is not None:
            pts.append(q + n * 0.12)
    f.add(Tube(pts, [r] * len(pts)), k=0.05)
    if not config.FDM:
        f.apply_ops(rope_ops(pts, r))
    q, n = on_torso(f, 18, 1.15)
    f.add(Sphere(q + n * 0.1, 0.8), k=0.1)
    for x, y in ((-0.5, 2.0), (0.6, 2.4)):
        e = q + n * 0.5 + T.R[:, 0] * x - UP * y
        f.add(Tube(spline([q, q + n * 0.55 - UP * 0.6 + T.R[:, 0] * x * 0.4, e], 5), [r * 0.95] * 11), k=0.06)
    q, n = on_torso(f, 200, 1.7)
    K = Local(q + n * 0.35, np.stack(frame(_n(np.cross(T.R[:, 2], n) * -1.0 - 0.35 * T.R[:, 2]), up=n), 1))
    f.add(K.box((0, 0, 1.4), (0.62, config.fdm_pick(0.42, 0.58), 1.9), 0.3), k=0.08)
    f.add(K.cone((0, 0, -0.5), (0, 0, -2.4), 0.5, 0.55), k=0.06)


# ------------------------------------------------------------------ birds
# bird by the hand: on the starboard gunwale, half turned to the bow. Every point lies in the bird's own frame: x left, y back, z up
G1 = Local(V(-5.9, -4.7, 7.0), rot_matrix(0, 0, 62) @ rot_matrix(-34, 0, 0))
NECK1 = [G1.p((0, -1.6, 0.8)), G1.p((0, -2.7, 2.2)), G1.p((0, -2.5, 4.1)), G1.p((0, -2.0, 5.6)), G1.p((0, -2.3, 7.0))]
G2 = Local(V(8.5, 0.5, 1.25), rot_matrix(6, 0, 4))
NECK2 = [G2.p((0, -1.8, 0.5)), G2.p((0, -3.1, 1.5)), G2.p((0, -2.9, 3.1)), G2.p((0, -2.2, 4.4)), G2.p((0, -2.5, 5.7))]
HAND_R = NECK1[0] * 0.0 + np.array(spline(NECK1, 8))[17]
FIST_L = V(5.9, -0.7, 25.0)


def feather(f, root, d, ln, w, nrm, k=0.05):
    """One flat feather from root along d."""
    d = _n(d)
    nrm = _n(nrm - d * (nrm @ d))
    M = np.stack([np.cross(nrm, d), nrm, d], 1)
    t = config.fdm_pick(0.43, 0.64)
    f.add(Ellipsoid(root + d * ln * 0.5, (max(w, config.fdm_pick(0.4, 0.62)), t, ln * 0.55), M), k=k)
    if not config.FDM and w > 0.5:  # shaft
        f.add(Cone(root + d * 0.2 + nrm * t * 0.8, root + d * ln * 0.75 + nrm * t * 0.55, 0.13, 0.1), k=0.05)


def bird(f, G, neck, look, wings=None, bulge=0.0, seed=0):
    """Cormorant: heavy low body, stiff wedge tail, snaking neck, hooked bill with a fish in it. wings: (elbow, wrist, tip) in the bird's
    frame for its left wing, mirrored for the right; None = folded."""
    fd = config.FDM
    rng = np.random.default_rng(seed)
    f.add(Union([G.ell((0, 0, 0), (1.55, 2.7, 1.45)), G.ell((0, -1.4, 0.4), (1.3, 1.5, 1.35)), G.cone((0, 1.6, 0.0), (0, 3.2, -0.1), 1.0, 0.65)], 0.5), k=0.15)
    X, back = G.R[:, 0], G.R[:, 1]
    for i in range(config.fdm_pick(5, 3)):  # tail
        a = (i - (config.fdm_pick(5, 3) - 1) / 2) * config.fdm_pick(0.17, 0.3)
        feather(f, G.p((a * 2.2, 2.6, -0.1)), back * math.cos(a) + X * math.sin(a) - G.R[:, 2] * 0.08, 2.5 - 1.3 * abs(a), 0.58, G.R[:, 2], k=0.08)
    Q = np.array(spline(neck, 8))
    u = np.linspace(0, 1, len(Q))
    f.add(Tube(Q, np.interp(u, [0, 0.3, 0.6, 1], [1.15, 0.85, 0.7, 0.68])), k=0.35)
    # scale-like feathers in rows over back and breast
    if not fd:
        for j, y in enumerate(np.arange(-2.0, 2.4, 0.72)):
            for a in np.arange(-150, 151, 27):
                aa = math.radians(a + (13.5 if j % 2 else 0))
                d = G.R @ np.array([math.sin(aa), 0, math.cos(aa)])
                q = f.surface_point(G.p((0, y, 0.1)), d, t_max=2.6)
                if q is not None:
                    n = grad(f, q)
                    b = _n(back - n * (back @ n))
                    f.add(Ellipsoid(q + b * 0.1, (0.42, 0.2, 0.52), np.stack([np.cross(n, b), n, _n(b - n * -0.12)], 1)), k=0.07)
    # head
    look = _n(look)
    side = _n(np.cross(look, UP))
    K = Local(Q[-1] + look * 0.2, np.stack([side, -look, _n(np.cross(side, look))], 1))
    f.add(K.ell((0, 0.0, 0.1), (0.92, 1.25, 0.92)), k=0.2)
    if bulge:  # the fish stuck above the ring
        f.add(Ellipsoid(Q[-6] + look * 0.42, (bulge, bulge * 1.05, 1.35), np.stack(frame(Q[-3] - Q[-9]), 1)), k=0.3)
        f.add(K.ell((0, -0.75, -0.55), (0.6, 0.85, 0.5)), k=0.25)
    rt = config.fdm_pick(0.3, 0.5)
    op = 0.32  # gape, half
    f.add(Tube([K.p((0, -0.7, 0.2)), K.p((0, -1.9, 0.75 + op * 0.7)), K.p((0, -3.0, 0.8 + op)), K.p((0, -3.45, 0.35 + op))], [0.46, 0.38, rt + 0.02, rt]), k=0.08)
    f.add(Tube([K.p((0, -0.7, -0.25)), K.p((0, -1.8, -0.75 - op * 0.7)), K.p((0, -2.8, -0.85 - op))], [0.42, 0.34, rt]), k=0.08)
    for g in (-1, 1):
        f.add(K.sphere((g * 0.74, -0.35, 0.32), config.fdm_pick(0.27, 0.34)), k=0.03)
        if not fd:
            f.sub(K.sphere((g * 1.02, -0.42, 0.34), 0.11), k=0.02)
            f.add(K.cone((g * 0.5, 0.1, 0.62), (g * 0.6, -0.8, 0.5), 0.13), k=0.06)
    # crest
    for i in range(config.fdm_pick(3, 1)):
        f.add(K.cone((0, 0.6, 0.45 - 0.3 * i), (0, 1.55 - 0.1 * i, 0.55 - 0.45 * i), 0.38, rt), k=0.08)
    # fish going down head first, its belly and forked tail still out of the bill
    F = Local(K.p((0, -1.2, 0.0)), K.R @ rot_matrix(-16, 0, 0))
    f.add(Union([F.ell((0, -1.6, 0), (0.62, 2.1, 0.92)), F.cone((0, -3.0, 0), (0, -4.2, 0), 0.6, 0.45)], 0.3), k=0.08)
    for g in (-1, 1):
        f.add(F.ell((0, -4.9, g * 0.62), (config.fdm_pick(0.42, 0.7), 1.35, config.fdm_pick(0.5, 0.72)), rot_matrix(-g * 36, 0, 0)), k=0.15)
    if not fd:
        for g in (-1, 1):
            f.add(F.ell((g * 0.55, -2.3, -0.25), (0.25, 0.6, 0.3)), k=0.08)
    # wings
    for g in (-1, 1):
        if wings is None:
            for i in range(config.fdm_pick(4, 2)):
                feather(f, G.p((g * (1.35 - 0.16 * i), -1.0 + 0.55 * i, 0.55 + 0.22 * i)), back + G.R[:, 2] * -0.05 - X * g * 0.14, 3.6 - 0.25 * i, 0.72, _n(X * g + G.R[:, 2] * 0.8), k=0.06)
            f.add(G.ell((g * 1.3, -1.0, 0.5), (0.45, 1.3, 0.85)), k=0.2)
            continue
        m = np.array([g, 1, 1.0])
        S = G.p(np.array([1.0, -1.2, 0.8]) * m)
        E, W, tip = (G.p(np.array(p) * m) for p in wings)
        dt, db = _n(tip - W), _n(back - 0.35 * G.R[:, 2])
        nrm = _n(np.cross(dt, db)) * g
        f.add(Tube([S, E, W, W + dt * 1.2], [0.75, 0.52, 0.48, 0.42]), k=0.2)
        L = float(np.linalg.norm(tip - W))
        np_, ns = config.fdm_pick(7, 4), config.fdm_pick(6, 4)
        for i in range(ns):  # secondaries along the arm
            t = (i + 0.3) / ns
            p = S + (E - S) * t * 2 if t < 0.5 else E + (W - E) * (2 * t - 1)
            feather(f, p, db + dt * (0.1 + 0.3 * t), 2.8 + 0.4 * t, 0.62, nrm, k=0.07)
        for i in range(np_):  # primaries fanned from the wrist
            t = i / (np_ - 1)
            feather(f, W + dt * 0.35 * t, dt * math.sin(t * 1.45 + 0.12) + db * math.cos(t * 1.45 + 0.12), 3.0 + (L - 3.0) * t ** 0.8, 0.6, nrm, k=0.06)
        for i in range(config.fdm_pick(9, 5)):  # coverts
            t = (i + 0.4) / config.fdm_pick(9, 5)
            p = S + (E - S) * t * 2 if t < 0.5 else E + (W - E) * (2 * t - 1)
            feather(f, p - nrm * 0.18 - db * 0.45, db + dt * (0.1 + 0.4 * t), 1.7 + 0.12 * rng.uniform(-1, 1), 0.5, nrm, k=0.07)
            feather(f, p + nrm * 0.18 - db * 0.45, db + dt * (0.1 + 0.4 * t), 1.65, 0.5, nrm, k=0.07)
    return Q


def birds(f):
    q1 = bird(f, G1, NECK1, _n(HEAD_C - NECK1[-1]) * 0.35 + _n(np.array([0.75, -0.62, 0.25])), wings=((1.9, -1.1, 2.4), (2.5, -2.3, 4.6), (3.0, 0.0, 8.6)), bulge=1.12, seed=3)
    # feet on the rail
    for s, x in ((0.9, 0.7), (2.7, -0.7)):
        foot = B(s, -(HALF(s) - 0.1), TOP(s) + 0.12)
        hip = G1.p((x, 0.5, -0.8))
        kn = (hip + foot) / 2 + G1.R[:, 1] * 0.35
        f.add(Tube([hip, kn, foot], [0.95, 0.62, 0.5]), k=0.2)
        for o in (-0.55, 0, 0.55) if not config.FDM else (-0.4, 0.4):
            e = foot + PORT * 0.95 + KEEL * o * 1.2
            f.add(Tube([foot, foot + (e - foot) * 0.6 + UP * 0.15, e - UP * 0.3], [0.36, 0.34, config.r_feature(0.3)]), k=0.08)
    q2 = bird(f, G2, NECK2, np.array([0.08, -0.8, 0.6]), wings=None, bulge=0.98, seed=8)
    r = config.fdm_pick(0.32, 0.5)
    for Q in (q1, q2):  # throat ring
        i = 14 if Q is q2 else 10
        f.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), 0.86, r), k=0.04)
    return q1, q2


# ------------------------------------------------------------------ arms and leashes
def arms(f):
    fd = config.FDM
    ax_n = np.array(spline(NECK1, 8))
    axis_r = _n(ax_n[19] - ax_n[15])
    for sx, hand, pole, axis, rh in ((-1, HAND_R, (-0.7, 0.9, 0.5), axis_r, 0.82), (1, FIST_L, (0.9, 0.55, -0.5), _n(np.array([0.35, -0.75, -0.35])), 0.75)):
        S = T.p((sx * 2.95, 0.1, 7.2 + (0.5 if sx > 0 else 0)))
        E, W = two_bone(S, hand, 4.9, 5.2, pole)
        d, b = _n(W - E), _n(E - S)
        hand_c = W
        W = W - d * 1.25
        inn = _n(_n(S - E) + d)
        # jacket sleeve, rolled above the elbow; bare forearm
        f.add(Union([Ellipsoid(S + b * 0.4, (1.6, 1.55, 1.8), np.stack(frame(b), 1)), Cone(S, S + (E - S) * 0.8, 1.42, 1.38)], 0.3), k=0.5)
        f.add(Union([Cone(S + (E - S) * 0.6, E, 0.98, 0.88), Sphere(E - inn * 0.1, 0.9), Cone(E, W, 0.92, 0.6),
                     Ellipsoid(E + d * 1.3 + inn * 0.12, (1.05, 1.0, 1.5), np.stack(frame(d), 1))], 0.25), k=0.12)
        f.add(Cone(W, hand_c - d * 0.35, 0.62, 0.68), k=0.15)
        c = S + (E - S) * 0.78
        for t, r in ((0.0, 1.38), (-0.45, 1.42)):  # rolled cuff
            f.add(Torus(c + b * t, b, r - 0.3, config.fdm_pick(0.4, 0.5)), k=0.1)
        f.add(Disc(c - b * 0.55, c + b * 0.1, 1.45, 1.4, 0.2), k=0.1)
        u = _n(np.cross(b, inn))
        for t0, r in ((0.9, 0.32), (1.8, 0.3), (2.6, 0.28)):
            for s0 in (-1, 1):
                aa = np.linspace(-0.2, 1.3, 9)
                fold_path(f, [S + b * (t0 + 0.6 * a) for a in aa], [inn * math.cos(a) * 1.0 + u * s0 * math.sin(a) for a in aa], r, r * 0.5, 0.2, t_max=2.6)
        f.apply_ops(grip_ops(hand_c, axis if sx > 0 else axis_r, _n(W - hand_c), rh, s=1.15))
        if sx > 0:
            f.add(Cone(hand_c - axis * 1.2, hand_c + axis * 1.2, rh), k=0.05)  # the bunched leashes in the fist
    if fd:
        return


def leashes(f, q1, q2):
    r = config.fdm_pick(0.46, 0.55)
    ax = _n(np.array([0.35, -0.75, -0.35]))
    h0, h1 = FIST_L + ax * 1.0, FIST_L - ax * 1.0
    lines = []
    e1, e2 = q1[10] + _n(np.array([0.7, -0.5, 0.2])) * 0.7, q2[14] + np.array([0, 0.8, 0.0])
    for e, sag in ((e1, 1.2), (e2, 0.3)):
        P = [h0 + (e - h0) * t - UP * 4 * sag * t * (1 - t) for t in np.linspace(0, 1, 15)]
        lines.append(P)
        f.add(Sphere(e, r * 1.35), k=0.08)
    # spare leash: a hanging coil behind the fist
    lines.append(spline([h0, h0 + np.array([0.9, -0.2, -1.2]), h0 + np.array([1.2, 0.2, -3.6]), h0 + np.array([0.9, 1.2, -4.6]), h1 + np.array([0.9, 0.5, -3.4]), h1 + np.array([0.4, 0.3, -1.0]), h1], 6))
    lines.append(spline([h1, h1 + np.array([0.4, 0.8, 0.0]), h1 + np.array([0.7, 1.2, -1.6]), h1 + np.array([0.6, 1.2, -5.6])], 6))
    f.add(Sphere(lines[-1][-1], r * 1.5), k=0.08)
    for Q in lines:
        f.add(Tube(Q, [r] * len(Q)), k=0.04)
        if not config.FDM:
            f.apply_ops(rope_ops(Q, r * 0.95))


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    fd, rf = config.FDM, config.r_feature
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(T.p((0, 0.1, 8.0)), L.p((0, 0.35, -1.2)), 1.35, 1.2), k=0.35)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.0, age=1.0)
    f.apply_ops(body + det)
    # calling: mouth open, lower lip pushed down
    f.sub(L.ell((0, -2.3, -1.52), (0.46, 0.5, 0.33)), k=0.08)
    f.add(L.ell((0, -2.14, -1.95), (0.46, 0.22, 0.17)), k=0.08)
    if not fd:
        f.add(L.ell((0, -2.0, -1.28), (0.36, 0.2, 0.11)), k=0.02)  # upper teeth
    for sx in (-1, 1):
        Q = spline([L.p((sx * 0.25, -2.32, 0.5)), L.p((sx * 0.75, -2.2, 0.74)), L.p((sx * 1.3, -1.8, 0.45))], 4)
        f.add(Tube(Q, np.linspace(rf(0.26), rf(0.18), len(Q))), k=0.07)
        if not fd:
            f.sub(L.sphere((sx * 0.6, -2.24, -0.04), 0.12), k=0.03)
        # thin moustache drooping past the mouth
        Q = spline([L.p((sx * 0.15, -2.42, -1.12)), L.p((sx * 0.6, -2.28, -1.25)), L.p((sx * 0.85, -2.05, -1.9)), L.p((sx * 0.92, -2.0, -2.5))], 4)
        f.add(Tube(Q, np.linspace(rf(0.24), rf(0.2), len(Q))), k=0.06)
    for i in range(config.fdm_pick(5, 2)):  # goatee
        x = (i / (config.fdm_pick(5, 2) - 1) - 0.5) * 0.9
        f.add(Tube(spline([L.p((x, -2.05, -2.2)), L.p((x * 0.8, -2.45, -2.9)), L.p((x * 0.3, -2.45, -3.9 + 0.5 * abs(x)))], 4), np.linspace(0.34, rf(0.2), 9)), k=0.08)
    # headcloth: wound tight round the skull, the peak folded over to the back, knotted over the left ear
    K = Local(L.p((0, 0.25, 0.75)), HEAD_R @ rot_matrix(-10, 0, 0), HS)
    f.add(Union([K.ell((0, 0, 0.35), (2.08, 2.42, 1.75)), K.ell((0, 0.5, 1.5), (1.4, 1.75, 1.0)), K.cone((0, 0.2, 1.9), (0, 1.8, 2.3), 0.95, 0.65), K.cone((0, 1.8, 2.3), (0, 2.8, 1.3), 0.65, 0.5)], 0.45), k=0.06)
    # clear the face again below the band
    for z, tilt in ((0.2, 4), (0.75, -5)) if not fd else ((0.45, 0),):
        a = np.linspace(0, 2 * math.pi, 41)
        pts = [K.p((2.07 * math.sin(t), -2.42 * math.cos(t), z + math.radians(tilt) * 2 * math.sin(t))) for t in a]
        f.add(Tube(pts, [config.fdm_pick(0.36, 0.62)] * 41), k=0.08)
    for i, (a0, a1) in enumerate(((-70, 60), (-40, 85), (-100, 30), (110, 230), (140, 260))):  # wrapped folds
        tt = np.linspace(0, 1, 11)
        fold_path(f, [K.p((0, 0, 0.7))] * 11, [K.R @ np.array([math.sin(math.radians(a0 + (a1 - a0) * t)), -math.cos(math.radians(a0 + (a1 - a0) * t)), 0.45 + 0.9 * (t if i % 2 else 1 - t)]) for t in tt],
                  config.fdm_pick(0.24, 0.3), 0.14, 0.12, t_max=4)
    kn = K.p((2.15, 0.5, 0.45))
    f.add(Sphere(kn, 0.62), k=0.12)
    for e, w in (((3.0, 1.3, -1.3), 0.62), ((2.6, 2.0, -0.7), 0.58)):
        d = K.p(e) - kn
        M = np.stack(frame(_n(d), up=K.R[:, 0]), 1)
        f.add(Ellipsoid(kn + d * 0.55, (w, config.fdm_pick(0.36, 0.55), np.linalg.norm(d) * 0.6), M), k=0.08)
    # hair at the nape
    for a in np.radians((130, 150, 170, 190, 210, 230)):
        d = np.array([math.sin(a), -math.cos(a), 0])
        f.add(Tube(spline([L.p(d * np.array([1.75, 1.95, 0]) + np.array([0, 0.3, 0.2])), L.p(d * np.array([1.65, 1.8, 0]) + np.array([0, 0.3, -1.0])), L.p(d * np.array([1.3, 1.5, 0]) + np.array([0, 0.3, -1.9]))], 4), np.linspace(0.45, rf(0.28), 9)), k=0.1)
    CROWN = float(K.p((0, 0.8, 2.6))[2] - H)


# ------------------------------------------------------------------ fire basket
def flame(f, p, h, r, ph, lean):
    Q, R = [], []
    for t in np.linspace(0, 1, 26):
        w = 1.25 * r * math.sin(5.2 * t + ph) * t ** 0.8
        Q.append(p + np.array([lean[0] * t * t + w * math.cos(ph), lean[1] * t * t + w * math.sin(ph), h * t]))
        R.append(max(config.fdm_pick(0.3, 0.52), r * (0.85 + 0.6 * t if t < 0.25 else math.cos((t - 0.25) / 0.75 * math.pi / 2) ** 0.9)))
    f.add(Tube(Q, R, exact=True), k=0.22)


def fire(f):
    """Iron cresset of pine logs on a pole lashed to the stem."""
    foot, top = B(9.6, 0.55, 3.4), V(7.3, -6.9, 13.4)
    d = _n(top - foot)
    rp = config.r_haft(0.55)
    Q = spline([foot, foot + (top - foot) * 0.5 + V(0.5, 0.4, -H), top], 8)
    f.add(Tube(Q, [rp + 0.1] * 8 + [rp] * 9), k=0.1)
    if not config.FDM:  # bamboo nodes
        for i in (3, 6, 9, 12):
            f.add(Torus(Q[i], _n(Q[i + 1] - Q[i]), rp, 0.2), k=0.06)
    for t in (0.6, 1.15, 1.7):  # lashing to the stem post
        c = foot + d * t
        f.add(Union([Torus(c, UP, 0.95, config.fdm_pick(0.34, 0.45)), Cone(c, B(11.3, 0, 3.6 + t), 0.6)], 0.1), k=0.05)
    K = Local(top, rot_matrix(0, 4, 0))
    r = config.fdm_pick(0.4, 0.54)
    f.add(Disc(K.p((0, 0, -0.9)), K.p((0, 0, 0.35)), 0.85, 1.35, 0.15), k=0.08)
    n = config.fdm_pick(8, 6)
    for i in range(n):
        a = 2 * math.pi * (i + 0.5) / n
        c = np.array([math.cos(a), math.sin(a), 0])
        f.add(Tube(spline([K.p(c * 0.9), K.p(c * 1.75 + UP * 1.0), K.p(c * 2.0 + UP * 2.6), K.p(c * 2.25 + UP * 3.5)], 4), [r] * 13), k=0.06)
    f.add(Torus(K.p((0, 0, 1.25)), K.R[:, 2], 1.85, r), k=0.05)
    f.add(Torus(K.p((0, 0, 2.7)), K.R[:, 2], 2.05, r), k=0.05)
    f.add(K.cone((0, 0, 0.6), (0, 0, 2.2), 1.2, 1.45), k=0.1)  # embers
    for a, z, t in ((15, 2.6, 14), (80, 2.9, -12), (140, 3.3, 16)):  # split logs
        c = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), math.sin(math.radians(t))])
        f.add(Disc(K.p(np.array([0, 0, z]) - c * 1.95), K.p(np.array([0, 0, z]) + c * 1.95), 0.62, 0.55, 0.12), k=0.08)
    for x, y, h, q, ph in ((0.1, 0.1, 6.6, 1.0, 0.5), (-0.9, 0.3, 4.9, 0.8, 2.1), (0.9, -0.5, 4.5, 0.78, 3.4), (-0.2, -1.0, 4.9, 0.8, 5.1), (0.4, 1.0, 4.0, 0.72, 1.2), (-1.3, -0.75, 2.9, 0.75, 4.2), (1.3, 0.6, 2.7, 0.75, 0.0))[:config.fdm_pick(7, 5)]:
        flame(f, K.p((x, y, 3.0)), h, q, ph, (0.7 + 0.2 * x, 0.6 + 0.2 * y))


# ------------------------------------------------------------------ catch basket
def catch(f):
    c = B(-7.2, 0.3, FLOOR - 0.15)
    ops, top = basket_ops(c, UP, PORT, 2.5, 2.05, 3.9, t=0.7, handle=False)
    f.apply_ops(ops)
    f.add(Ellipsoid(top - UP * 1.4, (2.1, 2.1, 1.3)), k=0.1)
    for (x, y), a, lean, s in (((-0.8, 0.2), 20, 0.5, 0.72), ((0.8, 0.6), 200, 0.4, 0.68), ((0.2, -0.8), 110, 0.55, 0.7)):  # tails up out of the basket
        d = _n(np.array([math.cos(math.radians(a)) * lean, math.sin(math.radians(a)) * lean, 1.0]))
        sd = _n(np.cross(d, (math.sin(math.radians(a * 2)), math.cos(math.radians(a * 2)), 0.1)))
        p = top + np.array([x, y, -2.4])
        L = Local(p, np.stack([sd, np.cross(d, sd), d], 1), s)
        f.add(Union([L.ell((0, 0, 2.0), (0.95, 1.6, 2.6)), L.cone((0, 0, 3.8), (0, 0, 5.2), 0.75, 0.55)], 0.3), k=0.08)
        tk = config.fdm_pick(0.55, 0.95)
        for g in (-1, 1):
            f.add(L.ell((0, g * 1.0, 6.2), (tk * 1.15, config.fdm_pick(0.75, 1.0), 2.0), rot_matrix(-g * 36, 0, 0)), k=0.15)


# ------------------------------------------------------------------ water
def water_ops(R_top, seed):
    """Night river: a light chop, the bow wave spreading along both sides, rings round the swimming bird."""
    n1, n2 = Noise2(2.4, seed), Noise2(1.1, seed + 1)
    c2 = G2.c

    def fn(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        s, v = X * KEEL[0] + Y * KEEL[1], X * PORT[0] + Y * PORT[1]
        h = 0.12 * n1(X, Y) + 0.05 * n2(X, Y)
        gap = np.abs(v) - HALF(np.clip(s, HS_[0], HS_[-1])) * 0.82
        run = np.clip((11.5 - s) / 22, 0, 1)
        wob = gap + 0.3 * n1(X, Y)
        h = h + 0.55 * np.exp(-((wob - 0.35 - 1.5 * run) / 0.55) ** 2) * (1 - 0.55 * run) + 0.28 * np.exp(-((wob - 2.0 - 3.0 * run) / 0.6) ** 2)
        q = np.hypot((X - c2[0]) / 0.75, (Y - c2[1]) / 1.15)
        h = h + 0.24 * np.cos(2 * math.pi * (q - 2.3) / 1.3) * np.exp(-np.abs(q - 2.3) / 1.8)
        top = H + WATER + h - 0.65 * np.clip((r - R_top + 1.1) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.7)), 0.0)]


def _trim(f, R, R_top):
    X, Y, Z = f.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    return f.to_manifold()


def build(seed=1815):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(0.124)
    f = Field(V(-R, -R, 0.5), V(R, R, 31.5), h)
    legs(f)
    f.add(Torso(0.0), k=0.4)
    tiers = [Skirt(f, 0, seed), Skirt(f, 1, seed + 1)]
    for s in tiers:
        f.add(s, k=0.05)
    clothes(f)
    belt(f)
    arms(f)
    head(f)
    b = Field(V(-R, -R, -0.7), V(R, R, 24.5), h)
    boat(b)
    catch(b)
    fire(b)
    q1, q2 = birds(b)
    leashes(f, q1, q2)
    out = textured_base(META["diam"], "rocky", seed=seed)[0] + _trim(field_from_ops(water_ops(R_top, seed), h, pad=0.6), R, R_top) + _trim(b, R, R_top) + _trim(f, R, R_top)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the headcloth above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cormorant_fisher.py",
#  "items": [
#   {"id": "detail:cormorant_fisher", "name": "Cormorant Fisher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/cormorant_fisher.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cormorants", "fish", "flames", "goatee", "headcloth", "straw sandals", "straw skirt"],
#     "gear": ["boat", "fire basket", "fish basket", "leashes"],
#     "pose": ["foot up on the bow of a punt, leashes held high, reaching over the side for a cormorant with a full throat"],
#     "race": ["human"],
#     "role": ["cormorant fisher"],
#     "weapons": ["knife"]}}
#  ]}
# ///
