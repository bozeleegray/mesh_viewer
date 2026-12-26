"""Customs Officer (#1739), Medium NPC, 25 mm base: an officer prying open a crate that is moving.

The crowbar is under the lid, and something inside has already got hold of it. He leans away with his head drawn back and his
teeth bared, the cargo list held well out of reach.

Clothes: a long brass-buttoned coat (`Coat`, an elliptical profile swept up a centre line that leans back) with braided edges,
lapels, epaulettes and turned-back cuffs, a sash knotted at the hip with a short sword through it, stockings and buckled
shoes, a tricorn (a round brim folded up along three chords).

Base: quay slabs with a mooring ring, the crate with its lid prised up, an eye in the gap, one tentacle wound round the
crowbar and another feeling its way out, and a barrel with a wax stamp on its head and belly.

Townsfolk NPC; the SRD has no customs officer, so the base carries the Guard stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top; B(x, y, z) is the
same measured from where he stands.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Customs Officer", "diam": 25.0, "size": "M", "height": 28.0, "color": (84, 112, 140)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "customs officer",
        "weapons": ["short sword", "crowbar"], "gear": ["crowbar", "cargo list", "crate", "barrel"], "armor": "none",
        "features": ["tricorn hat", "brass-buttoned coat", "epaulettes", "sash", "moustache", "tentacle", "quay slabs", "mooring ring"],
        "pose": "leaning back from a crate he is prying open, a tentacle round the crowbar"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
FLOOR = 0.35
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


OX, OY = -2.5, 1.7


def B(x, y, z):
    return V(x + OX, y + OY, z)


HEAD_C, HS = B(0.05, 0.75, 23.9), 1.1
HEAD_R = rot_matrix(5, 0, 26)
# the crate: centre, half sizes, turn; its lid hangs on the far edge and is prised up on the side toward him
CR, CE, CYAW = (5.1, -5.0), (2.85, 2.45, 2.75), -8
CRATE = Local(V(CR[0], CR[1], FLOOR + CE[2]), rot_matrix(0, 0, CYAW))
LIFT = 21
TIP = CRATE.p((-CE[0] + 0.6, 0.2, CE[2] + 0.75))
BAR_HAND = B(0.35, -5.3, 13.8)
BAR_D = _n(BAR_HAND - TIP)
LIST_HAND = B(8.4, -1.2, 21.6)
# rows: z, half-width x, half-depth y, centre x, centre y
COAT = np.array([(5.2, 5.0, 4.6, 0.0, 0.3), (8.0, 4.3, 3.9, 0.0, 0.2), (10.8, 3.6, 3.2, 0.0, 0.1), (13.2, 3.65, 3.3, 0.0, 0.3),
                 (16.0, 3.85, 3.3, 0.0, 0.7), (18.6, 3.9, 3.0, 0.0, 1.1), (20.3, 3.2, 2.4, 0.0, 1.3), (21.8, 1.8, 1.8, 0.0, 1.25)])
COAT[:, 3:] += (OX, OY)
RX, RY, CX, CY = (PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 5))


def to_local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


def step(x, w):
    t = np.clip(x / w + 0.5, 0, 1)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ legs
def legs(f):
    """Breeches, stockings with a turned calf, buckled shoes; the left foot forward."""
    rf = config.r_feature
    for sx, hip, knee, ankle, yaw in ((-1, B(-1.9, 0.6, 10.5), B(-2.4, 0.1, 6.6), B(-2.6, 1.3, 2.0), -24),
                                      (1, B(1.9, 0.5, 10.5), B(2.2, -1.5, 6.7), B(2.3, -1.5, 2.0), 14)):
        d = _n(ankle - knee)
        L = Local(np.array([ankle[0], ankle[1], H + FLOOR - 0.08]), rot_matrix(0, 0, yaw))
        f.add(Union([Cone(hip, knee, 2.1, 1.45), Cone(knee, ankle, 1.2, 0.82), Ellipsoid(knee + (ankle - knee) * 0.38 + np.array([0, 0.35, 0]), (1.3, 1.3, 1.9))], 0.45), k=0.2)
        f.add(Torus(knee + d * 0.75, d, 1.22, rf(0.34)), k=config.fdm_pick(0.08, 0.2))  # knee band
        f.add(Union([L.cone((0, 0.1, 1.0), (0, 0.05, 1.9), 1.0, 0.95), L.ell((0, -0.95, 0.85), (1.1, 1.9, 0.85)), L.ell((0, -2.1, 0.75), (1.05, 0.95, 0.72))], 0.4), k=0.06)
        f.add(L.box((0, -1.05, 0.22), (1.0, 1.85, 0.28), 0.27), k=0.05)  # sole
        f.add(L.box((0, 0.75, 0.4), (0.92, 0.55, 0.45), 0.2), k=0.05)  # heel
        t = L.R @ rot_matrix(28, 0, 0)
        f.add(L.box((0, -0.95, 1.72), (0.72, 0.62, 0.36), 0.15, rot_matrix(28, 0, 0)), k=0.08)  # tongue and buckle
        if not config.FDM:
            f.sub(Local(L.p((0, -0.95, 1.72)), t).box((0, 0, 0.42), (0.44, 0.34, 0.2), 0.06), k=0.03)


# ------------------------------------------------------------------ coat
def lapel_edge(z):
    """Half-angle of the coat's V opening at the chest."""
    return np.interp(z, [15.2, 16.5, 19.0, 20.5], [0.0, 0.16, 0.46, 0.75])


