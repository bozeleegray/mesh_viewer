"""Kappa, Small, 25 mm base: the river imp of Japanese folklore in the crouch of a sumo wrestler on a boulder in its
stream, one webbed palm planted on the rock, a bitten cucumber in the other fist, daring the next traveller to a bout.

Detail pass: sculpted from scratch, no longer the human kit with a ball for a shell.
- Shell: a turtle's carapace (`_shell`): five vertebral and eight costal scutes with growth rings and a keel, a flared
  rim of marginal scutes, waterweed caught under its lower edge; a plated plastron on the belly.
- Head: a broad hooked beak, parted, with a tongue; heavy-lidded eyes with slit pupils; on the crown the sara, the
  dish whose water is its strength, brim-full; a ragged fringe of wet hair round it.
- Limbs: frog's thighs, knobbly knees and elbows, webbed and clawed hands and feet (`_paw`, `_fist`), warty skin.

Base: a boulder in a stream whose ripples part round it (`_River`); a cucumber floating by, an ayu trout breaking the
surface, reeds, and on the bank a basket of cucumbers left by villagers to keep their children safe.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _basis, _n, _smoothstep
from detailed.nemean_lion import _limb
from detailed.undead import Tube
from detailed.vodyanoy import _drape, _strand, _web

META = {"name": "Kappa", "diam": 25.0, "size": "S", "height": 15.0, "color": (96, 128, 96)}
TAGS = {"category": "monster", "race": "kappa", "creature_type": "monstrosity", "role": "trickster",
        "weapons": ["claws", "beak"], "gear": ["cucumber"], "armor": "none",
        "features": ["turtle shell", "beak", "head dish", "webbed hands", "webbed feet", "river", "cucumber basket"],
        "pose": "sumo crouch on a boulder, a palm planted"}
HEAD_TOP = None
WATER = 0.75  # stream level above the base top
ROCK = 2.7  # top of the boulder above the base top


def _paw(f, c, M, L, spread, n=4, curl=0.0, k=0.15, heel=0.6):
    """Webbed hand or foot lying on a surface, with a hooked claw on every finger."""
    f.add(_web(c, M, L, n=n, spread=spread, heel=heel, curl=curl, under=0.6), k=k)
    r0, r1 = config.fdm_pick(0.34, 0.46), config.fdm_pick(0.24, 0.42)
    for t in np.linspace(-spread, spread, n):
        ln = L * (1.0 - 0.14 * abs(t / spread) ** 1.5) - 0.1
        d = M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)
        p = c + d * ln + M[:, 2] * (0.35 - curl * ln * ln)
        f.add(_limb([p - d * 0.3, p + d * 0.35 + M[:, 2] * 0.12, p + d * 0.95 - M[:, 2] * 0.3], [r0, r0, r1], 3), k=0.05)


def _fist(f, c, ax, palm, rc):
    """Three webbed fingers and a thumb closed round a rod of radius rc through c along ax; palm: from rod to palm."""
    ax = _n(ax)
    e0 = _n(palm - ax * np.dot(palm, ax))
    e1 = np.cross(ax, e0)
    r = config.fdm_pick(0.35, 0.44)
    f.add(Ellipsoid(c + e0 * (rc + 0.45), (1.15, 0.95, 0.6), np.stack([ax, e1, e0], 1)), k=0.25)

    for z in (-0.8, 0.0, 0.8):  # tendons on the back of the hand
        f.add(_limb([c + e0 * (rc + 1.15) - e1 * 0.75 + ax * 0.4 * z, c + e0 * (rc + 1.1) + ax * 0.9 * z, c + e0 * (rc + 0.45) + e1 * 0.95 + ax * z], [0.22, 0.27, 0.36], 4), k=0.12)

    def arc(z, a0, a1, rad, n=9, dz=0.0):
        return [c + ax * (z + dz * i / (n - 1)) + (rc + rad) * (e0 * math.cos(a) + e1 * math.sin(a)) for i, a in enumerate(np.linspace(a0, a1, n))]
    for i, z in enumerate((-0.85, 0.0, 0.85)):
        p = arc(z, 0.35, 3.75 - 0.2 * abs(i - 1), 0.2, dz=0.12 * (i - 1))
        f.add(_limb(p, [r * q for q in (1.2, 1.1, 1.0, 1.18, 1.0, 0.98, 1.1, 0.9, 0.8)], 2), k=0.06)
        t = _n(p[-1] - p[-2])
        f.add(_limb([p[-1], p[-1] + t * 0.8 - 0.1 * _n(p[-1] - c)], [0.32, config.fdm_pick(0.24, 0.38)], 2), k=0.03)
    for z in (-0.42, 0.42):  # web between the fingers
        f.add(Tube(arc(z, 0.4, 2.1, 0.02), [0.32] * 9), k=0.12)
    p = arc(1.25, -0.3, -2.1, 0.25, dz=0.4)
    f.add(_limb(p, [r * 1.25, r * 1.2, r * 1.1, r, r, r * 1.1, r, r * 0.9, r * 0.75], 2), k=0.1)


def _shell(c, u, nr):
    """Carapace. c: centre, u: toward the neck, nr: outward from the back."""
    M = np.stack([np.cross(u, nr), u, nr], 1)
    A, B, C = 4.35, 5.0, 3.5
    pts = np.array([(0, y) for y in (3.75, 1.85, 0.0, -1.85, -3.75)] + [(s * x, y) for s in (-1, 1) for x, y in ((2.35, 2.75), (2.65, 0.92), (2.65, -0.92), (2.35, -2.75))])
    fd = config.fdm_pick(1.0, 1.2)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        rho = np.sqrt((x / A) ** 2 + (y / B) ** 2) + 1e-6
        d2 = np.stack([(x - p[0]) ** 2 + (y - p[1]) ** 2 for p in pts])
        i1 = d2.argmin(0)
        m1 = d2.min(0)
        e = np.full(x.shape, 9.0)
        for j, p in enumerate(pts):  # distance to the border of the scute
            gap = np.sqrt((pts[i1, 0] - p[0]) ** 2 + (pts[i1, 1] - p[1]) ** 2)
            e = np.where(i1 == j, e, np.minimum(e, (d2[j] - m1) / (2 * gap + 1e-6)))
        inner = (0.85 - rho) * 4.4
        e = np.minimum(e, np.maximum(inner, 0.0))
        scute = 0.34 * _smoothstep(0.0, 0.32, e) + 0.2 * np.clip(e / 1.1, 0, 1) + 0.055 * np.sin(2 * np.pi * e / 0.4) * _smoothstep(0.2, 0.45, e)
        keel = 0.32 * np.exp(-(x / 0.3) ** 2) * _smoothstep(0.1, 0.8, e) * (i1 < 5)
        a = np.arctan2(x / A, y / B)
        q = np.abs(((a * 22 / (2 * np.pi)) % 1.0) - 0.5) * 2 * np.pi / 22 * 4.6 * rho  # 0 on a joint
        marg = (0.12 + 0.15 * _smoothstep(0.0, 0.2, q)) * _smoothstep(-0.02, -0.3, inner)
        rel = np.where(inner > 0, scute + keel, marg) * fd
        dome = np.sqrt((x / A) ** 2 + (y / B) ** 2 + (np.maximum(z, 0) / C) ** 2)
        body = (dome - 1.0) * 3.4
        flare = 0.5 * np.exp(-((z - 0.15) / 0.5) ** 2)  # the rim turns outward
        edge = 0.1 * np.abs(np.cos(a * 11)) * np.exp(-(z / 0.6) ** 2)
        return smax(body - rel - flare + edge, -z - 0.55, 0.3) * 0.72
    e = np.array([6.0] * 3)
    return Func(fn, c - e, c + e)


class _River:
    """Stream (flowing toward +x) parting round the boulder, and a gravel bank behind, as a height field."""

    def __init__(self, R_top, seed):
        self.R = R_top - 0.25
        self.n1, self.n2 = Noise2(2.6, seed), Noise2(0.8, seed + 1)

    def top(self, x, y):
        yy = y + 0.6
        r2 = np.maximum(x * x + yy * yy, 20.0)
        a2 = 6.4 ** 2
        psi = yy * (1 - 0.8 * a2 / r2) + 0.35 * self.n1(0.5 * x, y)  # stream function of flow round a cylinder
        w = WATER + 0.15 * np.sin(2 * np.pi * psi / 1.15) + 0.05 * self.n2(0.5 * x, 1.5 * y)
        s = np.sqrt(r2)
        up = np.clip(-x / s, 0, 1)
        w = w + 0.55 * up * np.exp(-((s - 7.2) / 0.7) ** 2) * (1 + 0.35 * self.n2(x, y))  # water piling up on the rock
        q = y - 7.6 + 0.35 * x + 0.03 * x * x + 0.5 * self.n1(x, y)
        bank = _smoothstep(-0.3, 1.0, q)
        w = w * (1 - bank) + bank * (1.35 + 0.15 * self.n1(x + 7, y) + 0.12 * self.n2(x, y))
        e = _smoothstep(self.R + 0.1, self.R - 1.2, np.sqrt(x * x + y * y)) ** 0.7
        return (w + 0.3) * e - 0.3

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _boulder(H, seed):
    n1, n2, n3 = Noise3(3.2, seed), Noise3(1.1, seed + 1), Noise3(0.45, seed + 2)

    def fn(X, Y, Z):
        x, y, z = X, Y + 0.6, Z - H
        rough = 0.45 * n1(X, Y, Z) + 0.16 * n2(X, Y, Z) + 0.05 * n3(X, Y, Z)
        a = np.arctan2(y, x)
        side = np.sqrt((x / 1.07) ** 2 + (y / 0.98) ** 2) - (7.25 + 0.3 * np.sin(3 * a + 1) - 0.2 * z)
        strat = 0.14 * np.abs(np.sin(2.4 * z + 1.2 * n1(X, Y, Z)))  # bedding planes
        crack = 0.3 * np.exp(-(n1(X + 9, Y, Z) / 0.05) ** 2)
        top = z - ROCK + 0.012 * (x * x + y * y)
        return smax(side + rough + strat, top + 0.3 * rough, 0.9) * 0.8 + 0.6 * crack
    return Func(fn, (-9, -9, H - 0.7), (9, 8.6, H + 3.6))


def _cucumber(f, a, b, r, bite=False, seed=0, k=0.03):
    """Knobbly cucumber from a (stalk) to b (flower end, or bitten off)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax, L = _n(b - a), float(np.linalg.norm(b - a))
    B = _basis(ax, (0, 0, 1) if abs(ax[2]) < 0.8 else (0, 1, 0))
    m = (a + b) / 2 + B[:, 1] * 0.06 * L
    f.add(_limb([a, a + (m - a) * 0.5 + B[:, 1] * 0.02 * L, m, b], [0.72 * r, r, 1.04 * r, 0.95 * r if bite else 0.72 * r], 5), k=k)
    f.add(_limb([a - ax * 0.35 * r, a - ax * (r + 0.5) - B[:, 1] * 0.2], [0.34, config.fdm_pick(0.31, 0.5)], 2), k=0.1)
    for i in range(int(L / 0.62)):
        for j in range(5):
            t = 2 * math.pi * (j + 0.5 * (i % 2)) / 5 + 0.2 * seed
            o = a + ax * (0.5 + 0.62 * i)
            p = f.surface_point(o + B[:, 1] * 0.05 * L, B[:, 0] * math.cos(t) + B[:, 1] * math.sin(t), t_max=2 * r)
            if p is not None and 0.7 * r < np.linalg.norm(p - o) < 1.2 * r:
                f.add(Sphere(p, 0.21 * r), k=0.06)
    if bite:
        for t, z, w in ((-2.0, 0.75, 0.9), (-0.5, 0.95, 0.75), (1.0, 1.1, 0.7)):  # beak marks, deepest in front
            f.sub(Sphere(b + ax * z * r + 0.75 * r * (B[:, 0] * math.cos(t) + B[:, 1] * math.sin(t)), w * r), k=0.1)


