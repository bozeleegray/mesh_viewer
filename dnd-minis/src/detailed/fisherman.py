"""Fisherman, Medium NPC, 25 mm base: a weathered old fisherman standing on a harbour dock, his right hand on
a boat hook planted beside him, his left holding up the morning's catch by the gills, a clay pipe in the
corner of his mouth.

Coat: one heavy oilskin surface (`Smock`), an elliptical profile swept up a nearly upright centre line, with
stiff, broad folds below the belt, a lapped, toggled front that parts over the thighs, and turned-back
cuffs over bare forearms. Thigh-high sea boots with rolled tops. A coil of line is slung from the right
shoulder to the left hip; a gutting knife in a sheath hangs at the right hip. Head: a bearded, weathered face
under a sou'wester (a round crown, a short brim at the front and a long one sloping down over the neck), a
knitted scarf at the neck and a short clay pipe.

Boat hook: an ash pole with a ferrule, a socket, a forward hook and a straight spike.
Catch: a fish held head-up, its gill cover under his fingers: a deep, flank-flattened body with a lateral
line and scale rows, a dorsal fin, pectoral and pelvic fins, and a forked tail.

Base (dock): weathered planks with grain, gaps and nail heads, a mooring bollard wrapped with rope and topped
by a gull, a lidded wicker creel with two tails sticking out of it, and a flat coil of line.

Townsfolk NPC; the SRD has no fisherman, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise3, field_from_ops, rot_matrix
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, rope_ops
from detailed.canine import _basis, _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Diff, Inter, Union, two_bone
from detailed.undead import Tube, spline

META = {"name": "Fisherman", "diam": 25.0, "size": "M", "height": 29.0, "color": (104, 112, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "fisherman",
        "weapons": ["boat hook", "knife"], "gear": ["fish", "rope", "pipe", "creel"], "armor": "none",
        "features": ["sou'wester", "beard", "oilskin coat", "sea boots", "scarf", "dock", "bollard", "gull"],
        "pose": "standing, holding up a fish"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None
DECK = 0.35  # plank tops above the base top


def V(x, y, z):
    return np.array([x, y, H + z], float)


# rows: z, half-width x, half-depth y, centre x, centre y (an upright stance: the centre line barely leans)
SMOCK = np.array([(6.6, 4.45, 3.8, 0.1, 0.55), (9.5, 3.95, 3.35, 0.05, 0.45), (12.6, 3.3, 2.75, 0.0, 0.4),
                  (14.5, 3.5, 2.9, 0.0, 0.35), (17.5, 3.9, 3.15, 0.0, 0.25), (19.5, 3.75, 3.0, 0.0, 0.05),
                  (21.2, 2.75, 2.4, 0.1, -0.3), (22.4, 1.8, 1.8, 0.12, -0.7)])


class Smock(Func):
    """Solid oilskin coat; `grow` offsets the surface (the belt is cut from a grown copy)."""

    def __init__(self, grow=0.0, seed=1.3):
        self.g, self.ph = grow, seed
        self.f = [PchipInterpolator(SMOCK[:, 0], SMOCK[:, i]) for i in range(1, 5)]
        super().__init__(self._d, V(-5.9, -5.0, 5.9), V(5.9, 6.0, 22.8))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, SMOCK[0, 0], SMOCK[-1, 0])
        rx, ry, cx, cy = (p(z) for p in self.f)
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((12.6 - z) / 6.0, 0, 1)
        t = th + 0.1 * np.sin(2 * th + 0.4)
        w = np.sin(7 * t + self.ph) + 0.35 * np.sin(11 * t + 1.7)  # broad, stiff oilskin folds
        rc = rc + 0.34 * low ** 0.7 * np.where(w > 0, w, 0.8 * w)
        rc = rc + config.fdm_pick(0.3, 0.0) * np.clip((th + 0.08) / 0.08, 0, 1) * np.clip(1 - (th - 0.2) / 0.7, 0, 1)  # lapped front
        zb = SMOCK[0, 0] + (0.15 * np.sin(3 * th + 0.5) + 0.08 * np.sin(7 * th)) * np.clip(r / 2.5 - 0.4, 0, 1)
        rc = rc + config.fdm_pick(0.14, 0.08) * np.clip((zb + 0.7 - z) / 0.1, 0, 1)  # turned hem
        side = 0.85 * (r - rc - self.g)
        ends = np.maximum(zb + H - Z, Z - H - SMOCK[-1, 0])
        k = 0.25
        h = np.clip(0.5 + 0.5 * (side - ends) / k, 0, 1)
        return ends * (1 - h) + side * h + k * h * (1 - h)


def axis_at(z):
    return V(np.interp(z, SMOCK[:, 0], SMOCK[:, 3]), np.interp(z, SMOCK[:, 0], SMOCK[:, 4]), z)


def on_coat(f, z, deg):
    """Surface point and outward normal at height z, deg from the front toward his left."""
    a = math.radians(deg)
    q = f.surface_point(axis_at(z), np.array([math.sin(a), -math.cos(a), 0.0]), t_max=9.0)
    return q, grad(f, q)


def tangent_frame(q, n):
    """Local frame on a surface: x along it, y outward, z up."""
    n = _n(n)
    t = _n(np.cross(UP, n))
    return Local(q, np.stack([-t, n, np.cross(-t, n)], 1))


# ------------------------------------------------------------------ body and clothes
def legs(f):
    """Breeches into thigh-high sea boots with rolled tops; he stands with his feet apart."""
    for sx, hip, knee, ankle, yaw in ((-1, V(-1.75, 0.6, 11.5), V(-2.3, -0.3, 7.0), V(-2.4, 0.3, 2.0), -14),
                                      (1, V(1.75, 0.6, 11.5), V(2.35, -0.6, 7.0), V(2.6, -0.4, 2.0), 16)):
        f.add(Union([Cone(hip, knee, 2.1, 1.65), Cone(knee, ankle + UP * 3, 1.65, 1.45)], 0.4), k=0.2)
        g = DECK - 0.05
        L = Local(np.array([ankle[0], ankle[1], H + g]), rot_matrix(0, 0, yaw))
        f.add(Union([L.cone((0, 0.1, 1.3), (0, 0.15, 5.6), 1.2, 1.5), L.ell((0, -1.1, 0.95), (1.12, 1.85, 0.95)),
                     L.ell((0, -2.2, 0.8), (1.05, 1.05, 0.78))], 0.45), k=0.05)
        f.add(L.box((0, -1.15, 0.25), (1.15, 2.15, 0.3), 0.28), k=0.05)  # sole
        f.add(L.box((0, 0.95, 0.35), (0.95, 0.55, 0.4), 0.2), k=0.05)  # heel
        top = Local(L.p((0, 0.15, 0)), L.R @ rot_matrix(-4 * sx, 3, 0))
        f.add(top.cone((0, 0, 5.4), (0, 0, 6.5), 1.85, 1.95), k=0.05)  # rolled boot top
        f.add(Torus(top.p((0, 0, 6.5)), top.R[:, 2], 1.85, config.fdm_pick(0.34, 0.42)), k=0.05)
        for z in () if config.FDM else (1.9, 2.6, 3.4):
            f.sub(L.cone((-1.4, -0.7 + 0.25 * (z - 1.9), z), (1.4, -0.7 + 0.25 * (z - 1.9), z + 0.1), 0.12), k=0.12)  # rubber creases


ARMS = {}


def arms(f):
    for sx, S, hand, pole in ((-1, V(-3.6, 0.1, 19.4), V(-6.3, -3.5, 16.6), (-0.6, 1.0, -0.6)),
                              (1, V(3.6, 0.1, 19.4), V(6.3, -5.0, 18.6), (0.8, 0.3, -1.0))):
        E, W = two_bone(S, hand, 5.0, 4.9, pole)
        d = _n(W - E)
        W = W - d * 1.05
        ARMS[sx] = (S, E, W, hand)
        cuff = E + d * 2.0
        f.add(Union([Cone(S, E, 1.7, 1.2), Cone(E, cuff, 1.2, 1.35), Cone(E - UP * 0.35 + d * 0.5, cuff - UP * 0.3, 1.05, 1.2)], 0.5), k=0.4)
        inn = _n(_n(S - E) + d)
        u = _n(np.cross(d, inn))
        for ax, t, r in ((d, 0.7, 0.3), (_n(S - E), 0.7, 0.32), (_n(S - E), 1.6, 0.26)):  # stiff elbow creases
            m = _n(inn - ax * (inn @ ax))
            aa = np.linspace(-1.4, 1.4, 11)
            fold_path(f, [E + ax * (t + 0.25 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], r, r * 0.8, 0.2, t_max=2.8)
        f.add(Cone(cuff - d * 0.4, cuff + d * 0.2, 1.65, 1.75), k=0.05)  # turned-back cuff
        f.add(Cone(E + d * 1.5, W, 1.0, 0.7), k=0.06)  # bare, weathered forearm
        f.add(Cone(W, hand - d * 0.4, 0.7, 0.74), k=0.15)


def dress(f):
    """Toggles, belt, gutting knife and the slung coil of line."""
    for z in (19.0, 17.1, 15.2, 10.9, 9.2):
        q, n = on_coat(f, z, 3)
        L = tangent_frame(q + n * 0.08, n)
        f.add(L.cone((-0.55, 0, 0), (0.55, 0, 0), config.fdm_pick(0.44, 0.5)), k=0.04)  # wooden toggle
    shell = Smock(config.fdm_pick(0.42, 0.52))
    f.add(Func(lambda X, Y, Z: np.maximum(shell(X, Y, Z), np.abs(Z - H - 12.7 + 0.04 * X) - 0.6), V(-5, -4, 11.5), V(5, 5, 14)), k=0.05)
    q, n = on_coat(f, 12.7, 0)
    L = tangent_frame(q, n * np.array([1, 1, 0]))
    f.add(Diff(L.box((0, 0.05, 0), (0.95, 0.32, 0.9), 0.15), L.box((0, 0.5, 0), (0.55, config.fdm_pick(0.4, 0.25), 0.48), 0.08), 0.03), k=0.04)
    # gutting knife: a leather sheath at the right hip, a wooden handle with a brass bolster
    q, n = on_coat(f, 11.6, -70)
    n = _n(n * np.array([1, 1, 0]))
    L = tangent_frame(q + n * 0.25, n)
    K = Local(L.p((0, 0.2, 0)), L.R @ rot_matrix(0, -18, 0))
    f.add(Union([K.box((0, 0, -1.6), (0.62, config.fdm_pick(0.42, 0.5), 1.7), 0.3), K.cone((0, 0, -3.3), (0, 0, -3.8), 0.45, 0.2)], 0.3), k=0.08)
    f.add(K.cone((0, 0, 0.1), (0, 0, 0.45), 0.6), k=0.04)  # bolster
    f.add(K.cone((0, 0, 0.45), (0, 0, 2.3), 0.5, 0.55), k=0.04)  # handle
    if not config.FDM:
        for z in (-0.6, -2.2):
            f.sub(K.cone((-0.7, -0.52, z), (0.7, -0.52, z), 0.1), k=0.03)  # sheath stitching welts
    # coil of line: two turns in a tilted plane, right shoulder to left hip, laid on the coat
    c = V(0.1, 0.25, 16.2)
    nrm = _n(np.array([0.80, 0.0, 0.62]))
    e1 = _n(np.cross(nrm, (0, 1.0, 0)))
    e2 = np.cross(nrm, e1)
    snap = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    snap.d = f.d.copy()
    for off in (-0.5, 0.55):
        loop = []
        for a in np.linspace(0, 2 * math.pi, 60, endpoint=False):
            q = snap.surface_point(c + nrm * off, e1 * math.cos(a) + e2 * math.sin(a), t_max=10.0)
            loop.append(np.linalg.norm(q - c - nrm * off) if q is not None else np.nan)
        r = np.array(loop)
        r = np.where(np.isnan(r), np.nanmedian(r), r)
        sm = np.array([np.mean(np.take(r, range(i - 3, i + 4), mode="wrap")) for i in range(60)])
        r = np.maximum(sm, r - 0.1) + 0.22
        pts = [c + nrm * off + (e1 * math.cos(a) + e2 * math.sin(a)) * ri for a, ri in zip(np.linspace(0, 2 * math.pi, 61), np.append(r, r[0]))]
        f.add(Tube(pts, [config.fdm_pick(0.3, 0.45)] * len(pts)), k=0.08)
        f.apply_ops(rope_ops(pts, config.fdm_pick(0.36, 0.42)))


# ------------------------------------------------------------------ head
def head(f):
    hs = 1.06
    c = V(0.25, -1.3, 24.1)
    R = rot_matrix(-6, 0, 18)  # chin a little up, turned toward the catch
    J = {"hs": hs, "head": c, "Rh": R}
    L = Local(c, R, hs)
    f.add(Cone(V(0.1, -0.4, 20.5), L.p((0, 0.4, -1.2)), 1.75, 1.5), k=0.4)  # neck
    body, det, P = head_ops(J, hair="none", age=1.0)
    f.apply_ops(body + det)
    rf = config.r_feature
    f.add(L.ell((0, -2.68, -0.8), (0.32, 0.3, 0.3)), k=0.12)  # broad nose tip
    # beard: a close, full sailor's beard from ear to ear, under the jaw
    f.add(Union([L.ell((0, -1.4, -2.15), (1.5, 0.95, 0.75)), L.ell((0, -1.55, -2.7), (1.05, 0.75, 0.75))]
                + [L.ell((sx * 1.42, -0.6, -1.4), (0.42, 0.75, 0.95)) for sx in (-1, 1)], 0.45), k=0.12)
    rng = np.random.default_rng(11)
    for row, (z0, n, ln) in enumerate(((-1.75, 9, 0.95), (-2.3, 8, 1.0), (-2.75, 5, 0.9))):
        for a in np.linspace(-1, 1, n) * (72 - 14 * row):
            t = math.radians(a)
            r = 1.0 if row < 2 else 0.8
            p = np.array([1.5 * r * math.sin(t), -0.85 - 1.4 * r * math.cos(t), z0 + 0.35 * abs(math.sin(t))])
            if row == 0 and abs(a) < 22:
                continue  # the mouth stays clear
            tip = p + np.array([-0.2 * math.sin(t) + rng.uniform(-0.12, 0.12), 0.2, -ln * rng.uniform(0.85, 1.1)])
            f.add(Tube(spline([L.p(p), L.p((p + tip) / 2 + np.array([0.08 * math.sin(3 * a), -0.12, 0])), L.p(tip)], 4),
                       np.linspace(rf(0.36), rf(0.18), 9)), k=config.fdm_pick(0.06, 0.25))
    for sx in (-1, 1):  # moustache and brows
        Q = spline([L.p((sx * 0.1, -2.55, -1.12)), L.p((sx * 0.6, -2.5, -1.28)), L.p((sx * 1.0, -2.2, -1.7))], 5)
        f.add(Tube(Q, np.linspace(0.3, rf(0.2), len(Q))), k=0.06)
        Q = spline([L.p((sx * 0.25, -2.32, 0.42)), L.p((sx * 0.7, -2.25, 0.58)), L.p((sx * 1.2, -1.85, 0.4))], 4)
        f.add(Tube(Q, np.linspace(rf(0.26), rf(0.2), len(Q))), k=0.08)
    if config.FDM:  # one mass behind the locks
        f.add(L.ell((0, 0.75, -0.6), (1.95, 1.9, 1.9)), k=0.3)
    # clay pipe from the left corner of the mouth: a short stem and a bowl turned up
    m0 = L.p((0.42, -2.3, -1.45))
    m1 = L.p((1.05, -3.6, -1.85))
    f.add(Cone(m0, m1, config.fdm_pick(0.34, 0.5)), k=0.05)
    bowl = Local(m1, R @ rot_matrix(-8, 0, 0), hs)
    f.add(Union([bowl.cone((0, -0.1, -0.15), (0, -0.25, 0.95), 0.45, 0.62), bowl.sphere((0, -0.05, -0.1), 0.45)], 0.2), k=0.1)
    if not config.FDM:  # the bowl's wall would fall below the FDM minimum
        f.sub(bowl.cone((0, -0.25, 0.55), (0, -0.25, 1.2), 0.24), k=0.05)
    for a in np.linspace(-110, 110, 11):  # short grey hair below the hat, sides and back
        t = math.radians(a)
        d = np.array([math.sin(t), math.cos(t), 0])
        p = np.array([0, 0.3, 0.6]) + d * np.array([1.75, 2.05, 0])
        e = p + d * 0.2 + np.array([rng.uniform(-0.15, 0.15), 0.1, -config.fdm_pick(1.8, 1.5) - rng.uniform(0, 0.4)])
        f.add(Tube(spline([L.p(p), L.p((p + e) / 2 + d * 0.2), L.p(e)], 4), np.interp(np.linspace(0, 1, 9), [0, 0.5, 1], [0.5, 0.46, rf(0.2)])), k=config.fdm_pick(0.1, 0.35))
    # knitted scarf: two thick rolls round the neck, ribbed on resin
    for z, r, t, tilt in ((21.3, 2.05, 0.72, 0.28), (22.0, 1.78, 0.62, 0.18)):
        cc = V(0.15, -0.45 - (z - 21.3) * 0.3, z)
        aa = np.linspace(0, 2 * math.pi, 48)
        pts = [cc + np.array([1.12 * r * math.sin(a), -r * math.cos(a), -tilt * r * math.cos(a)]) for a in aa]
        f.add(Tube(pts, t * (1 + config.fdm_pick(0.0, 0.08) * np.sin(16 * aa))), k=0.12)
    sou_wester(f, L, R)


def sou_wester(f, L, R):
    """Round crown; the brim short and turned up at the front, long and sloping down over the neck."""
    global CROWN
    M = R @ rot_matrix(4, 0, 0)
    c = L.p((0, 0.3, 1.05))
    t = config.fdm_pick(0.5, 0.76)

    def brim(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        r, th = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        back = 0.5 - 0.5 * np.cos(th)  # 0 at the front, 1 at the back
        ro = 3.2 + 1.9 * back ** 1.5 + 0.1 * np.sin(5 * th + 1.0)
        g = np.clip((r - 2.2) / 2.6, 0, 1.3)
        lift = g * (0.55 * (1 - back) ** 2 - 2.1 * back ** 1.3) + 0.12 * g * np.sin(3 * th + 0.7)
        q, ay = r - (ro - t), np.abs(z - lift)
        return 0.8 * (np.sqrt(np.maximum(q, 0) ** 2 + ay ** 2) - t)
    f.add(Func(brim, c - 6.0, c + 6.0), k=0.12)
    K = Local(c, M)
    crown = Union([K.cone((0, 0.05, 0.0), (0, 0.15, 1.2), 2.4, 2.25), K.ell((0, 0.2, 1.3), (2.2, 2.35, 1.35))], 0.6)
    f.add(crown, k=0.1)
    if not config.FDM:
        for a in (0, 90, 180, 270):  # crown panel seams
            s = math.radians(a)
            arc = [K.p((2.15 * math.sin(s) * math.cos(u), 0.2 + 2.3 * math.cos(s) * math.cos(u), 1.3 + 1.3 * math.sin(u)))
                   for u in np.linspace(0.05, 1.15, 7)]
            f.sub(Tube(arc, [0.1] * len(arc)), k=0.03)
    for sx in (-1, 1):  # chin tie from the brim to under the jaw
        Q = spline([K.p((sx * 2.25, -0.2, -0.1)), L.p((sx * 1.85, -0.7, -1.6)), L.p((sx * 1.2, -1.2, -2.55))], 5)
        f.add(Tube(Q, [config.fdm_pick(0.3, 0.42)] * len(Q)), k=0.08)
    CROWN = float(K.p((0, 0.2, 2.65))[2] - H)


# ------------------------------------------------------------------ held gear
def boat_hook(f):
    S, E, W, hand = ARMS[-1]
    foot = V(-7.1, -2.6, DECK)
    ax = _n(hand - foot)
    top = hand + ax * 8.6
    r = config.r_haft(0.5)
    f.add(Cone(foot, top, r * 1.08, r), k=0.03)
    f.add(Cone(foot, foot + ax * 0.9, r + 0.22, r + 0.18), k=0.05)  # iron ferrule
    fwd = _n(np.array([0.1, -1.0, 0]) - ax * (np.array([0.1, -1.0, 0]) @ ax))
    f.add(Cone(top - ax * 1.6, top + ax * 0.2, r + 0.18, r + 0.12), k=0.06)  # socket
    for t in (-1.6, -0.9):
        f.add(Torus(top + ax * t, ax, r + 0.2, 0.18), k=0.03)
    rs = config.fdm_pick(0.45, 0.58)
    f.add(Cone(top, top + ax * 2.4, rs, rf_tip()), k=0.05)  # spike
    hook = spline([top - ax * 0.6, top - ax * 0.1 + fwd * 1.0, top + ax * 0.9 + fwd * 1.55, top + ax * 1.7 + fwd * 1.0, top + ax * 1.55 + fwd * 0.45], 6)
    f.add(Tube(hook, np.linspace(rs, rf_tip(), len(hook))), k=0.05)
    f.apply_ops(grip_ops(hand, ax, _n(W - hand - ax * ((W - hand) @ ax)), r, s=1.12))
    return top + ax * 2.4


def rf_tip():
    return config.fdm_pick(0.42, 0.55)


def fish_ops(head_pt, down, side, length=7.6, s=1.0):
    """A fish hung by the gills: the body falls along `down`, its flank faces `side`."""
    u = _n(np.cross(down, side))  # dorsal direction
    B = np.stack([_n(side), u, _n(down)], 1)
    L = Local(head_pt, B, s)
    tk = config.fdm_pick(0.58, 0.66)  # half thickness of the flank
    sections = [(0.0, 0.45, 0.32), (0.8, 0.95, 0.5), (2.0, 1.2, tk), (3.4, 1.1, tk), (4.8, 0.75, tk * 0.85), (5.9, 0.42, tk * 0.65)]
    ops = []
    for (z0, h0, w0), (z1, h1, w1) in zip(sections, sections[1:]):
        ops.append(("add", L.ell((0, 0.05, (z0 + z1) / 2), (max(w0, w1), max(h0, h1), (z1 - z0) * 0.75)), 0.35 if ops else 0.0))
    ops.append(("add", L.ell((0, 0.0, 0.25), (0.42, 0.58, 0.55)), 0.3))  # snout
    thin = config.fdm_pick(0.42, 0.5)
    for sg in (-1, 1):
        ops.append(("add", L.box((0, sg * 0.55, 6.85), (thin, 0.45, 1.05), 0.15, rot_matrix(sg * 28, 0, 0)), 0.18))  # tail lobes
        ops.append(("add", L.sphere((sg * 0.42, 0.28, 0.75), 0.17), 0.03))  # eye
        ops.append(("add", L.box((sg * 0.48, -0.35, 2.0), (thin * 0.7, 0.32, 0.6), 0.12, rot_matrix(-30, 0, sg * 10)), 0.12))  # pectoral fin
    ops.append(("add", L.box((0, 1.15, 3.1), (thin, 0.4, 1.35), 0.15, rot_matrix(-12, 0, 0)), 0.2))  # dorsal fin
    ops.append(("add", L.box((0, -1.0, 4.3), (thin, 0.32, 0.8), 0.15, rot_matrix(12, 0, 0)), 0.2))  # anal fin
    ops.append(("sub", L.cone((0, -0.45, 0.05), (0, -0.2, 0.0), 0.16), 0.03))  # gaping mouth
    if not config.FDM:
        for sg in (-1, 1):
            gill = spline([L.p((sg * 0.55, 0.65, 1.0)), L.p((sg * 0.68, 0.0, 1.35)), L.p((sg * 0.55, -0.65, 1.05))], 4)
            ops.append(("sub", Tube(gill, [0.09] * len(gill)), 0.03))  # gill cover
            lat = [L.p((sg * (0.95 * tk + 0.12 * (1 - abs(z - 3.4) / 3)), 0.2 - 0.04 * z, z)) for z in np.linspace(1.6, 5.6, 9)]
            ops.append(("sub", Tube(lat, [0.07] * len(lat)), 0.02))  # lateral line
            for z in np.arange(1.9, 5.4, 0.55):  # scale rows
                for yy in (-0.45, 0.65):
                    ops.append(("sub", L.ell((sg * 0.95 * tk + sg * 0.12, yy, z), (0.1, 0.32, 0.08)), 0.02))
    return ops


def catch(f):
    S, E, W, hand = ARMS[1]
    d = _n((hand - W) * np.array([1, 1, 0]))
    side = _n(np.cross(UP, d))
    down = _n(np.array([0.05, -0.12, -1.0]))
    f.apply_ops(fish_ops(hand + UP * 0.9 - d * 0.1, down, d, s=1.22))
    f.apply_ops(grip_ops(hand, side, _n(UP * 0.6 - d * 0.8), config.r_haft(0.5), s=1.12))


# ------------------------------------------------------------------ base dressing
def dock_ops(R_top, seed):
    """Planks running across the base, with grain, gaps, nail heads and a few worn knots."""
    rng = np.random.default_rng(seed)
    w, gap = 3.9, 0.45
    ops = []
    for i, y in enumerate(np.arange(-12.5, 12.6, w + gap)):
        tilt = rng.uniform(-1.2, 1.2)
        L = Local(V(rng.uniform(-0.8, 0.8), y, DECK - 0.55), rot_matrix(tilt * 0.4, rng.uniform(-0.6, 0.6), 0))
        ops.append(("add", L.box((0, 0, 0), (R_top + 2, w / 2, 0.55), 0.18), 0.0))
        if config.FDM:
            continue
        for k in range(4):  # grain
            yy = rng.uniform(-w / 2 + 0.5, w / 2 - 0.5)
            x0 = rng.uniform(-13, 0)
            pts = [L.p((x, yy + 0.15 * math.sin(0.5 * x + k), 0.55)) for x in np.linspace(x0, x0 + rng.uniform(7, 14), 8)]
            ops.append(("sub", Tube(pts, [0.09] * len(pts)), 0.02))
        if rng.random() < 0.6:
            ops.append(("sub", L.ell((rng.uniform(-8, 8), rng.uniform(-1, 1), 0.6), (0.6, 0.4, 0.18)), 0.1))  # worn knot
    for x in (-9.6, 9.6):  # a joist line of nails under each plank end
        for y in np.arange(-12.5, 12.6, w + gap):
            if x * x + y * y < (R_top - 0.8) ** 2:
                for dy in (-1.1, 1.1):
                    ops.append(("add", Ellipsoid(V(x, y + dy, DECK), (0.34, 0.34, config.fdm_pick(0.2, 0.14))), 0.04))
    return ops


def bollard_ops():
    """A squat mooring bollard at the back right, a mooring rope wrapped round it and laid across the planks."""
    c = V(-6.6, 6.4, DECK)
    ops = [("add", Cone(c - UP * 0.3, c + UP * 4.2, 1.85, 1.6), 0.0),
           ("add", Cone(c + UP * 4.2, c + UP * 4.8, 2.15, 2.15), 0.2),
           ("add", Ellipsoid(c + UP * 4.9, (2.1, 2.1, 0.6)), 0.2),
           ("add", Cone(c - UP * 0.1, c + UP * 0.6, 2.35, 2.1), 0.2)]  # cast foot plate
    for a in range(0, 360, 90):
        t = math.radians(a + 45)
        ops.append(("add", Ellipsoid(c + np.array([2.25 * math.cos(t), 2.25 * math.sin(t), 0.55]), (0.3, 0.3, 0.2)), 0.04))  # bolt heads
    rr = config.fdm_pick(0.4, 0.45)
    for z in (2.0, 2.75):  # two wraps, then the line runs off across the deck
        pts = [c + np.array([2.0 * math.cos(a), 2.0 * math.sin(a), z + 0.25 * math.sin(a)]) for a in np.linspace(0, 2 * math.pi, 40)]
        ops.append(("add", Tube(pts, [rr] * len(pts)), 0.08))
        ops += rope_ops(pts, rr + 0.04)
    run = spline([c + np.array([1.6, -1.2, 1.8]), c + np.array([3.4, -2.6, 0.6]), V(-2.0, 3.2, DECK + 0.32), V(1.5, 5.0, DECK + 0.32)], 6)
    ops.append(("add", Tube(run, [rr] * len(run)), 0.1))
    ops += rope_ops(run, rr + 0.04)
    return ops, c + UP * 5.45


def line_coil_ops(center, seed):
    """A flat coil of line on the planks: a spiral of four turns, the end leading off."""
    rr = config.fdm_pick(0.38, 0.45)
    pts = []
    for a in np.linspace(0, 4 * 2 * math.pi, 160):
        r = 0.9 + 0.95 * rr * 2 * a / (2 * math.pi)
        pts.append(center + np.array([r * math.cos(a), r * math.sin(a), rr * 0.9]))
    pts.append(pts[-1] + np.array([1.0, -1.2, 0]))
    ops = [("add", Tube(pts, [rr] * len(pts)), 0.06)]
    return ops + rope_ops(pts, rr + 0.03)


def gull_ops(foot):
    """Herring gull on the bollard, head turned toward the catch."""
    L = Local(foot, rot_matrix(0, 0, -128), 1.3)
    rf = config.r_feature
    ops = [("add", L.ell((0, 0.2, 1.5), (0.95, 1.65, 0.95), rot_matrix(-14, 0, 0)), 0.0),
           ("add", L.ell((0, -1.05, 2.65), (0.62, 0.72, 0.65)), 0.4),
           ("add", Cone(L.p((0, -1.55, 2.6)), L.p((0, -2.55, 2.45)), 0.3, rf(0.16)), 0.08),
           ("add", L.sphere((0, -2.45, 2.35), config.fdm_pick(0.17, 0.26)), 0.05),  # hooked bill tip / gonys
           ("add", L.box((0, 2.05, 1.15), (0.5, 0.9, config.fdm_pick(0.3, 0.42)), config.fdm_pick(0.15, 0.2), rot_matrix(-12, 0, 0)), 0.15)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.78, 0.55, 1.6), (config.fdm_pick(0.32, 0.44), 1.85, 0.7), rot_matrix(-10, 0, s * 4)), config.fdm_pick(0.05, 0.3)),
                ("add", L.sphere((s * 0.5, -1.25, 2.85), 0.15), 0.03),
                ("add", Cone(L.p((s * 0.4, 0.05, 0.9)), L.p((s * 0.42, -0.1, -0.05)), config.fdm_pick(0.3, 0.4)), 0.1),
                ("add", L.box((s * 0.42, -0.45, 0.06), (0.4, 0.55, 0.12), 0.1), 0.05)]  # webbed foot
        if not config.FDM:
            for k in range(3):
                ops.append(("sub", Cone(L.p((s * 1.1, 0.0 + 0.5 * k, 1.85 - 0.1 * k)), L.p((s * 1.0, 1.0 + 0.5 * k, 1.3 - 0.1 * k)), 0.08), 0.03))  # wing feather edges
    return ops


def creel_ops(c):
    """A lidded wicker creel set down on the planks, two tails sticking out from under the lid."""
    L = Local(c, rot_matrix(0, 0, 25))
    t = config.fdm_pick(0.4, 0.5)
    ops = [("add", L.box((0, 0, 1.75), (2.2, 1.45, 1.75), 0.6), 0.0)]
    ops.append(("add", L.box((0, -0.05, 3.65), (2.35, 1.6, config.fdm_pick(0.34, 0.5)), 0.25, rot_matrix(6, 0, 0)), 0.08))  # lid, propped up a little
    if not config.FDM:
        for z in np.arange(0.45, 3.3, 0.42):  # weave courses
            for sy in (-1, 1):
                ops.append(("sub", L.cone((-2.3, sy * 1.47, z), (2.3, sy * 1.47, z), 0.09), 0.02))
            for sx in (-1, 1):
                ops.append(("sub", L.cone((sx * 2.22, -1.5, z), (sx * 2.22, 1.5, z), 0.09), 0.02))
        for x in np.arange(-1.8, 1.9, 0.6):  # stakes
            for sy in (-1, 1):
                ops.append(("add", L.cone((x, sy * 1.43, 0.2), (x, sy * 1.43, 3.3), 0.12), 0.02))
    for sx in (-1, 1):  # strap lugs and the shoulder strap lying over the lid
        ops.append(("add", L.box((sx * 2.2, 0, 2.6), (0.25, 0.45, 0.45), 0.12), 0.05))
    strap = spline([L.p((-2.3, 0, 2.6)), L.p((-1.5, -0.6, 4.2)), L.p((0.6, -1.4, 4.15)), L.p((2.3, 0, 2.6))], 6)
    ops.append(("add", Tube(strap, [t] * len(strap)), 0.06))
    thin = config.fdm_pick(0.42, 0.52)
    for x, a in ((-1.0, -14), (0.9, 18)):  # tails under the lid
        T = Local(L.p((x, 1.45, 3.35)), L.R @ rot_matrix(70, a, 0))
        ops.append(("add", T.ell((0, 0, 0.2), (thin * 1.5, 0.55, 0.8)), 0.1))
        for sg in (-1, 1):
            ops.append(("add", T.box((0, sg * 0.45, 1.15), (thin, 0.4, 0.65), 0.12, rot_matrix(sg * 25, 0, 0)), 0.12))
    return ops


def build(seed=2701):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 33.5), config.vox(0.107))
    legs(f)
    flap = Func(lambda X, Y, Z: np.maximum(0.8 * (np.abs(X - 0.3) - 1.0 * np.clip((H + 10.2 - Z) / 3.4, 0, 1)), np.maximum(Y + config.fdm_pick(1.3, 2.3), Z - H - 10.2)),
                V(-1.6, -6, 5.5), V(2.2, -1.0, 10.4))
    f.add(Diff(Smock(), flap, config.fdm_pick(0.25, 0.9)), k=0.05)
    arms(f)
    dress(f)
    head(f)
    boat_hook(f)
    catch(f)
    X, Y, Z = f.grid()  # oilskin: a faint crinkle below the neck
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    w = np.clip((H + 20.5 - Zb), 0, 1) * (np.hypot(Xb, Yb) < 5.8)
    f.d[band] += (config.fdm_pick(0.05, 0.02) * w * Noise3(0.9, seed)(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m = f.to_manifold()
    bops, perch = bollard_ops()
    gops = dock_ops(R_top, seed) + bops + gull_ops(perch)
    gops += creel_ops(V(5.6, -5.9, DECK - 0.3))
    gops += line_coil_ops(V(5.4, 5.6, DECK - 0.05), seed)
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.2)).astype(np.float32)
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    out = base + ground.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the sou'wester above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fisherman.py",
#  "items": [
#   {"id": "detail:fisherman", "name": "Fisherman", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/fisherman.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban", "water"],
#     "features": ["beard", "bollard", "dock", "gull", "oilskin coat", "scarf", "sea boots", "sou'wester"],
#     "gear": ["creel", "fish", "pipe", "rope"],
#     "pose": ["standing, holding up a fish"],
#     "race": ["human"],
#     "role": ["fisherman"],
#     "weapons": ["boat hook", "knife"]}}
#  ]}
# ///