def hem_z(th):
    return 5.5 + 0.12 * np.sin(4 * th + 1) + 4.3 * np.exp(-(np.abs(th - 0.03) / 0.42) ** 2.6)


class Coat(Func):
    def __init__(self):
        super().__init__(self._d, B(-6.6, -6.0, 5.0), B(6.6, 7.0, 22.3))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, COAT[0, 0], COAT[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 1.2) / 0.8, 0, 1)
        low = np.clip((10.8 - z) / 4.5, 0, 1)
        side = np.clip(np.abs(th) - 0.5, 0, 0.5) * 2
        rc = rc + near * low * side * (0.34 * np.cos(10 * th + 0.7 * np.sin(2 * th)) + 0.12 * np.cos(5 * th))  # skirt folds
        rc = rc - near * 0.22 * np.clip(1 - np.abs(z - 10.8) / 0.28, 0, 1)  # waist seam
        # back vent
        rc = rc - near * 0.4 * np.clip(1 - np.abs(np.abs(th) - math.pi) / 0.06, 0, 1) * np.clip((10.6 - z) / 0.5, 0, 1)
        # lapped front edge, from the V down to the skirt opening
        rc = rc + near * 0.2 * step(0.1 - np.abs(th - 0.06), 0.06) * np.clip((15.0 - z) / 0.5, 0, 1) * np.clip((z - 9.0) / 0.4, 0, 1)
        # lapels: a raised flap either side of the sunken V
        e = lapel_edge(z)
        up = np.clip((z - 14.9) / 0.5, 0, 1) * np.clip((20.7 - z) / 0.3, 0, 1)
        notch = np.where(np.abs(z - 18.7) < 0.22, 0.25, 0)
        wide = np.interp(z, [15.0, 18.5, 20.5], [0.12, 0.5, 0.45]) - notch
        a = np.abs(th)
        rc = rc + near * up * (config.fdm_pick(0.42, 0.3) * step(a - e, 0.07) * step(e + wide - a, 0.07) - 0.3 * step(e - a, 0.07))
        hem = hem_z(th)
        braid = np.clip(1.3 - np.abs(z - hem - 0.45) / 0.35, 0, 1)
        rc = rc + config.fdm_pick(0.2, 0.1) * braid * near * np.clip((12 - z) / 2, 0, 1)
        hem = hem + (9.4 - hem) * np.clip((rc - config.fdm_pick(1.25, 1.9) - r) / 0.8, 0, 1)  # hollow under the skirt
        return smax(0.82 * (r - rc), np.maximum(0.6 * (hem + H - Z), Z - H - COAT[-1, 0]), 0.22)


def on_coat(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), np.array([math.sin(a), -math.cos(a), 0]), t_max=7.5)
    return q, grad(f, q)


def facing(q, n):
    """Local frame on a surface: x across, -y outward, z up."""
    n = _n(n * np.array([1, 1, 0.0]))
    return Local(q, np.stack([np.cross(-n, UP), -n, UP], 1))


def clothes(f):
    f.add(Coat(), k=0.1)
    fat = config.fdm_pick(0.0, 0.1)
    # two rows of buttons
    for z in (10.0, 11.9, 13.4, 14.9):
        for a in (-19, 24):
            q, n = on_coat(f, a, z)
            f.add(Ellipsoid(q + n * 0.05, (0.46 + fat, 0.46 + fat, 0.32 + fat), np.stack(frame(n), 1)), k=0.04)
    # pocket flaps, each with three buttons
    for a in (-74, 74):
        q, n = on_coat(f, a, 9.2)
        L = facing(q, n)
        f.add(L.box((0, 0.05, 0), (1.35, 0.42, 0.62), 0.2), k=0.06)
        if not config.FDM:
            for x in (-0.85, 0, 0.85):
                f.add(L.sphere((x, -0.36, -0.2), 0.24), k=0.04)
    for a in (168, -168):  # buttons over the back vent
        q, n = on_coat(f, a, 11.3)
        f.add(Sphere(q, 0.42 + fat), k=0.05)
    sash(f)
    # neckcloth
    for z, R, t in ((21.2, 1.6, 0.6), (21.9, 1.45, 0.52)):
        f.add(Torus(B(0, 1.05, z), _n((0, -0.15, 1)), R, t), k=0.1)
    q, n = on_coat(f, 0, 19.9)
    f.add(Ellipsoid(q + UP * 0.4, (0.75, 0.6, 0.6)), k=0.1)
    for sx in (-1, 1):
        f.add(Union([Cone(q + UP * 0.3, q + np.array([sx * 0.55, -0.12, -1.5]), 0.42, 0.55)], 0.1), k=0.08)
    # epaulettes: a pad with a bullion fringe
    for sx in (-1, 1):
        E = Local(B(sx * 3.75, 1.35, 20.75), rot_matrix(0, sx * 17, 0))
        f.add(E.ell((0, 0, 0), (1.55, 1.35, config.fdm_pick(0.5, 0.65))), k=0.08)
        n_ = config.fdm_pick(11, 6)
        for a in np.linspace(-1.75, 1.75, n_):
            o = np.array([sx * math.cos(a) * 1.5, math.sin(a) * 1.35, 0])
            f.add(E.cone(o, o * 1.18 - np.array([0, 0, 1.05]), config.fdm_pick(0.32, 0.52)), k=0.05)