def _head(f, c, M, s):
    """Beaked imp's face. Local frame: -y forward, z up. Returns the local-to-world map."""
    P = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(P(*q), np.array(r) * s, M if R is None else M @ R)  # noqa: E731
    D = lambda x, y, z: _n(M @ np.array([x, y, z], float))  # noqa: E731
    ops = [("add", E((0, 0.15, 0.25), (2.35, 2.3, 1.85)), 0.6),
           ("add", E((0, -0.7, -0.75), (1.9, 1.6, 1.15)), 0.6)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 1.45, -0.85, -0.75), (0.8, 0.95, 0.75)), 0.4),  # cheek
                ("add", E((sx * 1.05, -1.35, 0.95), (0.95, 0.75, 0.5), rot_matrix(0, sx * -16, sx * 14)), 0.35)]  # brow
    f.apply_ops(ops)
    # beak: two horny plates, parted, hooked at the tip
    f.add(E((0, -2.15, -1.62), (1.1, 1.35, 0.42), rot_matrix(14, 0, 0)), k=0.12)

    def upper(X, Y, Z):
        d = [(X - c[0]) / s, (Y - c[1]) / s, (Z - c[2]) / s]
        x, y, z = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.clip((-1.2 - y) / 2.35, 0, 1.3)  # 0 at the root, 1 at the tip
        ridge = -0.05 - 0.75 * q ** 1.8 + 0.12 * np.exp(-(x / 0.22) ** 2)
        wide = 1.5 * np.sqrt(np.clip(1.02 - q ** 2.4, 0.0, 1)) + 0.05
        top = z - (ridge + 0.35 - 0.62 * (np.abs(x) / 1.5) ** 2)
        low = (-0.92 - 0.55 * q ** 5 - 0.12 * np.cos(2.2 * x) * (1 - q)) - z  # cutting edge, dropping into the hook
        return smax(smax(top, low, 0.12), smax((np.abs(x) - wide) * 0.8, np.maximum(-3.55 - y, y + 0.9), 0.15), 0.25) * 0.75 * s
    f.add(Func(upper, c - 4.4 * s, c + 4.4 * s), k=0.07)
    f.add(_limb([P(0, -3.2, -0.75), P(0, -3.62, -1.05), P(0, -3.6, -1.6)], [0.42 * s, 0.38 * s, config.fdm_pick(0.27, 0.4)], 3), k=0.15)
    f.sub(E((0, -2.3, -1.17), (1.45, 1.35, 0.14), rot_matrix(4, 0, 0)), k=0.08)  # gape
    f.add(_limb([P(0, -1.0, -1.2), P(0.05, -2.2, -1.12), P(0.1, -2.85, -1.2)], [0.4, 0.42, 0.32], 3), k=0.05)  # tongue
    for sx in (-1, 1):
        f.sub(_limb([P(sx * 0.42, -2.35, 0.2), P(sx * 0.52, -2.05, 0.3)], [0.15, 0.13], 2), k=0.06)  # nostril
        f.sub(Tube([P(sx * 1.3, -1.7, -1.15), P(sx * 1.75, -1.35, -1.0), P(sx * 2.0, -0.95, -0.6)], [0.2, 0.17, 0.08]), k=0.12)  # grin
        # eye: ball, slit pupil, slanting lid, bag
        eo, r = P(sx * 1.12, -1.72, 0.52), 0.68 * s
        ax = D(sx * 0.42, -1.0, 0.05)
        f.sub(Sphere(eo + ax * 0.4 * r, 0.98 * r), k=0.12)
        f.add(Sphere(eo, r), k=0.0)
        B = _basis(ax, M[:, 2])
        pl = D(-sx * 0.42, -0.12, 1.0)

        def lid(X, Y, Z, eo=eo, r=r, pl=pl, ax=ax):
            d = [X - eo[0], Y - eo[1], Z - eo[2]]
            q = np.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2)
            hgt, dep = (sum(v[i] * d[i] for i in range(3)) for v in (pl, ax))
            return smax(smax(q - r - 0.24, 0.3 * r - hgt, 0.12), -dep - 0.6 * r, 0.1)
        f.add(Func(lid, eo - r - 0.4, eo + r + 0.4), k=0.05)
        low = [eo + (r + 0.03) * _n(ax * 0.42 + 0.9 * (B[:, 0] * math.cos(t) + B[:, 1] * math.sin(t))) for t in np.linspace(math.pi + 0.15, 2 * math.pi - 0.15, 10)]
        f.add(Tube(low, [0.18 * s] * 10), k=0.08)
        f.sub(Ellipsoid(eo + ax * r - B[:, 1] * 0.15 * r, (0.13 * s, 0.4 * s, 0.3 * s), B), k=0.03)
    return P


