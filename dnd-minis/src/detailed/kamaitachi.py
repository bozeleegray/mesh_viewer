"""Kamaitachi, Small, 25 mm base: the sickle-weasel of Japanese folklore, bursting out of its whirlwind with both
sickles drawn. In the tale three come together: the first trips the traveller, the second cuts, the third salves the
wound so it never bleeds.

Detail pass:
- Body (`Pelt`): one seamless, sinuous weasel from nape to tail tip, wound over the top of the whirlwind and rearing at
  the front. Overlapping pointed locks of fur lie nose to tail and lengthen along the brush.
- Head: flat skull, lidded eyes, cupped round ears, open jaws with canines and a tongue, cheek ruffs.
- Sickles (`Sickle`): flat crescent blades with a thick back, a ground bevel and a point, growing out of clawed paws.
  One is raised to strike, the other sweeps out low.
- Whirlwind (`Funnel`, `Ribbon`): a twisting column of lapped sheets of air, solid inside so it carries the figure, with
  ribbons that peel off and curl.
- Base: swept grass, a traveller's straw hat sliced in two, a severed staff, fallen leaves and the salve jar.

Folklore creature (no SRD statistics). Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.stirge import Swept, _limb, _n, _step
from detailed.undead import spline

META = {"name": "Kamaitachi", "diam": 25.0, "size": "S", "height": 20.2, "color": (168, 124, 76)}
TAGS = {"category": "monster", "race": "kamaitachi", "creature_type": "fey", "role": "skirmisher",
        "weapons": ["sickle claws", "bite"], "gear": ["straw hat", "severed staff", "salve jar"], "armor": "none",
        "features": ["sickle blades", "whirlwind", "bushy tail", "weasel"], "pose": "rearing out of a whirlwind"}
HEAD_TOP = None


# ------------------------------------------------------------------ fur
def _locks(s, phi, n, pitch, seed):
    """Height (0..1) of overlapping pointed locks of fur: s (mm) runs from root to tip, n locks lie round the body."""
    rng = np.random.default_rng(seed)
    out = np.zeros_like(s)
    for fam in range(2):
        off, ln = rng.uniform(0, 1, n), rng.uniform(0.85, 1.2, n)
        v = phi * n / (2 * math.pi) + 0.5 * fam + 0.22 * np.sin(1.1 * s + 2 * phi + fam)
        i = np.floor(v).astype(int)
        f = v - i - 0.5
        i %= n
        w = (s / (pitch * ln[i]) + off[i]) % 1.0
        half = 0.62 * np.sqrt(np.clip(1 - w ** 2.2, 0.02, 1))
        body = np.clip(1 - (f / half) ** 2, 0, 1) ** 0.6
        strand = 0.86 + 0.14 * np.cos(2 * math.pi * f * 2.6)
        out = np.maximum(out, (0.25 + 0.75 * w) * _step(1.0, 0.86, w) * body * strand)
    return out


class Pelt(Swept):
    """Swept body covered in locks. Its frame is carried along the spine without twisting, so it may point any way."""

    def __init__(self, pts, rs, n, pitch, amp, seed):
        def relief(t, s, phi, r, q):
            a = np.interp(t, [0, 1], amp) if np.ndim(amp) else amp
            a = a * np.clip(r / 1.1, 0.35, 1)
            return a * (_locks(s, phi, n, pitch, seed) - 0.4)
        super().__init__(pts, rs, relief, back=(0.13, 0.61, 0.78), amp=0.5)
        u = _n(self.U[0])
        for i in range(len(self.T)):
            u = _n(u - self.T[i] * (u @ self.T[i]))
            self.U[i] = u
        self.S = np.cross(self.T, self.U)


# ------------------------------------------------------------------ sickle, wind
class Sickle(Func):
    """Crescent blade from p along the direction d, curling towards q. The back is outside, the edge inside."""

    def __init__(self, p, d, q, rad, sweep, width):
        d = _n(d)
        q = _n(np.asarray(q, float) - d * (d @ np.asarray(q, float)))
        self.c, self.M = np.asarray(p, float) + q * (rad - width * 0.5), np.stack([-q, d, np.cross(-q, d)], 1)
        self.rad, self.sweep, self.width = rad, sweep, width
        a = np.linspace(-0.1, sweep, 40)
        P = self.c + rad * (np.cos(a)[:, None] * -q + np.sin(a)[:, None] * d)
        self.tip = P[-1]
        super().__init__(self._d, P.min(0) - width - 0.6, P.max(0) + width + 0.6)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        L = [(X - self.c[0]) * self.M[0, i] + (Y - self.c[1]) * self.M[1, i] + (Z - self.c[2]) * self.M[2, i] for i in range(3)]
        r, a = np.hypot(L[0], L[1]), np.arctan2(L[1], L[0])
        t = np.clip(a / self.sweep, 0, 1)
        tip = config.fdm_pick(0.3, 0.85)
        w = tip + (self.width - tip) * (1 - t ** 2.0) * (0.72 + 0.28 * np.sin(math.pi * np.minimum(1, t * 1.5 + 0.1)))
        k = np.clip((self.rad - r) / w, 0, 1)  # 0 at the back, 1 at the edge
        edge, back = config.fdm_pick(0.32, 0.58), config.fdm_pick(0.5, 0.7)
        th = back + (edge - back) * _step(0.45, 0.6, k) - 0.1 * np.exp(-((k - 0.27) / 0.09) ** 2)  # bevel, fuller
        ends = np.maximum((a - self.sweep) * r, (-0.12 - a) * r)
        heel = 0.55 * _step(0.3, -0.12, a)  # the back runs into the paw
        q = np.maximum(np.maximum(r - self.rad + heel, self.rad - w - r), ends)
        e = 0.2  # rounding of the edges
        q, z = q + e, np.abs(L[2]) - th + e
        return (np.hypot(np.maximum(q, 0), np.maximum(z, 0)) + np.minimum(np.maximum(q, z), 0) - e) * 0.9


class Funnel(Func):
    """Column of air twisting up round a bending axis: n lapped sheets whose lips stand off the one beneath."""

    def __init__(self, axis, rs, n, twist, seed):
        self.zs = np.array([p[2] for p in axis], float)
        self.ax, self.rs, self.n, self.twist = np.array(axis, float), rs, n, twist
        self.nz = Noise3(2.2, seed)
        m = max(rs) + 1.0
        super().__init__(self._d, self.ax.min(0) - (m, m, 0), self.ax.max(0) + (m, m, 0.4))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - np.interp(Z, self.zs, self.ax[:, 0]), Y - np.interp(Z, self.zs, self.ax[:, 1])
        R = np.interp(Z, self.zs, self.rs)
        r, a = np.hypot(x, y), np.arctan2(y, x)
        z = Z - self.zs[0]
        v = self.n * (a / (2 * math.pi)) - self.twist * z + 0.16 * self.nz(X, Y, Z)
        w = v % 1.0
        lap = w ** 1.8 - 1.0 * _step(0.8, 1.0, w)  # rises to a lip, then drops to the next sheet
        fine = 0.06 * np.cos(2 * math.pi * v * 4)
        d = r - (R + 0.72 * lap + fine - 0.25)
        return np.maximum(d * 0.72, np.maximum(Z - self.zs[-1], self.zs[0] - Z))


class Ribbon(Func):
    """Flat streamer along pts, wide towards `across`, tapering to a point, with a groove down its length."""

    def __init__(self, pts, width, th, across=(0, 0, 1.0)):
        P = np.array(spline([np.asarray(p, float) for p in pts], 24))
        T = np.gradient(P, axis=0)
        W = np.asarray(across, float) - T * ((T @ np.asarray(across, float)) / (T * T).sum(1))[:, None]
        W /= np.linalg.norm(W, axis=1, keepdims=True) + 1e-9
        t = np.linspace(0, 1, len(P))
        half = width * 0.5 * np.clip(np.sin(math.pi * (0.22 + 0.78 * t)), 0, 1) ** 0.7
        v = np.linspace(-1, 1, 15)
        Q = P[:, None] + W[:, None] * (half[:, None] * v)[..., None]
        th = th * (0.95 + 0.25 * np.abs(v) ** 2)
        self.t = np.broadcast_to(th, Q.shape[:2]).ravel()
        self.tree = cKDTree(Q.reshape(-1, 3))
        super().__init__(self._d, Q.reshape(-1, 3).min(0) - 0.7, Q.reshape(-1, 3).max(0) + 0.7)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, j = self.tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=2.0)
        far = ~np.isfinite(d)
        d[far], j[far] = 2.0, 0
        return (d - self.t[j]).reshape(X.shape)


# ------------------------------------------------------------------ parts of the weasel
def _head(ops, det, c, fwd, seed):
    """Head at c looking along fwd. Local axes: x left, y back, z up."""
    f = _n(fwd)
    x = _n(np.cross((0, 0, 1.0), -f)) * -1
    x = x if x[0] > 0 else -x
    M = np.stack([x, -f, np.cross(x, -f)], 1)
    L = lambda a, b, d: np.asarray(c, float) + M @ np.array([a, b, d], float)  # noqa: E731
    E = lambda p, r, R=None: Ellipsoid(L(*p), r, M if R is None else M @ R)  # noqa: E731
    def pelt(prim, amp):
        def fn(X, Y, Z):
            q = [(X - c[0]) * M[0, i] + (Y - c[1]) * M[1, i] + (Z - c[2]) * M[2, i] for i in range(3)]
            q = np.broadcast_arrays(*q)
            h = _locks(q[1] + 6, np.arctan2(q[0], q[2]), 13, 1.5, seed + 9)
            return -amp * (h - 0.3) * _step(-1.6, -0.2, q[1])
        return Displace(prim, fn, amp)
    ops.add(pelt(E((0, 0.5, 0), (1.62, 1.95, 1.22)), 0.27), 0.4)
    ops.add(_limb([L(0, -0.6, 0.12), L(0, -1.7, 0.02), L(0, -2.5, -0.06)], [1.1, 0.84, 0.62]), 0.4)  # muzzle
    ops.add(E((0, -2.98, 0.18), (0.4, 0.3, 0.3)), 0.06)  # nose
    ops.add(_limb([L(0, -0.1, -0.95), L(0, -1.1, -1.5), L(0, -2.0, -1.78)], [0.8, 0.6, 0.46]), 0.2)  # dropped jaw
    for s in (-1, 1):
        ops.add(E((s * 0.42, -2.42, -0.12), (0.46, 0.6, 0.42)), 0.12)  # whisker pads
        ops.add(pelt(E((s * 1.12, 0.4, -0.35), (0.85, 1.5, 1.05), rot_matrix(12, 0, s * 14)), 0.42), 0.2)  # cheek ruff  # cheeks
        ops.add(_limb([L(s * 0.35, -1.45, 0.8), L(s * 0.95, -0.85, 0.98), L(s * 1.4, 0.0, 0.8)], [0.24, 0.34, 0.26]), 0.12)  # brow
        det.sub(E((s * 1.25, -1.3, 0.34), (0.42, 0.62, 0.4)), 0.08)  # socket
        det.add(Sphere(L(s * 0.98, -1.12, 0.36), 0.43), 0.02)  # eye
        det.add(_limb([L(s * 0.62, -1.62, 0.55), L(s * 1.05, -1.3, 0.84), L(s * 1.4, -0.7, 0.78)], [0.16, 0.2, 0.18]), 0.05)  # lid
        R = rot_matrix(-18, s * 24, s * 28)
        ops.add(E((s * 1.3, 0.95, 1.2), (0.8, config.fdm_pick(0.46, 0.68), 0.86), R), 0.14)  # ear
        det.sub(E((s * 1.36, 0.56, 1.3), (0.48, 0.34, 0.54), R), 0.06)
        det.sub(Sphere(L(s * 0.19, -3.24, 0.16), 0.12), 0.03)  # nostril
        tooth = config.fdm_pick(0.3, 0.56)
        det.add(Cone(L(s * 0.4, -2.55, -0.3), L(s * 0.42, -2.6, -1.12), tooth, tooth * 0.62), 0.04)  # canines
        det.add(Cone(L(s * 0.3, -2.0, -1.55), L(s * 0.32, -2.1, -0.98), tooth, tooth * 0.7), 0.04)
    det.sub(E((0, -1.75, -0.74), (0.62, 1.3, 0.34), rot_matrix(16, 0, 0)), 0.08)  # mouth
    det.add(_limb([L(0, -0.7, -1.0), L(0, -1.5, -1.12), L(0, -2.1, -1.3)], [0.36, 0.33, 0.24]), 0.05)  # tongue
    return L


def _paw(ops, c, d, up, spread=0.42):
    """Clawed paw at c pointing along d."""
    d = _n(d)
    s = _n(np.cross(d, up))
    ops.add(Ellipsoid(c, (0.72, 0.82, 0.6), np.stack([s, d, np.cross(s, d)], 1)), 0.2)
    rt = config.fdm_pick(0.3, 0.5)
    for k in (-1, 0, 1):
        a = c + s * k * spread + d * 0.5
        ops.add(_limb([a, a + d * 0.5 + s * k * 0.1, a + d * 1.15 - np.asarray(up) * 0.3 + s * k * 0.15], [0.36, 0.33, rt], 3), 0.05)


# ------------------------------------------------------------------ base
def _hat(H, c, seed):
    """Straw hat (kasa) lying on the ground, sliced clean through; the smaller half has slid away."""
    n = _n((-0.25, -0.35, 1.0))
    U = _n(np.cross((0.8, 0.6, 0), n))
    V = np.cross(n, U)
    c = np.array([c[0], c[1], H + 0.5])

    def shell(X, Y, Z, off, side):
        x, y, z = X - c[0] - off[0], Y - c[1] - off[1], Z - c[2] - off[2]
        u, v, w = (x * A[0] + y * A[1] + z * A[2] for A in (U, V, n))
        r, a = np.hypot(u, v), np.arctan2(v, u)
        top = 2.35 - 0.7 * r
        weave = 0.08 * np.cos(22 * a) - 0.12 * np.exp(-(((r % 0.95) - 0.47) / 0.12) ** 2)
        d = np.maximum((w - top - weave) * 0.8, r - 3.1)
        d = np.maximum(d, (top - config.fdm_pick(1.1, 2.0) - w) * 0.8)
        return np.maximum(d, side * (u - 1.1))

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        return np.minimum(shell(X, Y, Z, (0, 0, 0), 1), shell(X, Y, Z, U * 1.05 + V * 0.6 - n * 0.35, -1))
    return Func(fn, c - (4.4, 4.4, 1.5), c + (4.4, 4.4, 2.6))


def _ground(H, R_top, seed):
    nz, fine = Noise3(2.8, seed + 5), Noise3(0.55, seed + 6)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        r, a = np.hypot(X - 0.4, Y - 1.2), np.arctan2(Y - 1.2, X - 0.4)
        swirl = np.cos(3 * a - 1.15 * r) * _step(10.5, 4.0, r)  # dust drawn in towards the foot of the whirlwind
        h = 0.42 + 0.16 * nz(X, Y, Z * 0) + 0.07 * fine(X, Y, Z * 0) + 0.2 * swirl
        return (Z - H - h * np.clip((R_top - 0.25 - np.hypot(X, Y)) / 1.1, 0, 1) ** 0.6) * 0.75
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.5))


def _leaf(ops, det, c, R, s=1.0):
    ax = R @ np.array([1.0, 0, 0])
    ops.add(Ellipsoid(c, (1.2 * s, 0.75 * s, config.fdm_pick(0.34, 0.52)), R), 0.06)
    ops.add(_limb([c + ax * 0.7 * s, c + ax * 1.5 * s], [0.32, config.fdm_pick(0.3, 0.5)], 2), 0.05)
    up = R @ np.array([0, 0, config.fdm_pick(0.36, 0.55)])
    det.sub(_limb([c + up - ax * 0.9 * s, c + up * 1.12, c + up + ax * 0.8 * s], [0.08, 0.1, 0.08], 3), 0.03)


def _props(ops, det, H, seed):
    rng = np.random.default_rng(seed)
    ops.add(_hat(H, (-4.7, -5.5), seed), 0.04)
    # salve jar with a cloth tied over its mouth
    j = np.array([5.6, -6.6, H])
    ops.add(Ellipsoid(j + (0, 0, 1.25), (1.35, 1.35, 1.15)), 0.05)
    ops.add(Cone(j + (0, 0, 2.05), j + (0, 0, 2.45), 0.85, 0.82), 0.08)
    ops.add(Ellipsoid(j + (0, 0, 2.75), (1.0, 1.0, 0.42)), 0.05)
    for i in range(9):
        a = i * 2 * math.pi / 9
        e = np.array([math.cos(a), math.sin(a), 0])
        ops.add(_limb([j + e * 0.8 + (0, 0, 2.75), j + e * 1.12 + (0, 0, 2.2)], [0.3, 0.3], 2), 0.08)
    for i in range(24):
        a, b = i * math.pi / 12, (i + 1) * math.pi / 12
        det.sub(Cone(j + (1.38 * math.cos(a), 1.38 * math.sin(a), 1.4), j + (1.38 * math.cos(b), 1.38 * math.sin(b), 1.4), 0.1), 0.03)
    # walking staff, cut through at a slant
    a, b = np.array([8.6, -2.6, H + 0.75]), np.array([7.4, 5.6, H + 0.75])
    r = config.r_haft(0.5)
    ops.add(_limb([a, (a + b) / 2 + (0.2, 0, 0), b], [r, r * 1.1, r * 1.15], 6), 0.04)
    for k in (0.3, 0.62, 0.85):
        ops.add(Sphere(a + (b - a) * k + (0.12, 0, 0.05), r * 1.32), 0.12)
    m = a + (b - a) * 0.45
    det.sub(Box(m + (0, 0, 0.55), (1.6, 0.36, 1.0), 0.0, rot_matrix(0, 0, 38)), 0.0)
    # grass laid over by the wind, some of it mown off
    for bx, by, cut in ((-9.0, 1.0, 0), (-7.6, 5.4, 1), (-3.4, 8.8, 0), (2.8, 9.0, 1), (9.3, 1.6, 1), (0.6, -9.6, 0), (-9.4, -2.0, 1)):
        q = np.array([bx, by, 0]) / math.hypot(bx, by)
        w = np.array([-q[1], q[0], 0])
        for _ in range(7):
            p = np.array([bx + rng.normal(0, 0.55), by + rng.normal(0, 0.55), H + 0.2])
            z = rng.uniform(1.0, 1.7) if cut else rng.uniform(2.2, 3.4)
            tip = config.fdm_pick(0.38 if cut else 0.26, 0.5)
            e = p + w * z * rng.uniform(0.45, 0.8) - q * rng.uniform(0.2, 0.8) + (0, 0, z)
            ops.add(_limb([p, (p + e) / 2 + (0, 0, 0.12 * z), e + w * 0.3 * z * (1 - cut)], [config.fdm_pick(0.38, 0.5), config.fdm_pick(0.35, 0.5), tip], 4), 0.04)
    for x, y, a in ((2.2, -8.6, 30), (-6.4, 8.0, 100), (6.6, 7.6, 200), (-1.2, -7.4, 160)):
        _leaf(ops, det, np.array([x, y, H + 0.68]), rot_matrix(8, -9, a))


def _wind(ops, H, seed):
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    ops.add(Funnel([V(0.4, 1.2, 0.0), V(0.4, 1.2, 0.7), V(0.2, 1.2, 2.2), V(-0.2, 1.4, 4.6), V(-0.4, 1.5, 7.0), V(-0.5, 1.4, 8.3), V(-0.5, 1.4, 9.3)],
                   [5.0, 3.6, 2.3, 2.1, 2.9, 3.3, 1.9], 3, 0.46, seed + 3), 0.1)
    th = config.fdm_pick(0.34, 0.62)

    def helix(a0, a1, r0, r1, z0, z1, n=9, curl=1.5):
        """Streamer leaving the column and ending in a rolled curl."""
        P = []
        for t in np.linspace(0, 1, n):
            a, r = a0 + (a1 - a0) * t, r0 + (r1 - r0) * t
            P.append(V(0.1 + r * math.cos(a), 1.3 + r * math.sin(a), z0 + (z1 - z0) * t ** 1.3))
        out, tan = _n(P[-1] - (0.1, 1.3, P[-1][2])), _n(P[-1] - P[-2])
        c = P[-1] + (0, 0, curl)
        up = np.array([0, 0, 1.0])
        for g in np.linspace(0.5, 4.6, 9):
            q = curl * (1 - 0.13 * g)
            P.append(c + tan * q * math.sin(g) - up * q * math.cos(g))
        return P, out
    for args, w in (((-2.7, -0.4, 2.2, 5.6, 1.4, 4.2), 2.5), ((-0.4, 2.2, 2.2, 6.0, 2.6, 5.4), 2.5),
                    ((1.6, 4.0, 2.2, 6.2, 1.2, 4.0), 2.5)):
        P, out = helix(*args)
        ops.add(Ribbon(P, w, th, across=out * 0.9 + (0, 0, 0.45)), 0.12)


def build(seed=1890):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R + 0.1, -R + 0.1, H - 0.7), (R - 0.1, R - 0.1, H + 23.0), config.vox(config.fdm_pick(0.105, 0.11)))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    ops, det = OpList(), OpList()
    _wind(ops, H, seed)
    fur = config.fdm_pick(0.36, 0.24)
    # nape, shoulders, chest, waist over the whirlwind, hips
    spine = [V(0.1, -3.0, 17.0), V(0.5, -2.5, 15.2), V(0.7, -2.9, 13.0), V(-0.3, -2.4, 10.9), V(-1.7, -0.2, 9.8),
             V(-1.2, 2.6, 9.9), V(1.0, 4.4, 9.6), V(2.9, 4.9, 9.0)]
    ops.add(Pelt(spine, [1.3, 1.55, 1.95, 1.65, 1.5, 1.6, 1.9, 1.5], 13, 2.0, fur, seed), 0.25)
    tail = [V(2.4, 4.9, 9.2), V(4.6, 5.6, 9.2), V(6.7, 5.3, 11.0), V(7.0, 4.6, 13.6), V(5.6, 4.6, 16.0), V(5.4, 5.6, 18.4), V(6.6, 6.2, 20.0)]
    ops.add(Pelt(tail, [1.0, 0.95, 1.35, 1.75, 1.75, 1.2, 0.4], 11, 2.6, [fur, fur * 1.5], seed + 1), 0.25)
    # arms: right raised to strike, left sweeping out low
    for pts, d, q, rad, sweep in (
            ([V(-0.7, -3.2, 14.0), V(-3.4, -3.3, 14.3), V(-5.2, -4.2, 16.9)], (-0.35, -0.25, 1.0), (0.93, -0.42, 0.2), 4.3, 1.8),
            ([V(1.7, -3.4, 13.4), V(4.1, -4.0, 11.9), V(5.4, -5.3, 12.5)], (0.85, -0.3, 0.35), (-0.25, -0.2, -0.95), 3.3, 1.9)):
        ops.add(Pelt(pts, [1.15, 0.85, 0.72], 8, 1.7, fur * 0.75, seed + 2), 0.3)
        d = _n(d)
        _paw(ops, pts[-1], d, -_n(q))
        ops.add(Sickle(pts[-1] + d * 0.3, d, q, rad, sweep, 2.2), 0.06)
    # hind legs: one braced on the whirlwind, one kicking out behind
    ops.add(Pelt([V(1.6, 3.8, 9.2), V(3.6, 1.8, 8.4), V(3.4, 1.9, 5.8), V(2.9, 0.4, 5.2)], [1.45, 1.0, 0.65, 0.55], 9, 1.7, fur * 0.75, seed + 3), 0.3)
    _paw(ops, V(2.7, -0.1, 5.1), (-0.25, -1.0, -0.15), np.array([0.3, 0, 1.0]))
    ops.add(Pelt([V(0.6, 4.9, 9.2), V(-1.4, 6.9, 8.2), V(-0.6, 8.3, 6.0), V(-1.6, 9.5, 5.2)], [1.45, 1.0, 0.65, 0.55], 9, 1.7, fur * 0.75, seed + 4), 0.3)
    _paw(ops, V(-1.9, 9.8, 5.0), (-0.75, 0.6, -0.5), np.array([0, 0.3, 1.0]))
    ops.add(Pelt([V(0.1, -3.9, 16.4), V(0.5, -4.0, 14.6), V(0.6, -3.9, 12.8), V(0.2, -3.3, 11.4)], [0.8, 1.25, 1.2, 0.8], 9, 1.7, fur * 1.3, seed + 5), 0.2)  # chest ruff
    L = _head(ops, det, V(-0.1, -4.0, 18.0), (-0.12, -1.0, -0.22), seed)
    HEAD_TOP = float(L(0, 0.95, 2.0)[2] - H)
    ops.add(_ground(H, R_top, seed), 0.1)
    _props(ops, det, H, seed)
    f.apply_ops(ops.ops + det.ops)
    f.d -= config.fdm_pick(0.03, 0.1)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 1.0, np.maximum(f.d, rr - (R_top - 0.2)), np.maximum(f.d, rr - (R - 0.05))).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    m = base + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(float(b), 1) for b in p.bounding_box()]) for p in parts])
    return m


def measure_height(m):
    """Top of the ears above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kamaitachi.py",
#  "items": [
#   {"id": "detail:kamaitachi", "name": "Kamaitachi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.2, "preview": "dnd-minis/previews/detail/kamaitachi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland"],
#     "features": ["bushy tail", "sickle blades", "weasel", "whirlwind"],
#     "gear": ["salve jar", "severed staff", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["rearing out of a whirlwind"],
#     "race": ["kamaitachi"],
#     "role": ["skirmisher"],
#     "weapons": ["bite", "sickle claws"]}}
#  ]}
# ///