def sash(f):
    fat = config.fdm_pick(0.0, 0.1)
    P = []
    for a in np.linspace(0, 360, 61):
        q, n = on_coat(f, a, 11.3 + 0.35 * math.cos(math.radians(a - 60)))
        P.append(q + n * 0.12)
    for i, dz in enumerate((-0.72, -0.25, 0.25, 0.72)):
        f.add(Tube([q + UP * (dz + 0.12 * math.sin(math.radians(6 * j) * 3 + 2 * i)) for j, q in enumerate(P)], [0.4 + fat] * 61), k=0.05)
    q, n = on_coat(f, -52, 11.0)  # knot and two hanging ends on his right hip
    f.add(Ellipsoid(q + n * 0.25, (0.85, 0.85, 0.75)), k=0.1)
    t = _n(np.cross(UP, n))
    for sg, ln in ((-1, 4.0), (1, 3.1)):
        E = [q + n * 0.3, q + n * 0.85 + t * sg * 0.45 - UP * 1.2, q + n * 1.0 + t * sg * 0.75 - UP * ln * 0.7, q + n * 1.15 + t * sg * 0.8 - UP * ln]
        for o in (-0.3, 0.3):
            f.add(Tube(spline([e + t * o * (0.5 + 0.35 * k) for k, e in enumerate(E)], 5), np.linspace(0.4, config.fdm_pick(0.42, 0.55), 16)), k=0.08)
    sword(f)


def sword(f):
    """Short sword through the sash on his left: scabbard with locket and chape, knuckle bow, ribbed grip."""
    q, n = on_coat(f, 88, 10.7)
    d = _n((0.12, 0.62, -0.72))
    c = q + n * 0.35
    s_ = _n(np.cross(d, n))
    L = Local(c, np.stack([np.cross(s_, d), s_, d], 1))
    w = config.fdm_pick(0.42, 0.56)
    f.add(L.box((0, 0, 3.0), (w, 0.72, 4.0), 0.3), k=0.06)
    f.add(L.box((0, 0, -0.75), (w + 0.12, 0.85, 0.5), 0.2), k=0.04)  # locket
    f.add(L.box((0, 0, 6.5), (w + 0.12, 0.85, 0.6), 0.3), k=0.04)  # chape
    f.add(L.sphere((0, 0, 7.25), 0.5), k=0.08)
    f.add(L.cone((0, -1.25, -1.5), (0, 1.25, -1.5), config.fdm_pick(0.34, 0.52)), k=0.05)  # guard
    f.add(L.cone((0, 0, -1.5), (0, 0, -4.0), config.fdm_pick(0.42, 0.55)), k=0.05)
    for z in (-2.1, -2.7, -3.3) if not config.FDM else ():
        f.add(Torus(L.p((0, 0, z)), d, 0.36, 0.17), k=0.03)
    f.add(L.sphere((0, 0, -4.25), 0.66), k=0.06)
    f.add(Tube(spline([L.p((0, -1.25, -1.5)), L.p((0, -1.45, -2.6)), L.p((0, -1.1, -3.8)), L.p((0, -0.2, -4.3))], 5), [config.fdm_pick(0.31, 0.52)] * 16), k=0.05)


# ------------------------------------------------------------------ arms
def arms(f):
    for sx, S, hand, pole in ((-1, B(-3.6, 1.1, 19.2), BAR_HAND, (-1.0, 0.2, -0.6)), (1, B(3.6, 1.1, 19.2), LIST_HAND, (0.5, 0.6, -1.0))):
        E, W = two_bone(S, hand, 5.0, 4.9, pole)
        d, e = _n(W - E), _n(E - S)
        wr = W - d * 1.0
        f.add(Union([Sphere(S, 1.95), Cone(S, E, 1.85, 1.4), Cone(E, wr - d * 0.6, 1.4, 1.2)], 0.5), k=0.45)
        inn = _n(_n(S - E) + d)
        u = _n(np.cross(d, inn))
        for t, r in ((0.75, 0.24), (1.6, 0.2)):  # creases in the crook of the elbow
            for ax in (d, -e):
                m = _n(inn - ax * (inn @ ax))
                f.sub(Tube([E + ax * t + (m * math.cos(a) + u * math.sin(a)) * 1.46 for a in np.linspace(-1.1, 1.1, 9)], np.interp(np.linspace(-1, 1, 9), [-1, 0, 1], [0.08, r, 0.08])), k=0.18)
        c0 = E + d * 1.7
        f.add(Disc(c0, wr - d * 0.45, 1.72, 1.98, 0.2), k=0.05)  # turned-back cuff
        if not config.FDM:
            f.sub(Disc(wr - d * 0.62, wr + d * 0.3, 1.35, 1.45), k=0.1)
        f.add(Torus(c0 + d * 0.1, d, 1.62, config.fdm_pick(0.26, 0.34)), k=0.05)  # braid
        v = _n(np.cross(d, UP) * -sx + UP * 0.2)
        for t in (0.55, 1.2):
            q = c0 + d * t + v * (1.7 + 0.14 * t)
            f.add(Sphere(q, 0.36 + config.fdm_pick(0, 0.12)), k=0.04)
        f.add(Cone(wr - d * 1.2, hand - d * 0.5, 0.95, 0.72), k=0.08)
        aa = np.linspace(0, 2 * math.pi, 41)  # shirt ruffle
        uu, vv, _ = frame(d)
        f.add(Tube([wr - d * (0.28 + 0.06 * math.sin(8 * a)) + (uu * math.cos(a) + vv * math.sin(a)) * (1.02 + 0.08 * math.cos(8 * a)) for a in aa], [config.fdm_pick(0.34, 0.5)] * 41), k=0.06)
        if sx < 0:
            f.apply_ops(grip_ops(hand, BAR_D, _n(wr - hand - BAR_D * ((wr - hand) @ BAR_D)), config.r_haft(0.5), s=1.15, nails=False))
        else:
            back = wr - hand
            f.apply_ops(grip_ops(hand, SW, _n(back - SW * (back @ SW)), 0.4, s=1.12, thumb_end=-1, nails=False))