def _dish(f, P, M, s):
    """The sara: a lipped dish brim-full of water."""
    c = P(0, 0.2, 1.95)
    r0 = 1.72 * s

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.sqrt(x * x + y * y)
        a = np.arctan2(y, x)
        lip = r0 + 0.35 * _smoothstep(-0.5, 0.5, z) + 0.06 * np.cos(9 * a)
        water = 0.12 + 0.07 * np.cos(2 * np.pi * q / 0.85) * np.exp(-q / 2.2)
        top = water * _smoothstep(r0, r0 - 0.4, q) + 0.52 * np.exp(-((q - r0 - 0.08) / 0.27) ** 2)
        return smax(q - lip, np.maximum(z - top, -z - 1.1), 0.14) * 0.75
    f.add(Func(fn, c - 3.2, c + 3.2), k=0.06)
    return c


def _scene(g, H, R_top, seed):
    rng = np.random.default_rng(seed)
    land = _River(R_top, seed)
    P = lambda x, y, z=0.0: np.array([x, y, H + land.at(x, y) + z], float)  # noqa: E731
    g.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.85, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 2.6)))
    g.add(_boulder(H, seed + 4), k=0.25)
    for x, y, s in ((-9.3, 1.8, 0.95), (-9.9, 0.2, 0.6), (9.3, -2.2, 0.9), (8.6, -4.6, 0.7), (-1.4, 9.9, 0.75), (1.6, 10.2, 0.6), (-8.3, 5.6, 0.7), (-0.2, 9.0, 0.5), (9.9, 2.9, 0.7)):
        g.add(Ellipsoid(P(x, y, 0.05), np.array([1.15, 0.9, 0.7]) * s, rot_matrix(*rng.uniform(-15, 15, 2), rng.uniform(0, 180))), k=0.12)
    # basket of offered cucumbers on the bank
    c = P(4.3, 7.9, -0.15)
    fd = config.fdm_pick(1.0, 1.25)

    def basket(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        q, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        rr = 1.55 + 0.2 * z
        weave = 0.15 * fd * np.sin(2 * np.pi * z / 0.9) * np.tanh(2.5 * np.sin(7 * a))
        rim = 0.24 * np.exp(-((z - 1.75) / 0.2) ** 2)
        return smax(smax(q - rr - weave - rim, z - 1.95, 0.12), -z - 0.4, 0.1) * 0.7
    g.add(Func(basket, c - 2.7, c + 2.7), k=0.05)
    for i, (x, y, z, a, t) in enumerate(((-0.5, -0.1, 1.95, 25, 0.25), (0.55, 0.0, 2.0, 40, 0.1), (0.1, 0.1, 2.75, -35, 0.15))):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), t]) * 1.35
        o = c + (x, y, z)
        _cucumber(g, o - d, o + d, 0.56, seed=i)
    # cucumber floating by, ayu trout breaking the surface
    o = P(-6.6, -7.0, 0.12)
    _cucumber(g, o + (-1.5, 1.2, 0), o + (1.4, -1.0, 0.1), 0.72, seed=5)
    o = P(6.3, -7.2, 0.0)
    t = _n(np.array([0.85, 0.55, 0.0]))
    n = np.array([-t[1], t[0], 0])
    q = [o - t * 2.3 + (0, 0, 0.75), o - t * 1.2 + (0, 0, 0.75), o + (0, 0, 0.45), o + t * 1.4 + (0, 0, 0.0)]
    g.add(_limb(q, [0.42, 0.78, 0.8, 0.45], 5), k=0.12)
    g.add(_limb([o - t * 0.8 + (0, 0, 1.2), o - t * 0.15 + (0, 0, 1.85), o + t * 0.3 + (0, 0, 1.0)], [0.35, config.fdm_pick(0.31, 0.5), 0.35], 3), k=0.15)
    for sx in (-1, 1):
        g.sub(Sphere(o - t * 2.0 + n * sx * 0.62 + (0, 0, 1.0), 0.17), k=0.03)
        for w, up in ((0.35, 1.0), (0.9, 0.8)):  # forked tail fan, lifted out of the water
            g.add(_limb([o + t * 1.2 + (0, 0, 0.15), o + t * 1.9 + n * sx * 0.45 * w + (0, 0, 0.5 * up), o + t * (2.1 + 0.6 * w) + n * sx * w + (0, 0, up)], [0.42, 0.34, config.fdm_pick(0.31, 0.48)], 3), k=0.2)
    g.sub(_limb([o - t * 3.0 + (0, 0, 0.62), o - t * 2.3 + n * 0.45 + (0, 0, 0.62)], [0.1, 0.1], 2), k=0.03)
    # reeds
    rl = [config.fdm_pick(0.36, 0.52), config.fdm_pick(0.37, 0.52), config.fdm_pick(0.31, 0.48), config.fdm_pick(0.18, 0.43)]
    for bx, by in ((-6.6, 7.2), (-5.2, 8.3)):
        for j in range(5):
            a = 2 * math.pi * j / 5 + bx
            d = np.array([math.cos(a), math.sin(a), 0]) * rng.uniform(0.9, 1.6)
            if np.hypot(*(np.array([bx, by]) + 1.4 * d[:2])) > R_top - 0.6 or d[1] < -0.6:
                d = d * 0.35
            h = rng.uniform(4.0, 7.4)
            b = P(bx, by, -0.2) + d * 0.35
            w = _n(np.cross(d, (0, 0, 1.0))) * 0.22
            for sx in (-1, 1):
                g.add(_limb([b + w * sx, b + d * 0.3 + w * sx + (0, 0, 0.5 * h), b + d * 0.8 + 0.6 * w * sx + (0, 0, 0.85 * h), b + d * 1.5 + (0, 0, h)], rl, 5), k=0.12)
    return land


