"""Plague Doctor (#2512), Medium NPC, 25 mm base: a beak-masked physician halted on a cobbled street, a
crook-topped staff planted in the right hand with a smoking censer slung from the crook, the left hand
holding a round-bellied flask of physic up to the light, the mask turned to look at it.

Coat: one waxed-cloth surface (`Robe`), an elliptical profile swept up a slightly swaying centre line,
with irregular folds that start at the belt and deepen toward the hem, a lapped front with buttons, and a
front vent that opens on the boots. Over it a shoulder cape (a second `Robe`) with a turned hem and a high
collar. Sleeves: loose, creased at the elbow, ending in turned-back cuffs over gauntlets. Head: a leather
hood under a flat, wavy, wide-brimmed hat with a buckled band; the mask has a long down-curved beak with a
stitched side seam, a ridge, breathing holes, two rimmed glass eyes and a strap round the hood. Gear: belt
with buckle, three stoppered vials and a pouch, a cross-strapped satchel on the left hip.

Base (cobblestone): a rat sitting up to look at him, a skull and a dropped herb bundle.

Townsfolk NPC; the SRD has no plague doctor, so the base carries the Commoner stand-in (HP 4), as the
Herbalist does.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bandit_kit import grip_ops
from detailed.biped import grad
from detailed.canine import _basis, _n
from detailed.cultist import fold_path
from detailed.folk import Torus, herb_bundle_ops
from detailed.human import Diff, Inter, Plane, Union, two_bone
from detailed.parts import skull_ops
from detailed.undead import Tube, spline

META = {"name": "Plague Doctor", "diam": 25.0, "size": "M", "height": 31.0, "color": (112, 108, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "healer",
        "weapons": ["staff"], "gear": ["censer", "flask", "vials", "satchel", "pouch"], "armor": "none",
        "features": ["beaked mask", "wide-brimmed hat", "long coat", "shoulder cape", "gauntlets"],
        "pose": "standing, holding up a flask"}
H = base_dims(META["diam"])[1]
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


class Robe(Func):
    """Solid garment round a centre line. prof: rows (z, half-width x, half-depth y, centre x, centre y),
    ascending z. fold(z01) scales the fold depth, z01 running 1 at the hem to 0 at the top; hem_wave is
    the rise and fall of the hem; trim the step of a turned hem; lap = (angle, step) laps the cloth over at that angle from the front."""

    def __init__(self, prof, amp, nf, phase=0.0, z_fold=None, hem_wave=0.2, lap=None, trim=0.0):
        self.p = np.asarray(prof, float)
        self.amp, self.nf, self.ph, self.lap, self.hw, self.trim = amp, nf, phase, lap, hem_wave, trim
        self.zf = self.p[-1, 0] if z_fold is None else z_fold
        q = self.p
        rx, ry = q[:, 1].max() + amp * 2, q[:, 2].max() + amp * 2
        super().__init__(self._d, V(q[:, 3].min() - rx, q[:, 4].min() - ry, q[0, 0] - hem_wave - 0.3),
                         V(q[:, 3].max() + rx, q[:, 4].max() + ry, q[-1, 0] + 0.3))

    def _d(self, X, Y, Z):
        from scipy.interpolate import PchipInterpolator
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, self.p[0, 0], self.p[-1, 0])
        rx, ry, cx, cy = (PchipInterpolator(self.p[:, 0], self.p[:, i])(z) for i in range(1, 5))
        x, y = X - cx, Y - cy
        th = np.arctan2(x, -y)
        r = np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        f = np.clip((self.zf - z) / max(self.zf - self.p[0, 0], 1e-6), 0.0, 1.0)
        t = th + 0.10 * np.sin(2 * th + 1.1) + 0.12 * np.sin(3 * th + self.ph) * f  # folds wander and vary in width
        n = self.nf
        w = np.sin(n * t + self.ph) + 0.55 * np.sin((n - 4) * t + 2.1 + 1.2 * f) + 0.3 * np.sin((n + 5) * t + 4.0)
        w = np.where(w > 0, w, 1.25 * w)  # rounded crests, deeper valleys
        rc = rc + self.amp * f ** 0.8 * w
        if self.lap:
            a, st = self.lap
            rc = rc + st * np.clip((th - a) / 0.05, 0, 1) * np.clip(1 - (th - a - 0.25) / 0.7, 0, 1)
        zb = self.p[0, 0] + self.hw * (np.sin(4 * th + self.ph) + 0.5 * np.sin(9 * th + 1.0))
        rc = rc + self.trim * np.clip((zb + 0.75 - z) / 0.1, 0, 1)  # turned hem
        side = 0.85 * (r - rc)
        ends = np.maximum((zb + H) - Z, Z - H - self.p[-1, 0])
        k = 0.25  # rounded hem edge
        h = np.clip(0.5 + 0.5 * (side - ends) / k, 0, 1)
        return ends * (1 - h) + side * h + k * h * (1 - h)


COAT = [(0.7, 6.3, 5.7, 0.5, 0.9), (3.0, 5.5, 4.9, 0.4, 0.8), (7.0, 4.5, 3.9, 0.2, 0.5), (11.0, 3.55, 2.95, 0.0, 0.3),
        (13.0, 3.05, 2.45, -0.05, 0.25), (15.0, 3.3, 2.6, 0.0, 0.2), (18.0, 3.8, 2.7, 0.0, 0.1),
        (21.0, 3.6, 2.4, 0.0, 0.1), (23.0, 1.7, 1.7, 0.1, -0.2)]
CAPE = [(16.6, 5.0, 4.1, 0.1, 0.35), (18.5, 4.95, 3.75, 0.05, 0.25), (20.5, 4.55, 3.1, 0.0, 0.1), (21.6, 3.7, 2.6, 0.0, 0.0),
        (22.6, 2.4, 2.1, 0.05, -0.2), (23.6, 1.9, 1.9, 0.1, -0.35)]


def torso_frame(z):
    """Centre of the coat at height z."""
    p = np.asarray(COAT)
    return V(np.interp(z, p[:, 0], p[:, 3]), np.interp(z, p[:, 0], p[:, 4]), z)


def ray(f, z, deg, t_max=10.0):
    """Surface point of the coat at height z, deg from the front toward the figure's left."""
    a = math.radians(deg)
    return f.surface_point(torso_frame(z), np.array([math.sin(a), -math.cos(a), 0.0]), t_max=t_max)