# ------------------------------------------------------------------ crowbar and cargo list
SA = math.radians(14)
SF = np.array([math.sin(SA), -math.cos(SA), 0])  # the way the list faces
SW = np.array([math.cos(SA), math.sin(SA), 0])  # across it


def crowbar(f):
    r = config.r_haft(0.5)
    end = BAR_HAND + BAR_D * 3.0
    f.add(Cone(TIP, end, r), k=0.05)
    v = _n(UP - BAR_D * (UP @ BAR_D))
    s_ = np.cross(BAR_D, v)
    # hooked claw at the top, split at its tip
    Q = spline([end, end + BAR_D * 0.9 - v * 0.15, end + BAR_D * 1.5 - v * 0.95, end + BAR_D * 1.0 - v * 1.9], 6)
    f.add(Tube(Q, np.linspace(r, config.fdm_pick(0.42, 0.55), len(Q))), k=0.05)
    if not config.FDM:
        for sg in (-1, 1):
            f.add(Cone(Q[-4], Q[-1] + s_ * sg * 0.42 - v * 0.35, 0.42, 0.33), k=0.05)
    # flattened toe under the lid
    f.add(Union([Cone(TIP + BAR_D * 0.6 + s_ * o, TIP - BAR_D * 1.1 + s_ * o * 1.6, 0.42) for o in (-0.35, 0.35)], 0.2), k=0.1)


