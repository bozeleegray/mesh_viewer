"""Beekeeper (#1760), Small NPC, 25 mm base: a halfling calmly lifting a dripping comb out of a log hive while a bear cub
behind him empties his honey jar.

Left foot up on the hive's lid, left hand holding the comb by its top bar, a long string of honey still joining it to the
hive; the right hand works a bellows smoker, whose smoke climbs beside him.

Clothes: a belted smock (`Smock`, an elliptical profile swept up a centre line), long flared gloves, rolled trousers, bare
hairy feet, and a straw hat with a woven veil (`veil`) parted round the face.

Base: the hollow-log hive with combs inside and bees crowding its door, the lid, clover, the cub with the jar and its paw
prints across the turf.

Townsfolk NPC; the SRD has no beekeeper, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Beekeeper", "diam": 25.0, "size": "S", "height": 21.0, "color": (196, 150, 62)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "beekeeper",
        "weapons": ["none"], "gear": ["bee smoker", "honeycomb", "honey jar"], "armor": "none",
        "features": ["straw hat", "veil", "long gloves", "barefoot", "side whiskers", "bees", "log hive", "bear cub", "clover"],
        "pose": "lifting a dripping honeycomb out of a hive, smoker in the other hand"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
TURF = 0.6  # mean ground level above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(0.0, -0.7, 16.5), 1.06
YAW = 20
HEAD_R = rot_matrix(-7, 4, YAW)
COMB_HAND = V(6.9, -4.1, 18.0)
BAR = _n((0.93, -0.37, 0.05))
HIVE, HIVE_R, HIVE_H = V(6.5, -3.9, 0), 3.05, 7.6
SMOKE_HAND = V(-5.0, -3.6, 9.8)
LID = V(0.9, -5.6, 0.95)
CUB = Local(V(-6.3, 4.9, TURF - 0.1), rot_matrix(0, 0, -24))
# rows: z, half-width x, half-depth y, centre x, centre y
SMOCK = np.array([(4.4, 3.25, 2.95, 0.05, 0.3), (6.2, 3.0, 2.75, 0.0, 0.2), (8.0, 2.75, 2.6, 0.0, 0.05), (10.0, 2.7, 2.35, 0.0, 0.0),
                  (11.9, 2.6, 1.95, 0.05, -0.05), (13.1, 1.8, 1.5, 0.05, -0.2), (14.1, 1.05, 1.05, 0.0, -0.35)])


def to_local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


# ------------------------------------------------------------------ bees
def bee_ops(p, n, d, s=1.0):
    """Bee sitting on a surface at p (normal n), heading along d: banded abdomen, thorax, head, two folded wings."""
    s = s * config.fdm_pick(0.92, 1.1)
    n = _n(n)
    d = np.asarray(d, float)
    d = _n(d - n * (d @ n))
    L = Local(np.asarray(p, float) + n * 0.16 * s, np.stack([np.cross(d, n), d, n], 1), s)
    ops = [("add", L.ell((0, -0.5, 0), (0.44, 0.72, 0.42)), 0.05), ("add", L.sphere((0, 0.28, 0.08), 0.42), 0.06),
           ("add", L.ell((0, 0.74, 0), (0.33, 0.27, 0.29)), 0.03)]
    if not config.FDM:
        for y in (-0.88, -0.56, -0.24):
            ops.append(("sub", Torus(L.p((0, y, 0)), L.R[:, 1], (0.44 if y > -0.8 else 0.38) * s, 0.08), 0.04))
    for sx in (-1, 1):
        ops.append(("add", L.ell((sx * 0.48, -0.5, -0.02), (0.37, 0.74, config.fdm_pick(0.4, 0.5)), rot_matrix(0, sx * 14, sx * 26)), config.fdm_pick(0.05, 0.2)))
    return ops


def bees_on(f, spots):
    """spots: (ray origin, ray direction, heading, size); the bee sits where the ray leaves the surface."""
    todo = []
    for o, r, d, s in spots:
        q = f.surface_point(o, r, t_max=6.0)
        if q is not None:
            todo += bee_ops(q, grad(f, q), d, s)
    f.apply_ops(todo)


# ------------------------------------------------------------------ legs and smock
def legs(f):
    for sx, hip, knee, ankle, g, fwd in ((-1, V(-1.35, 0.3, 6.2), V(-2.0, -0.5, 4.0), V(-2.2, 0.9, TURF + 1.35), H + TURF, (-0.4, -1.0)),
                                         (1, V(1.35, 0.1, 6.2), V(1.75, -2.55, 5.5), V(1.35, -2.35, 2.95), H + 1.5, (0.0, -1.0))):
        sh = _n(ankle - knee)
        mid = knee + (ankle - knee) * 0.42
        f.add(Union([Cone(hip, knee, 1.75, 1.35), Cone(knee, mid, 1.35, 1.25)], 0.4), k=0.3)
        f.add(Torus(mid, sh, 1.02, config.fdm_pick(0.34, 0.42)), k=0.06)  # rolled trouser hem
        f.add(Cone(mid, ankle, 0.92, 0.68), k=0.1)
        body, det = bare_foot_ops(ankle, fwd, g, s=0.92, toe_spread=1.05)
        if config.FDM:
            f.add(Ellipsoid(np.array([ankle[0], ankle[1], g + 0.4]) + _n((fwd[0], fwd[1], 0)) * 2.75, (0.95, 0.75, 0.45)), k=0.2)
        f.apply_ops(body + [o for o in det if o[0] == "add"])
        d = _n((fwd[0], fwd[1], 0))
        side = np.cross(d, UP)
        for a, x in ((0.55, -0.35), (0.6, 0.3), (1.15, 0.0), (1.25, -0.5), (1.3, 0.5)):  # hair on the instep
            if config.FDM:
                break
            q = f.surface_point(np.array([ankle[0], ankle[1], g + 0.45]) + d * a + side * x, UP, t_max=1.8)
            if q is not None:
                f.add(Cone(q, q + d * 0.62 + UP * 0.05 + side * x * 0.4, 0.29, 0.2), k=0.1)


class Smock(Func):
    def __init__(self):
        self.f = [PchipInterpolator(SMOCK[:, 0], SMOCK[:, i]) for i in range(1, 5)]
        super().__init__(self._d, V(-4.6, -4.4, 3.2), V(4.6, 4.6, 14.6))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, SMOCK[0, 0], SMOCK[-1, 0])
        rx, ry, cx, cy = (p(z) for p in self.f)
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 0.8) / 0.6, 0, 1)
        low, high = np.clip((7.9 - z) / 3.2, 0, 1), np.clip((z - 8.0) / 0.6, 0, 1) * np.clip((11.0 - z) / 2.4, 0, 1)
        rc = rc + near * low * (0.27 * np.cos(9 * th + 0.7 * np.sin(2 * th)) + 0.1 * np.cos(4 * th + 1))
        rc = rc + near * high * 0.13 * np.cos(13 * th + 0.5 * z)  # gathers above the belt
        yoke = 11.55 + 0.25 * np.cos(2 * th)
        rc = rc - near * 0.13 * np.exp(-((z - yoke) / 0.12) ** 2)
        hem = 4.55 + 1.15 * np.exp(-((th - 0.55) / 0.5) ** 2) + 0.12 * np.sin(5 * th)  # lifted by the raised thigh
        rc = rc + 0.13 * np.clip(1 - np.abs(z - hem - 0.35) / 0.3, 0, 1) * near  # turned hem
        return smax(0.85 * (r - rc), np.maximum(0.8 * (hem + H - Z), Z - H - SMOCK[-1, 0]), 0.25)


def on_smock(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(V(0, 0, z), np.array([math.sin(a), -math.cos(a), 0]), t_max=4.6)
    return q, (None if q is None else grad(f, q))


def clothes(f):
    f.add(Smock(), k=0.1)
    # laced slit at the throat
    if not config.FDM:
        q0, q1 = on_smock(f, 4, 12.6)[0], on_smock(f, 4, 10.3)[0]
        f.sub(Cone(q0, q1, 0.13), k=0.06)
        for z in (10.8, 11.35, 11.9):
            a, b = on_smock(f, -5, z)[0], on_smock(f, 13, z + 0.3)[0]
            f.add(Cone(a, b, 0.17), k=0.03)
    # apron strings crossing on the back
    for s in (-1, 1):
        P = []
        for t in np.linspace(0, 1, 14):
            q, n = on_smock(f, 180 + s * (48 - 96 * t), 12.2 - 3.9 * t)
            P.append(q + n * 0.02)
        f.add(Tube(P, [config.fdm_pick(0.34, 0.45)] * len(P)), k=0.05)
    # belt, buckle
    ring = [on_smock(f, a, 7.95) for a in np.linspace(0, 360, 49)]
    for dz in (-0.27, 0.0, 0.27):
        f.add(Tube([q + UP * dz for q, _ in ring], [config.fdm_pick(0.34, 0.42)] * len(ring)), k=0.05)
    q, n = on_smock(f, 2, 7.95)
    f.add(Local(q, np.eye(3)).box((0, -0.05, 0), (0.85, 0.36, 0.72), 0.15), k=0.04)
    if not config.FDM:
        f.sub(Local(q, np.eye(3)).box((0, -0.45, 0), (0.5, 0.2, 0.4), 0.06), k=0.03)
        f.add(Cone(q + V(-0.1, -0.22, 0) - UP * H, q + V(0.7, -0.22, 0) - UP * H, 0.15), k=0.02)
    # bow at the back
    q, n = on_smock(f, 180, 7.95)
    for s in (-1, 1):
        f.add(Ellipsoid(q + np.array([s * 0.95, 0.3, 0.15]), (0.9, config.fdm_pick(0.42, 0.55), 0.52), rot_matrix(0, s * -18, 0)), k=0.1)
        if not config.FDM:
            f.sub(Ellipsoid(q + np.array([s * 1.05, 0.75, 0.15]), (0.45, 0.25, 0.22), rot_matrix(0, s * -18, 0)), k=0.08)
        f.add(Tube(spline([q + np.array([0, 0.25, 0]), q + np.array([s * 0.5, 0.3, -1.2]), q + np.array([s * 0.95, 0.42, -2.5])], 5), np.linspace(0.36, 0.45, 11) + config.fdm_pick(0, 0.12)), k=0.08)
    f.add(Sphere(q + np.array([0, 0.35, 0]), 0.5), k=0.08)
    # comb knife in a sheath on the right hip
    q, n = on_smock(f, -82, 7.6)
    K = Local(q + n * 0.35, np.stack(frame(_n((-0.12, 0.25, -1.0)), up=n), 1))
    f.add(K.box((0, 0, 1.5), (0.6, config.fdm_pick(0.4, 0.55), 1.7), 0.25), k=0.1)
    f.add(K.cone((0, 0, -0.4), (0, 0, -1.7), 0.42, 0.5), k=0.06)
    # patch on the skirt
    if not config.FDM:
        q, n = on_smock(f, -34, 6.0)
        M = np.stack(frame(UP, up=n), 1)
        P = Local(q, M)
        f.add(P.box((0, 0, 0), (0.85, 0.24, 0.75), 0.1, rot_matrix(0, 12, 0)), k=0.05)


# ------------------------------------------------------------------ arms
ARMS = {}


def arms(f):
    """Full sleeves tucked into long gloves with flared, turned cuffs reaching the elbow."""
    for sx, S, hand, l1, l2, pole in ((-1, V(-2.45, -0.15, 12.2), SMOKE_HAND, 3.5, 3.6, (-1.0, 0.5, -0.6)),
                                      (1, V(2.45, -0.3, 12.5), COMB_HAND + UP * 0.1, 4.0, 4.3, (0.5, 0.6, -1.0))):
        E, W = two_bone(S, hand, l1, l2, pole)
        d, e = _n(W - E), _n(E - S)
        W = W - d * 0.95
        ARMS[sx] = (S, E, W, hand)
        f.add(Union([Sphere(S, 1.5), Cone(S, E, 1.45, 1.3), Cone(E, W, 1.2, 0.8)], 0.35), k=0.35)
        u = _n(np.cross(e, d))
        for t, r in ((0.5, 0.3), (0.95, 0.26), (1.4, 0.22)):  # sleeve creases at the elbow
            c = S + (E - S) * (1 - 0.2 * t)
            f.sub(Torus(c, _n(e + u * 0.2 + d * 0.25), 1.52, r * 0.6), k=0.2)
        # gauntlet: flared from the wrist to just below the elbow
        a = E + d * 0.75
        ln = float((W - a) @ d)
        L = Local(a, np.stack(frame(d), 1))

        def cuff(X, Y, Z, L=L, ln=ln):
            x, y, z = to_local(L, X, Y, Z)
            r, th = np.sqrt(x * x + y * y), np.arctan2(y, x)
            t = np.clip(z / ln, 0, 1)
            rc = 0.8 + 0.6 * (1 - t) ** 1.6 + 0.07 * (1 - t) * np.cos(6 * th)
            return smax((r - rc) * 0.85, np.maximum(-z, z - ln - 0.2), config.fdm_pick(0.35, 0.6))
        f.add(Func(cuff, a - 3.6, a + 3.6), k=0.05)
        if not config.FDM:
            f.add(Torus(a + d * 0.25, d, 1.16, config.fdm_pick(0.34, 0.45)), k=0.1)
        f.add(Cone(W - d * 0.3, hand - d * 0.2, 0.74, 0.7), k=0.15)
        f.add(Torus(W - d * 0.15, d, 0.72, config.fdm_pick(0.27, 0.36)), k=0.06)


# ------------------------------------------------------------------ head, veil and hat
def veil(f):
    """Woven veil hanging from the brim round the back and sides, solid behind the head, spread on the shoulders."""
    L = Local(HEAD_C, rot_matrix(0, 0, YAW), HS)
    prof = PchipInterpolator([-3.3, -2.4, -1.0, 1.6], [config.fdm_pick(3.3, 3.05), 2.95, 2.7, 2.65])
    m = config.fdm_pick(9, 7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = (q / HS for q in to_local(L, X, Y, Z))
        y = (y - 0.35) / 1.04
        th, r = np.arctan2(x, -y), np.hypot(x, y)
        near = np.clip((r - 1.4) / 0.6, 0, 1)
        rc = prof(np.clip(z, -3.3, 1.6)) + near * 0.13 * np.cos(8 * th) * np.clip((1.4 - z) / 3, 0, 1)
        w = 2.0  # lattice: two families of crossing cords
        g1, g2 = np.abs(np.sin(m * th + w * z)), np.abs(np.sin(m * th - w * z))
        net = np.clip(1 - np.minimum(g1, g2) / 0.6, 0, 1)
        net = net * net * (3 - 2 * net)
        rc = rc + near * config.fdm_pick(0.14, 0.08) * (net - 0.4)
        hem = config.fdm_pick(-3.05, -3.2) + 0.18 * np.cos(8 * th) + 0.3 * np.cos(th)
        return smax(0.85 * (r - rc), np.maximum(0.9 * (hem - z), z - 1.6), 0.2) * HS
    f.add(Func(fn, HEAD_C - 4.6, HEAD_C + 4.6), k=0.05)
    f.sub(L.ell((0, -2.7, -1.35), (1.95, 2.75, 3.3)), k=0.2)
    # corded edge of the opening
    for sx in (-1, 1):
        P = []
        for t in np.linspace(-0.5, 0.75, 13):
            zz = -1.35 + 3.3 * math.sin(t)
            q = f.surface_point(L.p((sx * (1.95 * math.cos(t) + 0.32), 0.5, zz)), L.R @ np.array([0, -1.0, 0]), t_max=3.6)
            if q is not None:
                P.append(q)
        if len(P) > 3:
            f.add(Tube(P, [config.fdm_pick(0.34, 0.46)] * len(P)), k=0.15)


def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(V(0, -0.3, 13.4), L.p((0, 0.35, -1.2)), 1.15, 1.1), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.95, ears=False)
    f.apply_ops(body)
    for sx in (-1, 1):  # round cheeks lifted by a contented smile
        f.add(L.ell((sx * 0.98, -1.55, -0.8), (0.66, 0.6, 0.56)), k=0.3)
        f.add(L.ell((sx * 0.8, -1.15, -1.6), (0.75, 0.8, 0.65)), k=0.3)
    f.add(L.ell((0, -1.6, -2.0), (0.8, 0.6, 0.5)), k=0.25)
    f.apply_ops([o for o in det if o[1].bbox()[1][2] > L.p((0, 0, -0.95))[2]])
    f.add(L.sphere((0, -2.62, -0.72), 0.4), k=0.12)  # button nose
    # smile
    Q = [L.p((x, -2.34 + 0.55 * x * x, -1.5 + 0.36 * x * x)) for x in np.linspace(-0.8, 0.8, 11)]
    f.add(Tube([q - UP * 0.17 for q in Q], np.r_[np.linspace(0.2, 0.3, 5), 0.31, np.linspace(0.3, 0.2, 5)]), k=0.2)
    f.sub(Tube([q - L.R[:, 1] * 0.1 for q in Q], [config.fdm_pick(0.16, 0.19)] * 11), k=0.08)
    for sx in (-1, 1):
        Q = spline([L.p((sx * 0.3, -2.26, 0.6)), L.p((sx * 0.72, -2.16, 0.85)), L.p((sx * 1.25, -1.75, 0.55))], 4)  # bushy brows
        f.add(Tube(Q, np.linspace(config.fdm_pick(0.26, 0.32), config.fdm_pick(0.17, 0.26), len(Q))), k=0.08)
        # side whiskers curling forward on the jaw
        for i, (p0, p1, p2) in enumerate((((1.75, -0.6, 0.5), (1.85, -0.9, -0.5), (1.5, -1.45, -1.15)), ((1.75, -0.4, 0.0), (1.8, -0.6, -1.0), (1.35, -1.3, -1.75)),
                                          ((1.7, -0.2, -0.5), (1.6, -0.4, -1.5), (1.05, -1.25, -2.2)))):
            Q = spline([L.p((sx * a, b, c)) for a, b, c in (p0, p1, p2)], 5)
            f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.36, 0.42, rf(0.2)])), k=config.fdm_pick(0.06, 0.2))
    # straw hat: spiral-plaited brim and crown
    K = Local(L.p((0, 0.15, 1.35)), HEAD_R @ rot_matrix(-6, -3, 0), HS)
    t = config.fdm_pick(0.46, 0.64)

    def brim(X, Y, Z):
        x, y, z = (q / HS for q in to_local(K, X, Y, Z))
        a, r = np.arctan2(x, -y), np.hypot(x, y)
        q = np.clip((r - 1.8) / 2.1, 0, 1.2)
        zc = -0.55 * q ** 1.5 + 0.13 * q * np.sin(3 * a + 0.6)
        plait = 0.0 if config.FDM else 0.07 * np.sin(2 * math.pi * r / 0.62) * np.clip((r - 1.9) * 3, 0, 1) * (0.6 + 0.4 * np.sin(26 * a + 5 * r))
        return smax((np.abs(z - zc) - t - plait) * 0.85, r - 3.85 - 0.07 * np.sin(7 * a), 0.3) * HS
    f.add(Func(brim, K.c - 4.6, K.c + 4.6), k=0.06)

    def crown(X, Y, Z):
        x, y, z = (q / HS for q in to_local(K, X, Y, Z))
        r, a = np.sqrt((x / 1.95) ** 2 + (y / 2.1) ** 2 + (z / 2.35) ** 2), np.arctan2(x, -y)
        plait = 0.0 if config.FDM else 0.06 * np.sin(2 * math.pi * z / 0.6) * (0.6 + 0.4 * np.sin(18 * a + 5 * z)) * np.clip(2.0 - z, 0, 1)
        return smax((r - 1) * 1.95 - plait, -0.2 - z, 0.1) * HS
    f.add(Func(crown, K.c - 2.7, K.c + 2.7), k=0.12)
    for z0 in (0.55, 0.95):  # band
        f.add(Torus(K.p((0, 0, z0)), K.R[:, 2], (2.0 - 0.13 * z0) * HS, config.fdm_pick(0.3, 0.38)), k=0.06)
    CROWN = float(K.p((0, 0, 2.35))[2] - H)
    bees_on(f, [(K.p((0, 0, 1.0)), K.R @ _n((-0.55, -0.8, 0.75)), K.R @ np.array([0.5, 0.3, 1.0]), 1.05)])
    bees_on(f, [(K.p((-2.6, 1.6, -0.2)), K.R[:, 2], K.R @ np.array([1.0, -0.6, 0]), 0.95)])


# ------------------------------------------------------------------ comb and smoker
CF = Local(COMB_HAND, np.stack([BAR, _n(np.cross(UP, BAR)), _n(np.cross(BAR, np.cross(UP, BAR)))], 1))  # x along the bar, -y toward the viewer


def comb(f):
    pitch = config.fdm_pick(0.98, 1.6)
    depth, half = 5.6, config.fdm_pick(0.82, 0.95)

    def cells(x, z):
        """Distance to the nearest centre of a hexagonal grid, and a cell number."""
        best, idx = np.full(np.broadcast(x, z).shape, 9.0), np.zeros(np.broadcast(x, z).shape)
        for k in (0, 1):
            u, v = x / pitch - 0.5 * k, z / (pitch * 1.732) - 0.5 * k
            i, j = np.round(u), np.round(v)
            d = np.hypot((u - i) * pitch, (v - j) * pitch * 1.732)
            m = d < best
            best, idx = np.where(m, d, best), np.where(m, i * 7 + j * 13 + 3 * k, idx)
        return best, idx

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = to_local(CF, X, Y, Z)
        w = np.clip(-z / depth, 0, 1)
        out = np.abs(x + 0.1 * np.sin(2 * z)) - 2.75 * np.sqrt(np.clip(1 - w ** 2.4, 0, 1)) - 0.02
        edge = np.maximum(out * 0.75, -depth - z)
        d, idx = cells(x, z)
        capped = (z > -1.5 + 0.5 * np.sin(1.7 * x)) | (np.sin(idx * 12.9) > 0.93)  # sealed honey above, open cells below
        s = np.clip((pitch * 0.42 - d) / 0.16, 0, 1)
        relief = np.where(capped, 0.12 * s, -config.fdm_pick(0.34, 0.17) * s)
        return smax((np.abs(y) - half - relief) * 0.8, np.maximum(edge, z), 0.25)
    f.add(Func(fn, COMB_HAND - 6.2, COMB_HAND + 6.2), k=0.04)
    f.add(CF.box((0, 0, 0.15), (3.0, 0.5, 0.48), 0.12), k=0.05)
    S, E, W, hand = ARMS[1]
    f.apply_ops(grip_ops(COMB_HAND + UP * 0.1, BAR, _n(W - COMB_HAND + np.array([0, 0.6, 0.6])), 0.5, s=1.12))
    # honey running off the comb: sagging beads and one long string down to the hive
    r = config.r_haft(0.42)
    b = CF.p((-0.3, 0, -depth + 0.4))
    top = HIVE + UP * (HIVE_H - 0.5)
    low = np.array([b[0], b[1], top[2] - 0.2])
    f.add(Tube([b, b - UP * 1.0, (b + low) / 2, low + UP * 0.9, low], [0.95, 0.62, r + 0.02, r + 0.1, 0.95]), k=0.15)
    for x, z, ln in ((-1.75, -4.0, 1.15), (1.35, -4.6, 1.6)):
        p = CF.p((x, 0, z))
        f.add(Tube([p, p - UP * (ln * 0.7 + 0.4), p - UP * (ln + 0.6)], [0.75, r, 0.56]), k=0.12)
    if not config.FDM:
        for x, z0, z1 in ((-1.9, -1.2, -3.0), (2.1, -0.9, -2.2)):  # runs down the face
            f.add(Cone(CF.p((x, -half, z0)), CF.p((x, -half - 0.05, z1)), 0.24, 0.38), k=0.1)
    bees_on(f, [(CF.p((0.8, 0, -3.3)), -CF.R[:, 1], CF.R @ np.array([-0.6, 0, 1.0]), 1.0),
                (CF.p((-0.9, 0, -2.6)), CF.R[:, 1], CF.R @ np.array([0.3, 0, 1.0]), 1.0), (CF.p((1.2, 0, -3.4)), CF.R[:, 1], CF.R @ np.array([-1, 0, 0.4]), 1.0)][:config.fdm_pick(3, 1)])


def smoker(f):
    """Tin fire pot with a hooked spout, bellows behind it in the fist, and the smoke."""
    d = _n((0.3, -0.95, 0))
    z = _n(UP + d * 0.16)
    y = _n(d - z * (d @ z))
    L = Local(SMOKE_HAND, np.stack([np.cross(y, z), y, z], 1))  # y toward the pot
    # bellows: two boards and pleats between them
    n = config.fdm_pick(4, 3)

    def bellows(X, Y, Z):
        x, yy, zz = to_local(L, X, Y, Z)
        hy = 0.95 - 0.1 * zz
        pleat = config.fdm_pick(0.08, 0.04) * np.cos(2 * math.pi * n * (yy + 0.95) / 1.9)
        return smax(smax(np.abs(x) - 0.75 - pleat, np.abs(yy) - hy, 0.1), np.abs(zz) - 1.75 - pleat, 0.15) * 0.8
    f.add(Func(bellows, SMOKE_HAND - 2.8, SMOKE_HAND + 2.8), k=0.05)
    f.add(L.box((0, 1.05, 0), (1.0, config.fdm_pick(0.32, 0.5), 1.95), 0.12), k=0.04)
    c = 2.75
    f.add(Union([Disc(L.p((0, c, -2.0)), L.p((0, c, 1.55)), 1.4)], 0.0), k=0.08)
    for zz, rr in ((-1.8, 1.32), (-0.3, 1.32), (1.4, 1.32)):
        f.add(Torus(L.p((0, c, zz)), z, rr, config.fdm_pick(0.27, 0.36)), k=config.fdm_pick(0.05, 0.12))
    tip = L.p((0, c + 0.65, 3.5))
    f.add(Union([Cone(L.p((0, c, 1.45)), L.p((0, c + 0.1, 2.3)), 1.3, 0.85), Cone(L.p((0, c + 0.1, 2.3)), tip, 0.85, 0.62)], 0.15), k=0.05)
    f.add(Torus(tip, _n(tip - L.p((0, c + 0.1, 2.3))), 0.58, config.fdm_pick(0.24, 0.34)), k=0.04)
    S, E, W, hand = ARMS[-1]
    f.apply_ops(grip_ops(SMOKE_HAND - y * 0.1, z, _n(W - SMOKE_HAND), 0.82, s=1.12))
    # smoke: puffs climbing out of the spout and growing, the topmost curling over
    way = spline([tip, tip + np.array([-0.35, 0.1, 1.4]), tip + np.array([0.15, 0.3, 2.9]), tip + np.array([-0.7, 0.6, 4.4]), tip + np.array([-2.0, 0.9, 5.3]), tip + np.array([-2.75, 0.9, 4.5])], 6)
    u = np.linspace(0, 1, len(way))
    f.add(Tube(way, np.interp(u, [0, 0.3, 0.8, 1], [0.55, 0.62, 0.8, 0.45])), k=0.08)
    rng = np.random.default_rng(1760)
    for i in range(3, len(way)):
        for q in range(2):
            a = 2.4 * (2 * i + q) + 0.4
            off = np.array([math.cos(a), 0.8 * math.sin(a), 0.25 * math.sin(3 * a)]) * (0.25 + 0.6 * u[i]) * (1 - 0.7 * u[i] ** 5)
            f.add(Sphere(way[i] + off, (0.42 + 0.5 * u[i] ** 0.8 * (1.55 - 0.6 * u[i])) * (1 - 0.5 * u[i] ** 5) * rng.uniform(0.75, 1.2)), k=0.05)
    bees_on(f, [(way[15], np.array([0.6, -0.9, 0.5]), np.array([1.0, 0, 0.6]), 0.95)])


# ------------------------------------------------------------------ base dressing
def hive_ops():
    """Upright hollow log: bark, two withy bands, combs hanging inside the open top, a door full of bees."""
    n1, n2 = Noise2(0.55, 5), Noise2(1.6, 6)
    c = HIVE

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - H
        th, r = np.arctan2(y, x), np.hypot(x, y)
        a = th * HIVE_R
        crack = np.abs(np.sin(1.55 * a * 1.0327 + 1.5 * n2(a * 0.35 + 9, z * 0.45)))
        rc = HIVE_R + 0.32 * np.clip((1.8 - z) / 1.8, 0, 1) ** 2 - config.fdm_pick(0.32, 0.2) * np.exp(-(crack / 0.3) ** 2) + config.fdm_pick(0.06, 0.0) * n1(a, z * 0.5)
        top = HIVE_H + 0.18 * n2(x * 0.7, y * 0.7)
        body = smax((r - rc) * 0.8, np.maximum(z - top, -0.7 - z), 0.2)
        inner = smax(r - (HIVE_R - config.fdm_pick(1.0, 1.35)), HIVE_H - 1.7 - z, 0.15)
        slab = np.abs((-x * BAR[1] + y * BAR[0]) / 1.45 - np.round((-x * BAR[1] + y * BAR[0]) / 1.45)) * 1.45 - config.fdm_pick(0.4, 0.6)
        slab = np.maximum(slab, z - HIVE_H + 0.45)  # combs standing in the hollow
        return np.maximum(body, -np.maximum(inner, -slab))
    ops = [("add", Func(fn, c + np.array([-3.6, -3.6, -0.7]), c + np.array([3.6, 3.6, HIVE_H + 0.5])), 0.0)]
    for z in (1.75, 6.35):  # withy bands
        aa = np.linspace(0, 2 * math.pi, 41)
        for s in (0, math.pi):
            ops.append(("add", Tube([c + np.array([(HIVE_R + 0.05) * math.cos(a), (HIVE_R + 0.05) * math.sin(a), z + 0.2 * math.sin(6 * a + s)]) for a in aa], [config.fdm_pick(0.3, 0.42)] * 41), 0.05))
    d = np.array([-0.25, -0.97, 0])
    p = c + d * (HIVE_R - 0.1) + UP * 3.25
    ops.append(("add", Torus(p, d, 0.95, 0.35), 0.1))
    ops.append(("sub", Ellipsoid(p + d * 0.3, (0.8, 0.9, 0.8)), 0.08))
    # honey over the rim where the comb came out
    for a, ln in ((-2.35, 1.7), (-0.9, 1.1)):
        q = c + np.array([math.cos(a), math.sin(a), 0]) * (HIVE_R - 0.05)
        ops.append(("add", Tube([q + UP * (HIVE_H - 0.1) - (q - c) * 0.12, q + UP * (HIVE_H - 0.3), q + UP * (HIVE_H - ln)], [0.42, 0.42, 0.52]), 0.12))
    return ops


def hive_bees(g):
    sp = []
    for deg, z, h, s in ((-103, 5.05, (0.3, 0, -1), 1.0), (-137, 4.6, (1, -0.6, -0.4), 1.0), (-72, 3.7, (-1, 0, -0.2), 1.0), (-134, 2.85, (0.8, 0, 0.5), 1.0),
                         (-50, 5.1, (-1, -0.8, -0.5), 1.0), (-42, 3.0, (-0.5, -0.6, 0.8), 1.0), (-160, 5.2, (0.2, -1, -0.4), 1.0), (-8, 4.3, (0, -1, 0.5), 1.0),
                         (35, 5.0, (0.3, -0.2, 1), 1.0), (75, 3.6, (0.5, 0, -1), 1.0), (110, 5.0, (0.4, 0, 1), 1.0)):
        if config.FDM and deg in (-137, -42, 35, -8):
            continue
        a = math.radians(deg)
        sp.append((HIVE + UP * z, np.array([math.cos(a), math.sin(a), 0]), np.array(h, float), s))
    bees_on(g, sp)


def lid_ops():
    """Sawn slab laid in the grass, bark on its edge, growth rings on top, a stone on it."""
    c = LID
    n1 = Noise2(0.7, 8)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        r, th = np.hypot(x, y), np.arctan2(y, x)
        rc = 3.1 + 0.12 * np.sin(5 * th) + 0.12 * n1(th * 4, z)
        ring = 0.0 if config.FDM else 0.06 * np.sin(2 * math.pi * r / 0.62 + 0.8 * np.sin(2 * th))
        return smax(r - rc, np.maximum(z - 0.58 - ring, -1.6 - z), 0.15) * 0.9
    ops = [("add", Func(fn, c - 3.6, c + 3.6), 0.0)]
    if not config.FDM:
        for a in (0.5, 2.7, 4.0):
            ops.append(("sub", Cone(c + UP * 0.72, c + UP * 0.68 + np.array([math.cos(a), math.sin(a), 0]) * 3.0, 0.08, 0.2), 0.04))
    return ops


def cub_ops():
    """Bear cub sitting behind him, one paw in the honey jar, licking the other."""
    L = CUB
    body = [L.ell((0, 0.35, 1.9), (2.25, 2.1, 2.0)), L.ell((0, -0.05, 3.7), (1.75, 1.55, 1.75)), L.ell((0, -0.4, 6.0), (1.6, 1.5, 1.4)), L.ell((0, -1.6, 5.6), (0.78, 0.95, 0.62)),
            L.cone((1.45, -0.2, 4.2), (2.0, -1.4, 3.3), 0.95, 0.8), L.cone((2.0, -1.4, 3.3), (0.75, -2.5, 3.0), 0.8, 0.62),
            L.cone((-1.45, -0.2, 4.2), (-2.15, -1.5, 3.6), 0.95, 0.78), L.cone((-2.15, -1.5, 3.6), (-1.0, -2.35, 4.7), 0.78, 0.66),
            L.cone((1.45, -0.4, 1.1), (2.05, -2.3, 0.85), 1.05, 0.8), L.cone((-1.45, -0.4, 1.1), (-2.05, -2.3, 0.85), 1.05, 0.8)]
    U = Union(body, 0.35)
    n1, n2 = Noise3(0.42, 21), Noise3(1.0, 22)
    amp = config.fdm_pick(0.17, 0.06)

    def fur(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = to_local(L, X, Y, Z)
        keep = np.clip((np.sqrt(x * x + (y + 1.9) ** 2 + (z - 5.5) ** 2) - 0.9) / 0.5, 0.1, 1)  # smooth muzzle
        w = 0.7 * n2(x, y, z * 0.6)
        return U(X, Y, Z) - amp * keep * n1(x + w, y + w, z * 0.33)
    lo, hi = U.bbox()
    ops = [("add", Func(fur, lo - 0.2, hi + 0.2), 0.0)]
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 1.2, -0.15, 7.15), 0.66), 0.12), ("sub", L.ell((s * 1.22, -0.72, 7.25), (0.32, 0.3, 0.36)), 0.08),
                ("add", L.sphere((s * 0.62, -1.62, 6.25), 0.24), 0.02), ("add", L.cone((s * 0.35, -1.65, 6.6), (s * 0.95, -1.4, 6.62), 0.2, 0.16), 0.1),
                ("add", L.ell((s * 2.1, -2.75, 1.0), (0.8, 0.5, 1.0)), 0.15), ("add", L.ell((s * 2.1, -3.15, 0.75), (0.45, 0.22, 0.38)), 0.05)]
        for t in config.fdm_pick((-0.45, 0.0, 0.45), ()):  # toe pads on the soles
            ops.append(("add", L.sphere((s * 2.1 + t, -3.12, 1.5 - abs(t) * 0.35), config.fdm_pick(0.27, 0.34)), config.fdm_pick(0.1, 0.25)))
    ops += [("add", L.ell((0, -2.5, 5.85), (0.36, 0.27, 0.27)), 0.04), ("sub", L.cone((-0.45, -2.38, 5.3), (0.45, -2.38, 5.3), 0.1), 0.05),
            ("add", L.ell((-0.42, -2.5, 5.05), (0.34, 0.45, 0.3)), 0.06)]  # nose, mouth, tongue on the paw
    for k in (-0.4, 0, 0.4):
        ops.append(("add", L.sphere((-0.85 + k * 0.6, -2.75, 4.75 + k * 0.5), config.fdm_pick(0.31, 0.4)), config.fdm_pick(0.1, 0.25)))
    # honey jar
    jar = PchipInterpolator([0, 0.5, 1.4, 2.1, 2.5], [0.95, 1.25, 1.35, 1.0, 1.08])
    J = Local(L.p((0.55, -3.1, 0)), L.R)

    def pot(X, Y, Z):
        x, y, z = to_local(J, X, Y, Z)
        return smax((np.hypot(x, y) - jar(np.clip(z, 0, 2.5))) * 0.85, np.maximum(z - 2.5, -0.4 - z), 0.12)
    ops += [("add", Func(pot, J.c - np.array([1.6, 1.6, 0.4]), J.c + np.array([1.6, 1.6, 2.7])), 0.04), ("add", Torus(J.p((0, 0, 2.45)), UP, 1.02, config.fdm_pick(0.27, 0.36)), 0.05)]
    ops.append(("add", L.ell((0.62, -2.75, 2.75), (0.66, 0.7, 0.5)), 0.12))
    for a, z in ((-1.9, 1.2), (-0.7, 1.6)):
        o = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", J.cone(o * 1.05 + (0, 0, 2.45), o * 1.32 + (0, 0, z), 0.32, 0.42), 0.1))
    return ops


PRINTS = [((-3.6, -8.6), 62), ((-6.4, -7.7), 40), ((-6.6, -5.2), 14), ((-9.0, -3.7), 8), ((-7.6, -1.6), -8), ((-10.0, 0.0), -10)]  # position, heading (degrees left of +y)


def ground(R_top, seed):
    n1, n2 = Noise2(3.4, seed), Noise2(0.8, seed + 1)
    pits = []
    for (x, y), a in PRINTS:
        a = math.radians(a)
        fw, sd = np.array([-math.sin(a), math.cos(a)]), np.array([math.cos(a), math.sin(a)])
        c = np.array([x, y])
        pits.append((c, fw, sd, 0.9, 0.62))
        for t in (-0.85, -0.3, 0.3, 0.85):
            q = c + fw * (1.4 - 0.45 * abs(t)) + sd * t
            pits.append((q - fw * config.fdm_pick(0, 0.25), fw, sd, config.fdm_pick(0.23, 0.3), 0.33))

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        bare = np.full(x.shape, 9.0)
        h = 0.0
        for c, fw, sd, a, b in pits:
            u, v = (x - c[0]) * sd[0] + (y - c[1]) * sd[1], (x - c[0]) * fw[0] + (y - c[1]) * fw[1]
            e = np.sqrt((u / a) ** 2 + (v / b) ** 2)
            h = h - config.fdm_pick(0.4, 0.35) * np.clip((1.15 - e) / config.fdm_pick(0.4, 0.6), 0, 1)
            if a > 0.5:
                bare = np.minimum(bare, np.hypot(u, v - 0.4))
        rough = np.clip((bare - 1.4) / 0.8, 0.15, 1)
        top = H + TURF + 0.08 * n1(x, y) + 0.13 * rough * n2(x, y) + h
        top = top - 0.55 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.75 * (Z - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.2)), 0.0)]


def clover_ops(seed):
    """Clover: three-leaved sprigs in the turf and round flower heads on stems."""
    ops = []
    rng = np.random.default_rng(seed)
    for x, y, h in ((3.2, 5.6, 1.1), (5.4, 6.4, 1.3), (4.4, 8.2, 0.9), (1.2, 8.0, 1.2), (7.6, 4.2, 1.0), (9.3, 2.2, 1.2), (-0.8, 5.9, 0.8), (-1.6, 9.4, 1.0), (6.4, 7.1, 0.8), (-3.6, -5.2, 0.8)):
        p = V(x, y, TURF + 0.18 + 0.12 * h)
        a0 = rng.uniform(0, 6)
        ops.append(("add", Cone(V(x, y, -0.2), p - UP * 0.2, 0.55, 0.5), 0.1))
        for i in range(3):
            a = a0 + i * 2 * math.pi / 3
            o = np.array([math.cos(a), math.sin(a), 0])
            for s in (-1, 1):  # heart-shaped leaflet from two lobes
                b = a + s * 0.42
                q = p + np.array([math.cos(b), math.sin(b), 0]) * 0.95
                ops.append(("add", Ellipsoid(q - UP * 0.1, (0.78, 0.5, 0.4), rot_matrix(0, 0, math.degrees(b))), config.fdm_pick(0.05, 0.15)))
            if not config.FDM:
                ops.append(("sub", Cone(p + o * 0.3 + UP * 0.33, p + o * 1.6 + UP * 0.28, 0.1), 0.04))
    r = config.fdm_pick(0.45, 0.58)
    for x, y, h, lx in ((4.2, 6.9, 4.0, 0.5), (6.6, 5.6, 3.1, 0.4), (2.2, 7.0, 3.0, -0.6), (8.9, 3.6, 2.8, 0.3), (-0.2, 9.0, 3.4, -0.4)):
        t = V(x + lx, y + 0.2, h)
        ops.append(("add", Tube(spline([V(x, y, -0.2), V(x + 0.1 * lx, y, h * 0.5), t], 5), [r] * 11), 0.12))
        ops.append(("add", Ellipsoid(t, (0.95, 0.95, 0.85)), 0.1))
        nf, rf = config.fdm_pick(34, 16), config.fdm_pick(0.27, 0.42)
        for i in range(nf):  # florets
            z = 1 - 2 * (i + 0.5) / nf
            n = np.array([math.sqrt(1 - z * z) * math.cos(2.4 * i), math.sqrt(1 - z * z) * math.sin(2.4 * i), z])
            ops.append(("add", Sphere(t + n * config.fdm_pick(0.8, 0.68) + UP * 0.03, rf), 0.05))
    return ops


def build(seed=1760):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 23.0), config.vox(0.115))
    legs(f)
    clothes(f)
    arms(f)
    veil(f)
    head(f)
    comb(f)
    smoker(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    g = field_from_ops(ground(R_top, seed) + clover_ops(seed) + lid_ops() + hive_ops() + cub_ops(), config.vox(0.115), pad=0.6)
    hive_bees(g)
    bees_on(g, [(CUB.p((0, -0.4, 6.0)), CUB.R @ _n((0.15, -0.35, 1.0)), CUB.R @ np.array([0.3, -1.0, 0]), 0.95)])
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    base = bevel_base(META["diam"])
    out = base + g.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beekeeper.py",
#  "items": [
#   {"id": "detail:beekeeper", "name": "Beekeeper", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/beekeeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["barefoot", "bear cub", "bees", "clover", "log hive", "long gloves", "side whiskers", "straw hat", "veil"],
#     "gear": ["bee smoker", "honey jar", "honeycomb"],
#     "pose": ["lifting a dripping honeycomb out of a hive, smoker in the other hand"],
#     "race": ["halfling"],
#     "role": ["beekeeper"]}}
#  ]}
# ///