def build(seed=1713):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    box = ((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.5), config.vox(0.07))
    f = Field(*box)
    X, Y, Z = f.grid()
    # ---- torso and plastron
    f.apply_ops([("add", Ellipsoid(P(0, 1.7, 5.3), (3.1, 2.6, 2.3)), 0.0),
                 ("add", Ellipsoid(P(0, 0.4, 6.6), (3.05, 2.7, 2.7), rot_matrix(14, 0, 0)), 0.8),
                 ("add", Ellipsoid(P(0, 0.4, 9.0), (3.0, 2.2, 2.0), rot_matrix(22, 0, 0)), 0.9)])
    x, z = np.broadcast_to(X, f.d.shape), np.broadcast_to(Z - H, f.d.shape)
    w = 2.25 - 0.09 * (z - 7.0) ** 2
    e = np.minimum(np.minimum((w - np.abs(x)) * 0.9, (-Y - 0.2)), 9)
    rows = np.abs(((z + 0.12 * x * x + 0.2) / 1.35) % 1.0 - 0.5) * 1.35
    groove = np.minimum(rows, np.abs(x + 0.08 * np.sin(3 * z)))
    plate = _smoothstep(0.0, 0.3, e) * (0.4 - 0.27 * _smoothstep(0.24, 0.02, groove))
    f.d = (f.d - np.where(np.abs(f.d) < 1.2, plate, 0)).astype(np.float32)
    # ---- limbs
    sk = []
    legs = {}
    for sx in (-1, 1):
        hip, kn, an = P(sx * 1.7, 1.5, 4.6), P(sx * 5.0, -2.3, 6.5), P(sx * 4.3, -1.4, 3.5)
        legs[sx] = (kn, an)
        sk += [("add", _limb([hip, (hip + kn) / 2 + (sx * 0.2, 0.1, 0.1), kn], [1.7, 1.55, 0.95], 5), 0.5),
               ("add", Sphere(kn + (sx * 0.1, -0.2, 0.15), 0.98), 0.25),
               ("add", _limb([kn, (kn + an) / 2 + (0, 0.5, 0), an, an + (sx * 0.1, -0.5, -0.5)], [0.9, 1.0, 0.62, 0.65], 5), 0.25)]
    sR, eR, wR = P(-2.7, 0.3, 9.6), P(-5.6, -1.2, 7.7), P(-5.5, -3.7, 9.2)
    sL, eL, wL = P(2.7, 0.3, 9.6), P(3.7, -2.6, 7.5), P(1.6, -4.4, ROCK + 1.25)
    for a, b, c in ((sR, eR, wR), (sL, eL, wL)):
        sk += [("add", Sphere(a, 1.25), 0.6),
               ("add", _limb([a, (a + b) / 2, b], [1.1, 0.95, 0.68], 5), 0.3),
               ("add", Sphere(b + _n(b - (a + c) / 2) * 0.2, 0.68), 0.2),
               ("add", _limb([b, b + (c - b) * 0.35, c], [0.7, 0.86, 0.52], 5), 0.2)]
    f.apply_ops(sk)
    # wet, warty skin on back, arms and legs, but not on the plastron
    n1 = Noise3(0.62, seed)
    near = (np.abs(f.d) < 0.5) & ~((e > -0.2) & (np.abs(x) < 2.6))
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[near] for A in (X, Y, Z))
    f.d[near] -= (0.17 * np.clip(n1(Xb, Yb, Zb) - 0.12, 0, 1)).astype(np.float32)
    # ---- shell
    u = _n(np.array([0, -0.42, 0.91]))
    nr = _n(np.array([0, 0.91, 0.42]))
    sc = P(0, 2.75, 7.7)
    f.add(_shell(sc, u, nr), k=0.08)
    # ---- the stream and the boulder
    g = Field(*box)
    _scene(g, H, R_top, seed)
    top_at = lambda x, y: g.surface_point(P(x, y, 1.0), (0, 0, 1), t_max=4.0)  # noqa: E731
    # feet, planted hand
    for sx in (-1, 1):
        a = math.radians(-90 + sx * 24)
        p = legs[sx][1]
        q = top_at(p[0] + sx * 0.1, p[1] - 0.5)
        d = _n(top_at(p[0] + 2.4 * math.cos(a), p[1] - 0.5 + 2.4 * math.sin(a)) - q)
        S = _n(np.cross((0, 0, 1.0), d))
        _paw(f, q + (0, 0, 0.18), np.stack([d, S, np.cross(d, S)], 1), 3.3, 0.6, heel=0.75, k=0.3)
    q = top_at(wL[0], wL[1] - 0.15)
    d = _n(np.array([-0.12, -1.0, -0.22]))
    S = _n(np.cross((0, 0, 1.0), d))
    f.add(_limb([wL, q + (0, 0, 0.45)], [0.56, 0.68], 2), k=0.2)
    _paw(f, q + (0, 0, 0.2), np.stack([d, S, np.cross(d, S)], 1), 2.75, 0.75, heel=0.6, curl=0.02, k=0.25)
    f.d = smin(f.d, g.d, 0.07).astype(np.float32)
    del g
    # ---- head
    s, hc, HM = 1.12, P(0.1, -1.7, 11.9), rot_matrix(-9, 4, -12)
    f.add(_limb([P(0, 0.6, 9.6), P(0, -0.6, 11.0)], [1.75, 1.55], 3), k=0.4)
    for i in range(3):  # wrinkles of the neck
        o = P(0, 0.2 - 0.3 * i, 10.0 + 0.4 * i)
        pts = [f.surface_point(o, (math.sin(t), -math.cos(t), -0.35), t_max=2.6) for t in np.linspace(-1.2, 1.2, 11)]
        pts = [p for p in pts if p is not None]
        if len(pts) > 4:
            f.sub(Tube(pts, [0.13] * len(pts)), k=0.15)
    L = _head(f, hc, HM, s)
    # ---- hair: wet locks from under the dish, two rows; then the dish over their roots
    base_f = Field(*box)
    base_f.d = f.d.copy()
    tip = config.fdm_pick(0.18, 0.47)
    for row, n in enumerate((22, 19)):
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * row) / n + rng.uniform(-0.06, 0.06)
            d = np.array([math.sin(a), math.cos(a), 0])  # 0 at the back
            fr = float(_smoothstep(-0.35, -0.85, np.array([d[1]]))[0])
            ln = (3.9 * (1 - fr) + 2.0 * fr) * (1 - 0.25 * row) * rng.uniform(0.85, 1.15)
            p = base_f.surface_point(L(0, 0.2, 0.6), HM @ _n(d * 1.35 + (0, 0, 1.0)), t_max=4)
            if p is None:
                continue
            pts = _drape(base_f, p, HM @ (d + (0.9 * fr * np.sign(d[0] + 0.12), 0, 0.1)), ln, 0.2 + 0.2 * row, sag=0.5, n=7, wave=0.12, phase=rng.uniform(0, 6))
            f.add(_strand(pts, rng.uniform(0.36, 0.48) * config.fdm_pick(1, 1.15), tip), k=0.04)
    dc = _dish(f, L, rot_matrix(-1, 1, -12), s)  # held level, whatever the head does: spilt water is lost strength
    HEAD_TOP = float(dc[2] + 0.6 - H)
    # ---- waterweed trailing from the lower rim of the shell
    for j in range(15):
        a = -0.8 + 1.6 * j / 14
        o = sc + 4.75 * math.sin(a) * 0.86 * np.array([1.0, 0, 0]) - u * 5.0 * math.cos(a) + nr * 0.15
        pts = _drape(base_f, o + u * 0.3, _n(nr * 0.35 - u), rng.uniform(1.6, 3.4), 0.24, sag=0.7, n=8, wave=0.3, phase=2.0 * j)
        f.add(_strand(pts, rng.uniform(0.32, 0.46) * config.fdm_pick(1, 1.2), tip), k=0.1)
    del base_f
    # ---- cucumber and the fist that holds it
    ax = _n(np.array([0.22, -0.3, 1.0]))
    c = P(-5.2, -4.75, 9.9)
    _cucumber(f, c - ax * 1.9, c + ax * 3.5, 0.8, bite=True, seed=3)
    _fist(f, c, ax, wR - c, 0.8)
    f.add(_limb([wR, wR + (c - wR) * 0.3], [0.56, 0.66], 2), k=0.25)
    lim = np.maximum((H - 0.5) - np.broadcast_to(Z, f.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25))
    f.d = np.maximum(f.d, lim).astype(np.float32)
    f.d -= config.fdm_pick(0.05, 0.12)
    f.d = np.maximum(f.d, lim).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "rocky", seed=seed)
    m = base + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m.simplify(0.005) if config.QUALITY == "print" else m


def measure_height(m):
    """Lip of the head dish above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kappa.py",
#  "items": [
#   {"id": "detail:kappa", "name": "Kappa", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/kappa.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["water"],
#     "features": ["beak", "cucumber basket", "head dish", "river", "turtle shell", "webbed feet", "webbed hands"],
#     "gear": ["cucumber"],
#     "origin": ["japanese"],
#     "pose": ["sumo crouch on a boulder, a palm planted"],
#     "race": ["kappa"],
#     "role": ["trickster"],
#     "weapons": ["beak", "claws"]}}
#  ]}
# ///
