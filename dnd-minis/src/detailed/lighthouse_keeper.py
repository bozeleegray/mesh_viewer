"""Lighthouse Keeper (#1693), Medium NPC, 25 mm base: an old woman on the gallery of her lighthouse, braced against a
gale, a storm lantern held high in her right hand, the left cupped at her mouth as she calls out to a ship.

The wind blows from her right front to her left rear (`WIND`), and everything loose follows it: the skirt of the storm
coat is pressed against her right leg and streams off her left, a front flap and a back tail (`Flap`) fly out, her
grey braid whips behind her and the lantern swings on its bail.

Coat: an elliptical profile swept up a leaning centre line (`Coat`), folds that deepen on the lee side, a buttoned
front that parts over the thighs, a turned-up collar, belt and turned-back cuffs. A brass spyglass is pushed through the
belt. Head: an aged, shouting face under a ribbed knitted cap with a rolled edge.

Lantern: a round fount, a globe with a flame and guard wires, two side tubes, a vented cap, a bail.

Base (gallery): two rings of dressed stones, a curved section of iron railing behind her with a gull bracing
on the top rail, a coil of rope and an oil can.

Townsfolk NPC; the SRD has no lighthouse keeper, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, field_from_ops, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops, open_hand_ops
from detailed.biped import grad, rope_ops
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Diff, Union, two_bone
from detailed.undead import Tube, spline

META = {"name": "Lighthouse Keeper", "diam": 25.0, "size": "M", "height": 27.1, "color": (92, 108, 124)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "lighthouse keeper",
        "weapons": ["none"], "gear": ["storm lantern", "spyglass", "oil can", "rope"], "armor": "none",
        "features": ["old woman", "knitted cap", "storm coat", "braid", "sea boots", "gallery railing", "gull", "wind-blown"],
        "pose": "leaning into the gale, lantern raised, calling out"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
WIND = np.array([0.80, 0.60, 0.0])
DECK = 0.45  # stone tops above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


# rows: z, half-width x, half-depth y, centre x, centre y (she leans to her right front, into the wind)
COAT = np.array([(5.4, 4.7, 4.1, 0.95, 1.1), (8.5, 4.15, 3.6, 0.55, 0.85), (12.4, 3.1, 2.6, 0.0, 0.45),
                 (14.6, 3.2, 2.65, -0.25, 0.2), (17.3, 3.55, 2.9, -0.55, -0.2), (19.3, 3.4, 2.75, -0.75, -0.55),
                 (21.0, 2.5, 2.2, -0.85, -0.9), (22.2, 1.7, 1.7, -0.9, -1.2)])


class Coat(Func):
    """Solid storm coat; `grow` offsets the surface (the belt is cut from a grown copy)."""

    def __init__(self, grow=0.0):
        self.g = grow
        self.f = [PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 5)]
        super().__init__(self._d, V(-5.4, -5.0, 4.6), V(7.6, 7.2, 22.6))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, COAT[0, 0], COAT[-1, 0])
        rx, ry, cx, cy = (p(z) for p in self.f)
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((12.4 - z) / 7.0, 0, 1)
        lee = 0.5 + 0.5 * np.cos(th - math.radians(127))  # 1 on the lee side, 0 to windward
        t = th + 0.10 * np.sin(2 * th + 0.4) + 0.25 * low * lee  # folds sweep round with the wind
        w = np.sin(9 * t + 0.6) + 0.45 * np.sin(6 * t + 2.1) + 0.2 * np.sin(14 * t)
        rc = rc + (0.16 + 0.34 * lee) * low ** 0.8 * np.where(w > 0, w, 1.1 * w) + 0.55 * low * lee ** 2
        rc = rc + config.fdm_pick(0.3, 0.0) * np.clip((th + 0.08) / 0.08, 0, 1) * np.clip(1 - (th - 0.2) / 0.7, 0, 1)
        zb = COAT[0, 0] + (0.9 * lee ** 2 + 0.18 * np.sin(4 * th + 0.5)) * np.clip(r / 2.5 - 0.4, 0, 1)  # hem lifted to leeward
        rc = rc + config.fdm_pick(0.14, 0.08) * np.clip((zb + 0.7 - z) / 0.1, 0, 1)
        side = 0.82 * (r - rc - self.g)
        ends = np.maximum(zb + H - Z, Z - H - COAT[-1, 0])
        return smax(side, ends, 0.25)


class Flap(Func):
    """A loose panel of cloth flying along `d` (horizontal) from p0: a rippling sheet whose lower and upper edges
    rise with the wind and whose free edge is ragged with ripples."""

    def __init__(self, p0, d, length, z0, z1, lift=2.5, wave=0.6, ph=0.0, t=0.58):
        self.p0, self.d = np.asarray(p0, float), _n(d)
        self.s = np.cross(UP, self.d)
        self.L, self.z0, self.z1, self.lift, self.wave, self.ph = length, z0, z1, lift, wave * config.fdm_pick(0.9, 0.62), ph
        self.t = config.fdm_pick(t, 1.1)
        e = self.p0 + self.d * (length + 1.2)
        lo, hi = np.minimum(self.p0, e) - 2.0, np.maximum(self.p0, e) + 2.0
        lo[2], hi[2] = H + z0 - 1.5, H + z1 + lift + 1.5
        super().__init__(self._d, lo, hi)

    def _d(self, X, Y, Z):
        dx, dy = X - self.p0[0], Y - self.p0[1]
        u = dx * self.d[0] + dy * self.d[1]
        v = dx * self.s[0] + dy * self.s[1]
        z = Z - H
        q = np.clip(u / self.L, 0, 1.2)
        c = self.wave * np.clip(q * 1.6, 0, 1) * (np.sin(1.55 * u - 0.32 * z + self.ph) + 0.3 * np.sin(0.6 * u + 0.75 * z))
        zb = self.z0 + self.lift * q ** 1.4 + 0.3 * np.sin(1.5 * u + self.ph)
        zt = self.z1 + (0.55 * self.lift - 0.35 * (self.z1 - self.z0)) * q ** 1.3
        ue = self.L + 0.45 * np.sin(1.1 * z + self.ph) + 0.12 * (z - self.z0)
        edge = smax(smax(zb - z, z - zt, 0.8), smax(u - ue, -u - 1.0, 0.2), 1.0) * 0.8
        low = smax(zb - z, u - ue, 0.3) * 0.8  # stitched hem along the lower and free edges only
        hem = config.fdm_pick(0.09, 0.0) * np.clip((low + 0.6) / 0.12, 0, 1)
        return smax((np.abs(v - c) - self.t - hem) * 0.68, edge, 0.3)


class Disc(Func):
    """Flat-ended round section of a turned part, from a to b with radii ra and rb and slightly eased edges."""

    def __init__(self, a, b, ra, rb=None, ease=0.1):
        self.a, self.b, self.ra, self.rb, self.e = np.asarray(a, float), np.asarray(b, float), ra, ra if rb is None else rb, ease
        self.L = float(np.linalg.norm(self.b - self.a))
        self.u = (self.b - self.a) / self.L
        m = max(self.ra, self.rb)
        super().__init__(self._d, np.minimum(self.a, self.b) - m, np.maximum(self.a, self.b) + m)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        t = dx * self.u[0] + dy * self.u[1] + dz * self.u[2]
        r = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - t * t, 0))
        k = (self.rb - self.ra) / self.L
        side = (r - self.ra - k * np.clip(t, 0, self.L)) / math.sqrt(1 + k * k)
        return smax(side, np.maximum(-t, t - self.L), self.e)


def turned(L, rows):
    """Discs along the z axis of L: rows of (z0, z1, r0, r1)."""
    return [Disc(L.p((0, 0, a)), L.p((0, 0, b)), ra * L.s, rb * L.s) for a, b, ra, rb in rows]


def axis_at(z):
    return V(np.interp(z, COAT[:, 0], COAT[:, 3]), np.interp(z, COAT[:, 0], COAT[:, 4]), z)


def on_coat(f, z, deg):
    """Surface point and outward normal at height z, deg from the front toward her left."""
    a = math.radians(deg)
    q = f.surface_point(axis_at(z), np.array([math.sin(a), -math.cos(a), 0.0]), t_max=4.6)
    return q, grad(f, q)


def tangent_frame(q, n):
    """Local frame on a surface: x along it, y outward, z up."""
    n = _n(n)
    t = _n(np.cross(UP, n))
    return Local(q, np.stack([-t, n, np.cross(-t, n)], 1))


# ------------------------------------------------------------------ body and clothes
def legs(f):
    """Trousers in sea boots, feet wide apart: the right one forward into the wind, the left braced behind."""
    for hip, knee, ankle, yaw in ((V(-1.4, 0.3, 11.5), V(-2.6, -1.5, 6.9), V(-2.9, -1.7, 2.0 + DECK), -24),
                                  (V(1.6, 0.8, 11.5), V(2.5, 0.8, 6.8), V(3.3, 2.0, 2.0 + DECK), 30)):
        f.add(Union([Cone(hip, knee, 2.0, 1.55), Cone(knee, ankle + UP * 3, 1.55, 1.35)], 0.4), k=0.2)
        L = Local(np.array([ankle[0], ankle[1], H + DECK - 0.05]), rot_matrix(0, 0, yaw))
        k = (knee - ankle) * np.array([1, 1, 0]) / (knee[2] - ankle[2])
        top = Local(L.c + k * 3.6, L.R)
        f.add(Union([Cone(L.p((0, 0.1, 1.3)), top.p((0, 0.1, 5.0)), 1.12, 1.42), L.ell((0, -1.05, 0.95), (1.05, 1.75, 0.92)),
                     L.ell((0, -2.1, 0.8), (1.0, 1.0, 0.76))], 0.45), k=0.05)
        f.add(L.box((0, -1.1, 0.25), (1.1, 2.05, config.fdm_pick(0.3, 0.5)), 0.28), k=0.05)  # sole
        f.add(L.box((0, 0.95, 0.35), (0.92, 0.55, 0.4), 0.2), k=0.05)  # heel
        f.add(Torus(top.p((0, 0.1, 5.0)), UP, 1.42, config.fdm_pick(0.36, 0.44)), k=0.05)  # boot top
        for z in () if config.FDM else (1.8, 2.45, 3.2):
            f.sub(L.cone((-1.4, -0.72 + 0.25 * (z - 1.9), z), (1.4, -0.72 + 0.25 * (z - 1.9), z + 0.1), 0.12), k=0.12)


ARMS = {}
HEAD_C = V(-1.15, -2.2, 23.7)
HEAD_R = rot_matrix(-9, 4, 8)  # chin up
HS = 1.04
LANTERN_HAND = V(-9.6, -2.4, 25.4)


def arms(f):
    mouth = Local(HEAD_C, HEAD_R, HS)
    for sx, S, hand, pole in ((-1, V(-4.0, -0.5, 19.0), LANTERN_HAND, (0.1, 0.8, -0.6)),
                              (1, V(2.4, -0.5, 18.9), mouth.p((2.2, -2.35, -2.35)), (1.0, -0.25, -0.75))):
        E, W = two_bone(S, hand, 4.9, 4.8, pole)
        d = _n(W - E)
        W = W - d * 1.05
        ARMS[sx] = (S, E, W, hand)
        cuff = E + d * 2.3
        lee = WIND * 0.35 - UP * 0.2  # the sleeve bellies to leeward
        f.add(Union([Cone(S, E, 1.6, 1.12), Cone(E, cuff, 1.12, 1.2), Cone(E + lee + d * 0.4, cuff + lee * 0.7, 1.0, 1.1),
                     Cone(S + d * 0.2 + lee * 0.3, (S + E) / 2 + lee, 1.4, 1.2)], 0.5), k=0.4)
        inn = _n(_n(S - E) + d)
        u = _n(np.cross(d, inn))
        for ax, t, r in ((d, 0.6, 0.3), (d, 1.3, 0.24), (_n(S - E), 0.6, 0.32), (_n(S - E), 1.5, 0.28), (_n(S - E), 2.4, 0.24)):
            m = _n(inn - ax * (inn @ ax))
            aa = np.linspace(-1.5, 1.5, 11)
            fold_path(f, [E + ax * (t + 0.25 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], r, r * 0.8, 0.2, t_max=2.8)
        f.add(Disc(cuff - d * 0.8, cuff + d * 0.75, 1.42, 1.62, 0.25), k=0.05)  # turned-back cuff
        f.add(Cone(E + d * 1.5, W, 0.9, 0.62), k=0.06)  # forearm
        f.add(Cone(W, hand - d * 0.4, 0.62, 0.68), k=0.15)


def dress(f):
    """Buttons, belt, pocket flap, spyglass and collar."""
    for z in (18.6, 16.9, 15.2) if config.FDM else (18.6, 16.9, 15.2, 10.7, 9.1):
        q, n = on_coat(f, z, 3)
        f.add(tangent_frame(q, n).ell((0, 0.05, 0), (0.42, 0.28, 0.42)), k=0.03)
    shell = Coat(config.fdm_pick(0.42, 0.52))
    f.add(Func(lambda X, Y, Z: np.maximum(shell(X, Y, Z), np.abs(Z - H - 12.5 + 0.06 * X) - 0.6), V(-5, -4, 11.3), V(5, 5, 13.9)), k=0.05)
    q, n = on_coat(f, 12.5, 0)
    L = tangent_frame(q, n * np.array([1, 1, 0]))
    f.add(Diff(L.box((0, 0.05, 0), (0.95, 0.32, 0.9), 0.15), L.box((0, 0.5, 0), (0.55, config.fdm_pick(0.4, 0.25), 0.48), 0.08), 0.03), k=0.04)
    # brass spyglass pushed through the belt at the right front: eyepiece up, three draws, a bell at the lens
    q, n = on_coat(f, 12.4, -50)
    n = _n(n * np.array([1, 1, 0]))
    L = tangent_frame(q + n * 0.62, n)
    G = Local(L.p((0, 0, 0)), L.R @ rot_matrix(-6, -24, 0))
    e = config.fdm_pick(0.52, 0.68)
    for D in turned(G, ((-3.4, 1.0, 0.82, 0.82), (0.9, 2.5, 0.66, 0.66), (2.4, 4.0, e, e), (-3.7, -3.1, 1.02, 0.98), (-1.15, -0.8, 0.96, 0.96),
                        (0.8, 1.2, 0.94, 0.94), (2.3, 2.7, 0.8, 0.8), (3.7, 4.15, 0.78, 0.7))):
        f.add(D, k=0.03)
    if not config.FDM:
        f.sub(G.cone((0, 0, -4.6), (0, 0, -3.95), 0.62), k=0.05)  # lens
    f.add(L.box((0, 0.7, 0), (1.5, config.fdm_pick(0.34, 0.5), 0.6), 0.25), k=0.15)  # the belt over it
    # drag folds: gathered above the belt and drawn across the chest and back toward the raised arm
    for a, z0, z1, da in ((-28, 13.5, 16.2, -14), (24, 13.5, 15.8, 8), (48, 13.4, 17.0, 6), (78, 13.4, 16.0, 10), (112, 13.4, 17.2, 4),
                          (145, 13.4, 16.4, 14), (178, 13.4, 17.4, 16), (212, 13.4, 16.6, 18), (246, 13.5, 17.2, 10),
                          (-34, 17.6, 19.0, -28), (150, 19.6, 18.6, 60), (165, 18.0, 17.6, 55)):
        s = np.linspace(0, 1, 9)
        aa = np.radians(a + da * s + 3 * np.sin(4 * s))
        fold_path(f, [axis_at(z) for z in z0 + (z1 - z0) * s], [np.array([math.sin(b), -math.cos(b), 0]) for b in aa], 0.42, 0.22, 0.25, t_max=4.6)
    for deg in (-88, 62):  # pocket flaps
        q, n = on_coat(f, 9.8, deg)
        f.add(tangent_frame(q, n).box((0, 0, 0), (1.2, config.fdm_pick(0.32, 0.45), 0.55), 0.18), k=0.05)
    # collar turned up against the wind, open at the throat
    c = V(-0.9, -1.0, 21.6)
    t = config.fdm_pick(0.36, 0.55)

    def collar(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        a = np.arctan2(x, -y)
        r = np.sqrt((x / 1.08) ** 2 + y * y)
        rc = 2.0 + 0.24 * (z + 0.8) + 0.12 * np.sin(4 * a + 1)
        top = 1.35 - 0.35 * np.cos(a) + 0.15 * np.sin(3 * a)
        return smax(smax(np.abs(r - rc) - t, np.maximum(z - top, -1.4 - z), 0.3) * 0.85, (0.62 - np.abs(a)) * r * 0.8, 0.3)
    f.add(Func(collar, c - 3.6, c + 3.6), k=0.12)


def flying_cloth(f):
    """The panels the wind has torn loose: the left front of the coat and the back vent."""
    f.add(Flap(V(3.6, -2.3, 0), (0.93, 0.36, 0), 6.0, 5.3, 11.9, lift=2.7, wave=0.8, ph=0.4), k=0.5)
    f.add(Flap(V(2.0, 3.6, 0), (0.70, 0.71, 0), 5.4, 5.2, 11.8, lift=2.4, wave=0.8, ph=2.2), k=0.5)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    J = {"hs": HS, "head": HEAD_C, "Rh": HEAD_R}
    f.add(Cone(V(-0.9, -0.9, 20.5), L.p((0, 0.4, -1.2)), 1.5, 1.3), k=0.4)  # neck
    body, det, P = head_ops(J, hair="none", jaw=0.9, age=1.0)
    f.apply_ops(body + det)
    rf = config.r_feature
    # shouting: the jaw dropped, lips drawn round an open mouth
    f.add(Union([L.ell((0, -1.75, -2.45), (0.72, 0.6, 0.5)), L.ell((0, -1.3, -2.1), (1.05, 0.9, 0.7))], 0.3), k=0.25)
    f.add(L.ell((0, -2.08, -1.7), (0.78, 0.36, 0.88)), k=0.2)
    f.sub(L.ell((0, -2.5, -1.7), (config.fdm_pick(0.5, 0.48), 0.72, config.fdm_pick(0.62, 0.5))), k=0.1)
    if not config.FDM:
        f.add(L.ell((0, -1.95, -2.12), (0.3, 0.32, 0.14)), k=0.05)  # tongue
        f.add(L.box((0, -2.12, -1.24), (0.36, 0.12, 0.12), 0.05), k=0.03)  # upper teeth
        for sx in (-1, 1):  # sunken cheeks, folds and brow lines
            Q = spline([L.p((sx * 0.5, -2.36, -0.85)), L.p((sx * 0.95, -2.05, -1.3)), L.p((sx * 0.98, -1.8, -2.0))], 5)
            f.sub(Tube(Q, np.linspace(0.1, 0.07, len(Q))), k=0.07)
            f.sub(L.ell((sx * 1.38, -1.25, -1.25), (0.22, 0.42, 0.4)), k=0.35)
    f.add(L.ell((0, -2.72, -0.72), (0.27, 0.3, 0.27)), k=0.12)  # sharp old nose
    for sx in (-1, 1):  # brows raised
        Q = spline([L.p((sx * 0.25, -2.28, 0.5)), L.p((sx * 0.7, -2.2, 0.72)), L.p((sx * 1.22, -1.8, 0.45))], 4)
        f.add(Tube(Q, np.linspace(rf(0.24), rf(0.18), len(Q))), k=0.08)
    # grey hair: a mass at the nape, wisps blown back from under the cap, a braid whipping to leeward
    f.add(L.ell((0, 1.15, -0.5), (1.65, 1.35, 1.6)), k=0.3)
    w = HEAD_R.T @ WIND
    rng = np.random.default_rng(1693)
    for a in np.linspace(-118, 118, 15):
        t = math.radians(a)
        d = np.array([math.sin(t), math.cos(t), 0])
        p = np.array([0, 0.3, 0.75]) + d * np.array([1.78, 2.05, 0])
        e = p + 1.1 * _n(w - d * min(w @ d, 0)) + d * 0.2 + np.array([0, 0.2, -1.5 - rng.uniform(0, 0.5)])
        f.add(Tube(spline([L.p(p), L.p((p + e) / 2 + d * 0.2), L.p(e)], 4), np.interp(np.linspace(0, 1, 9), [0, 0.5, 1], [0.48, 0.44, rf(0.2)])), k=config.fdm_pick(0.1, 0.35))
    b0 = L.p((0.7, 2.1, -0.9))
    B = np.array(spline([b0, b0 + WIND * 1.7 + UP * 0.35, b0 + WIND * 3.6 - UP * 0.45, b0 + WIND * 5.4 + UP * 0.5, b0 + WIND * 6.9 + UP * 1.3], 8))
    s = np.linspace(0, 1, len(B))
    f.add(Tube(B, np.interp(s, [0, 0.8, 1], [0.62, 0.46, 0.4]) + config.fdm_pick(0.0, 0.08)), k=0.3)
    side = np.cross(UP, WIND)
    tot = 6.9
    for i in range(13):  # the plaits: lobes that cross alternately over the core
        t = (i + 0.4) / 13.2
        c = np.array([np.interp(t, s, B[:, j]) for j in range(3)])
        for q in (side, -side):
            sg = 1 if i % 2 else -1
            r = 0.74 - 0.22 * t
            f.add(Ellipsoid(c + UP * sg * 0.36 * (1 - 0.3 * t) + q * 0.2, (r * 0.75, r * 1.05, r * 0.7),
                            np.stack([side, _n(WIND + UP * -sg * 0.7), _n(np.cross(side, _n(WIND + UP * -sg * 0.7)))], 1)), k=0.05)
    f.add(Torus(B[-5], _n(B[-1] - B[-5]), 0.45, 0.24), k=0.04)  # tie
    for k in range(3):  # loose end
        e = B[-1] + WIND * 1.0 + UP * (0.55 * (k - 1) + 0.2) + side * 0.25 * (k - 1)
        f.add(Cone(B[-3], e, 0.45, rf(0.26)), k=0.1)
    # knitted cap pulled down over the ears: ribs up the crown, a rolled edge
    K = Local(L.p((0, 0.28, 0.85)), HEAD_R @ rot_matrix(-10, 0, 0), HS)

    def cap(X, Y, Z):
        dx, dy, dz = (A - o for A, o in zip((X, Y, Z), K.c))
        x, y, z = ((K.R[0, i] * dx + K.R[1, i] * dy + K.R[2, i] * dz) / HS for i in range(3))
        a = np.arctan2(x, -y)
        rho = np.sqrt((x / 2.12) ** 2 + (y / 2.42) ** 2 + (np.maximum(z, 0) / 2.25) ** 2)
        rib = config.fdm_pick(0.1, 0.0) * np.cos(24 * a) * np.clip((np.hypot(x, y) - 0.7) / 0.8, 0, 1)
        return smax((rho - 1) * 2.05 - rib, -0.3 - z, 0.1) * 0.8
    f.add(Func(cap, K.c - 2.9, K.c + 2.9), k=0.06)
    aa = np.linspace(0, 2 * math.pi, 97)
    roll = [K.p((2.1 * math.sin(a), -2.4 * math.cos(a), 0.12)) for a in aa]
    f.add(Tube(roll, 0.5 + config.fdm_pick(0.07, 0.0) * np.sin(24 * aa)), k=0.05)
    f.add(K.ell((0, 0.1, 2.3), (0.5, 0.5, 0.35)), k=0.15)  # gathered top
    CROWN = float(K.p((0, 0.1, 2.65))[2] - H)


def calling_hand(f):
    """Left hand cupped beside the mouth, fingers together, thumb along the jaw."""
    S, E, W, hand = ARMS[1]
    L = Local(HEAD_C, HEAD_R, HS)
    fwd = L.R @ _n((-0.05, -0.55, 0.85))
    palm = L.R @ _n((-1.0, 0.15, 0.1))
    f.apply_ops(open_hand_ops(hand, fwd, palm, s=1.2, curl=0.5, spread=0.0))
    M = np.stack([np.cross(palm, fwd), palm, fwd], 1)
    f.add(Ellipsoid(hand + fwd * 1.25 + palm * 0.12, (0.78, config.fdm_pick(0.27, 0.6), 0.9), M), k=0.1)  # closes the gaps between the fingers


# ------------------------------------------------------------------ lantern
def lantern(f):
    S, E, W, hand = ARMS[-1]
    ax = _n(UP - WIND * 0.2)  # swung to leeward on its bail
    a = _n(np.cross(ax, (0.35, -1.0, 0)))
    r = config.r_haft(0.45)
    c = hand - ax * 5.7
    L = Local(c, np.stack([a, np.cross(ax, a), ax], 1))
    bail = spline([L.p(q) for q in ((-1.75, 0, 1.6), (-1.95, 0, 3.4), (-1.5, 0, 5.2), (0, 0, 5.7), (1.5, 0, 5.2), (1.95, 0, 3.4), (1.75, 0, 1.6))], 6)
    f.add(Tube(bail, [r] * len(bail)), k=0.05)
    cap = config.fdm_pick(0.5, 0.75)
    for D in turned(L, ((-config.fdm_pick(3.55, 3.75), -3.1, 1.75, 1.75), (-3.15, -2.2, 1.55, 1.5), (-2.25, -1.85, 1.62, 1.1), (-1.9, -1.45, 0.98, 0.98),
                        (1.6 - cap, 1.6, 1.25, 1.25), (1.45, 2.45, 0.92, 0.82), (2.35, 2.35 + cap, 1.3, 1.25), (2.3 + cap, 2.8 + cap, 1.15, 0.6))):
        f.add(D, k=0.05)  # foot, fount, burner; gallery, chimney and cap
    f.add(L.cone((1.05, -0.75, -2.0), (1.05, -0.75, -1.75), 0.4), k=0.05)  # filler cap
    f.add(L.ell((0, 0, -0.1), (1.35, 1.35, 1.6)), k=0.05)  # globe
    if not config.FDM:
        for k in range(8):  # vents
            t = k * math.pi / 4
            f.sub(L.ell((0.92 * math.cos(t), 0.92 * math.sin(t), 2.0), (0.17, 0.17, 0.24)), k=0.03)
    p = config.fdm_pick(0.36, 0.52)
    for sx in (-1, 1):  # side tubes
        Q = spline([L.p(q) for q in ((sx * 1.2, 0, -2.2), (sx * 1.85, 0, -1.5), (sx * 1.9, 0, 0.6), (sx * 1.6, 0, 1.6), (sx * 0.7, 0, 2.1))], 5)
        f.add(Tube(Q, [p] * len(Q)), k=0.06)
    for sy in (-1, 1):  # flame seen through the glass, front and back
        fl = spline([L.p(q) for q in ((0, sy * 1.12, -0.95), (0.08, sy * 1.28, -0.35), (-0.05, sy * 1.28, 0.2), (0.05, sy * 1.06, 0.95))], 4)
        f.add(Tube(fl, np.interp(np.linspace(0, 1, len(fl)), [0, 0.3, 0.65, 1], [0.26, 0.42, 0.3, 0.16])), k=0.05)
    f.add(Torus(L.p((0, 0, -0.1)), ax, 1.3, config.fdm_pick(0.22, 0.32)), k=0.04)  # guard wire round the globe
    d = _n(hand - W)
    f.apply_ops(grip_ops(hand, a, _n(UP * 0.35 - (W - hand) * -0.9), r, s=1.08))
    return L


# ------------------------------------------------------------------ base dressing
RAIL_R = 9.35


def deck_ops(R_top, seed):
    """Gallery floor: a round middle stone and two rings of wedge-shaped slabs with worn joints."""
    n1, n2 = Noise2(3.2, seed), Noise2(0.8, seed + 1)
    rings = ((0.0, 2.9, 1, 0.0), (2.9, 7.0, 8, 0.25), (7.0, 13.0, 14, 0.1))
    tilt = np.random.default_rng(seed).uniform(-0.1, 0.1, 40)

    def fn(X, Y, Z):
        r, a = np.sqrt(X * X + Y * Y), np.arctan2(Y, X)
        gap, lev = np.full(r.shape, 9.0), np.zeros(r.shape)
        k0 = 0
        for r0, r1, n, ph in rings:
            m = (r >= r0) & (r < r1)
            g = np.minimum(r - r0 if r0 else 9.0, r1 - r)
            s = (a + ph) * n / (2 * math.pi)
            if n > 1:
                g = np.minimum(g, np.abs(s - np.round(s)) * 2 * math.pi / n * r)
            gap = np.where(m, g, gap)
            lev = np.where(m, tilt[k0 + np.floor(s).astype(int) % n], lev)
            k0 += n
        e = np.clip(gap / 0.42, 0, 1)
        top = H + DECK - 0.42 * (1 - e) ** 2 + (lev + 0.06 * n1(X, Y) + config.fdm_pick(0.05, 0.0) * n2(X, Y)) * e
        top = top - 0.6 * np.clip((r - R_top + 1.1) / 0.9, 0, 1) ** 2  # worn down to the rim
        return np.maximum(0.7 * (Z - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.0)), 0.0)]


def railing_ops():
    """Curved iron railing behind her: posts with ball finials on flanged feet, two rails and thin bars."""
    P = lambda deg, z: V(RAIL_R * math.cos(math.radians(deg)), RAIL_R * math.sin(math.radians(deg)), z)  # noqa: E731
    ops = []
    rr = config.fdm_pick(0.42, 0.52)
    a0, a1 = 97, 193
    for z, r in ((7.6, rr + 0.08), (4.3, rr)):
        Q = [P(a, z) for a in np.linspace(a0, a1, 30)]
        ops.append(("add", Tube(Q, [r] * len(Q)), 0.05))
    for a in np.linspace(a0, a1, 4):
        ops += [("add", Cone(P(a, 0), P(a, 8.1), 0.62, 0.56), 0.08), ("add", Ellipsoid(P(a, 8.75), (0.88, 0.88, 0.88)), 0.12),
                ("add", Cone(P(a, 0.2), P(a, DECK + 0.45), 1.15, 1.0), 0.1), ("add", Torus(P(a, 7.6), UP, 0.6, 0.28), 0.05),
                ("add", Torus(P(a, 4.3), UP, 0.58, 0.26), 0.05)]
    for a in np.linspace(a0, a1, 10):  # bars below the middle rail
        if min(abs(a - b) for b in np.linspace(a0, a1, 4)) > 4:
            ops.append(("add", Cone(P(a, 0.1), P(a, 4.3), config.fdm_pick(0.34, 0.52)), 0.06))
    return ops, P


def gull_ops(P):
    """Herring gull on the top rail, leaning into the wind with its wings half raised to keep its footing."""
    foot = P(145, 8.0)
    # frame: -y is its front (faces the wind)
    yaw = math.degrees(math.atan2(-WIND[0], WIND[1])) + 0.0
    L = Local(foot, rot_matrix(0, 0, yaw) @ rot_matrix(10, 0, 0), 1.12)
    rf = config.r_feature
    t = config.fdm_pick(0.48, 0.76)
    ops = [("add", L.ell((0, 0.15, 1.55), (0.9, 1.65, 0.88), rot_matrix(-6, 0, 0)), 0.0),
           ("add", L.ell((0, -1.35, 2.35), (0.58, 0.72, 0.6)), 0.45),
           ("add", Cone(L.p((0, -1.8, 2.35)), L.p((0, -2.8, 2.15)), 0.33, rf(0.18)), 0.08),
           ("add", L.sphere((0, -2.65, 2.02), config.fdm_pick(0.18, 0.28)), 0.05),
           ("add", L.box((0, 2.1, 1.35), (0.55, 0.9, t), t * 0.6, rot_matrix(4, 0, 0)), 0.15)]
    for s in (-1, 1):
        # wing: an arm rising out from the shoulder, the hand swept back, with overlapping flight feathers
        a, b, c = np.array([s * 0.6, -0.5, 1.9]), np.array([s * 1.65, -0.8, 3.5]), np.array([s * 2.0, 1.0, 4.6])
        ops += [("add", Cone(L.p(a), L.p(b), 0.52, 0.42), 0.2), ("add", Cone(L.p(b), L.p(c), 0.42, config.fdm_pick(0.4, 0.58)), 0.12)]
        for i, q in enumerate(np.linspace(0, 1, 7)):
            root = a + (b - a) * min(1, q * 1.7) + (c - b) * max(0, (q * 1.7 - 1) / 0.7) * 0.75
            tip = root + np.array([s * (0.1 + 0.35 * q), 1.8 + 0.3 * q, -0.1 + 0.5 * q])
            f1 = Tube([L.p(root), L.p((root + tip) / 2 + np.array([0, 0, 0.1])), L.p(tip)], [t * 1.15, t * 1.2, config.fdm_pick(0.42, 0.68)])
            ops.append(("add", f1, config.fdm_pick(0.1, 0.4)))
        ops += [("add", L.sphere((s * 0.47, -1.55, 2.52), 0.15), 0.03),
                ("add", Cone(L.p((s * 0.4, 0.1, 0.95)), foot + (L.p((s * 0.45, 0, 0)) - foot), config.fdm_pick(0.32, 0.5)), 0.1),
                ("add", L.ell((s * 0.45, -0.3, 0.0), (0.42, 0.62, 0.24)), 0.08)]
    return ops


def coil_ops(c):
    """A coil of rope: stacked turns and the loose end across the stones."""
    rr = config.fdm_pick(0.52, 0.66)
    pts = []
    for a in np.linspace(0, 2.6 * 2 * math.pi, 120):
        pts.append(c + np.array([2.0 * math.cos(a), 2.0 * math.sin(a), rr * 0.8 + 1.5 * rr * a / (2 * math.pi)]))
    e = pts[-1] - c
    pts += list(spline([pts[-1], c + np.array([-2.6, -1.9, e[2] - 0.6]), c + np.array([-3.5, -2.2, rr * 0.8]), c + np.array([-5.0, -1.6, rr * 0.7])], 6))[1:]
    ops = [("add", Tube(pts, [rr] * len(pts)), 0.04), ("add", Cone(c - UP * 0.3, c + UP * 0.3, 1.6), 0.1)]
    return ops if config.FDM else ops + rope_ops(pts, rr * 0.98)


def oil_can_ops(c):
    """Conical oil can with a long spout, a strap handle and a screw cap."""
    L = Local(c, rot_matrix(0, 0, -35))
    rh = config.fdm_pick(0.36, 0.52)
    ops = [("add", D, 0.05) for D in turned(L, ((-0.3, 0.35, 1.75, 1.75), (0.3, 1.8, 1.6, 1.6), (1.75, 2.95, 1.55, 0.62), (2.9, 3.35, 0.85, 0.85)))]
    ops.append(("add", Torus(L.p((0, 0, 1.75)), UP, 1.55, 0.24), 0.04))
    sp = spline([L.p((-1.1, 0, 1.0)), L.p((-2.0, 0, 1.9)), L.p((-2.35, 0, 3.0)), L.p((-2.95, 0, 3.6))], 5)
    ops.append(("add", Tube(sp, np.linspace(0.55, config.fdm_pick(0.33, 0.52), len(sp))), 0.1))
    hd = spline([L.p((1.4, 0, 0.9)), L.p((2.4, 0, 1.5)), L.p((2.2, 0, 3.0)), L.p((0.6, 0, 3.0))], 5)
    ops.append(("add", Tube(hd, [rh] * len(hd)), 0.08))
    return ops


def build(seed=1693):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 30.5), config.vox(0.112))
    legs(f)
    flap = Func(lambda X, Y, Z: np.maximum(0.8 * (np.abs(X - 0.5) - 1.15 * np.clip((H + 10.0 - Z) / 3.6, 0, 1)), np.maximum(Y + config.fdm_pick(1.0, 2.0), Z - H - 10.0)),
                V(-1.6, -6, 4.5), V(2.6, -0.7, 10.2))
    f.add(Diff(Coat(), flap, config.fdm_pick(0.25, 0.9)), k=0.05)
    dress(f)
    flying_cloth(f)
    arms(f)
    head(f)
    calling_hand(f)
    lantern(f)
    X, Y, Z = f.grid()  # heavy cloth: a faint irregularity below the neck
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    w = np.clip((H + 20.0 - Zb), 0, 1) * (Xb > -4.5)
    f.d[band] += (config.fdm_pick(0.045, 0.02) * w * Noise3(0.9, seed)(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    rails, P = railing_ops()
    gops = deck_ops(R_top, seed) + rails + gull_ops(P) + coil_ops(V(5.6, -5.7, DECK)) + oil_can_ops(V(-7.0, -5.6, DECK))
    ground = field_from_ops(gops, config.vox(0.112), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    rim = np.sqrt(Xg ** 2 + Yg ** 2) - np.where(Zg < H + 1.2, R_top - 0.2, R - 0.1)
    ground.d = np.maximum(ground.d, rim).astype(np.float32)
    ground.fill_voids()
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    out = base + ground.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the cap above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lighthouse_keeper.py",
#  "items": [
#   {"id": "detail:lighthouse_keeper", "name": "Lighthouse Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.1, "preview": "dnd-minis/previews/detail/lighthouse_keeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast"],
#     "features": ["braid", "gallery railing", "gull", "knitted cap", "old woman", "sea boots", "storm coat", "wind-blown"],
#     "gear": ["oil can", "rope", "spyglass", "storm lantern"],
#     "pose": ["leaning into the gale, lantern raised, calling out"],
#     "race": ["human"],
#     "role": ["lighthouse keeper"]}}
#  ]}
# ///