def cargo_list(f):
    """A long sheet pinched at the top, fluttering away from the crate."""
    h = LIST_HAND
    z0 = h[2] - H
    P = np.array(spline([np.array([a, b, 0]) for a, b in ((-0.1, z0 + 0.9), (0.15, z0), (0.95, z0 - 1.3), (1.15, z0 - 3.0), (0.85, z0 - 4.8), (1.5, z0 - 6.0), (2.0, z0 - 5.4))], 5))[:, :2]
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    t = config.fdm_pick(0.38, 0.56)
    rng = np.random.default_rng(9)
    stop = rng.uniform(0.5, 1.35, 20)

    def sheet(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w = (X - h[0]) * SW[0] + (Y - h[1]) * SW[1]
        a = (X - h[0]) * SF[0] + (Y - h[1]) * SF[1] - 0.14 * np.sin(1.4 * w + 0.5 * Z)
        z = Z - H
        best, s, sg = np.full(w.shape, 99.0), np.zeros(w.shape), np.ones(w.shape)
        for i in range(len(P) - 1):
            p, q = P[i], P[i + 1]
            da, dz = q - p
            L2 = da * da + dz * dz
            u = np.clip(((a - p[0]) * da + (z - p[1]) * dz) / L2, 0, 1)
            d = np.hypot(a - p[0] - u * da, z - p[1] - u * dz)
            m = d < best
            best = np.where(m, d, best)
            s = np.where(m, seg[i] + u * math.sqrt(L2), s)
            sg = np.where(m, np.sign(da * (z - p[1]) - dz * (a - p[0])), sg)
        gap = config.fdm_pick(0.85, 1.5)
        row = np.floor((s - 2.3) / gap).astype(int)
        v = s - 2.3 - (row + 0.5) * gap
        line = np.clip(1.5 - np.abs(v) / config.fdm_pick(0.12, 0.24), 0, 1) * (row >= 0) * (s < seg[-1] - 0.9)
        line = line * (w < stop[np.clip(row, 0, 19)]) * (w > -1.4) * (np.abs(w + 0.85) > 0.16)  # a column of ticks, then the goods
        cut = np.where(sg > 0, line * config.fdm_pick(0.2, 0.15), 0)
        edge = np.abs(w) - 1.85 + 0.06 * np.sin(2.3 * s)
        return smax(best - t + cut, edge, 0.15)
    f.add(Func(sheet, h - np.array([3.2, 3.2, 7.2]), h + np.array([3.2, 3.2, 1.8])), k=0.05)


# ------------------------------------------------------------------ head
def head(f):
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(B(0, 1.1, 21.0), L.p((0, 0.4, -1.2)), 1.65, 1.5), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="short", jaw=1.1)
    f.apply_ops(body)
    # the eyes, wide with effort, from the kit; its closed mouth is left out
    f.apply_ops([o for o in det if o[0] == "add" and o[1].bbox()[0][2] > L.p((0, -2, -0.55))[2] - 0.05])
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.12, -1.6, -0.72), (0.55, 0.5, 0.42)), k=0.25)  # cheeks, pulled up
        f.add(L.sphere((sx * 0.34, -2.42, -0.72), 0.27), k=0.1)
        Q = spline([L.p((sx * 0.28, -2.3, 0.5)), L.p((sx * 0.75, -2.25, 0.82)), L.p((sx * 1.3, -1.8, 0.5))], 5)  # raised brows
        f.add(Tube(Q, np.linspace(rf(0.32), rf(0.22), len(Q))), k=0.06)
    f.add(L.cone((0, -2.1, 0.15), (0, -2.65, -0.65), 0.28, 0.42), k=0.1)
    for sx in (-1, 1):  # bulging eyes with drilled pupils
        f.sub(L.ell((sx * 0.72, -2.2, 0.08), (0.46, 0.42, 0.38)), k=0.1)
        f.add(L.sphere((sx * 0.72, -1.82, 0.08), 0.4), k=0.03)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.7, -2.24, 0.1), 0.13), k=0.03)
    # bared teeth, the corners of the mouth pulled down
    f.add(L.ell((0, -1.75, -1.72), (1.05, 0.62, 0.78)), k=0.2)
    f.sub(L.ell((0, -2.4, -1.76), (0.85, 0.62, config.fdm_pick(0.46, 0.42))), k=0.08)
    if not config.FDM:
        f.add(L.ell((0, -1.72, -1.76), (0.85, 0.5, 0.5)), k=0.03)  # set teeth
        f.sub(Tube([L.p((x, -2.28 + 0.42 * x * x, -1.74 - 0.1 * x * x)) for x in np.linspace(-0.75, 0.75, 9)], [0.09] * 9), k=0.02)
        for x in (-0.42, -0.14, 0.14, 0.42):
            f.sub(L.cone((x, -2.26 + 0.4 * x * x, -1.4), (x, -2.26 + 0.4 * x * x, -2.1), 0.06), k=0.02)
    for sx in (-1, 1):  # waxed moustache, side whiskers
        Q = spline([L.p((sx * 0.08, -2.5, -1.12)), L.p((sx * 0.62, -2.45, -1.1)), L.p((sx * 1.15, -2.2, -1.45)), L.p((sx * 1.5, -2.0, -2.0))], 5)
        f.add(Tube(Q, np.linspace(rf(0.36), rf(0.24), len(Q))), k=0.06)
        for i in range(config.fdm_pick(4, 2)):
            Q = spline([L.p((sx * 1.72, -0.45 - 0.2 * i, 0.3)), L.p((sx * 1.72, -0.6 - 0.24 * i, -0.7)), L.p((sx * 1.5, -0.85 - 0.24 * i, -1.55))], 4)
            f.add(Tube(Q, np.linspace(rf(0.34), rf(0.26), len(Q))), k=0.08)
    # hair clubbed at the nape with a ribbon
    f.add(L.ell((0, 0.75, -0.35), (1.85, 1.95, 1.7)), k=0.15)
    root = L.p((0, 2.45, -1.2))
    Q = spline([L.p((0, 1.9, -0.7)), root, root + np.array([-0.4, 0.5, -1.5]), root + np.array([-0.6, 0.5, -2.7])], 6)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.7, 1], [0.8, 0.62, 0.75, rf_tip()])), k=0.1)
    for dz in (0, -0.45):
        f.add(Torus(root + np.array([-0.05, 0.12, -0.25 + dz]), _n((0, -0.4, 1)), 0.55, config.fdm_pick(0.28, 0.4)), k=0.05)
    tricorn(f, L)


def rf_tip():
    return config.fdm_pick(0.36, 0.52)