# ------------------------------------------------------------------ body and clothes
def boot_ops(x, y, yaw):
    L = Local(V(x, y, 0.0), rot_matrix(0, 0, yaw))
    return [("add", Union([L.cone((0, 0.5, 1.2), (0, 1.5, 6.0), 1.05, 1.3),
                           L.ell((0, -0.5, 1.0), (1.0, 1.7, 0.95)), L.ell((0, -1.6, 0.75), (0.9, 1.0, 0.7))], 0.5), 0.05),
            ("add", L.box((0, -0.75, 0.28), (0.98, 1.85, 0.3), 0.28), 0.05),  # sole
            ("sub", L.cone((-1.2, -0.35, 1.95), (1.2, -0.35, 1.95), 0.13), 0.12)]  # ankle crease


def coat(f):
    back = config.fdm_pick(0.2, -3.2)  # FDM: a shallower vent leaves no thin flaps

    def vent_d(X, Y, Z):  # wedge from the knee to the hem, cut back to the shins
        w = 2.3 * np.clip((H + 9.0 - Z) / 8.0, 0, 1) ** 0.8
        return np.maximum(0.8 * (np.abs(X - 0.35) - w), np.maximum(Y - back, Z - (H + 9.0)))
    vent = Func(vent_d, V(-3.0, -7.5, -0.5), V(3.6, 0.2, 9.0))
    f.add(Diff(Robe(COAT, 0.34, 13, 0.6, z_fold=13.0, hem_wave=0.22, lap=(-0.10, 0.28), trim=config.fdm_pick(0.13, 0.08)),
               vent, config.fdm_pick(0.3, 1.0)))
    f.add(Diff(Cone(V(0.5, 1.6, 0.0), V(0.4, 1.4, 5.0), 3.9, 3.0),
               vent, 0.2), k=0.1)  # footing under the hem
    if config.FDM:  # the hem runs down to the cobbles instead of overhanging them
        low = [(-0.4, 6.15, 5.55, 0.5, 0.9)] + [(z, a - 0.05, b - 0.05, x, y) for z, a, b, x, y in COAT[1:4]]
        f.add(Diff(Robe(low, 0.3, 13, 0.6, z_fold=13.0, hem_wave=0.0), vent, 1.0), k=0.1)
    boots = boot_ops(-1.05, -1.9, -14) + boot_ops(1.75, -2.8, 16)
    if config.FDM:  # toes only: the shins would leave thin slots against the shallower vent
        boots = [("add", Inter(p, Plane(V(0, 0, 1.9), (0, 0, 1.0)), 0.3), k) for op, p, k in boots if op == "add"]
    f.apply_ops(boots)


