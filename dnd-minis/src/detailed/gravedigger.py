"""Gravedigger (#2667), Medium NPC, 25 mm base: a stooped old sexton halted beside a fresh grave at night,
his right hand on a spade driven into the turned earth, his left holding up a lit lantern, his head turned
to look along its light.

Coat: one heavy-cloth surface (`Coat`), an elliptical profile swept up a stooped centre line, with irregular
folds below the belt, a lapped, buttoned front that parts over the thighs, and a patch. Turned-back cuffs over
bare forearms, breeches, turned-down boots. A coil of coffin rope is slung from the right shoulder to the left
hip; a ring of keys hangs from the belt. Head: a bearded, aged face under a slouch hat, a scarf at the neck.

Base (packed earth): the mound with clods, a leaning headstone with a raven on it, a skull and a long bone.

Townsfolk NPC; the SRD has no gravedigger, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, rope_ops
from detailed.canine import _basis, _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Diff, Inter, Plane, Union, two_bone
from detailed.parts import bone_ops, skull_ops
from detailed.undead import Tube, spline

META = {"name": "Gravedigger", "diam": 25.0, "size": "M", "height": 28.5, "color": (116, 110, 98)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "commoner",
        "weapons": ["spade"], "gear": ["lantern", "rope", "keys"], "armor": "none",
        "features": ["slouch hat", "beard", "patched coat", "scarf", "headstone", "raven"],
        "pose": "standing stooped, holding up a lantern"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


# rows: z, half-width x, half-depth y, centre x, centre y
COAT = np.array([(6.9, 4.55, 3.9, 0.1, 0.8), (9.5, 4.0, 3.45, 0.05, 0.7), (12.6, 3.3, 2.75, 0.0, 0.6), (14.5, 3.5, 2.85, 0.0, 0.5),
                 (17.5, 3.85, 3.1, 0.0, 0.3), (19.5, 3.7, 2.95, 0.0, 0.0), (21.2, 2.7, 2.4, 0.1, -0.6), (22.4, 1.8, 1.8, 0.15, -1.2)])


class Coat(Func):
    """Solid coat; `grow` offsets the surface (belts and patches are cut from a grown copy)."""

    def __init__(self, grow=0.0, seed=0.7):
        self.g, self.ph = grow, seed
        self.f = [PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 5)]
        super().__init__(self._d, V(-5.9, -5.0, 6.2), V(5.9, 6.0, 22.8))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, COAT[0, 0], COAT[-1, 0])
        rx, ry, cx, cy = (p(z) for p in self.f)
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((12.6 - z) / 5.7, 0, 1)
        t = th + 0.12 * np.sin(2 * th + 1.0) + 0.1 * np.sin(3 * th + self.ph) * low
        w = np.sin(10 * t + self.ph) + 0.5 * np.sin(7 * t + 2.0 + low) + 0.25 * np.sin(15 * t + 4.0)
        rc = rc + 0.36 * low ** 0.8 * np.where(w > 0, w, 1.2 * w)
        rc = rc + config.fdm_pick(0.3, 0.0) * np.clip((th + 0.08) / 0.08, 0, 1) * np.clip(1 - (th - 0.2) / 0.7, 0, 1)  # lapped front
        zb = COAT[0, 0] + (0.22 * np.sin(4 * th + 0.5) + 0.12 * np.sin(9 * th)) * np.clip(r / 2.5 - 0.4, 0, 1)  # flat at the axis
        rc = rc + config.fdm_pick(0.14, 0.08) * np.clip((zb + 0.7 - z) / 0.1, 0, 1)  # turned hem
        side = 0.85 * (r - rc - self.g)
        ends = np.maximum(zb + H - Z, Z - H - COAT[-1, 0])
        k = 0.25
        h = np.clip(0.5 + 0.5 * (side - ends) / k, 0, 1)
        return ends * (1 - h) + side * h + k * h * (1 - h)


def axis_at(z):
    return V(np.interp(z, COAT[:, 0], COAT[:, 3]), np.interp(z, COAT[:, 0], COAT[:, 4]), z)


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
    for sx, hip, knee, ankle, yaw in ((-1, V(-1.75, 0.8, 11.5), V(-2.35, -0.7, 7.0), V(-2.3, 0.5, 2.0), -16),
                                      (1, V(1.75, 0.8, 11.5), V(2.4, -1.2, 7.0), V(2.6, -1.1, 2.0), 20)):
        f.add(Union([Cone(hip, knee, 2.1, 1.6), Cone(knee, ankle + UP * 3, 1.6, 1.4),
                     Ellipsoid(knee + np.array([0, 0.1, -1.0]), (1.65, 1.6, 0.9))], 0.4), k=0.2)  # breeches bagging over the boot
        L = Local(np.array([ankle[0], ankle[1], H]), rot_matrix(0, 0, yaw))
        f.add(Union([L.cone((0, 0.1, 1.3), (0, 0.15, 4.4), 1.12, 1.35), L.ell((0, -1.1, 0.95), (1.08, 1.8, 0.95)),
                     L.ell((0, -2.2, 0.8), (1.02, 1.05, 0.78))], 0.45), k=0.05)
        f.add(L.box((0, -1.15, 0.25), (1.12, 2.1, 0.3), 0.28), k=0.05)  # sole
        f.add(L.cone((0, 0.12, 4.0), (0, 0.15, 4.75), 1.62, 1.75), k=0.04)  # turned-down cuff
        for z in () if config.FDM else (1.75, 2.35):
            f.sub(L.cone((-1.3, -0.75 + 0.2 * (z - 1.75), z), (1.3, -0.75 + 0.2 * (z - 1.75), z), 0.12), k=0.12)  # ankle creases


ARMS = {}


def arms(f):
    for sx, S, hand, pole in ((-1, V(-3.55, 0.0, 19.3), V(-6.7, -4.7, 14.6), (-1.0, 0.8, -0.5)),
                              (1, V(3.55, 0.0, 19.3), V(5.7, -6.1, 20.0), (0.8, 0.2, -1.0))):
        E, W = two_bone(S, hand, 5.0, 4.9, pole)
        d = _n(W - E)
        W = W - d * 1.05
        ARMS[sx] = (S, E, W, hand)
        cuff = E + d * 2.0
        f.add(Union([Cone(S, E, 1.65, 1.15), Cone(E, cuff, 1.15, 1.3), Cone(E - UP * 0.35 + d * 0.5, cuff - UP * 0.3, 1.0, 1.15)], 0.5), k=0.4)
        inn = _n(_n(S - E) + d)
        u = _n(np.cross(d, inn))
        for ax, t, r in ((d, 0.6, 0.3), (d, 1.2, 0.24), (_n(S - E), 0.6, 0.32), (_n(S - E), 1.4, 0.28), (_n(S - E), 2.2, 0.22)):
            m = _n(inn - ax * (inn @ ax))
            aa = np.linspace(-1.5, 1.5, 11)
            fold_path(f, [E + ax * (t + 0.25 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], r, r * 0.8, 0.2, t_max=2.8)
        f.add(Cone(cuff - d * 0.35, cuff + d * 0.15, 1.6, 1.7), k=0.05)  # turned-back cuff
        f.add(Cone(E + d * 1.5, W, 0.98, 0.68), k=0.06)  # bare forearm
        f.add(Cone(W, hand - d * 0.4, 0.68, 0.72), k=0.15)


def dress(f):
    """Buttons, belt, patch, pocket flap, keys and the slung rope."""
    for z in (19.0, 17.3, 15.6, 10.9, 9.4):
        q, n = on_coat(f, z, 3)
        f.add(Ellipsoid(q + n * 0.05, (0.38, 0.38, 0.28), _basis(n, UP)), k=0.03)
    shell = Coat(config.fdm_pick(0.42, 0.52))
    f.add(Func(lambda X, Y, Z: np.maximum(shell(X, Y, Z), np.abs(Z - H - 12.7 + 0.05 * X) - 0.62), V(-5, -4, 11.5), V(5, 5, 14)), k=0.05)
    q, n = on_coat(f, 12.7, 0)
    L = tangent_frame(q, n * np.array([1, 1, 0]))
    f.add(Diff(L.box((0, 0.05, 0), (1.0, 0.32, 0.92), 0.15), L.box((0, 0.5, 0), (0.58, config.fdm_pick(0.4, 0.25), 0.5), 0.08), 0.03), k=0.04)
    # patch on the right breast skirt, pocket flap on the left
    q, n = on_coat(f, 9.6, -48)
    L = tangent_frame(q, n)
    f.add(L.box((0, 0, 0), (1.05, config.fdm_pick(0.28, 0.45), 1.15), 0.12, rot_matrix(0, 9, 0)), k=config.fdm_pick(0.05, 0.3))
    if not config.FDM:
        for i in range(-1, 2):
            for sg in (-1, 1):
                f.add(L.cone((i * 0.65, 0.22, sg * 0.95), (i * 0.65, 0.16, sg * 1.4), 0.12), k=0.03)
                f.add(L.cone((sg * 0.85, 0.22, i * 0.65), (sg * 1.3, 0.12, i * 0.65), 0.12), k=0.03)
    q, n = on_coat(f, 10.4, 40)
    f.add(tangent_frame(q, n).box((0, 0, 0), (1.3, 0.35, 0.6), 0.18), k=0.05)
    # rope: two turns in a tilted plane, right shoulder to left hip, laid on the coat
    c = V(0.1, 0.35, 16.2)
    nrm = _n(np.array([0.80, 0.0, 0.62]))  # plane normal: the loop climbs toward his right (-x)
    e1 = _n(np.cross(nrm, (0, 1.0, 0)))
    e2 = np.cross(nrm, e1)
    snap = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    snap.d = f.d.copy()
    for off in (-0.5, 0.55):
        loop = []
        for a in np.linspace(0, 2 * math.pi, 60, endpoint=False):
            q = snap.surface_point(c + nrm * off, e1 * math.cos(a) + e2 * math.sin(a), t_max=10.0)
            if q is not None:
                loop.append(np.linalg.norm(q - c - nrm * off))
            else:
                loop.append(np.nan)
        r = np.array(loop)
        r = np.where(np.isnan(r), np.nanmedian(r), r)
        # a taut rope bridges hollows: smooth the radii, never below the cloth
        sm = np.array([np.mean(np.take(r, range(i - 3, i + 4), mode="wrap")) for i in range(60)])
        r = np.maximum(sm, r - 0.1) + 0.22
        pts = [c + nrm * off + (e1 * math.cos(a) + e2 * math.sin(a)) * ri for a, ri in zip(np.linspace(0, 2 * math.pi, 61), np.append(r, r[0]))]
        f.add(Tube(pts, [config.fdm_pick(0.3, 0.45)] * len(pts)), k=0.08)
        f.apply_ops(rope_ops(pts, config.fdm_pick(0.36, 0.42)))
    # keys on the right hip
    q, n = on_coat(f, 12.0, -82)
    n = _n(n * np.array([1, 1, 0]))
    L = tangent_frame(q + n * 0.3, n)
    rk = config.fdm_pick(0.3, 0.52)
    f.add(Torus(L.p((0, 0.15, -0.6)), n, 0.95, rk), k=0.05)
    for x, a in ((-0.75, 14), (0.55, -10)):
        K = Local(L.p((x * 0.6, 0.35, -1.4)), L.R @ rot_matrix(0, a, 0))
        f.add(K.cone((0, 0, 0), (0, 0, -2.6), config.fdm_pick(0.32, 0.52)), k=0.04)
        f.add(K.box((0.45, 0, -2.4), (0.5, config.fdm_pick(0.3, 0.56), config.fdm_pick(0.36, 0.56)), config.fdm_pick(0.1, 0.4)), k=0.04)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    hs = 1.06
    c = V(0.35, -2.0, 24.0)
    R = rot_matrix(4, 0, 24)  # chin down a little, turned toward the lantern
    J = {"hs": hs, "head": c, "Rh": R}
    L = Local(c, R, hs)
    f.add(Cone(V(0.1, -0.7, 20.5), L.p((0, 0.4, -1.2)), 1.7, 1.45), k=0.4)  # neck
    body, det, P = head_ops(J, hair="none", age=1.0)
    f.apply_ops(body + det)
    rf = config.r_feature
    f.add(L.ell((0, -2.72, -0.78), (0.36, 0.34, 0.33)), k=0.12)  # drinker's nose
    # beard: a full mass from ear to ear with overlapping tapering locks
    f.add(Union([L.ell((0, -1.45, -2.25), (1.45, 0.95, 0.8)), L.ell((0, -1.6, -3.0), (0.95, 0.75, 1.0))]
                + [L.ell((sx * 1.4, -0.65, -1.45), (0.42, 0.75, 1.0)) for sx in (-1, 1)], 0.45), k=0.12)
    rng = np.random.default_rng(3)
    for row, (z0, n, ln) in enumerate(((-1.75, 9, 1.25), (-2.3, 8, 1.5), (-2.8, 5, 1.5))):
        for a in np.linspace(-1, 1, n) * (72 - 14 * row):
            t = math.radians(a)
            r = 1.0 if row < 2 else 0.8
            p = np.array([1.5 * r * math.sin(t), -0.85 - 1.4 * r * math.cos(t), z0 + 0.35 * abs(math.sin(t))])
            if row == 0 and abs(a) < 22:
                continue  # the mouth stays clear
            tip = p + np.array([-0.25 * math.sin(t) + rng.uniform(-0.15, 0.15), 0.25, -ln * rng.uniform(0.85, 1.1)])
            f.add(Tube(spline([L.p(p), L.p((p + tip) / 2 + np.array([0.1 * math.sin(3 * a), -0.14, 0])), L.p(tip)], 4),
                       np.linspace(rf(0.36), rf(0.17), 9)), k=config.fdm_pick(0.06, 0.25))
    for sx in (-1, 1):  # moustache and brows
        Q = spline([L.p((sx * 0.1, -2.55, -1.12)), L.p((sx * 0.6, -2.5, -1.3)), L.p((sx * 1.05, -2.15, -1.85))], 5)
        f.add(Tube(Q, np.linspace(0.3, rf(0.2), len(Q))), k=0.06)
        Q = spline([L.p((sx * 0.25, -2.32, 0.42)), L.p((sx * 0.7, -2.25, 0.56)), L.p((sx * 1.2, -1.85, 0.38))], 4)
        f.add(Tube(Q, np.linspace(rf(0.26), rf(0.2), len(Q))), k=0.08)
    if config.FDM:  # one mass behind the locks
        f.add(L.ell((0, 0.75, -0.6), (1.95, 1.9, 1.9)), k=0.3)
    for a in np.linspace(-115, 115, 13):  # lank hair under the hat, sides and back
        t = math.radians(a)
        d = np.array([math.sin(t), math.cos(t), 0])
        p = np.array([0, 0.3, 0.7]) + d * np.array([1.75, 2.05, 0])
        e = p + d * 0.25 + np.array([rng.uniform(-0.2, 0.2), 0.1, -config.fdm_pick(2.7, 2.1) - rng.uniform(0, 0.7) + 0.9 * (abs(a) > 90)])
        f.add(Tube(spline([L.p(p), L.p((p + e) / 2 + d * 0.22), L.p(e)], 4), np.interp(np.linspace(0, 1, 9), [0, 0.5, 1], [0.5, 0.46, rf(0.2)])), k=config.fdm_pick(0.1, 0.35))
    # scarf: two rolls round the neck and an end over the shoulder blade
    for z, r, t, tilt in ((21.35, 2.05, 0.68, 0.32), (22.05, 1.75, 0.6, 0.2)):
        cc = V(0.15, -0.75 - (z - 21.35) * 0.35, z)
        aa = np.linspace(0, 2 * math.pi, 40)
        pts = [cc + np.array([1.12 * r * math.sin(a), -r * math.cos(a), -tilt * r * math.cos(a) + 0.12 * math.sin(3 * a)]) for a in aa]
        f.add(Tube(pts, t * (1 + 0.1 * np.sin(5 * aa))), k=0.12)
    zs = np.linspace(21.2, 17.7, 12)
    aa = 150 + 1.8 * (21.2 - zs) + 2.0 * np.sin(1.3 * zs)
    pts = [on_coat(f, z, a) for z, a in zip(zs, aa)]
    tail = []
    for i, (q, n) in enumerate(pts):  # flat cloth strip following the back, widening to a fringe
        t = pts[min(i + 1, 11)][0] - pts[max(i - 1, 0)][0]
        w = _n(t)
        n = _n(n - w * (n @ w))
        B = np.stack([np.cross(n, w), n, w], 1)
        tail.append(Ellipsoid(q + n * 0.12, (0.85 + 0.03 * i, 0.5, 0.75), B))
    f.add(Union(tail, 0.35), k=0.1)
    for x in (-0.75, 0.0, 0.75):
        f.add(Ellipsoid(q + B @ np.array([x, 0.12, 0.75]), (0.33, 0.45, 0.75), B), k=0.06)
    hat(f, L, R)


def hat(f, L, R):
    global CROWN
    M = R @ rot_matrix(-11, 5, 0)  # pushed back off the brow
    c = L.p((0, 0.25, 1.15))
    t = config.fdm_pick(0.4, 0.56)

    def brim(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        r, th = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        g = np.clip(r / 4.2, 0, 1.2) ** 2
        lift = g * (-0.55 + 0.75 * np.cos(th) - 0.35 * np.cos(2 * th) + 0.2 * np.sin(3 * th + 0.6) + 0.12 * np.sin(5 * th + 2))
        q, ay = r - (4.15 + 0.14 * np.sin(4 * th + 1) - t), np.abs(z - lift)
        return 0.85 * (np.sqrt(np.maximum(q, 0) ** 2 + ay ** 2) - t)
    f.add(Func(brim, c - 5.2, c + 5.2), k=0.12)
    K = Local(c, M)
    crown = Union([K.cone((0, 0.05, 0.1), (0.1, 0.35, 1.5), 2.45, 2.05), K.ell((0.15, 0.55, 2.4), (1.95, 2.05, 1.25))], 0.5)
    f.add(crown, k=0.1)
    f.sub(K.ell((0.15, 0.2, 3.85), (0.75, 1.7, 0.75)), k=0.5)  # creased crown
    for sx in (-1, 1):
        f.sub(K.ell((0.1 + sx * 1.75, -1.25, 2.75), (0.55, 0.7, 0.7)), k=0.45)  # pinched front
    CROWN = float(K.p((0.15, 0.55, 3.6))[2] - H)
    grown = Union([K.cone((0, 0.05, 0.1), (0.1, 0.35, 1.5), 2.45 + 0.26, 2.05 + 0.26)], 0)
    f.add(Inter(grown, K.box((0, 0, 0.75), (4, 4, 0.45), 0.08), 0.06), k=0.05)  # band


# ------------------------------------------------------------------ held gear
def spade(f):
    S, E, W, hand = ARMS[-1]
    foot = V(-7.0, -5.0, 4.4)
    ax = _n(hand - foot)
    top = hand + ax * 2.9
    r = config.r_haft(0.5)
    f.add(Cone(foot - ax * 0.5, top, r * 1.06, r), k=0.03)
    side = _n(np.cross((0.12, -1.0, 0), ax))
    f.add(Cone(top - side * 1.45, top + side * 1.45, 0.56), k=0.1)  # T-handle
    f.add(Cone(top - ax * 0.9, top - ax * 0.1, r + 0.08, r + 0.25), k=0.1)
    nrm = np.cross(ax, side)
    B = Local(foot, np.stack([side, nrm, ax], 1))
    t = config.fdm_pick(0.42, 0.56)

    def blade(X, Y, Z):  # dished plate, its shoulders square, its point buried in the mound
        dx, dy, dz = X - foot[0], Y - foot[1], Z - foot[2]
        x, y, z = (B.R[0, i] * dx + B.R[1, i] * dy + B.R[2, i] * dz for i in range(3))
        qx, qz = np.abs(x) - (1.95 + 0.04 * z - 0.3), np.abs(z + 2.3) - (2.5 - 0.3)
        q = np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qz, 0) ** 2) + np.minimum(np.maximum(qx, qz), 0) - 0.3
        return 0.9 * np.maximum(q, np.abs(y - 0.12 * x * x) - t)
    f.add(Func(blade, foot - np.array([3.2, 2.2, 5.5]), foot + np.array([3.2, 2.2, 1.2])), k=0.04)
    for sg in (-1, 1):  # foot treads
        f.add(B.cone((sg * 0.7, 0.1, 0.2), (sg * 1.85, 0.4, 0.2), 0.52), k=0.05)
    f.add(B.cone((0, 0, -2.3), (0, 0, 1.6), config.fdm_pick(0.42, 0.55), 0.78), k=0.12)  # socket and strap
    f.add(Torus(B.p((0, 0, 1.7)), ax, 0.62, 0.27), k=0.04)
    f.apply_ops(grip_ops(hand, ax, _n(W - hand - ax * ((W - hand) @ ax)), r, s=1.12))


def lantern(f):
    S, E, W, hand = ARMS[1]
    d = hand - W
    d = _n(d * np.array([1, 1, 0]))
    a = np.cross(UP, d)  # bail axis across the hand
    r = config.r_haft(0.46)
    c = hand - UP * 5.3
    L = Local(c, np.stack([a, np.cross(UP, a), UP], 1))
    bail = spline([L.p(q) for q in ((-1.35, 0, 2.0), (-1.75, 0, 3.6), (-1.45, 0, 5.05), (0, 0, 5.3), (1.45, 0, 5.05), (1.75, 0, 3.6), (1.35, 0, 2.0))], 6)
    f.add(Tube(bail, [r] * len(bail)), k=0.05)
    f.add(L.box((0, 0, -2.15), (1.6, 1.6, 0.36), 0.14), k=0.0)  # foot plate
    f.add(L.box((0, 0, -1.7), (1.35, 1.35, 0.3), 0.12), k=0.05)
    f.add(L.box((0, 0, 0), (1.0, 1.0, 1.9), 0.1), k=0.03)  # glazing core
    p = config.fdm_pick(0.34, 0.54)
    for sx in (-1, 1):
        for sy in (-1, 1):
            f.add(L.cone((sx * 1.12, sy * 1.12, -1.8), (sx * 1.12, sy * 1.12, 1.6), p), k=0.04)  # corner posts
    f.add(L.box((0, 0, 1.6), (1.6, 1.6, 0.34), 0.14), k=0.04)
    for i in range(4):  # flame in relief behind each pane, with a guard bar on resin
        M = Local(c, L.R @ rot_matrix(0, 0, 90 * i))
        fl = spline([M.p(q) for q in ((0, -1.0, -1.1), (0.1, -1.02, -0.4), (-0.06, -1.0, 0.3), (0.08, -0.98, 0.95))], 4)
        f.add(Tube(fl, np.interp(np.linspace(0, 1, len(fl)), [0, 0.3, 0.65, 1], [0.3, 0.46, 0.34, 0.2])), k=0.05)
    roof = [L.cone((0, 0, 1.55), (0, 0, 2.7), 1.35, 0.7), L.cone((0, 0, 2.7), (0, 0, 3.1), 0.62, 0.6)]
    f.add(Union(roof, 0.12), k=0.06)
    f.add(Torus(L.p((0, 0, 2.75)), UP, 0.68, config.fdm_pick(0.24, 0.32)), k=0.05)
    f.apply_ops(grip_ops(hand, a, _n(UP * 0.8 - d * 0.6), r, s=1.12))


# ------------------------------------------------------------------ base dressing
def mound_ops(seed):
    """Freshly turned earth: a low ridge with clods that spill from it."""
    rng = np.random.default_rng(seed)
    ridge = Union([Ellipsoid(V(-6.9, -4.9, -0.1), (3.6, 2.5, 1.55), rot_matrix(0, 0, -50)),
                   Ellipsoid(V(-8.0, -2.0, -0.1), (2.1, 2.7, 1.2)), Ellipsoid(V(-4.7, -7.4, -0.1), (2.6, 2.0, 1.1))], 0.6)
    ns = Noise3(1.1, seed)
    ops = [("add", Displace(ridge, lambda X, Y, Z: 0.3 * ns(X, Y, Z), 0.35), 0.0)]
    for _ in range(46):
        q = np.array([(-6.9, -4.9), (-8.3, -2.2), (-4.7, -7.4)][rng.integers(3)]) + rng.normal(0, 1.45, 2)
        if np.hypot(*q) > 10.6 or (abs(q[0] + 2.4) < 1.9 and q[1] > -4.4):
            continue
        s = rng.uniform(0.42, 0.85)
        z = float(-ridge(q[0], q[1], np.array(H + 0.3)))  # higher inside the ridge
        ops.append(("add", Ellipsoid(V(q[0], q[1], np.clip(z, 0.1, 1.15)), (s, s * rng.uniform(0.7, 1), s * 0.75), rot_matrix(*rng.uniform(0, 90, 3))), 0.12))
    return ops


def headstone_ops():
    L = Local(V(4.9, 7.4, 0.0), rot_matrix(-5, 7, -14))
    w, t, h = 2.65, 0.85, 7.0
    slab = Union([L.box((0, 0, h / 2 - 1.0), (w, t, h / 2 + 0.6), 0.2)], 0)

    def arch(X, Y, Z):
        dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
        x, y, z = (L.R[0, i] * dx + L.R[1, i] * dy + L.R[2, i] * dz for i in range(3))
        return np.maximum(np.sqrt(x * x + (z - 5.9) ** 2) - w, np.abs(y) - t)
    ops = [("add", slab, 0.0), ("add", Func(arch, L.p((0, 0, 5.9)) - 3.4, L.p((0, 0, 5.9)) + 3.4), 0.05),
           ("add", L.box((0, 0, 0.2), (w + 0.45, t + 0.5, 0.75), 0.2), 0.05)]
    g = 0.24
    y = -t
    ops += [("sub", L.cone((0, y, 4.7), (0, y, 7.4), g), 0.05), ("sub", L.cone((-0.85, y, 6.5), (0.85, y, 6.5), g), 0.05)]  # cross
    for z, a, b in ((3.75, -1.6, 1.6), (2.85, -1.2, 1.35), (1.95, -1.5, 0.6)):  # worn lettering
        x = a
        while x < b:
            ops.append(("sub", L.cone((x, y, z), (min(x + 0.55, b), y, z + 0.03), 0.17), 0.05))
            x += 0.95
    crack = [L.p(q) for q in ((2.7, y, 5.6), (1.9, y, 5.0), (2.0, y, 4.3), (1.45, y, 3.6))]
    ops.append(("sub", Tube(crack, [0.2, 0.17, 0.15, 0.1]), 0.04))
    ops.append(("sub", L.ell((-2.7, 0, 7.4), (0.75, 1.5, 0.7)), config.fdm_pick(0.1, 0.6)))  # broken shoulder
    return ops, L.p((0.2, 0, 5.9 + w))


def raven_ops(foot):
    """Raven perched on the stone, looking across at the lantern."""
    L = Local(foot, rot_matrix(0, 0, 32), 1.05)
    rf = config.r_feature
    ops = [("add", L.ell((0, 0.15, 1.35), (0.85, 1.4, 0.9), rot_matrix(-32, 0, 0)), 0.0),
           ("add", L.ell((0, -0.95, 2.6), (0.62, 0.72, 0.62)), 0.35),
           ("add", L.cone((0, -1.45, 2.6), (0, -2.3, 2.42), 0.34, rf(0.18) / 1.05), 0.08),
           ("add", L.box((0, 2.0, 0.55), (0.55, 1.1, config.fdm_pick(0.32, 0.7)), config.fdm_pick(0.2, 0.55), rot_matrix(-28, 0, 0)), 0.15)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.72, 0.45, 1.35), (0.34, 1.55, 0.68), rot_matrix(-34, 0, s * 5)), config.fdm_pick(0.05, 0.3)),
                ("add", L.sphere((s * 0.52, -1.2, 2.75), 0.17), 0.03),
                ("add", L.cone((s * 0.42, -0.1, 0.9), (s * 0.45, -0.2, -0.15), config.fdm_pick(0.34, 0.54)), 0.1)]
        if not config.FDM:
            ops.append(("sub", L.cone((s * 1.06, 0.2, 1.5), (s * 0.92, 1.4, 0.75), 0.1), 0.05))  # wing feathers
    return ops


def grass_ops(x, y, seed, n=6):
    rng = np.random.default_rng(seed)
    ops = []
    for _ in range(n):
        a, h = rng.uniform(0, 2 * math.pi), rng.uniform(1.3, 2.3)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = V(x, y, -0.1) + d * 0.3
        ops.append(("add", Tube(spline([p, p + d * 0.25 + UP * h * 0.6, p + d * 0.85 + UP * h], 4), np.linspace(0.42, config.r_feature(0.2), 9)), 0.08))
    return ops


def build(seed=2667):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 30.0), config.vox(0.107))
    legs(f)
    flap = Func(lambda X, Y, Z: np.maximum(0.8 * (np.abs(X - 0.3) - 1.0 * np.clip((H + 10.2 - Z) / 3.4, 0, 1)), np.maximum(Y + config.fdm_pick(1.3, 2.3), Z - H - 10.2)),
                V(-1.6, -6, 5.5), V(2.2, -1.0, 10.4))
    f.add(Diff(Coat(), flap, config.fdm_pick(0.25, 0.9)), k=0.05)
    arms(f)
    dress(f)
    head(f)
    spade(f)
    lantern(f)
    X, Y, Z = f.grid()  # coarse cloth: a faint irregularity below the neck
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    w = np.clip((H + 20.5 - Zb), 0, 1) * (np.hypot(Xb, Yb) < 5.8)
    f.d[band] += (config.fdm_pick(0.05, 0.025) * w * Noise3(1.0, seed)(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m = f.to_manifold()
    stone, perch = headstone_ops()
    gops = mound_ops(seed) + stone + raven_ops(perch)
    gops += skull_ops(V(2.6, -8.4, 0.95), yaw=20.0, pitch=-8.0, scale=0.62)
    gops += bone_ops(V(5.3, -8.0, 0.35), V(8.0, -5.4, 0.45), r=0.42, knob=0.72)
    gops += grass_ops(8.6, 5.4, 1) + grass_ops(1.2, 8.7, 2) + grass_ops(-7.2, 5.6, 3)
    ground = field_from_ops(gops, config.vox(0.085), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.2)).astype(np.float32)
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    out = base + ground.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gravedigger.py",
#  "items": [
#   {"id": "detail:gravedigger", "name": "Gravedigger", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.5, "preview": "dnd-minis/previews/detail/gravedigger.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["tomb", "urban"],
#     "features": ["beard", "headstone", "patched coat", "raven", "scarf", "slouch hat"],
#     "gear": ["keys", "lantern", "rope"],
#     "pose": ["standing stooped, holding up a lantern"],
#     "race": ["human"],
#     "role": ["commoner"],
#     "weapons": ["spade"]}}
#  ]}
# ///