def tricorn(f, L):
    """A round brim of radius R folded up along three chords: every wall is the circle segment beyond its chord."""
    global CROWN
    K = Local(L.p((0, 0.5, 1.25)), L.R @ rot_matrix(-13, 5, 0), HS)
    R, a = 4.55, 2.45
    t = config.fdm_pick(0.36, 0.52)
    tilt = math.radians(17)
    ang = [math.radians(q) for q in (60, 180, 300)]  # outward normals of the chords, 0 is the front

    def loc(X, Y, Z):
        return tuple(q / HS for q in to_local(K, X, Y, Z))

    def brim(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = loc(X, Y, Z)
        r = np.sqrt(x * x + y * y)
        n = [x * math.sin(q) - y * math.cos(q) for q in ang]
        tri = np.maximum(np.maximum(n[0], n[1]), n[2]) - a
        droop = -0.02 * r * r
        d = smax(np.abs(z - droop) - t, np.maximum(tri, r - R), 0.15)
        for q, m in zip(ang, n):
            s = x * math.cos(q) + y * math.sin(q)
            e = m - a
            h = z * math.cos(tilt) + e * math.sin(tilt) + 0.2
            o = e * math.cos(tilt) - z * math.sin(tilt)
            o = o - 0.045 * s * s + 0.12  # bowed inwards at the middle
            seg_ = np.sqrt(s * s + (np.maximum(h, 0) + a) ** 2) - R + 0.25
            rim = np.clip(1.4 - np.abs(seg_ + 0.3) / 0.28, 0, 1) * config.fdm_pick(0.14, 0.08)  # braid along the edge
            d = np.minimum(d, smax(np.abs(o) - t - rim, np.maximum(seg_, -h - 0.3), 0.18))
        return d * HS * 0.9
    f.add(Func(brim, K.c - 6.2, K.c + 6.2), k=0.1)
    f.add(Union([K.cone((0, 0, 0.1), (0, 0, 0.8), 2.2, 2.05), K.ell((0, 0, 0.85), (2.1, 2.15, 1.15))], 0.4), k=0.15)
    # cockade on his left front wall
    q = ang[0]
    n = np.array([math.sin(q), -math.cos(q), 0])
    o = n * (a + 0.62) + np.array([0, 0, 1.35])
    w = K.R @ _n(n + np.array([0, 0, -0.3]))
    p = K.p(o)
    for i in range(config.fdm_pick(9, 5)):
        g = 2 * math.pi * i / config.fdm_pick(9, 5)
        u, v, _ = frame(w)
        f.add(Sphere(p + (u * math.cos(g) + v * math.sin(g)) * 0.68 + w * 0.05, config.fdm_pick(0.36, 0.55)), k=0.04)
    f.add(Sphere(p + w * 0.25, 0.45), k=0.04)
    CROWN = float(K.p((0, 0, 2.0))[2] - H)


# ------------------------------------------------------------------ base
def slab_ops(R_top):
    """Broad quay slabs in staggered rows, worn and chipped."""
    rng = np.random.default_rng(1739)
    n1, n2 = Noise2(1.9, 3), Noise2(0.7, 4)
    A, W = 5.6, 4.1
    lev = rng.uniform(-0.09, 0.09, (24, 24))
    rot = math.radians(9)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        u, v = x * math.cos(rot) + y * math.sin(rot), -x * math.sin(rot) + y * math.cos(rot)
        j = np.floor(v / W).astype(int)
        u = u + 0.5 * A * (j % 2) + 0.25 * np.sin(2.1 * j)
        i = np.floor(u / A).astype(int)
        uu, vv = (u - (i + 0.5) * A) / (A / 2), (v - (j + 0.5) * W) / (W / 2)
        q = (np.abs(uu) ** 8 + np.abs(vv) ** 8) ** 0.125
        top = FLOOR + 0.05 + lev[i + 10, j + 10] - 0.05 * q * q - 0.42 * np.clip((q - 0.88) / 0.1, 0, 1) + 0.07 * n1(x, y) + 0.04 * n2(x, y)
        top = top - 0.22 * np.clip((n1(x + 9, y) - 0.45) / 0.1, 0, 1)  # spalls
        top = np.maximum(top, -0.12)
        top = top - 0.5 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.65 * (Z - H - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.0)), 0.0)]


def crate_ops():
    """Planked crate with battens and nails, its lid prised up toward the crowbar."""
    fd = config.FDM
    ex, ey, ez = CE
    L = CRATE
    ops = [("add", L.box((0, 0, 0), (ex, ey, ez), 0.12), 0.0),
           ("sub", L.box((0, 0, ez), (ex - config.fdm_pick(0.7, 1.05), ey - config.fdm_pick(0.7, 1.05), 1.5), 0.2), 0.05)]
    if not fd:
        for z in (-1.0, 0.75):  # gaps between the planks
            for sg in (-1, 1):
                ops.append(("sub", L.box((0, sg * ey, z), (ex + 0.2, 0.17, 0.1), 0.05), 0.02))
                ops.append(("sub", L.box((sg * ex, 0, z), (0.17, ey + 0.2, 0.1), 0.05), 0.02))
    bt = config.fdm_pick(0.3, 0.42)
    for sx in (-1, 1):
        for sy in (-1, 1):  # corner battens
            ops.append(("add", L.box((sx * (ex - 0.45), sy * ey, 0), (0.55, bt, ez), 0.1), 0.02))
            ops.append(("add", L.box((sx * ex, sy * (ey - 0.45), 0), (bt, 0.55, ez), 0.1), 0.02))
            for z in (-ez + 0.55, ez - 0.75):
                ops.append(("add", L.sphere((sx * (ex - 0.45), sy * (ey + bt), z), config.fdm_pick(0.22, 0.36)), 0.03))
                if not fd:
                    ops.append(("add", L.sphere((sx * (ex + bt), sy * (ey - 0.45), z), 0.22), 0.03))
    for sy in (-1, 1):  # diagonal braces
        a = math.degrees(math.atan2(2 * ez - 0.9, 2 * ex - 1.9))
        ops.append(("add", L.box((0, sy * ey, 0), (math.hypot(ex - 1.0, ez - 0.4), bt * 0.8, 0.42), 0.08, rot_matrix(0, -a, 0)), 0.02))
    # lid, turning on the far edge
    R = rot_matrix(0, LIFT, 0)
    K = Local(L.p((ex, 0, ez + 0.1)), L.R @ R)
    t = config.fdm_pick(0.42, 0.58)
    ops.append(("add", K.box((-ex, 0, t), (ex + 0.2, ey + 0.2, t), 0.12), 0.0))
    if not fd:
        for y in (-0.9, 0.9):
            ops.append(("sub", K.box((-ex, y, 2 * t), (ex + 0.4, 0.09, 0.2), 0.04), 0.02))
        rng = np.random.default_rng(2)
        for y in (-1.9, -1.3, -0.3, 0.4, 1.4, 2.0):
            y1 = rng.uniform(-0.15, 0.15)
            ops.append(("sub", K.cone((-2 * ex + 0.4 + rng.uniform(0, 1), y, 2 * t + 0.02), (-0.5 - rng.uniform(0, 1), y + y1, 2 * t + 0.02), 0.08), 0.03))
    for x in (-2 * ex + 0.75, -0.7):  # cross battens with nails
        ops.append(("add", K.box((x, 0, 2 * t + 0.12), (0.52, ey + 0.1, 0.34), 0.1), 0.02))
        for y in (-1.8, 0, 1.8):
            ops.append(("add", K.sphere((x, y, 2 * t + 0.42), config.fdm_pick(0.23, 0.36)), 0.03))
    if not fd:  # nails drawn out of the wood
        for y in (-1.75, 1.75):
            ops.append(("add", K.cone((-2 * ex + 0.1, y, 0.1), (-2 * ex + 0.1, y, -0.75), 0.31), 0.03))
    # what is inside: a heap of wet body and an eye at the gap
    ops.append(("add", L.ell((-0.3, -0.1, ez - 0.5), (2.0, 1.75, 1.6)), 0.1))
    e = L.p((-0.85, -ey + 0.35, ez + 0.5))
    n = L.R @ _n((-0.25, -1, 0.15))
    ops.append(("add", Sphere(e, 0.98), 0.1))
    ops.append(("add", Sphere(e + n * 0.42, 0.74), 0.03))
    if not fd:
        ops.append(("sub", Ellipsoid(e + n * 1.2, (0.3, 0.3, 0.13), np.eye(3)), 0.04))
    return ops