ARMS = {}


def arms(f):
    """Shoulder, elbow, wrist per side: right hand on the staff, left hand holding the flask up."""
    for sx, S, hand, pole in ((-1, V(-3.5, 0.0, 20.4), V(-6.6, -4.4, 16.6), (-1.0, 0.7, -0.7)),
                              (1, V(3.5, 0.0, 20.4), V(5.6, -5.9, 20.6), (0.9, 0.1, -1.0))):
        E, W = two_bone(S, hand, 5.0, 4.9, pole)
        d = _n(W - E)
        W = W - d * 1.15
        ARMS[sx] = (S, E, W, hand)
        sag = np.array([0, 0, -1.0])
        parts = [Cone(S, E, 1.5, 1.15), Cone(E, W - d * 0.9, 1.15, 1.4),
                 Cone(E + d * 1.2 + sag * 0.35, W - d * 1.0 + sag * 0.6, 0.9, 1.2)]  # the loose underside
        f.add(Union(parts, 0.5), k=0.35)
        # creases crowding the inner elbow and running round the forearm
        inn = _n(_n(S - E) + d)
        u = _n(np.cross(d, inn))
        for t, sw, r in ((0.45, 0.9, 0.3), (1.25, 0.8, 0.27), (2.05, 0.65, 0.22)):
            for ax, o in ((d, E), (_n(S - E), E)):
                c = o + ax * t
                m = _n(inn - ax * (inn @ ax))
                aa = np.linspace(-sw * 1.9, sw * 1.9, 11)
                fold_path(f, [c + ax * 0.3 * a * a for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa],
                          r * 1.1, r * 0.9, 0.2, t_max=2.6)
        f.add(Union([Cone(W - d * 1.0, W - d * 0.05, 1.5, 1.72)], 0), k=0.05)  # turned-back cuff
        f.sub(Torus(W - d * 1.0 - d * 1.45, d, 1.5, 0.12), k=0.1)
        f.add(Cone(W - d * 0.3, W + d * 0.75, 1.02, 0.72), k=0.1)  # gauntlet wrist
        f.add(Torus(W + d * 1.0, d, 0.68, config.fdm_pick(0.14, 0.25)), k=0.06)


def cape(f):
    """Shoulder cape draped over the shoulders and the tops of the arms, turned hem, standing collar."""
    S = {sx: ARMS[sx][0] for sx in (-1, 1)}
    E = {sx: ARMS[sx][1] for sx in (-1, 1)}
    body = Robe(CAPE, 0.3, 11, 2.0, z_fold=21.6, hem_wave=0.28, trim=config.fdm_pick(0.15, 0.08))
    drape = []
    for sx in (-1, 1):  # cloth lifted by each upper arm
        a, b = S[sx], S[sx] + (E[sx] - S[sx]) * 0.42
        drape.append(Cone(a + np.array([0, 0, 0.1]), b, 1.6, 1.75))
    f.add(Union([body] + drape, 0.9), k=0.06)
    # throat clasp and standing collar
    f.add(Diff(Inter(Cone(V(0.1, -0.2, 22.0), V(0.2, -0.5, 24.0), 2.05, 2.45), Plane(V(0.2, -0.5, 24.1), (0, 0.25, 1.0)), 0.15), Cone(V(0.1, -3.4, 25.2), V(0.1, -2.9, 22.2), 1.2, 0.35), 0.2), k=0.12)


