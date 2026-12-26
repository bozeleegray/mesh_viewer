"""Normal Squirrel, Tiny, 25 mm base: a perfectly ordinary garden squirrel, sitting on the wreck of a bird feeder it was never supposed to reach, hugging an acorn. Everything the homeowner has tried so far lies around it in pieces.

Built here:
- Squirrel: a round, pear-shaped body with a big head cocked to one side, stuffed cheeks, large shining eyes, two
  front teeth and tufted ears; both hands round the acorn, long hind feet on the roof; a plume of a tail in an S up
  the back with a curled tip, combed into locks that run outward from its middle.
- Bird feeder: a little gabled house with shingled roof, off its post and spilling seed from the hatch.
- What did not work: a sword broken across the blade and an arrow snapped in two.

Base (earth): lawn with grass tufts, spilled seed and two more acorns.

Comic outlier, no published statistics: hit points, armor class, challenge rating and bite are those of the SRD 5.1
Weasel; the immunities and resistances are the joke and stand in dnd/other_stat_blocks.json.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.undead import Tube
from detailed.young_dragon import arclen, catmull

META = {"name": "Normal Squirrel", "diam": 25.0, "size": "S", "height": 22.0, "color": (158, 104, 66)}
TAGS = {"category": "monster", "race": "squirrel", "creature_type": "beast", "role": "garden pest",
        "weapons": ["bite"], "gear": ["acorn"], "armor": "none",
        "features": ["squirrel", "bushy tail", "ear tufts", "stuffed cheeks", "acorn", "bird feeder", "broken sword",
                     "snapped arrow"],
        "pose": "sitting on a wrecked bird feeder hugging an acorn"}
HEAD_TOP = None

UP = np.array([0.0, 0.0, 1.0])


# ------------------------------------------------------------------ bird feeder
def feeder(f, H):
    """Gabled feeder: tray, box with a hatch in front, shingled roof; it has come down a little askew."""
    L = Local((0.0, 0.0, H), rot_matrix(rz=-9.0))
    p = config.fdm_pick
    f.add(L.box((0, 0, 0.35), (6.3, 4.6, 0.75), 0.15), 0.0)  # tray
    R, c, s = L.R, math.cos(math.atan2(3.1, 5.4)), math.sin(math.atan2(3.1, 5.4))

    def roof(X, Y, Z):
        dx, dy, z = X - L.c[0], Y - L.c[1], Z - L.c[2]
        x = R[0, 0] * dx + R[1, 0] * dy
        y = R[0, 1] * dx + R[1, 1] * dy
        n = (z - 5.6) * c + np.abs(y) * s  # height above the slope
        t = np.abs(y) * c - (z - 5.6) * s  # distance down the slope from the ridge
        row = np.floor(t / 1.55)
        u = t / 1.55 - row
        lap = 0.32 * np.minimum(u / 0.86, (1 - u) / 0.14)  # each course stands proud at its lower edge
        gap = np.abs((x / 1.75 + 0.5 * (row % 2)) % 1.0 - 0.5) * 1.75
        slot = 0.22 * np.clip(1.0 - gap / p(0.2, 0.3), 0, 1)
        d = np.maximum(n - lap + slot, -(n + p(1.15, 1.6)))
        d = np.maximum(d, t - 6.15)
        d = np.maximum(d, np.abs(x) - 6.7)
        wall = np.maximum(np.maximum(np.abs(x) - 5.3, np.abs(y) - 3.4), np.maximum(n + 0.6, 0.2 - z))
        hatch = np.maximum(np.maximum(np.abs(x) - 2.4, np.abs(z - 1.9) - 0.9), y + 2.8)
        return np.minimum(d, np.maximum(wall, -hatch)) * 0.9

    f.add(Func(roof, (-8, -8, H), (8, 8, H + 6.4)), 0.0)
    f.add(L.cone((-6.7, 0, 5.45), (6.7, 0, 5.45), 0.55), 0.05)  # ridge pole


def roof_z(x, y):
    """Height of the shingles above the base top at (x, y)."""
    a = math.radians(-9.0)
    return 5.75 - abs(-math.sin(a) * x + math.cos(a) * y) * 3.1 / 5.4


class Blade(Func):
    """Sword blade from a to b: lens-shaped section `w` wide and `t` thick; the last `tip` mm run to a point."""

    def __init__(self, a, b, w, t, tip=0.0):
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = _n(b - a)
        side = _n(np.cross(UP, d))
        nn = np.cross(d, side)
        ln = float(np.linalg.norm(b - a))

        def fn(X, Y, Z):
            p = [X - a[0], Y - a[1], Z - a[2]]
            u, v, n = (sum(e[i] * p[i] for i in range(3)) for e in (d, side, nn))
            hw = w / 2 * (np.clip((ln - u) / tip, config.fdm_pick(0.0, 0.55), 1.0) if tip else 1.0)
            roof = np.abs(n) - np.maximum(t / 2 * (1.0 - config.fdm_pick(0.62, 0.35) * np.abs(v) / (w / 2)), 0.05)
            return np.maximum(np.maximum(np.abs(v) - hw, roof * 0.85), np.maximum(-u, u - ln))

        m = max(w, t)
        super().__init__(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def lawn(f, H, seed):
    """Broken weapons, spilled seed, acorns."""
    rf = config.r_feature
    # seed pouring out of the hatch and scattered over the grass
    rng = np.random.default_rng(seed + 3)
    n = config.fdm_pick(46, 26)
    for i in range(n):
        a = rng.normal(0.0, 0.5)
        r = 4.7 + abs(rng.normal(0, 1.9))
        x, y = r * math.sin(a) - 0.7, -r * math.cos(a)
        if math.hypot(x, y) > 10.6:
            continue
        z = H + 0.35 + 0.8 * max(0.0, 1.0 - (r - 4.7) / 1.8)
        t = rng.uniform(0, math.pi)
        u = np.array([math.cos(t), math.sin(t), rng.uniform(-0.2, 0.3)])
        c = np.array([x, y, z])
        f.add(Cone(c - u * 0.3, c + u * 0.4, rf(0.36), rf(0.2)), 0.06)
    f.add(Ellipsoid((-0.7, -4.9, H + 0.3), (2.5, 1.5, 0.85)), 0.2)
    # sword, snapped across the blade: hilt end and point end
    t = config.fdm_pick(1.15, 1.6)
    d = _n(np.array([0.22, 1.0, 0.0]))
    sd = np.cross(UP, d)
    o = np.array([7.2, -5.6, H + 0.85])
    f.add(Blade(o, o + d * 5.6, 2.0, t), 0.0)
    e = o + d * 5.7
    f.sub(Box(e + sd * 0.75, (1.0, 0.55, 1.5), 0.0, rot_matrix(rz=30)), 0.0)  # ragged break
    f.sub(Box(e - sd * 0.75, (1.0, 0.35, 1.5), 0.0, rot_matrix(rz=-50)), 0.0)
    f.add(Tube([o - sd * 2.0 + d * 0.35, o, o + sd * 2.0 + d * 0.35], [config.fdm_pick(0.5, 0.6)] * 3), 0.08)  # guard
    f.add(Cone(o, o - d * 2.0, rf(0.45), rf(0.45)), 0.05)
    for u in (0.75, 1.3, 1.85):  # wire on the grip
        f.add(Cone(o - d * u - sd * 0.12, o - d * u + sd * 0.12, 0.52, 0.52), 0.05)
    f.add(Sphere(o - d * 2.5, 0.78), 0.05)
    o = np.array([9.3, 1.6, H + 0.75])
    f.add(Blade(o, o + _n(np.array([-0.38, 1.0, 0.08])) * 5.4, 2.0, t, tip=2.2), 0.0)
    f.sub(Box(o + np.array([0.7, -0.1, 0]), (1.0, 0.5, 1.5), 0.0, rot_matrix(rz=48)), 0.0)
    # arrow, snapped in the middle
    r = config.fdm_pick(0.36, 0.6)
    a0, a1 = np.array([-9.4, -3.2, H + 0.6]), np.array([-6.0, -6.9, H + 0.6])
    b0, b1 = np.array([-5.3, -7.6, H + 0.8]), np.array([-1.3, -9.6, H + 0.55])
    f.add(Cone(a0, a1, r, r), 0.0)
    f.add(Cone(a1, a1 + np.array([0.35, 0.1, 0.35]), r * 0.9, rf(0.15)), 0.0)
    f.add(Cone(b0, b1, r, r), 0.0)
    da, db = _n(a1 - a0), _n(b1 - b0)
    for w in (np.cross(UP, da), UP, -np.cross(UP, da)):  # fletching
        f.add(FlatCone(a0 + w * 0.35 + da * 0.2, a0 + w * 0.3 + da * 2.0, 0.65, 0.35, config.fdm_pick(0.6, 1.0),
                       side=w, rr=0.15), 0.04)
    f.add(FlatCone(b1, b1 + db * 1.9, 1.15, rf(0.2), config.fdm_pick(0.7, 1.05), side=np.cross(UP, db), rr=0.2), 0.04)
    # grass
    for x, y in ((-9.6, -0.3), (10.2, 0.2), (4.0, -9.0), (-5.0, 8.4), (6.0, 8.2), (1.6, 9.8)):
        for j in range(config.fdm_pick(6, 3)):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.1, 0.6)
            u = np.array([math.cos(a), math.sin(a), 0.0])
            c = np.array([x, y, H - 0.2]) + u * r
            f.add(Cone(c, c + u * rng.uniform(0.3, 0.8) + UP * rng.uniform(1.4, 2.2), config.fdm_pick(0.45, 0.65), config.fdm_pick(0.34, 0.6)), 0.08)
    for x, y, a in ((-8.6, 2.6, 40), (-7.6, 5.6, 170)):
        acorn(f, np.array([x, y, H + 0.85]), rot_matrix(rx=78, rz=a), 0.62)


def acorn(f, c, R, s):
    """Acorn, point down in its frame, with a knobbled cap."""
    L = Local(c, R, s)
    nut = OpList()
    nut.add(L.ell((0, 0, -0.2), (1.55, 1.55, 1.95)))
    nut.add(L.cone((0, 0, -1.9), (0, 0, -2.35), 0.4, 0.22), 0.25)
    for op, q, k in nut.ops:
        f.apply(q, op, k)
    M = L.R

    def cap(X, Y, Z):
        d = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        x, y, z = (sum(M[j, i] * d[j] for j in range(3)) / s for i in range(3))
        z0 = z - 0.55
        r = np.sqrt((x / 1.9) ** 2 + (y / 1.9) ** 2 + (z0 / 1.35) ** 2)
        th = np.arctan2(y, x)
        ring = np.floor(z0 / 0.42)
        knob = 0.09 * np.cos(th * 11 + math.pi * (ring % 2)) * np.abs(np.sin(math.pi * z0 / 0.42))
        return np.maximum((r - 1.0) * 1.35 - knob, -z0) * s * 0.9

    m = 2.2 * s
    f.add(Func(cap, L.c - m, L.c + m), 0.03)
    f.add(L.cone((0, 0, 1.7), (0.25, 0, 2.35), max(0.3, config.r_feature(0.3) / s), max(0.3, config.r_feature(0.3) / s)), 0.08)


# ------------------------------------------------------------------ squirrel
def tail(H):
    """The plume: a flattened sweep up the back, combed into locks that run outward and up from its middle."""
    Q = catmull(np.array([(0.0, 2.6, 6.6), (0.3, 5.0, 6.4), (0.8, 6.5, 8.6), (1.1, 6.5, 12.0), (1.0, 5.9, 15.4),
                          (0.8, 6.2, 18.4), (0.7, 7.8, 20.4), (0.6, 9.3, 19.6), (0.6, 9.3, 18.0)]) + UP * H, 12)
    widths = (1.3, 2.4, 3.4, 4.1, 4.3, 4.1, 3.5, 2.5, 1.3)
    s = arclen(Q)
    si = np.linspace(0, s[-1], 2500)
    P = np.stack([np.interp(si, s, Q[:, k]) for k in range(3)], 1)
    w = np.interp(si / s[-1], np.linspace(0, 1, len(widths)), widths)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    A = np.array([1.0, 0, 0]) - T * T[:, :1]
    A /= np.linalg.norm(A, axis=1)[:, None]
    B = np.cross(T, A)
    tree = cKDTree(P)
    pitch, depth = config.fdm_pick((1.15, 0.2), (1.7, 0.24))

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = tree.query(q)
        rel = q - P[i]
        a, b, t = (rel * A[i]).sum(1), (rel * B[i]).sum(1), (rel * T[i]).sum(1)
        h = 0.56 * w[i]
        e = np.abs(a) / w[i]
        # locks: a herringbone, steep in the middle and leaning out toward the edges
        u = (si[i] - 0.95 * np.sqrt(a * a + 0.25) + 0.25 * np.sin(si[i] * 1.7 + np.sign(a))) / pitch
        lock = np.abs(np.sin(math.pi * u))
        fine = np.abs(np.sin(3 * math.pi * u + 0.8))
        k = np.sqrt(e ** 3.2 + (b / h) ** 2 + (t / h) ** 2)
        return ((k - 1.0) * h + depth * (1 - lock) ** 1.5 * (1 + 0.6 * e ** 3) + 0.05 * (1 - fine) - 0.05).reshape(X.shape)

    m = float(w.max()) + 0.5
    return Func(fn, P.min(0) - m, P.max(0) + m)


def fur(f, H, seed, zlo, quiet):
    """Short fur: fine strands running down the body; `quiet` spheres (c, r) stay smooth."""
    idx = np.nonzero(np.abs(f.d) < 0.4)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = X[:, 2] > H + zlo
    idx, X = tuple(i[keep] for i in idx), X[keep]
    nf = Noise3(0.62, seed + 5)
    v = nf(X[:, 0] * 1.4, X[:, 1] * 1.4, X[:, 2] * 0.42)
    m = np.clip((X[:, 2] - H - zlo) / 0.8, 0, 1)
    for c, r in quiet:
        m = m * np.clip((np.linalg.norm(X - c, axis=1) - r) / 0.8, 0, 1)
    f.d[idx] = (f.d[idx] + config.fdm_pick(0.1, 0.08) * v * m).astype(np.float32)


def squirrel(H, h, R_top, seed):
    """The animal in a field of its own, so that its fur leaves the feeder alone."""
    rf = config.r_feature
    f = Field((-7.0, -8.0, H + 2.0), (7.0, R_top + 0.8, H + 24.5), h)
    V = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    ops = OpList()
    ops.add(Ellipsoid(V(0, 0.4, 8.0), (3.9, 3.6, 3.7)))
    ops.add(Ellipsoid(V(0, -0.1, 11.2), (2.9, 2.7, 3.0)), 1.4)
    for sx in (-1, 1):
        ops.add(Ellipsoid(V(sx * 3.0, -1.5, 6.9), (1.95, 3.1, 2.6), rot_matrix(rx=-10, rz=sx * 10)), 0.4)  # haunch
    L = Local(V(0.0, -0.9, 15.6), rot_matrix(rx=-7, ry=-9, rz=-10))  # head cocked to its right
    ops.add(L.ell((0, 0, 0), (4.0, 3.5, 3.4)), 0.7)
    for sx in (-1, 1):
        ops.add(L.ell((sx * 2.15, -1.75, -1.3), (2.0, 1.8, 1.6)), 0.5)  # stuffed cheek
    ops.add(L.ell((0, -3.1, -0.65), (1.35, 1.25, 1.0)), 0.55)  # muzzle
    f.apply_ops(ops.ops)
    f.add(tail(H), 0.35)
    # ---- arms and hind legs, under the fur
    arms, feet = [], []
    for sx in (-1, 1):
        sh, el, wr = V(sx * 2.4, -0.7, 12.2), V(sx * 3.6, -2.4, 10.3), V(sx * 2.0, -4.6, 10.7)
        f.add(Tube([sh, el, wr], [1.2, 1.0, 0.7], exact=True), 0.35)
        arms.append(wr)
        he, to = np.array([sx * 3.0, -2.6, 0.0]), np.array([sx * 3.6, -5.0, 0.0])
        he[2], to[2] = H + roof_z(*he[:2]) + 0.75, H + roof_z(*to[:2]) + 0.6
        d = _n(to - he)
        s = _n(np.cross(d, UP))
        f.add(Ellipsoid((he + to) / 2, (1.25, 2.0, 0.9), np.stack([s, d, np.cross(s, d)], 1)), 0.3)  # long flat foot
        feet.append((to, d, s))
    eyes = [L.p((sx * 1.95, -2.2, 0.45)) for sx in (-1, 1)]
    fur(f, H, seed, 5.2, [(e, 1.2) for e in eyes] + [(L.p((0, -3.8, -0.7)), 1.3), (V(0.1, -4.5, 10.9), 2.4), (V(0, -3.0, 6.6), 2.0)])
    # ---- face
    for sx, e in zip((-1, 1), eyes):
        look = _n(L.R @ np.array([sx * 0.34, -1.0, 0.06]))
        f.sub(Sphere(e + look * 0.25, 1.32), 0.15)
        f.add(Sphere(e, 1.25), 0.03)  # big round eye, level with the fur
        f.sub(Sphere(e + look * 1.62, 1.0), 0.03)  # wide pupil
        f.add(Sphere(e + 0.86 * look + L.R @ np.array([-0.28, 0.0, 0.3]), 0.29), 0.02)  # the light in it
        nz = _n(L.R @ np.array([sx * 0.12, 0.3, 1.0]))  # upper lid

        def lid(X, Y, Z, e=e, nz=nz):
            p = [X - e[0], Y - e[1], Z - e[2]]
            r = np.sqrt(p[0] ** 2 + p[1] ** 2 + p[2] ** 2)
            return np.maximum(r - 1.4, 0.8 - (p[0] * nz[0] + p[1] * nz[1] + p[2] * nz[2]))

        f.add(Func(lid, e - 1.5, e + 1.5), 0.08)
        b = L.p((sx * 1.95, 0.5, 2.3))  # ears
        d = _n(L.R @ np.array([sx * 0.45, 0.05, 1.0]))
        side = _n(L.R @ np.array([1.0, sx * 0.35, 0.0]))
        t = b + d * 1.9
        f.add(FlatCone(b - d * 0.3, t, 1.5, 0.6, config.fdm_pick(1.25, 1.65), side=side, rr=0.4), 0.25)
        front = _n(np.cross(side, d))
        front = front if front[1] < 0 else -front
        f.sub(Ellipsoid(b + d * 0.95 + front * 0.72, (0.72, 0.42, 1.15), np.stack([side, front, d], 1)), 0.1)
        for j in (-1, 0, 1):  # tuft
            f.add(Cone(t - d * 0.2 + side * j * 0.2, t + _n(d + side * j * 0.4) * (0.85 - 0.2 * abs(j)), rf(0.4), rf(0.3)), 0.05)
    f.add(L.ell((0, -4.25, -0.2), (0.62, 0.45, 0.42)), 0.06)  # nose
    f.sub(L.cone((0, -4.5, -0.6), (0, -4.35, -1.05), 0.13), 0.04)  # lip cleft
    for sx in (-1, 1):  # smile
        f.sub(Tube([L.p((0, -4.32, -1.05)), L.p((sx * 0.6, -4.1, -1.3)), L.p((sx * 1.15, -3.72, -1.05))], [0.14] * 3), 0.04)
    f.add(L.box((0, -3.85, -1.5), (0.5, 0.3, 0.42), 0.12), 0.03)  # front teeth
    if not config.FDM:
        f.sub(L.cone((0, -4.18, -1.3), (0, -4.18, -2.1), 0.08), 0.02)
    # ---- the acorn, held to the chest
    acorn(f, V(0.1, -4.5, 10.9), rot_matrix(rx=-12, ry=8), 1.05)
    # ---- hands and toes
    for sx, wr in zip((-1, 1), arms):
        f.add(Sphere(wr, 0.8), 0.2)
        for j in range(4):
            z = 11.25 - 0.55 * j
            f.add(Tube([V(sx * 1.95, -4.9, z), V(sx * 1.55, -5.75, z), V(sx * 0.85, -6.2, z - 0.05)],
                       config.fdm_pick([0.36, 0.33, 0.3], [0.45, 0.45, 0.55])), 0.06)
    for to, d, s in feet:
        for j in (-1.0, 0.0, 1.0):
            a = to + s * j * 0.66
            q = a + _n(d + s * j * 0.2) * (1.15 - 0.2 * abs(j))
            f.add(Cone(a, q, config.fdm_pick(0.5, 0.58), config.fdm_pick(0.46, 0.58)), 0.06)
    return f


def build(seed=1903):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(0.1)
    g = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 7.0), h)
    feeder(g, H)
    lawn(g, H, seed)
    X, Y, Zg = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15)).astype(np.float32)
    f = squirrel(H, h, R_top, seed)
    solid = np.nonzero((f.d < 0).any((0, 1)))[0]
    HEAD_TOP = float(f.lo[2] + solid[-1] * f.h - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + g.to_manifold() + f.to_manifold()


def measure_height(m):
    """Highest point (tail or ear tufts) above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/normal_squirrel.py",
#  "items": [
#   {"id": "detail:normal_squirrel", "name": "Normal Squirrel", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/normal_squirrel.jpg", "hp": 1, "armor_class": 13, "challenge": 0.0, "stat_block": "Normal Squirrel (Homebrew)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "urban"],
#     "features": ["acorn", "bird feeder", "broken sword", "bushy tail", "ear tufts", "snapped arrow", "squirrel", "stuffed cheeks"],
#     "gear": ["acorn"],
#     "immunity": ["piercing", "psychic", "slashing", "thunder"],
#     "pose": ["sitting on a wrecked bird feeder hugging an acorn"],
#     "race": ["squirrel"],
#     "resistance": ["acid", "cold", "fire", "force", "lightning", "necrotic", "poison", "radiant"],
#     "role": ["garden pest"],
#     "weapons": ["bite"]}}
#  ]}
# ///