def tentacle_ops():
    ops = []
    rng = np.random.default_rng(17)

    def tentacle(Q, r0, r1, inner, first=0.0):
        """Tapering arm along Q with a double row of suckers on the side `inner(i)` points to."""
        n = len(Q)
        rs = r0 + (r1 - r0) * np.linspace(0, 1, n) ** 0.9
        ops.append(("add", Tube(Q, rs), 0.12))
        ln = np.r_[0, np.cumsum([np.linalg.norm(b - a) for a, b in zip(Q[:-1], Q[1:])])]
        s = first
        while s < ln[-1] - 0.3:
            i = min(int(np.searchsorted(ln, s)), n - 2)
            i = max(i, 1)
            d = _n(Q[i + 1] - Q[i - 1])
            v = inner(i)
            v = _n(v - d * (v @ d))
            u = np.cross(d, v)
            b = max(0.42 * rs[i], config.fdm_pick(0.2, 0.36))
            for sg in (-1, 1) if not config.FDM else (0,):
                o = _n(v + u * 0.55 * sg)
                c = Q[i] + o * rs[i] * 0.95
                ops.append(("add", Sphere(c, b), 0.05))
                if not config.FDM and b > 0.26:
                    ops.append(("sub", Sphere(c + o * b * 1.0, b * 0.5), 0.03))
            s += b * 2.3
        for i in range(2, n - 2, 5):  # warts on the outside
            if not config.FDM:
                d = _n(Q[i + 1] - Q[i - 1])
                v = inner(i)
                w = _n(-_n(v - d * (v @ d)) + rng.normal(size=3) * 0.35)
                ops.append(("add", Sphere(Q[i] + w * rs[i] * 0.9, 0.24), 0.08))

    # wound round the crowbar
    a = _n(np.cross(BAR_D, UP))
    b = np.cross(BAR_D, a)
    r = config.r_haft(0.5)
    T = np.linspace(0, 1, 34)
    H_ = []
    for t in T:
        g = 2.2 + 2 * math.pi * 2.2 * t
        off = r + 0.8 - 0.3 * t
        H_.append(TIP + BAR_D * (1.0 + 3.7 * t) + (a * math.cos(g) + b * math.sin(g)) * off)
    d = _n(H_[-1] - H_[-3])
    out = _n(H_[-1] - (TIP + BAR_D * 4.7))
    Q = spline([CRATE.p((-0.9, 0.3, CE[2] - 0.2)), (CRATE.p((-0.9, 0.3, CE[2] - 0.2)) + H_[0]) / 2 + UP * 0.15, H_[0]], 5)[:-1] + H_ + [H_[-1] + d * 0.7 + out * 0.3, H_[-1] + d * 1.2 + out * 0.95 + BAR_D * 0.3]
    tentacle(Q, 0.95, config.fdm_pick(0.45, 0.55), lambda i: (TIP + BAR_D * ((Q[i] - TIP) @ BAR_D)) - Q[i], first=1.4)
    # feeling its way out over the front edge and up
    p = lambda x, y, z: CRATE.p((x, y, z))
    ex, ey, ez = CE
    C = spline([p(-2.0, -1.2, ez - 0.3), p(-2.55, -ey + 0.1, ez + 0.75), p(-2.9, -ey - 1.15, ez + 0.9), p(-3.35, -ey - 1.35, ez + 2.6), p(-3.0, -ey - 0.7, ez + 4.4),
                p(-3.6, -ey - 0.45, ez + 5.9), p(-4.7, -ey - 0.75, ez + 6.0), p(-4.9, -ey - 1.0, ez + 5.0), p(-4.2, -ey - 1.0, ez + 4.75)], 7)
    tentacle(C, 0.95, config.fdm_pick(0.38, 0.52), lambda i: L_in(C, i), first=2.6)
    # and one down the outside, holding on
    G = spline([p(-1.6, 0.9, ez - 0.2), p(-ex + 0.1, 1.2, ez + 0.6), p(-ex - 0.75, 1.3, ez - 0.2), p(-ex - 0.75, 1.0, ez - 2.2), p(-ex - 0.8, 0.2, ez - 3.6), p(-ex - 0.8, -0.8, ez - 3.3)], 6)
    tentacle(G, 0.82, config.fdm_pick(0.42, 0.55), lambda i: CRATE.R @ np.array([-0.4, 0.2, 1.0]), first=99)
    return ops