def front(f):
    """Buttons down the lap, belt, buckle, vials, pouch, satchel and its strap."""
    rf = config.r_feature
    for z in (15.4, 11.4, 10.0, 8.7):
        q = ray(f, z, -1)
        if q is not None:
            n = grad(f, q)
            f.add(Ellipsoid(q + n * 0.05, (0.36, 0.36, 0.26), _basis(n, (0, 0, 1.0))), k=0.03)
    # strap (right shoulder to left hip) and belt: the coat's own surface grown outward inside a slab
    shell = Robe(COAT, 0.34, 13, 0.6, z_fold=13.0, hem_wave=0.22)
    t1, t2 = config.fdm_pick(0.3, 0.4), config.fdm_pick(0.42, 0.55)

    def strap(X, Y, Z):
        q = np.abs((Z - H - 15.6) + 0.8 * X) / 1.28 - 0.5
        return np.maximum(np.maximum(shell(X, Y, Z) - t1, q), H + 12.6 - Z)

    def belt(X, Y, Z):
        return np.maximum(shell(X, Y, Z) - t2, np.abs(Z - H - 12.95 + 0.06 * X) - 0.58)
    f.add(Func(strap, V(-5, -4.5, 12), V(5, 4.5, 20)), k=0.05)
    f.add(Func(belt, V(-5, -4.5, 12), V(5, 4.5, 14)), k=0.05)
    q = ray(f, 12.95, 0, 6.0)
    n = _n(grad(f, q) * np.array([1, 1, 0]))
    L = Local(q, np.stack([_n(np.cross((0, 0, 1.0), n)), n, (0, 0, 1.0)], 1))
    f.add(Diff(L.box((0, 0.08, 0), (0.95, 0.3, 0.85), 0.15), L.box((0, 0.5, 0), (0.55, config.fdm_pick(0.42, 0.25), 0.46), 0.08), 0.03), k=0.04)
    if not config.FDM:
        f.add(L.cone((-0.05, 0.22, 0), (0.85, 0.3, 0), 0.17), k=0.04)  # tongue
    up = np.array([0, 0, 1.0])
    for a in (-30, -50, -70):  # stoppered vials in loops
        q = ray(f, 12.9, a, 6.0)
        n = _n(grad(f, q) * np.array([1, 1, 0]))
        c = q + n * 0.35
        f.add(Union([Cone(c - up * 1.7, c - up * 0.2, 0.55), Cone(c, c + up * 0.75, config.fdm_pick(0.32, 0.52))], 0.15), k=0.06)
        f.add(Cone(c + up * 0.8, c + up * 1.05, config.fdm_pick(0.42, 0.56)), k=0.03)  # stopper
        f.add(Torus(c - up * 0.45, up, 0.55, config.fdm_pick(0.17, 0.25)), k=0.04)
    q = ray(f, 11.3, -128, 9.0)  # belt pouch, back right
    n = _n(grad(f, q) * np.array([1, 1, 0]))
    L = Local(q + n * 0.35, np.stack([_n(np.cross(up, n)), n, up], 1))
    f.add(L.box((0, 0, 0), (1.05, 0.75, 1.1), 0.4), k=0.12)
    f.add(L.box((0, 0.22, 0.5), (1.15, 0.7, 0.72), 0.3), k=0.03)  # flap
    f.add(L.sphere((0, 0.92, 0.0), 0.26), k=0.04)
    # satchel on the left hip
    q = ray(f, 10.2, 78, 9.0)
    n = _n(grad(f, q) * np.array([1, 1, 0.0]))
    t = _n(np.cross(up, n))
    L = Local(q + n * 0.55, np.stack([t, n, up], 1) @ rot_matrix(4, 0, 0))
    f.add(L.box((0, 0, 0), (1.95, 0.95, 1.55), 0.4), k=0.12)
    f.add(L.box((0, 0.35, 0.62), (2.08, 0.85, 1.08), 0.35), k=0.03)  # flap
    for x in (-1.05, 1.05):
        f.add(L.box((x, 1.12, 0.0), (0.3, 0.22, 0.95), 0.12), k=0.04)  # flap straps
        f.add(L.box((x, 1.25, -0.35), (0.42, 0.25, 0.3), 0.1), k=0.03)  # buckles
    f.add(L.box((0, 1.15, 0.55), (0.2, 0.25, 0.6), 0.1), k=0.03)  # physician's cross
    f.add(L.box((0, 1.15, 0.65), (0.5, 0.25, 0.2), 0.1), k=0.03)
    f.add(Tube(spline([L.p((-0.6, -0.1, 1.5)), L.p((-0.35, -0.2, 2.3)), ray(f, 13.9, 70, 6.0)]), [0.42] * 13), k=0.1)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    c = V(0.25, -0.75, 25.4)
    R = rot_matrix(3, 0, 27)  # +3: nose down; yaw toward the flask at the figure's left
    L = Local(c, R)
    rf = config.r_feature
    f.add(Cone(V(0.1, -0.2, 22.5), c, 1.6, 1.6), k=0.3)
    f.add(L.ell((0, 0.1, 0.0), (1.95, 2.2, 2.35)), k=0.3)  # leather hood
    # beak: long, down-curved, with a ridge, lapped onto the face
    Q = spline([L.p(q) for q in ((0, -0.7, -0.25), (0, -2.3, -0.25), (0, -3.9, -0.6), (0, -5.3, -1.45), (0, -6.2, -2.55))], 8)
    s = np.linspace(0, 1, len(Q))
    rs = np.interp(s, [0, 0.25, 0.5, 0.78, 1.0], [1.65, 1.35, 0.95, 0.6, 0.33])
    f.add(Tube(Q, rs), k=0.25)
    side, upv = R @ np.array([1.0, 0, 0]), R @ np.array([0, 0, 1.0])
    f.add(Tube([q + upv * r * 0.88 for q, r in zip(Q[8:-2], rs[8:-2])], [0.2] * len(Q[8:-2])), k=0.15)  # ridge
    for sg in (-1, 1):
        ln = [q + side * sg * r * 0.97 - upv * r * 0.25 for q, r in zip(Q, rs)]
        f.sub(Tube(ln[8:-3], [0.12] * len(ln[8:-3])), k=0.04)  # side seam
        if not config.FDM:
            for a in ln[9:-4:2]:
                f.add(Cone(a + upv * 0.24, a - upv * 0.24, 0.1), k=0.03)  # stitches over it
        for i in (17, 20):  # breathing holes
            f.sub(Sphere(Q[i] + side * sg * rs[i] * 0.85 + upv * rs[i] * 0.45, 0.19), k=0.04)
        # rimmed glass eyes
        d = R @ _n((sg * 0.62, -0.8, 0.05))
        e = L.p((sg * 1.0, -1.45, 0.12))
        f.add(Cone(e - d * 0.4, e + d * 0.05, 0.8), k=0.15)
        f.sub(Sphere(e + d * 1.2, 0.72), k=0.03)
        f.add(Ellipsoid(e + d * 0.32, (0.56, 0.56, 0.36), _basis(d, upv)), k=0.02)
        f.add(Torus(e + d * 0.55, d, 0.74, rf(0.2)), k=0.05)
        for a in np.arange(0, 360, 60) if not config.FDM else ():
            u, w = _basis(d, upv)[:, 0], _basis(d, upv)[:, 1]
            f.add(Sphere(e + d * 0.72 + (u * math.cos(math.radians(a)) + w * math.sin(math.radians(a))) * 0.78, 0.13), k=0.03)
    # strap round the hood at eye level
    band = Inter(L.ell((0, 0.1, 0.0), (2.2, 2.45, 2.6)), L.box((0, 1.4, 0.2), (3, 2.3, 0.42), 0.05), 0.08)
    f.add(band, k=0.05)
    f.add(L.box((0, 2.5, 0.2), (0.5, 0.25, 0.62), 0.15), k=0.05)
    # hat
    Hm = R @ rot_matrix(-9, 4, 0)
    hc = L.p((0, 0.3, 1.75))
    t = config.fdm_pick(0.38, 0.56)

    def brim(X, Y, Z):
        dx, dy, dz = X - hc[0], Y - hc[1], Z - hc[2]
        x, y, z = (Hm[0, i] * dx + Hm[1, i] * dy + Hm[2, i] * dz for i in range(3))
        r, th = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        g = np.clip(r / 4.7, 0, 1.2) ** 2
        lift = g * (0.3 * np.cos(2 * th + 0.3) + 0.22 * np.sin(3 * th + 1.0) + 0.12 * np.sin(5 * th))
        ax, ay = r - (4.7 + 0.1 * np.sin(4 * th) - t), np.abs(z - lift)
        return 0.92 * (np.sqrt(np.maximum(ax, 0) ** 2 + ay ** 2) - t * (0.85 + 0.25 * np.clip((r - 4.0) / 0.4, 0, 1)))
    f.add(Func(brim, hc - 5.6, hc + 5.6), k=0.12)
    K = Local(hc, Hm)
    crown = Inter(Union([K.cone((0, 0.1, 0.2), (0.0, 0.35, 2.4), 2.42, 2.0), K.ell((0, 0.4, 3.0), (1.95, 1.95, 1.0))], 0.4),
                  Plane(K.p((0, 0, 3.75)), Hm @ _n((0.1, 0.12, 1.0))), 0.5)
    f.add(crown, k=0.12)
    f.sub(K.ell((0.1, 0.3, 4.15), (1.1, 1.4, 0.55)), k=0.4)  # dented top
    CROWN = float(K.p((0, 0.3, 3.75))[2] - H)
    f.add(Inter(Cone(K.p((0, 0.1, 0.2)), K.p((0, 0.35, 2.4)), 2.42 + config.fdm_pick(0.22, 0.3), 2.22 + config.fdm_pick(0.05, 0.12)),
                K.box((0, 0, 0.95), (4, 4, 0.5), 0.05), 0.06), k=0.04)  # band
    bq = K.p((0, -2.5, 0.95))
    f.add(K.box((0, -2.55, 0.95), (0.72, 0.32, 0.68), 0.12), k=0.04)
    f.sub(K.box((0, -2.95, 0.95), (0.36, 0.25, 0.32), 0.05), k=0.03)
    return bq


