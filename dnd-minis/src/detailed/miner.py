"""Miner (#1699), Medium NPC, 25 mm base: a dwarf at the top of the swing, the ore already showing in the face.

- Pose: feet braced wide, belly out, both arms overhead; the pick lies back over the right shoulder, eyes on the vein.
- Dress: padded cap with a lit candle on its brim, rolled sleeves, belted tunic, knee pads, hobnailed boots; the beard is
  tucked into the belt.
- Gear: pickaxe, hammer and wedge in the belt, a rope coil slung across the body.
- Base: broken rock with a raised vein of ore crystals, a length of rail on sleepers, a basket of ore, a caged canary.

No Miner in the SRD: hit points of the Commoner, the stand-in named in the issue.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix
from detailed.beacon_keeper import _cyl, _ring
from detailed.canine import _n
from detailed.figkit import V, basis, finish, grip, ground
from detailed.loft import Loft, cord, lock

META = {"name": "Miner", "diam": 25.0, "size": "M", "height": 22.0, "color": (164, 142, 118)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "miner",
        "weapons": ["pickaxe"], "gear": ["pickaxe", "hammer", "wedge", "rope coil", "candle"], "armor": "none",
        "features": ["beard tucked into the belt", "padded cap", "knee pads", "ore vein", "mine rail",
                     "ore basket", "caged canary"],
        "pose": "pickaxe swung overhead in both hands, feet braced wide"}
INFO = {}
BELT = 9.0


def _head(f, K, rng):
    """Broad dwarf face with a bulbous nose, cheeks pushed up by the effort, teeth clenched in the beard."""
    E = K.ell
    f.add(E((0, 0.3, 0.4), (2.3, 2.3, 2.3)), k=0.4)
    f.add(E((0, -0.7, -1.2), (1.8, 1.5, 1.3)), k=0.5)
    for x in (-1, 1):
        f.add(E((x * 1.25, -1.5, -0.35), (0.8, 0.7, 0.6)), k=0.25)
        f.sub(E((x * 0.95, -2.2, 0.45), (0.6, 0.5, 0.36)), k=0.12)
        f.add(K.sphere((x * 0.9, -1.8, 0.42), 0.46), k=0.02)
        f.add(cord([K.p(p) for p in ((x * 0.3, -2.4, 0.75), (x * 0.95, -2.4, 1.15), (x * 1.75, -1.75, 0.95))], V(0.34, 0.42, 0.28) * K.s), k=0.08)
        f.add(cord([K.p(p) for p in ((x * 0.5, -2.1, 0.12), (x * 0.95, -2.1, 0.0), (x * 1.4, -1.75, 0.16))], V(0.14, 0.18, 0.14) * K.s), k=0.08)
        f.add(E((x * 2.3, 0.2, -0.1), (0.42, 0.65, 0.9)), k=0.12)
    f.add(K.cone((0, -2.1, 0.6), (0, -2.85, -0.25), 0.4, 0.68), k=0.15)
    for x in (-1, 1):
        f.add(E((x * 0.55, -2.45, -0.4), (0.4, 0.42, 0.34)), k=0.1)


def _beard(f, K, rng):
    """Locks from the cheeks and the chin running down over the belly and in behind the belt."""
    chin = K.p((0, -1.7, -1.5))
    f.add(Loft([(*chin, 1.5, 0.5, 1.0), (chin[0] * 0.6, -3.0, 13.6, 1.7, 0.4, 1.0), (0, -3.6, 11.4, 1.3, 0.35, 0.9), (0, -3.6, BELT, 0.7, 0.3, 0.8)], V(0, -1, 0), n=12), k=0.2)
    for row, (n, w) in enumerate(((7, 0.55), (6, 0.55), (5, 0.5))):
        for u in np.linspace(-1, 1, n):
            a = u * (1.25 - 0.25 * row)
            p = K.p((1.75 * math.sin(a), 0.3 - 2.1 * math.cos(a), -1.0 - 0.45 * row + 0.8 * u * u))
            e = V(u * (0.75 - 0.1 * row), -4.15 - 0.1 * row + 0.5 * u * u, BELT + 0.1 + 0.6 * u * u)
            m = (p + e) / 2 + V(u * 1.1, -1.1 - 0.3 * row, 0)
            rows = []
            for t in np.linspace(0, 1, 8):
                q = p * (1 - t) ** 2 + 2 * m * t * (1 - t) + e * t * t + V(0.28 * math.sin(7 * t + 2.3 * row + 3 * u), 0, 0)
                rows.append((*q, 0.45, w * (1.05 - 0.4 * t), w * (1.05 - 0.4 * t)))
            f.add(Loft(rows, V(1, 0, 0), n=12, blade=True, strand=config.fdm_pick(0.17, 0.0)), k=0.1)
    for x in (-1, 1):
        f.add(lock(K.p((x * 0.15, -2.45, -0.9)), K.R @ _n(V(x, -0.25, -0.25)), 2.5, 0.55, K.R @ V(0.3 * x, 0, 1), K.R @ V(x * 0.5, 0.3, -0.7), t=0.45, wob=0.05), k=0.1)


def _cap(f, K):
    """Padded cap: stitched rolls over the crown, a stiff brim and a candle stuck on it with clay."""
    fp = config.fdm_pick
    M = Local(K.p((0, 0.3, 1.35)), K.R @ rot_matrix(-6, 0, 0), K.s)
    f.add(M.ell((0, 0, 0), (2.55, 2.6, 2.0)), k=0.04)
    for i in range(8):
        a = math.pi * (i + 0.5) / 4
        f.sub(cord([M.p((2.6 * math.sin(b) * math.cos(a), 2.65 * math.sin(b) * math.sin(a), 2.05 * math.cos(b))) for b in np.linspace(0.3, 1.45, 6)], [fp(0.16, 0.13)] * 6), k=0.12)
    f.add(M.sphere((0, 0, 2.0), 0.45), k=0.1)
    f.add(_ring(M, 0.0, 2.55, 0.42), k=0.05)
    f.add(M.ell((0, -1.9, -0.05), (2.1, 1.8, fp(0.36, 0.5))), k=0.08)
    f.add(M.ell((0, -2.85, 0.35), (0.95, 0.75, 0.5)), k=0.15)
    C = Local(M.p((0, -2.85, 0.4)), np.eye(3), K.s)
    f.add(_cyl(C, 0, 2.0, 0.62), k=0.08)
    f.add(cord([C.p((0.55, -0.2, 2.0)), C.p((0.66, -0.25, 1.1))], [0.24, 0.32]), k=0.06)
    f.add(Loft([(*C.p((0, 0, 1.9)), 0.35, 0.35, 0.35), (*C.p((0, 0, 2.5)), 0.58, 0.58, 0.58), (*C.p((0.05, 0.1, 3.2)), 0.38, 0.38, 0.38), (*C.p((0.1, 0.25, 3.8)), fp(0.24, 0.42), fp(0.24, 0.42), fp(0.24, 0.42))], V(1, 0, 0), n=12, cap=1.0), k=0.05)
    INFO["top"] = float(M.p((0, 0, 2.4))[2])


def _boot(f, an, yaw):
    S = Local(V(an[0], an[1], 0.4), rot_matrix(0, 0, yaw))
    f.add(S.ell((0, -1.5, 0.95), (1.5, 2.2, 1.15)), k=0.4)
    f.add(S.ell((0, 0.4, 0.9), (1.35, 1.35, 1.3)), k=0.4)
    f.add(S.box((0, -1.2, 0.1), (1.5, 2.65, 0.36), 0.32), k=0.05)
    f.add(S.box((0, 0.8, 0.25), (1.3, 0.9, 0.5), 0.2), k=0.05)
    f.add(_ring(Local(V(an[0], an[1], 3.1), np.eye(3)), 0, 1.45, 0.42), k=0.12)
    for z, y in ((1.75, -1.35), (2.2, -0.75)):
        f.add(cord([S.p((-0.9, y + 0.25, z - 0.35)), S.p((0, y - 0.1, z)), S.p((0.9, y + 0.25, z - 0.35))], [config.fdm_pick(0.25, 0.32)] * 3), k=0.06)


def _pick(f, g1, d):
    """Pickaxe: haft along d through the grip g1, forged head with a point and a chisel end, langets and a wedge."""
    fp = config.fdm_pick
    up = _n(V(0.1, -0.55, 0.83) - d * float(V(0.1, -0.55, 0.83) @ d))
    e = g1 + d * 9.4
    f.add(cord([g1 - d * 2.0, g1 + d * 2.0, g1 + d * 6, e + d * 0.9], [0.72, 0.58, 0.6, 0.74]), k=0.05)
    f.add(Sphere(g1 - d * 2.1, 0.82), k=0.15)
    sd = np.cross(d, up)
    f.add(Loft([(*(e + up * 5.0 - d * 1.7), 0.36, 0.36, 0.36), (*(e + up * 3.0 - d * 0.55), 0.62, 0.66, 0.66), (*(e + up * 1.1), 0.82, 0.85, 0.85), (*e, 1.05, 1.0, 1.0),
                (*(e - up * 1.1), 0.82, 0.85, 0.85), (*(e - up * 2.8 - d * 0.5), 0.8, 0.6, 0.6), (*(e - up * 4.2 - d * 1.3), 1.05, fp(0.34, 0.5), fp(0.34, 0.5))], d, n=22), k=0.05)
    f.add(Box(e - d * 0.2, (1.05, 1.15, 1.15), 0.25, np.stack([sd, up, d], 1)), k=0.1)
    f.add(Box(e + d * 1.1, (0.28, 0.6, 0.35), 0.1, np.stack([sd, up, d], 1)), k=0.03)


def _rock(f, rng, seed):
    """Broken face at his right front: tilted slabs, with a band of ore crystals standing out of it."""
    n = Noise3(1.7, seed)
    for x, y, z, ex, ey, ez, ax, ay, az in ((-7.2, -5.6, 1.6, 3.4, 3.0, 2.6, 8, -10, 25), (-7.8, -4.2, 4.6, 2.5, 2.4, 2.4, -6, 14, -12), (-4.4, -8.2, 1.2, 2.6, 2.2, 1.9, 12, 8, -20),
                                            (-8.6, -2.6, 2.0, 2.2, 2.8, 2.5, 5, -8, 8), (-7.0, -5.6, 6.6, 1.7, 1.5, 1.7, 14, -10, 34), (-2.0, -9.2, 0.6, 1.5, 1.3, 1.1, 20, 5, 30)):
        b = Box(V(x, y, z), V(ex, ey, ez), 0.3, rot_matrix(ax, ay, az))
        lo, hi = b.bbox()
        f.add(Func(lambda X, Y, Z, b=b: b(X, Y, Z) + 0.32 * n(*np.broadcast_arrays(X, Y, Z)), lo - 0.4, hi + 0.4), k=0.12)
    line = [V(-2.6, -8.9, 1.2), V(-3.9, -7.6, 2.4), V(-4.8, -6.6, 3.6), V(-5.4, -5.4, 5.0), V(-6.0, -5.0, 6.6), V(-6.6, -4.9, 8.0)]
    o = V(-8.6, -5.0, 0.5)
    for i in range(24):                                                                 # crystals along the vein
        t = i / 23 * (len(line) - 1)
        j = min(int(t), len(line) - 2)
        p = line[j] + (line[j + 1] - line[j]) * (t - j) + rng.uniform(-0.6, 0.6, 3)
        q = f.surface_point(V(p[0] - 2.2, p[1] + 1.6, p[2] - 0.2), V(0.75, -0.6, 0.15), t_max=6)
        if q is None:
            continue
        d = _n(V(0.7, -0.6, 0.35) + rng.uniform(-0.45, 0.45, 3))
        r = rng.uniform(0.5, 0.78)
        f.add(Box(q + d * 0.2, (r, r * 0.9, r * 1.35), 0.08, basis(d, rng.uniform(-1, 1, 3))), k=0.03)
    return o


def _lump(f, c, r, rng):
    f.add(Box(c, V(r, r * 0.85, r * 0.8), 0.2, rot_matrix(*rng.uniform(-60, 60, 3))), k=0.05)


def _basket(f, c, rng):
    """Woven back basket heaped with ore."""
    K = Local(c, np.eye(3))
    amp = config.fdm_pick(0.16, 0.1)

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        a, t = np.arctan2(y, x), np.clip(z / 4.4, 0, 1)
        row = np.floor(z / 0.88)
        weave = amp * np.cos(12 * a + math.pi * (row % 2)) * np.abs(np.sin(math.pi * z / 0.88))
        return np.maximum((np.hypot(x, y) - (1.9 + 0.65 * t + weave)) * 0.85, np.abs(z - 2.2) - 2.2)
    f.add(Func(fn, c - V(3, 3, 0.2), c + V(3, 3, 4.6)), k=0.05)
    f.add(_ring(K, 4.35, 2.5, 0.42, twist=9, amp=config.fdm_pick(0.09, 0.0)), k=0.05)
    for x, y, z, r in ((0, 0, 4.9, 1.1), (1.2, 0.5, 4.6, 0.9), (-1.2, 0.4, 4.7, 0.95), (0.3, -1.3, 4.6, 0.9), (0.2, 1.3, 4.6, 0.85), (0.2, 0.1, 5.9, 0.8)):
        _lump(f, c + V(x, y, z), r, rng)


def _cage(f, c):
    """Wire cage with a canary on its floor."""
    fp = config.fdm_pick
    K, r = Local(c, np.eye(3)), fp(0.32, 0.5)
    n, R = fp(9, 6), 2.15
    f.add(_cyl(K, 0, 0.8, R + 0.35), k=0.05)
    f.add(_ring(K, 3.6, R, r), k=0.05)
    for i in range(n):
        a = 2 * math.pi * (i + 0.5) / n - math.pi / 2
        d = V(math.cos(a), math.sin(a), 0)
        f.add(cord([K.p(d * R + V(0, 0, 0.5)), K.p(d * R + V(0, 0, 3.6)), K.p(d * R * 0.75 + V(0, 0, 4.9)), K.p(V(0, 0, 5.6))], [r] * 4), k=0.05)
    f.add(K.sphere((0, 0, 5.6), 0.55), k=0.1)
    B = Local(K.p((0, 0, 6.4)), rot_matrix(90, 0, 0))
    f.add(_ring(B, 0, 0.7, fp(0.28, 0.42)), k=0.05)
    f.add(K.ell((0, 0.1, 1.55), (0.85, 1.2, 0.9), rot_matrix(-25, 0, 0)), k=0.1)
    f.add(K.sphere((0, -0.65, 2.55), 0.68), k=0.2)
    f.add(K.cone((0, -1.2, 2.5), (0, -1.65, 2.4), 0.32, fp(0.2, 0.42)), k=0.05)
    f.add(K.cone((0, 0.9, 1.3), (0, 1.75, 0.9), 0.5, fp(0.3, 0.45)), k=0.1)


def _rail(f):
    """Two sleepers and a short length of rail leading off the base."""
    M = Local(V(5.0, -8.0, 0.2), rot_matrix(0, 0, 118))
    for y in (-1.9, 1.5):
        f.add(M.box((0, y, 0.25), (3.7, 0.75, 0.5), 0.12), k=0.05)
    for x in (-1.9, 1.9):
        f.add(M.box((x, 0, 0.95), (0.62, 3.9, 0.3), 0.1), k=0.04)
        f.add(M.box((x, 0, 1.35), (0.36, 3.9, 0.5), 0.1), k=0.04)
        f.add(M.box((x, 0, 1.85), (0.55, 3.9, 0.32), 0.14), k=0.04)
        for y in (-1.9, 1.5):
            for e in (-0.95, 0.95):
                f.add(M.box((x + e, y, 0.85), (0.3, 0.34, 0.3), 0.08), k=0.03)


def build(seed=1699):
    INFO.clear()
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    R_b, _H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 34.0), config.vox(0.092))
    # ---- legs, knee pads, boots
    for hp, kn, an, yaw in ((V(-2.0, 1.2, 7.8), V(-4.0, 0.2, 5.3), V(-4.3, 2.6, 1.9), -30), (V(2.0, 0.6, 7.8), V(3.9, -2.2, 5.2), V(4.1, -1.2, 1.9), 24)):
        f.add(Cone(hp, kn, 2.1, 1.75), k=0.3)
        f.add(Cone(kn, an, 1.7, 1.4), k=0.3)
        fw = _n(V(math.sin(math.radians(yaw)), -math.cos(math.radians(yaw)), 0.25))
        P = Local(kn + fw * 1.05, basis(fw))
        f.add(P.ell((0, 0, 0), (1.45, 1.55, 0.95)), k=0.04)
        f.sub(_ring(P, 0.5, 0.85, fp(0.16, 0.12)), k=0.08)
        f.add(_ring(Local(kn + V(0, 0, 0.1), np.eye(3)), 0, 1.62, 0.36), k=0.06)
        _boot(f, an, yaw)
    # ---- trunk, belly pushed out by the swing
    f.add(Loft([(0, 0.9, 6.2, 3.7, 3.0, 2.8), (0, 0.6, 8.0, 4.2, 3.8, 3.3), (0, 0.5, 10.2, 4.4, 4.2, 3.4), (0, 1.0, 12.6, 4.5, 3.6, 3.2), (0, 1.5, 14.6, 4.2, 2.8, 2.7), (0, 1.5, 16.0, 2.4, 2.0, 2.0)], V(0, -1, 0), n=24), k=0.2)
    f.add(Loft([(0, 0.6, 9.2, 4.2, 3.9, 3.4), (0, 0.6, 7.2, 4.5, 4.1, 3.7), (0, 0.6, 5.2, 4.7, 4.2, 3.9)], V(0, -1, 0), n=12, cap=0.1), k=0.1)
    f.sub(Ellipsoid(V(0, 0.8, 4.7), (3.1, 2.7, 0.9)), k=0.3)
    X, Y, Z = f.grid()                                                                  # creases of the shirt, folds of the tunic skirt
    near = (np.abs(f.d) < 0.9) & (Z > 5.0)
    P = [np.broadcast_to(A, f.d.shape)[near] for A in (X, Y, Z)]
    a = np.arctan2(P[1] - 0.8, P[0])
    f.d[near] -= (fp(0.24, 0.16) * np.cos(10 * a) * np.clip((BELT - P[2]) / 2.5, 0, 1) + fp(0.17, 0.1) * Noise3(1.6, seed)(P[0] * 0.6, P[1] * 0.6, P[2] * 1.2) * (P[2] > BELT)).astype(np.float32)
    c = V(0, 0.6, BELT)
    f.add(Func(lambda X, Y, Z: np.maximum((np.hypot(X / 4.62, (Y - 0.6) / 4.25) - 1) * 4.2, np.abs(Z - BELT) - 0.72) * 0.9, c - V(5, 4.8, 1), c + V(5, 4.8, 1)), k=0.05)
    f.add(Box(V(0, -3.8, BELT), (1.35, 0.4, 1.0), 0.15), k=0.03)
    # ---- rope coil from the left shoulder to the right hip, three turns
    for j in (-1, 0, 1):
        pts, o = [], V(0, 1.0, 12.9)
        ax = _n(V(0.72, 0, 0.7))
        w = _n(np.cross(ax, (0, 1, 0)))
        for t in np.linspace(0, 2 * math.pi, 17):
            d = V(0, -1, 0) * math.cos(t) + w * math.sin(t)
            q = f.surface_point(o + _n(np.cross(w, (0, 1, 0))) * j * 0.85, d, t_max=8)
            if q is not None:
                pts.append(q + d * 0.12)
        if len(pts) > 6:
            f.add(cord(pts, [0.46] * len(pts)), k=0.03)
    # ---- head, beard, cap
    K = Local(V(-0.2, -0.2, 17.9), rot_matrix(0, 0, -24) @ rot_matrix(6, 0, 0), 1.0)
    f.add(Cone(V(0, 1.2, 15.0), V(-0.1, 0.4, 17.2), 2.0, 1.8), k=0.4)
    _head(f, K, rng)
    _beard(f, K, rng)
    _cap(f, K)
    # ---- arms and pick
    d = _n(V(-0.45, 0.75, 0.5))
    g1 = V(1.0, -0.8, 25.4)
    g2 = g1 + d * 3.1
    _pick(f, g1, d)
    for sh, el, g, bk, th, tn in ((V(3.9, 1.4, 14.4), V(6.6, 0.2, 19.6), g1, V(1.0, 0.1, -0.7), 1, -1), (V(-3.9, 1.6, 14.4), V(-6.6, 1.6, 20.0), g2, V(-0.75, -0.2, -0.75), 1, 1)):
        wr = grip(f, g, d, bk, 0.6, 0.78, thumb=th, turn=tn)
        ax = _n(wr - el)
        f.add(Sphere(sh, 2.15), k=0.7)
        f.add(Cone(sh, el, 2.0, 1.55), k=0.4)
        f.add(Cone(el, el + ax * 2.4, 1.5, 1.45), k=0.25)
        f.add(Cone(el + ax * 2.0, wr, 1.35, 0.85), k=0.2)
        up = _n(el - sh)
        for j in range(4):                                                              # creases of the sleeve
            f.sub(_ring(Local(sh + up * (1.7 + 0.95 * j), basis(up + V(0.3 * (-1) ** j, 0.35, 0))), 0, 1.98 - 0.09 * j, 0.24), k=0.25)
        f.add(_ring(Local(el + ax * 1.9, basis(ax)), 0, 1.35, 0.42), k=0.06)             # rolled sleeve
        f.add(_ring(Local(el + ax * 1.2, basis(ax)), 0, 1.35, 0.36), k=0.1)
    # ---- hammer and wedge in the belt on his left
    f.add(cord([V(4.7, -0.4, 5.0), V(4.9, -0.6, 8.0), V(4.9, -0.7, 10.6)], [0.52, 0.52, 0.55]), k=0.08)
    f.add(Box(V(5.0, -0.7, 11.0), (0.85, 1.7, 0.85), 0.2), k=0.05)
    f.add(Loft([(3.6, -3.2, 10.7, 0.75, 0.45, 0.6), (3.8, -3.4, 8.6, 0.65, 0.42, 0.6), (3.9, -3.5, 6.8, 0.5, 0.3, 0.5)], V(0.6, -0.8, 0), n=8), k=0.05)
    # ---- base
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    n1, n2 = Noise2(3.0, seed), Noise2(0.9, seed + 1)
    ground(g, R_top, lambda X, Y: 0.4 + 0.3 * n1(X, Y) + 0.14 * n2(X, Y))
    _rock(g, rng, seed)
    _rail(g)
    _basket(g, V(-6.6, 7.2, 0.0), rng)
    g.add(Box(V(7.0, 6.2, 1.2), (2.9, 2.7, 1.6), 0.3, rot_matrix(4, -5, 20)), k=0.05)
    _cage(g, V(7.0, 6.2, 2.6))
    for x, y, r in ((0.2, -7.2, 0.75), (-0.6, -5.6, 0.5), (1.0, 8.8, 0.8), (-1.2, 9.6, 0.55), (0.4, -10, 0.6), (9.8, 1.0, 0.7), (-10.4, 2.2, 0.75)):
        _lump(g, V(x, y, 0.45), r, rng)
    f.d = np.minimum(f.d, g.d)
    return finish(f, META["diam"], INFO)


def measure_height(m):
    """Top of the cap above the base top (candle and pickaxe excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/miner.py",
#  "items": [
#   {"id": "detail:miner", "name": "Miner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/miner.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "mountain", "underdark"],
#     "features": ["beard tucked into the belt", "caged canary", "knee pads", "mine rail", "ore basket", "ore vein", "padded cap"],
#     "gear": ["candle", "hammer", "pickaxe", "rope coil", "wedge"],
#     "pose": ["pickaxe swung overhead in both hands, feet braced wide"],
#     "race": ["dwarf"],
#     "role": ["miner"],
#     "weapons": ["pickaxe"]}}
#  ]}
# ///