def L_in(C, i):
    """Toward the side the curl closes on: suckers face him and end up inside the coil."""
    m = 0.5 * (C[-1] + C[-9])
    return m - C[i] + np.array([-1.5, 1.0, 0]) * (i < len(C) * 0.6)


BARREL = (7.3, 4.6)


def barrel_ops():
    c = V(BARREL[0], BARREL[1], 0)
    h = 6.3
    prof = PchipInterpolator([0, h / 2, h], [1.95, 2.4, 1.95])
    n = config.fdm_pick(14, 9)

    def body(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - H
        r, th = np.hypot(x, y), np.arctan2(y, x)
        saw = np.abs(((th * n / (2 * math.pi)) % 1) - 0.5) * 2
        R = prof(np.clip(z, 0, h)) - 0.16 * np.clip((saw - 0.8) / 0.2, 0, 1)
        top = h - 0.55 * np.clip((config.fdm_pick(1.5, 1.2) - r) / 0.12 + 0.5, 0, 1)  # head set below the chime
        top = top - np.where(np.abs(((x + 0.45) % 0.95) - 0.47) < 0.09, 0.14, 0) * (r < 1.4) * (not config.FDM)
        return np.maximum((r - R) * 0.95, np.maximum((z - top) * 0.8, -0.3 - z))
    ops = [("add", Func(body, c - np.array([2.6, 2.6, 0.3]), c + np.array([2.6, 2.6, h + 0.2])), 0.0)]
    for z in (0.75, 1.9, h - 1.9, h - 0.75):
        for dz in (-0.2, 0.2):
            ops.append(("add", Torus(c + UP * (z + dz), UP, float(prof(z)) - 0.02, config.fdm_pick(0.24, 0.32)), 0.04))
    # wax stamp with its ribbon on the belly, and a second on the head
    g = math.radians(-118)
    n_ = np.array([math.cos(g), math.sin(g), 0])
    q = c + n_ * 2.4 + UP * (h / 2 + 0.05)
    t = np.cross(UP, n_)
    for sg in (-1, 1):
        ops.append(("add", Cone(q - n_ * 0.12, q + t * sg * 0.55 - UP * 1.5 - n_ * 0.15, config.fdm_pick(0.34, 0.5)), 0.05))
    for o, m in ((q, n_), (c + UP * (h - 0.55), UP)):
        ops.append(("add", Disc(o - m * 0.3, o + m * 0.3, 0.95), 0.08))
        ops.append(("add", Torus(o + m * 0.28, m, 0.72, config.fdm_pick(0.2, 0.32)), 0.04))
        ops.append(("add", Sphere(o + m * 0.22, 0.32), 0.05))
    return ops


def ring_ops():
    """Iron mooring ring lying on the slabs, its staple let into the stone, with a turn of cut rope."""
    c = V(-7.0, -5.6, FLOOR + 0.3)
    r = config.fdm_pick(0.4, 0.52)
    ops = [("add", Disc(c - UP * 0.4, c + UP * 0.12, 1.25), 0.05)]
    k = c + np.array([0, 0, 0.55])
    ops.append(("add", Tube([k + np.array([-0.7, 0, -0.6]), k + np.array([-0.5, 0, 0.35]), k + np.array([0.5, 0, 0.35]), k + np.array([0.7, 0, -0.6])], [0.38, 0.4, 0.4, 0.38] if not config.FDM else [0.52] * 4), 0.05))
    ops.append(("add", Torus(c + np.array([0.0, -1.35, 0.35]), _n((0, 0.2, 1)), 1.4, r), 0.04))
    return ops


def build(seed=1739):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 31.0), config.vox(0.115))
    legs(f)
    clothes(f)
    arms(f)
    head(f)
    crowbar(f)
    cargo_list(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    g = field_from_ops(slab_ops(R_top) + crate_ops() + tentacle_ops() + barrel_ops() + ring_ops(), config.vox(0.115), pad=0.6)
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    out = bevel_base(META["diam"]) + g.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat's crown above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/customs_officer.py",
#  "items": [
#   {"id": "detail:customs_officer", "name": "Customs Officer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/customs_officer.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "urban"],
#     "features": ["brass-buttoned coat", "epaulettes", "mooring ring", "moustache", "quay slabs", "sash", "tentacle", "tricorn hat"],
#     "gear": ["barrel", "cargo list", "crate", "crowbar"],
#     "pose": ["leaning back from a crate he is prying open, a tentacle round the crowbar"],
#     "race": ["human"],
#     "role": ["customs officer"],
#     "weapons": ["crowbar", "short sword"]}}
#  ]}
# ///