# ------------------------------------------------------------------ held gear
def staff(f):
    rf = config.r_feature
    hand = V(-6.6, -4.4, 16.6)
    r = config.r_haft(0.5)
    foot, top = V(-6.75, -4.2, 0.1), V(-6.5, -4.55, 25.2)
    out = _n(np.array([-0.35, -1.0, 0]))
    up = np.array([0, 0, 1.0])
    Q = spline([foot, V(-6.8, -4.35, 6), V(-6.62, -4.3, 12), hand, V(-6.55, -4.5, 21), top,
                top + up * 1.5 + out * 0.55, top + up * 2.0 + out * 1.65, top + up * 1.2 + out * 2.55, top + up * 0.2 + out * 2.25], 7)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [r * 1.08, r, r * 0.9])), k=0.05)
    for z, w in ((3.6, 0.22), (9.4, 0.2), (22.2, 0.18)):  # knots
        i = int(np.argmin([abs(q[2] - H - z) for q in Q[:35]]))
        f.add(Ellipsoid(Q[i] + np.array([0.12, -0.12, 0]), (r + w, r + w, 0.6)), k=0.3)
    f.add(Cone(foot, foot + up * 1.5, r + 0.2), k=0.03)  # ferrule
    for z in (18.9, 19.35, 19.8):
        f.add(Torus(V(-6.57, -4.45, z), up, r + 0.02, config.fdm_pick(0.18, 0.28)), k=0.03)  # binding
    W = ARMS[-1][2]
    f.apply_ops(grip_ops(hand, up, _n((W - hand) * np.array([1, 1, 0.0])), r, s=1.12, nails=False))
    # censer slung from the crook
    hook = top + up * 0.2 + out * 2.25
    c = hook - up * 5.0
    f.add(Torus(hook - up * 0.55, _n(np.cross(out, up)), 0.5, rf(0.24)), k=0.05)
    knot = hook - up * 1.2
    f.add(Sphere(knot, 0.45), k=0.1)
    f.add(Ellipsoid(c, (1.5, 1.5, 1.05)), k=0.0)  # bowl
    f.add(Ellipsoid(c - up * 1.25, (0.85, 0.85, 0.4)), k=0.15)  # foot
    f.add(Torus(c + up * 0.15, up, 1.48, rf(0.24)), k=0.05)  # rim
    f.add(Ellipsoid(c + up * 0.45, (1.25, 1.25, 1.25)), k=0.05)  # pierced lid
    f.add(Cone(c + up * 1.6, c + up * 2.1, 0.42, 0.34), k=0.08)
    for i in range(6):
        a = math.radians(60 * i + 30)
        d = np.array([math.cos(a), math.sin(a), 0])
        f.sub(Cone(c + d * 1.15 + up * 0.75, c + d * 0.95 + up * 1.15, config.fdm_pick(0.22, 0.28)), k=0.03)
    for i in range(3):  # chains
        a = math.radians(120 * i + 90)
        p = c + np.array([math.cos(a), math.sin(a), 0]) * 1.5 + up * 0.25
        f.add(Cone(p, knot, rf(0.24)), k=0.05)
        for j in range(1, 6):
            f.add(Ellipsoid(p + (knot - p) * j / 6, (rf(0.34), rf(0.34), 0.3)), k=0.05)
    # smoke: billows rolling out of the lid, back past the staff and up, thinning to a curled wisp
    rng = np.random.default_rng(7)
    path = spline([c + up * 1.0 - out * 0.4, c + up * 1.9 - out * 1.5 + np.array([-0.5, 0, 0]), V(-7.5, -3.6, 23.4),
                   V(-7.0, -3.2, 25.4), V(-7.7, -3.1, 27.4), V(-7.5, -3.3, 28.7)], 4)
    n = len(path)
    puffs = [Tube(path, np.interp(np.linspace(0, 1, n), [0, 0.3, 0.7, 1], [0.5, 0.7, 0.55, 0.4]))]
    for i, q in enumerate(path[2:-2]):
        t = i / (n - 5)
        a = 2.4 * i  # golden-angle scatter, so the billows never line up in rows
        rad = (0.88 - 0.42 * t) * rng.uniform(0.85, 1.12)
        puffs.append(Sphere(q + np.array([math.cos(a), math.sin(a), 0.2]) * rad * 0.5, rad))
    f.add(Union(puffs, 0.32), k=0.12)
    e = path[-1]
    curl = [e + np.array([0.75 * (1 - math.cos(a)) * (1 - a / 9), 0, 0.75 * math.sin(a) * (1 - a / 12)]) for a in np.linspace(0, 4.4, 14)]
    f.add(Tube(curl, np.linspace(0.42, rf(0.3), 14)), k=0.12)


def flask(f):
    """Round-bellied flask held up by its neck, stoppered, with a label and bubbles in the glass."""
    S, E, W, hand = ARMS[1]
    up = _n(np.array([0.12, -0.1, 1.0]))
    r = 0.5
    f.add(Cone(hand - up * 1.6, hand + up * 1.25, r, r), k=0.05)
    f.add(Torus(hand + up * 1.3, up, 0.5, 0.26), k=0.05)  # lip
    f.add(Cone(hand + up * 1.4, hand + up * 1.95, 0.42, 0.5), k=0.03)  # cork
    c = hand - up * 3.15
    f.add(Inter(Sphere(c, 1.85), Plane(c - up * 1.45, -up), 0.15), k=0.4)
    f.add(Inter(Inter(Sphere(c, 1.98), Plane(c - up * 1.5, -up), 0.15), Plane(c + up * 0.35, up), 0.05), k=0.02)  # the liquid
    for a, z, q in ((-75, -0.15, 0.24), (-105, -0.45, 0.3), (-140, -0.1, 0.24), (10, -0.3, 0.26)):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), z])
        f.add(Sphere(c + _n(d) * 1.92, q), k=0.05)
    f.apply_ops(grip_ops(hand, up, _n((W - hand) * np.array([1, 1, 0.0])), r, s=1.12, nails=False))


# ------------------------------------------------------------------ base dressing
def rat_ops(x, y, yaw):
    """Rat sitting up on its haunches, forepaws together, tail curling over the cobbles."""
    L = Local(V(x, y, 0.15), rot_matrix(0, 0, yaw))
    rf = lambda x: config.fdm_pick(config.r_feature(x), 0.56)  # noqa: E731
    ops = [("add", L.ell((0, 0.35, 1.05), (1.05, 1.15, 1.15)), 0.0),
           ("add", L.cone((0, 0.2, 1.4), (0, -0.35, 2.75), 0.85, 0.62), 0.35),
           ("add", L.ell((0, -0.75, 3.15), (0.6, 0.85, 0.58), rot_matrix(-12, 0, 0)), 0.2),
           ("add", L.cone((0, -1.1, 3.2), (0, -1.75, 3.28), 0.42, rf(0.28)), 0.15),
           ("add", L.sphere((0, -1.9 - rf(0.0) * 0.3, 3.32), config.fdm_pick(0.17, 0.4)), 0.04)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.72, -0.05, 0.75), (0.5, 0.85, 0.75)), 0.12),  # haunch
                ("add", L.cone((s * 0.7, -0.4, 0.28), (s * 0.75, -1.25, 0.25), rf(0.32), rf(0.26)), 0.08),  # hind foot
                ("add", L.cone((s * 0.6, -0.4, 2.2), (s * 0.28, -1.15, 1.95), rf(0.28), rf(0.24)), 0.08),  # forepaw
                ("add", L.ell((s * 0.55, -0.4, 3.72), (0.45, config.fdm_pick(0.3, 0.5), 0.48)), 0.06),  # ear
                ("sub", L.sphere((s * 0.57, -0.4 - config.fdm_pick(0.42, 0.66), 3.76), 0.24), 0.05),
                ("add", L.sphere((s * 0.42, -1.12, 3.38), 0.17), 0.03)]  # eye
    tail = spline([L.p(q) for q in ((0, 1.2, 0.5), (-0.5, 1.9, 0.4), (-1.5, 1.9, 0.4), (-2.3, 1.1, 0.4), (-2.6, 0.1, 0.4))], 6)
    ops.append(("add", Tube(tail, np.linspace(rf(0.42), rf(0.28), len(tail))), 0.1))
    return ops


def build(seed=2512):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 33.0), config.vox(0.107))
    coat(f)
    arms(f)
    cape(f)
    front(f)
    head(f)
    staff(f)
    flask(f)
    # waxed cloth: a faint irregularity over the surface below the hat
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    w = np.clip((H + 22.5 - Zb) / 1.0, 0, 1) * (np.hypot(Xb, Yb + 0.0) < 6.6)
    f.d[band] += (0.045 * w * Noise3(1.1, seed)(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        m = max(parts, key=lambda q: q.volume())
    gops = rat_ops(6.9, -6.3, -70.0)
    gops += skull_ops(V(-2.2, -9.0, 0.95), yaw=-28.0, pitch=-8.0, scale=0.62)
    gops += herb_bundle_ops(V(3.6, -8.6, 0.5), (-1.0, -0.35, 0.0), s=0.85, n=6, length=3.0, seed=seed)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.2)).astype(np.float32)
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the hat above the base top (the staff's crook excluded)."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plague_doctor.py",
#  "items": [
#   {"id": "detail:plague_doctor", "name": "Plague Doctor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/plague_doctor.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["beaked mask", "gauntlets", "long coat", "shoulder cape", "wide-brimmed hat"],
#     "gear": ["censer", "flask", "pouch", "satchel", "vials"],
#     "pose": ["standing, holding up a flask"],
#     "race": ["human"],
#     "role": ["healer"],
#     "weapons": ["staff"]}}
#  ]}
# ///
