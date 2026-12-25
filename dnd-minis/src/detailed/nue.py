"""Nue, Medium, 25 mm base: the chimera of Japanese legend and the Tale of the Heike. Night after night a black cloud settled on the roof
of the imperial palace and the emperor fell ill, until Minamoto no Yorimasa shot into it and brought this down: the face
of a monkey, the body of a tanuki, the legs of a tiger and a living snake for a tail. Here it comes over the roof ridge
out of its cloud, and Yorimasa's first arrow has missed.

Body: lofted sections (`loft.Loft`) with separate muscles over the shoulder, forearm, thigh and gaskin. The barrel has a
tanuki's thick coat of overlapping locks; the legs have a tiger's short fur with tapered stripes.
Head: a snarling macaque: bare face under a heavy brow, wrinkled muzzle, long canines, ears in a radiating ruff. It is
meshed on a finer grid than the rest and set into it.
Tail: a snake with rows of overlapping scales and belly scutes, rearing over the back to strike past the left shoulder.

Base: a tiled palace roof with rolls of round tiles, a stacked ridge and a demon end-tile (onigawara); the black cloud in
scrolls round its edge; the arrow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold
from scipy.ndimage import label, map_coordinates

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, muscle, no_specks

META = {"name": "Nue", "diam": 25.0, "size": "M", "height": 13.0, "color": (120, 96, 70)}
TAGS = {"category": "monster", "race": "nue", "creature_type": "monstrosity", "role": "omen",
        "weapons": ["bite", "claws", "snake bite"], "gear": [], "armor": "none",
        "features": ["monkey face", "snake tail", "tiger stripes", "fangs", "shaggy", "storm cloud", "tiled roof",
                     "demon end-tile", "arrow"],
        "pose": "stalking over a roof ridge, snake tail rearing over the back"}
HEAD_TOP = None
RIDGE = 4.35  # top of the roof ridge above the base top
UP = np.array([0, 0, 1.0])


def roof(x):
    """Height of the pan tiles above the base top: a slope that eases out toward the eaves."""
    a = np.abs(x)
    return 3.05 - 0.36 * a + 0.0125 * a * a


def _hair(p0, d0, L, w, side, bend, t=0.29, n=8, wob=0.06):
    """A lock like loft.lock, at the smaller scale of a 25 mm figure: flat, S-curved, pointed."""
    p0, d0, bend, side = np.asarray(p0, float), _n(d0), _n(bend), _n(side)
    t = max(t, config.fdm_pick(0.33, 0.46))
    tip = config.fdm_pick(0.27, 0.48)
    rows = []
    for u in np.linspace(0, 1, 6):
        p = p0 + L * (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) + side * L * wob * math.sin(6.0 * u)
        prof = (0.8 + 0.8 * u) if u < 0.3 else (1.04 - 1.04 * ((u - 0.3) / 0.7) ** 1.25)
        hw = max(tip, w * prof)
        rows.append((*p, max(tip, t * (1 - 0.42 * u ** 3)), hw, hw))
    return Loft(rows, side, n=n, blade=True)


class _Snake(Loft):
    """Round loft with overlapping keeled scales above and broad scutes below."""
    pad = 0.15

    def __init__(self, rows, n, around=13, pitch=0.78):
        super().__init__(rows, (1.0, 0.12, 0.0), n=n, cap=1.0)
        # carry the 'above' direction along the line, starting at the back of the root
        U = [np.array([0, 0.95, -0.3])]
        for T in self.T:
            U.append(_n(U[-1] - (U[-1] @ T) * T))
        self.U = np.array(U[1:])
        self.S = np.cross(self.T, self.U)
        self.s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(self.c, axis=0), axis=1))]
        self.around, self.pitch = around, pitch

    def __call__(self, X, Y, Z):
        d = super().__call__(X, Y, Z)
        near = np.abs(d) < 0.5
        P = np.stack([np.broadcast_to(A, d.shape)[near] for A in (X, Y, Z)], 1).astype(np.float32)
        if not len(P):
            return d
        best, S, A = np.full(len(P), 1e9), np.zeros(len(P)), np.zeros(len(P))
        for i in range(len(self.c) - 1):
            ba = self.c[i + 1] - self.c[i]
            t = np.clip((P - self.c[i]) @ ba / (ba @ ba), 0, 1)
            v = P - self.c[i] - t[:, None] * ba
            d2 = (v * v).sum(1)
            m = d2 < best
            best[m] = d2[m]
            S[m] = (self.s[i] + t * (self.s[i + 1] - self.s[i]))[m]
            A[m] = np.arctan2(v @ self.S[i], v @ self.U[i])[m]
        amp = config.fdm_pick(0.17, 0.12)
        q = A / (2 * math.pi) * self.around
        h = np.zeros(len(P))
        for k in (0, 1):  # two staggered lattices; every scale is highest at its free, pointed end
            u = q - 0.5 * k
            u = u - np.round(u)
            v = S / self.pitch - 0.5 * k
            v = v - np.floor(v)
            edge = 0.62 * np.sqrt(np.clip(1 - v, 0, 1)) * np.clip(v * 4 + 0.4, 0, 1)
            h = np.maximum(h, (0.35 + 0.65 * v) * _smoothstep(edge, edge - 0.17, np.abs(u)))
        v = S / (self.pitch * 1.05)
        scute = 0.35 + 0.65 * (v - np.floor(v))
        belly = _smoothstep(2.25, 2.45, np.abs(A))
        d[near] -= (amp * (h * (1 - belly) + scute * belly) - 0.05).astype(np.float32)
        return d


def _paw(f, wr, c, yaw, s=0.6, curl=0.0):
    """Broad tiger paw: c is the middle of the sole, `curl` drops the toes over an edge."""
    a = math.radians(yaw)
    F, S = np.array([math.sin(a), -math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
    f.add(Cone(wr, c + UP * 1.15 * s - F * 0.4 * s, 1.35 * s, 1.45 * s), k=0.3)
    f.add(Ellipsoid(c + UP * 0.8 * s, (1.85 * s, 1.8 * s, 1.0 * s), rot_matrix(0, 0, yaw)), k=0.3)
    for k, spread, L in ((-1.5, -0.32, 1.35), (-0.5, -0.1, 1.85), (0.5, 0.1, 1.85), (1.5, 0.32, 1.35)):
        d = _n(F + S * spread)
        r = c + S * k * 1.0 * s + F * 0.3 * s
        kn = r + d * L * 0.45 * s + UP * 1.3 * s
        tip = r + d * L * s + UP * (0.62 - curl) * s
        f.add(Cone(r + UP * 0.95 * s, kn, 0.8 * s, 0.86 * s), k=0.1)
        f.add(Cone(kn, tip, 0.86 * s, 0.76 * s), k=0.06)
        cl = tip + d * 0.4 * s + UP * 0.22 * s
        rt = config.fdm_pick(0.22, 0.4)
        f.add(cord([cl, cl + d * 0.85 * s + UP * 0.05, cl + d * 1.4 * s - UP * 0.75 * s], [0.36, max(rt, 0.33), rt]), k=0.04)


def _head(f, L):
    """Snarling macaque in the frame L (x its left, -y toward the nose)."""
    P = L.p
    tr = config.fdm_pick(0.18, 0.3)
    f.add(L.ell((0, 0.5, 0.55), (2.0, 2.0, 1.95)), k=0.5)  # cranium
    f.add(L.ell((0, -0.9, 0.0), (1.62, 1.0, 1.65)), k=0.35)  # bare face
    up = L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(-0.8, -0.35, 1.4, 0.95, 0.75), row(-2.0, -0.45, 1.24, 0.85, 0.6), row(-2.9, -0.55, 1.1, 0.72, 0.5), row(-3.3, -0.6, 0.85, 0.55, 0.42)], up, n=12), k=0.35)
    # lower jaw dropped wide
    J = Local(P((0, -0.35, -0.95)), L.R @ rot_matrix(40, 0, 0), L.s)
    jp = lambda y, z, w, a, b: (*J.p((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([jp(0.3, 0.0, 1.35, 0.4, 0.85), jp(-1.1, -0.15, 1.22, 0.36, 0.86), jp(-2.2, -0.15, 1.05, 0.36, 0.84), jp(-2.85, -0.1, 0.78, 0.32, 0.66)], up, n=12), k=0.3)
    f.sub(J.ell((0, -1.4, 0.38), (0.74, 1.15, 0.2)), k=0.08)
    f.sub(L.ell((0, -1.9, -1.12), (0.78, 1.15, 0.3)), k=0.08)
    f.sub(L.cone((0, -0.7, -1.2), (0, -2.1, -1.6), 0.5, 0.62), k=0.12)
    f.add(Loft([(*J.p(q), 0.33 * L.s, w * L.s, w * L.s) for q, w in (((0, -0.4, 0.0), 0.42), ((0, -1.3, 0.26), 0.54), ((0, -2.1, 0.3), 0.52), ((0, -2.5, 0.22), 0.36))], L.R[:, 0], n=12, blade=True), k=0.04)
    # brow: one heavy bar, drawn down to the root of the nose
    f.add(cord([P(q) for q in ((-1.62, -1.15, 0.95), (-1.05, -1.8, 1.2), (-0.4, -2.05, 0.98), (0, -2.05, 0.8), (0.4, -2.05, 0.98), (1.05, -1.8, 1.2), (1.62, -1.15, 0.95))], [0.3, 0.4, 0.36, 0.28, 0.36, 0.4, 0.3]), k=0.15)
    f.add(L.cone((0, -1.85, 0.6), (0, -3.15, 0.12), 0.26, 0.34), k=0.15)  # bridge of the nose
    for x in (-0.24, 0.0, 0.24):  # frown
        f.sub(L.cone((x, -2.42, 0.95), (x * 1.4, -2.1, 1.35), 0.09, 0.05), k=0.05)
    for sx in (-1, 1):
        # eye: socket, ball, pupil, lids and the pouch under it
        e = np.array([sx * 0.74, -1.62, 0.46])
        a = _n(np.array([sx * 0.22, -1.0, 0.02]))
        f.sub(L.ell(e + a * 0.34, (0.58, 0.42, 0.5)), k=0.1)
        f.add(L.sphere(e + a * 0.04, 0.52), k=0.0)
        f.sub(L.sphere(e + a * 0.6, 0.18), k=0.03)
        f.add(cord([P(e + np.array(q)) for q in ((-sx * 0.5, -0.33, 0.02), (-sx * 0.1, -0.5, 0.4), (sx * 0.34, -0.33, 0.36), (sx * 0.55, 0.0, 0.0))], [0.13, 0.17, 0.17, 0.13]), k=0.04)
        f.add(cord([P(e + np.array(q)) for q in ((-sx * 0.46, -0.38, -0.12), (0, -0.44, -0.44), (sx * 0.47, -0.2, -0.32))], [0.12, 0.15, 0.12]), k=0.04)
        # cheekbone and the snarl folds from nose to jaw
        f.add(L.cone((sx * 1.35, -0.95, 0.1), (sx * 0.9, -1.75, -0.12), 0.34, 0.26), k=0.2)
        for j in range(3):
            y = -2.95 + 0.42 * j
            f.sub(cord([P((sx * x, y + dy, z)) for x, dy, z in ((0.34, 0.0, 0.2 - 0.03 * j), (0.78, 0.12, 0.02), (1.06, 0.26, -0.32), (1.2, 0.4, -0.68))], [0.07, 0.12, 0.12, 0.06]), k=0.06)
        # lips curled back off the teeth
        f.add(cord([P(q) for q in ((sx * 1.18, -0.8, -1.12), (sx * 1.2, -1.6, -0.9), (sx * 1.12, -2.5, -0.92), (sx * 0.75, -3.2, -0.86), (0, -3.42, -0.8))], [0.2, 0.22, 0.22, 0.22, 0.2]), k=0.08)
        f.add(cord([P((sx * 1.18, -0.8, -1.12))] + [J.p(q) for q in ((sx * 1.1, -1.2, 0.22), (sx * 0.98, -2.1, 0.22), (sx * 0.62, -2.78, 0.2), (0, -2.98, 0.18))], [0.25, 0.28, 0.28, 0.28, 0.28]), k=0.08)
        # nostril
        f.add(L.ell((sx * 0.3, -3.2, 0.0), (0.32, 0.28, 0.25)), k=0.08)
        f.sub(L.ell((sx * 0.29, -3.5, 0.0), (0.14, 0.2, 0.12), rot_matrix(0, sx * 25, 0)), k=0.03)
        # teeth: long canines, incisors, cheek teeth
        f.add(cord([P((sx * 0.76, -2.92, -0.85)), P((sx * 0.8, -3.02, -1.45)), P((sx * 0.76, -2.85, -2.15))], [0.33, 0.3, tr]), k=0.03)
        f.add(cord([J.p((sx * 0.58, -2.5, 0.15)), J.p((sx * 0.62, -2.6, 0.7)), J.p((sx * 0.6, -2.45, 1.2))], [0.31, 0.29, tr]), k=0.03)
        for x in (0.15, 0.44):
            f.add(L.cone((sx * x, -3.16, -0.85), (sx * x, -3.18, -1.28), 0.17, 0.14), k=0.02)
            f.add(J.cone((sx * x * 0.8, -2.68, 0.2), (sx * x * 0.8, -2.7, 0.55), 0.15, 0.13), k=0.02)
        for y in (-2.3, -1.85, -1.4):
            f.add(L.cone((sx * 0.92, y, -0.9), (sx * 0.9, y, -1.32), 0.2, 0.14), k=0.03)
            f.add(J.cone((sx * 0.82, y + 0.25, 0.15), (sx * 0.82, y + 0.25, 0.55), 0.19, 0.14), k=0.03)
        # ear: a thick round shell with a rolled rim
        E = Local(P((sx * 2.0, 0.0, 0.75)), L.R @ rot_matrix(0, 0, sx * 32), L.s)
        f.add(E.ell((sx * 0.35, 0, 0.1), (0.72, 0.32, 0.86)), k=0.12)
        f.sub(E.ell((sx * 0.42, -0.36, 0.1), (0.42, 0.25, 0.55)), k=0.06)
        f.add(E.ell((sx * 0.12, -0.2, -0.12), (0.17, 0.2, 0.26)), k=0.06)


def _snake_head(f, L):
    """Viper head, jaws open, in the frame L (-y forward)."""
    tr = config.fdm_pick(0.18, 0.3)
    up = L.R[:, 2]
    row = lambda Q, y, z, w, a, b: (*Q.p((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(L, 0.7, 0.0, 0.75, 0.6, 0.6), row(L, -0.3, 0.05, 1.22, 0.7, 0.45), row(L, -1.2, 0.05, 1.05, 0.66, 0.32), row(L, -2.2, 0.0, 0.76, 0.5, 0.3), row(L, -2.75, -0.05, 0.5, 0.36, 0.26)], up, n=16), k=0.2)
    J = Local(L.p((0, 0.0, -0.3)), L.R @ rot_matrix(42, 0, 0), L.s)
    f.add(Loft([row(J, 0.5, 0.0, 0.8, 0.34, 0.5), row(J, -0.8, -0.05, 0.92, 0.32, 0.52), row(J, -1.8, 0.0, 0.66, 0.32, 0.48), row(J, -2.4, 0.05, 0.44, 0.3, 0.38)], up, n=14), k=0.12)
    f.sub(J.ell((0, -1.2, 0.3), (0.5, 0.95, 0.12)), k=0.05)
    f.sub(L.ell((0, -1.4, -0.36), (0.55, 1.0, 0.14)), k=0.05)
    f.add(cord([J.p(q) for q in ((0, -0.6, 0.1), (0, -1.6, 0.42), (0, -2.6, 0.5), (0, -3.1, 0.3))], [config.fdm_pick(0.33, 0.48)] * 4), k=0.04)
    for sx in (-1, 1):
        f.add(cord([L.p(q) for q in ((sx * 0.42, -1.95, 0.38), (sx * 0.7, -1.25, 0.62), (sx * 0.95, -0.4, 0.5))], [0.18, 0.22, 0.18]), k=0.08)  # brow
        f.sub(L.sphere((sx * 0.95, -1.3, 0.22), 0.36), k=0.06)
        f.add(L.sphere((sx * 0.78, -1.28, 0.22), 0.33), k=0.0)
        f.sub(L.ell((sx * 1.12, -1.32, 0.22), (0.12, 0.06, 0.2)), k=0.02)
        f.sub(L.sphere((sx * 0.3, -2.95, 0.12), 0.11), k=0.03)
        f.add(cord([L.p((sx * 0.42, -2.2, -0.15)), L.p((sx * 0.45, -2.35, -0.7)), L.p((sx * 0.43, -2.12, -1.25))], [0.3, 0.28, tr]), k=0.03)
        for j in range(5):  # plates over the crown
            f.add(L.ell((sx * (0.24 + 0.05 * (j % 2)), 0.3 - 0.52 * j, 0.68 - 0.02 * j * j), (0.25, 0.32, 0.1)), k=0.03)


def _onigawara(f, L):
    """Demon end-tile of the ridge, facing -y."""
    f.add(L.box((0, 0.1, -0.35), (1.55, 0.42, 1.75), 0.35), k=0.05)
    f.add(L.ell((0, 0.1, 1.0), (1.35, 0.5, 1.15)), k=0.15)
    f.add(L.ell((0, -0.3, 0.1), (1.12, 0.55, 1.15)), k=0.1)
    f.sub(L.ell((0, -0.95, -0.62), (0.68, 0.45, 0.3)), k=0.06)  # mouth
    f.add(L.ell((0, -0.95, 0.02), (0.36, 0.32, 0.28)), k=0.06)
    for sx in (-1, 1):
        f.add(L.cone((sx * 0.15, -0.8, 0.45), (sx * 0.85, -0.55, 0.85), 0.2, 0.24), k=0.06)
        f.add(L.sphere((sx * 0.46, -0.68, 0.36), 0.25), k=0.02)
        f.add(cord([L.p(q) for q in ((sx * 0.55, -0.1, 1.2), (sx * 0.95, -0.2, 1.75), (sx * 0.8, -0.2, 2.35))], [0.36, 0.34, config.fdm_pick(0.33, 0.45)]), k=0.08)
        f.add(L.cone((sx * 0.42, -0.72, -0.4), (sx * 0.42, -0.85, -0.85), 0.2, 0.15), k=0.02)
        f.add(cord([L.p(q) for q in ((sx * 0.9, -0.35, -0.8), (sx * 1.45, -0.3, -1.1), (sx * 1.75, -0.2, -0.65), (sx * 1.4, -0.3, -0.45))], [0.34, 0.34, 0.32, 0.32]), k=0.05)


def _tiles(f, V, R_top, seed):
    """Both slopes of the roof: stepped pan tiles, rolls of round cover tiles, and the stacked ridge."""
    n = Noise2(0.7, seed)
    p, c0 = 2.3, 1.75  # spacing of the rolls, exposed length of a tile

    def fn(X, Y, Z):
        z = Z - V(0, 0, 0)[2]
        a = np.abs(X)
        q = Y - p * np.round(Y / p)
        s = (a - 0.4) / c0
        step = s - np.floor(s)  # each course is highest at its lower edge
        pan = roof(a) + 0.2 * step - 0.13 + 0.12 * (np.abs(q) / (p / 2) - 1) ** 2
        r2 = (a + 0.55) / (c0 * 1.25)
        joint = r2 - np.floor(r2)
        rad = 0.56 + 0.07 * _smoothstep(0.72, 0.84, joint) - 0.09 * np.exp(-((joint - 0.02) / 0.05) ** 2)
        roll = np.hypot(q, (z - roof(a) - 0.02) * 0.95) - rad
        d = np.minimum((z - pan) * 0.9, roll)
        layers = 0.09 * (np.abs(np.mod(z / 0.42, 1.0) - 0.5) > 0.36)  # courses of flat ridge tiles
        ridge = np.maximum(np.maximum(a - 0.98 + layers, z - RIDGE + 0.55), np.abs(Y) - 9.6)
        cy = np.mod(Y + 0.6, 2.4)
        cap = np.maximum(np.hypot(X, z - RIDGE + 0.72) - 0.76 + 0.1 * np.exp(-((cy - 1.2) / 0.1) ** 2), np.abs(Y) - 9.6)
        d = np.minimum(d, np.minimum(ridge, cap))
        d = np.maximum(d, np.abs(Y) - 9.7)
        return smax(d + 0.025 * n(X, Y), np.hypot(X, Y) - (R_top - 0.6), 0.1)
    f.add(Func(fn, V(-R_top, -R_top, -0.6), V(R_top, R_top, RIDGE + 0.4)), k=0.0)


def _scroll(f, c, nrm, r, hand=1, turn=0.0, k=0.12):
    """Cloud head: a bossed puff with a spiral wound into its outer face."""
    nrm = _n(nrm)
    e1 = _n(np.cross(UP, nrm))
    e2 = np.cross(nrm, e1)
    pitch = config.fdm_pick(0.95, 1.25)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (sum(d[i] * a[i] for i in range(3)) for a in (e1, e2, nrm))
        rr = np.sqrt(u * u + v * v)
        body = (np.sqrt((rr / r) ** 2 + (w / (0.72 * r)) ** 2 + 1e-6) - 1) * 0.72 * r
        ph = rr / pitch - hand * np.arctan2(v, u) / (2 * math.pi) + turn
        g = np.abs(ph - np.round(ph)) * pitch
        cut = np.exp(-(g / config.fdm_pick(0.17, 0.22)) ** 2) * _smoothstep(0.0, 0.3 * r, w) * _smoothstep(r * 1.02, r * 0.86, rr) * _smoothstep(0.1, 0.35, rr)
        return (body + 0.24 * cut) * 0.85
    f.add(Func(fn, c - r * 1.05, c + r * 1.05), k=k)


def _cloud(f, V, seed):
    rng = np.random.default_rng(seed)
    # low bank all the way round the eaves, open over the end-tile and where the tiles run out to the sides
    for i, (deg, rad, z, r) in enumerate(((-66, 10.0, 1.0, 1.75), (-48, 9.7, 1.5, 2.1), (-29, 10.2, 0.8, 1.5), (24, 10.3, 0.8, 1.45), (42, 9.9, 1.3, 1.95), (62, 9.9, 1.7, 2.1), (82, 10.1, 1.2, 1.8),
                                          (100, 10.0, 1.7, 1.95), (119, 9.7, 2.0, 2.3), (140, 9.8, 1.6, 2.1), (160, 10.3, 0.8, 1.5), (208, 10.3, 0.8, 1.5), (227, 9.9, 1.4, 2.0), (246, 10.0, 1.0, 1.75))):
        a = math.radians(deg)
        o = np.array([math.cos(a), math.sin(a), 0])
        _scroll(f, V(*(o[:2] * rad), z), o + UP * 0.75, r, 1 if i % 2 else -1, rng.uniform(0, 1))
    # the arm of cloud it is stepping out of: up from behind on its right, along the flank
    for pts, rs in (([V(-6.6, 8.2, 1.2), V(-7.0, 6.0, 3.2), V(-6.4, 3.4, 4.6), V(-6.6, 1.0, 5.0)], [1.5, 1.4, 1.25, 1.05]),
                    ([V(-4.6, 9.2, 2.0), V(-5.2, 8.2, 4.2), V(-5.8, 6.4, 5.6), V(-6.8, 5.0, 6.2)], [1.4, 1.3, 1.15, 0.95]),
                    ([V(6.4, 8.0, 1.2), V(7.0, 6.0, 2.8), V(7.4, 3.8, 3.4), V(7.6, 2.2, 3.2)], [1.4, 1.25, 1.05, 0.9])):
        f.add(cord(pts, rs), k=0.35)
    for q, nrm, r, h in (((-6.9, 1.0, 5.1), (-1, -0.35, 0.3), 1.6, 1), ((-7.1, 4.9, 6.5), (-1, 0.1, 0.35), 1.65, -1), ((-7.6, 5.6, 3.5), (-1, 0.4, 0.2), 1.7, 1), ((-5.3, 8.6, 4.3), (-0.6, 1, 0.3), 1.75, -1), ((-7.6, 2.9, 3.7), (-1, 0, 0.2), 1.3, -1),
                         ((7.7, 2.3, 3.2), (1, -0.25, 0.4), 1.5, -1), ((7.7, 5.4, 3.0), (1, 0.4, 0.4), 1.75, 1)):
        _scroll(f, V(*q), nrm, r, h, 0.3)


def _arrow(f, V):
    """Yorimasa's arrow, driven through a tile on its left."""
    a, d = V(6.3, -5.2, float(roof(6.3)) - 0.3), _n(np.array([0.10, -0.36, 1.0]))
    r = config.fdm_pick(0.42, 0.55)
    f.add(Cone(a, a + d * 9.2, r), k=0.05)
    f.add(Cone(a + d * 9.0, a + d * 9.5, r * 1.2), k=0.03)  # nock
    f.sub(Cone(a + d * 9.85 - (0.8, 0, 0), a + d * 9.85 + (0.8, 0, 0), 0.17), k=0.02)
    s = _n(np.cross(d, (0.3, 1, 0)))
    for i in range(3):
        q = 2 * math.pi * i / 3 + 0.4
        o = s * math.cos(q) + np.cross(d, s) * math.sin(q)
        th = config.fdm_pick(0.23, 0.38)
        w = np.cross(d, o)
        L = [(5.7, 0.2), (6.4, 0.42), (7.4, 0.62), (8.5, 0.66), (8.75, 0.5)]
        f.add(Loft([(*(a + d * t + o * (r + 0.4 * h)), th, h, h) for t, h in L], o, n=14, blade=True), k=0.05)
        for t in np.arange(6.5, 8.6, 0.5):
            c = a + d * t + o * (r + 0.1)
            for sg in (-1, 1):
                f.sub(Cone(c + w * sg * (th + 0.13), c + o * 1.1 + d * 0.55 + w * sg * (th + 0.1), 0.1), k=0.03)
    for t in (5.5, 8.95):
        f.add(Cone(a + d * t, a + d * (t + 0.3), r + 0.12), k=0.03)


def _stripes(f, bones, amp):
    """Tapered tiger stripes cut across the legs. bones: (a, b, radius, spacing, phase)."""
    for a, b, rad, sp, ph in bones:
        a, b = np.asarray(a, float), np.asarray(b, float)
        w = f._window(np.minimum(a, b) - rad - 0.4, np.maximum(a, b) + rad + 0.4)
        sl = tuple(slice(i, j) for i, j in zip(*w))
        d = f.d[sl]
        near = np.abs(d) < 0.4
        P = np.stack([np.broadcast_to(A, d.shape)[near] for A in f.grid(*w)], 1)
        ax, L = _n(b - a), np.linalg.norm(b - a)
        s = _n(np.cross(ax, (0, -1.0, 0.2)))  # sideways
        v = P - a
        t = v @ ax
        th = np.arctan2(v @ np.cross(s, ax), np.abs(v @ s))  # 0 at the side, +-90 degrees front and back
        rr = np.linalg.norm(v - t[:, None] * ax, axis=1)
        q = (t + 0.2 * np.sin(2.6 * th + 1.1 * t + ph) + 0.3 * np.abs(th)) / sp + ph
        i = np.round(q)
        half = (0.23 - 0.05 * (i % 2)) * np.clip(1.25 - np.abs(th - 0.55 * np.where(i % 2, 1, -1)) / 1.35, 0, 1)
        cut = _smoothstep(half + 0.06, half - 0.1, np.abs(q - i)) * (half > 0.04) * _smoothstep(rad + 0.3, rad, rr) * _smoothstep(-0.2, 0.3, t) * _smoothstep(L + 0.2, L - 0.3, t)
        d[near] += (amp * cut).astype(np.float32)
        f.d[sl] = d


def build(seed=1153):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.095, 0.095))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R - 0.1, -R - 0.1, H - 0.6), (R + 0.1, R + 0.1, H + 23.5), h)

    # ---- a tanuki's barrel: round, deep in the belly, rump high
    barrel = Loft([(*V(0, 6.3, 11.6), 1.4, 1.3, 1.6), (*V(0, 4.6, 12.1), 2.6, 2.1, 2.6), (*V(0, 1.8, 12.0), 3.0, 2.1, 3.2), (*V(0, -1.2, 11.7), 3.1, 2.2, 3.4),
                   (*V(0, -3.7, 11.8), 2.75, 2.4, 3.1), (*V(0, -5.6, 12.1), 2.1, 2.0, 2.4)], (0, 0, 1.0), n=30)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -4.0, 12.4), 2.2, 2.0, 2.5), (*V(-0.1, -5.8, 12.8), 2.0, 1.8, 2.2), (*V(-0.2, -7.4, 13.0), 1.8, 1.6, 1.9)], (0, 0, 1.0), n=12)
    f.add(neck, k=0.8)
    # ---- legs: one fore paw on the ridge, the rest on the tiles
    foot = lambda x: float(roof(x)) + 0.25  # noqa: E731
    fore = {1: [V(2.0, -4.4, 11.3), V(3.6, -2.9, 8.0), V(3.7, -5.0, 4.7), V(3.8, -6.0, foot(3.8))],
            -1: [V(-2.0, -4.6, 11.4), V(-2.7, -4.7, 8.5), V(-0.8, -6.0, 6.5), V(-0.2, -6.9, RIDGE - 0.05)]}
    hind = {1: [V(1.8, 4.2, 11.5), V(3.7, 1.9, 7.8), V(3.6, 5.5, 5.2), V(3.8, 4.5, foot(3.8))],
            -1: [V(-1.8, 4.6, 11.5), V(-3.5, 3.1, 7.6), V(-3.5, 7.0, 5.4), V(-3.7, 6.4, foot(3.7))]}
    bones = []
    for sx in (-1, 1):
        sh, el, wr, pa = fore[sx]
        f.add(muscle(barrel.surf(0.80, 25, sx, -0.6), sh + np.array([sx * 0.3, 0, -0.4]), 0.85, 1.6, 0.62), k=0.45)
        f.add(muscle(sh + np.array([0, -0.4, 0.4]), el, 1.2, 1.45, 0.75), k=0.4)
        f.add(muscle(barrel.surf(0.66, 85, sx, -0.5), el + np.array([0, 0.5, 0.2]), 0.85, 1.15, 0.6), k=0.4)
        f.add(Sphere(el + np.array([0, 0.35, 0.1]), 0.8), k=0.3)
        f.add(Cone(el, wr, 1.1, 0.82), k=0.3)
        f.add(muscle(el, el + (wr - el) * 0.8, 1.15, 1.25, 0.58), k=0.3)
        _paw(f, wr, pa, sx * 6 if sx > 0 else 4, 0.63)
        bones += [(sh, el, 1.9, 0.95, 0.2), (el, wr, 1.6, 0.85, 0.6)]
        hp, st, ho, pa = hind[sx]
        f.add(muscle(hp + np.array([0, 0.5, 0.8]), st + np.array([0, 0.3, 0.1]), 1.5, 2.15, 0.62), k=0.55)
        f.add(muscle(hp + np.array([0, 1.2, 0]), st + (ho - st) * 0.45 + np.array([0, 0.4, 0.4]), 1.0, 1.15, 0.6), k=0.4)
        f.add(Sphere(st, 1.0), k=0.4)
        f.add(Cone(st, ho, 1.05, 0.7), k=0.3)
        f.add(muscle(st + np.array([sx * 0.1, 0.2, 0.1]), st + (ho - st) * 0.7, 0.95, 1.2, 0.6), k=0.3)
        f.add(Cone(ho + (st - ho) * 0.5 + np.array([0, 0.8, 0.5]), ho + np.array([0, 0.5, 0.35]), 0.38, 0.42), k=0.2)
        f.add(Ellipsoid(ho, (0.7, 0.8, 0.85)), k=0.2)
        w = pa + np.array([0, 0.45, 1.35])
        f.add(Cone(ho, w, 0.74, 0.76), k=0.2)
        _paw(f, w, pa, sx * 6, 0.63)
        bones += [(hp, st, 2.5, 1.05, 0.35), (st, ho, 1.7, 0.9, 0.1), (ho, w, 1.1, 0.8, 0.5)]

    # short fur, then the stripes
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    al, ac = 0.6 * Q[1] - 0.8 * Q[2], 0.8 * Q[1] + 0.6 * Q[2]
    f.d[band] += (config.fdm_pick(0.06, 0.04) * Noise3(0.36, seed)(Q[0], 0.22 * al, ac)).astype(np.float32)
    _stripes(f, bones, config.fdm_pick(0.15, 0.15))

    # ---- the coat
    def tuft(o, nrm, flow, L, w, lift=0.35, t=0.29, droop=0.3, k=0.07):
        nrm = _n(nrm)
        for _ in range(3):  # root it on the surface
            o = o - nrm * float(np.clip(f.sample([o])[0], -0.2, 0.7))
        flow = _n(flow - nrm * (flow @ nrm))
        d = _n(flow + nrm * lift + rng.uniform(-0.12, 0.12, 3))
        b = _n(flow - nrm * 0.15 + np.array([0, 0, -droop]) + rng.uniform(-0.14, 0.14, 3))
        f.add(_hair(o - nrm * 0.15, d, L * rng.uniform(0.85, 1.2), w * rng.uniform(0.85, 1.15), np.cross(d, nrm), b, t=t,
                    wob=rng.uniform(0.03, 0.09) * rng.choice((-1, 1))), k=k)

    def on(lf, t, ang, sx):
        a = lf.surf(t, ang, sx)
        return a, _n(lf.surf(t, ang, sx, 0.5) - a), lf.at(t)[1]
    for i, t in enumerate(np.linspace(0.03, 0.97, 19)):  # tail to neck, each row over the one behind it
        hi = 172 if t < 0.93 else 100
        for sx in (-1, 1):
            for ang in np.arange(7 + 7 * (i % 2), hi, 14.5):
                if 60 < ang < 128 and (t < 0.33 or 0.70 < t):  # shoulder and thigh stay short and striped
                    continue
                o, nr, T = on(barrel, t, ang, sx)
                a = math.radians(ang)
                tuft(o, nr, -T + np.array([0, 0, -0.75 * math.sin(a)]), 1.75 + 0.5 * (ang > 135), 0.46, 0.3 if ang > 25 else 0.5, droop=0.2 + 0.4 * (ang > 135))
    for i, t in enumerate(np.linspace(0.05, 0.95, 6)):  # mane over the neck and brisket
        for sx in (-1, 1):
            for ang in np.arange(8 + 8 * (i % 2), 176, 17):
                o, nr, T = on(neck, t, ang, sx)
                tuft(o, nr, -T + np.array([0, 0, -0.8 * math.sin(math.radians(ang))]), 2.1 + 0.5 * (ang > 120), 0.5, 0.45)
    for sx in (-1, 1):  # where the coat gives way to the legs; breeches
        sh, hp, ho = fore[sx][0], hind[sx][0], hind[sx][2]
        for row in (0, 1):
            for j in range(5):
                y, z = 0.85 * (j + 0.5 * row), 0.75 * row + rng.uniform(-0.25, 0.25)
                tuft(sh + np.array([sx * 1.4, -1.7 + y, 0.5 - 0.12 * j + z]), np.array([sx, -0.3 + 0.14 * j, 0.2]), np.array([0, 0.9, -0.9]), 1.9, 0.5, 0.2)
                tuft(hp + np.array([sx * 1.5, -1.8 + y, 0.8 + z]), np.array([sx, -0.2 + 0.12 * j, 0.3]), np.array([0, 0.9, -0.9]), 1.9, 0.5, 0.2)
        for j in range(2):
            for x in (-0.6, 0.0, 0.6):
                tuft(hp + (ho - hp) * (0.08 + 0.15 * j + 0.06 * (x == 0)) + np.array([x, 1.2, 0.3]), np.array([x * 0.6, 1.0, 0.1]), np.array([0, 0.1, -1.0]), 1.7, 0.52, 0.12, droop=0.0)

    # ---- the snake: up from the rump, over the back and out past the left shoulder
    w = lambda x, y, z, r: (*V(x, y, z), r, r, r)  # noqa: E731
    f.add(_Snake([w(0, 4.8, 12.2, 1.35), w(0.0, 7.2, 13.0, 1.35), w(-0.3, 9.1, 14.8, 1.3), w(-0.7, 9.3, 17.4, 1.25), w(-0.4, 7.3, 19.2, 1.2), w(0.9, 4.7, 18.9, 1.12),
                  w(2.2, 2.7, 17.4, 1.05), w(3.3, 0.8, 16.9, 0.98), w(3.9, -1.0, 17.7, 0.9), w(4.0, -2.3, 18.5, 0.82)], 70), k=0.12)
    for i in range(14):  # tufts closing over its root
        a = 2 * math.pi * i / 14
        o = V(0, 6.2, 12.5) + 1.45 * np.array([math.cos(a), -0.35 * math.sin(a), math.sin(a)])
        tuft(o, np.array([math.cos(a), 0.0, math.sin(a)]), np.array([0, 1.0, 0.3]), 1.6, 0.42, 0.25, droop=0.0)

    # ---- roof, cloud, arrow
    _tiles(f, V, R_top, seed + 3)
    _onigawara(f, Local(V(0, -9.9, 2.35), np.eye(3), 0.92))
    _cloud(f, V, seed)
    _arrow(f, V)

    # ---- both heads, on this grid and once more on finer ones
    HL = Local(V(-0.35, -8.0, 13.5), rot_matrix(0, 0, -12) @ rot_matrix(6, 0, 0) @ rot_matrix(0, -5, 0), 1.0)
    SL = Local(V(4.05, -3.2, 18.95), rot_matrix(0, 0, 8) @ rot_matrix(12, 0, 0), 1.0)

    def face(g):
        st = np.random.default_rng(seed + 9)
        _head(g, HL)
        for ring, (n, rx, rz, y, L, back) in enumerate(((16, 1.62, 1.72, -0.95, 1.7, 0.7), (18, 1.95, 2.0, -0.2, 2.1, 1.3), (18, 2.05, 2.05, 0.8, 2.0, 2.6))):
            for j in range(n):  # ruff: rings of locks fanning back from the face
                a = 2 * math.pi * (j + 0.5 * (ring % 2)) / n
                c, s = math.cos(a), math.sin(a)
                if s < -0.45 and ring == 0 or (abs(s) < 0.42 and ring == 1 and s > -0.1):  # leave the jaw and the ears free
                    continue
                e = np.array([c, 0, s])
                d = _n(e * 0.9 + np.array([0, back, 0]))
                g.add(_hair(HL.p((c * rx, y, 0.35 + s * rz)), HL.R @ d, L * st.uniform(0.85, 1.15), 0.52, HL.R @ np.array([-s, 0, c]), HL.R @ _n(e * 0.35 + np.array([0, 1.0, -0.4])),
                            wob=0.05 * st.choice((-1, 1))), k=0.06)

    boxes = ((HL, (-2.75, -4.1, -4.1), (2.75, -0.15, 2.55), face), (SL, (-1.6, -3.9, -3.0), (1.6, 0.3, 1.2), lambda g: _snake_head(g, SL)))
    fine = []
    for L, lo, hi, fn in boxes:
        lo, hi = np.array(lo), np.array(hi)
        cor = np.array([L.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
        g = Field(cor.min(0) - 0.3, cor.max(0) + 0.3, config.vox(0.06))
        ax = [np.clip((a - f.lo[k]) / f.h, 0, f.n[k] - 1) for k, a in enumerate(g.axes())]
        g.d = map_coordinates(np.minimum(f.d, 5.0), np.stack(np.meshgrid(*ax, indexing="ij")).astype(np.float32), order=1).astype(np.float32)
        fn(g)
        fine.append((g, L, lo, hi))
    face(f)
    _snake_head(f, SL)

    if config.FDM:
        for q in [f] + [g for g, *_ in fine]:
            q.d -= 0.07
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 0.6, np.hypot(Xg, Yg) - (R_top - 0.15), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(Xg, Yg) - (R - 0.12)).astype(np.float32)
    for q in [f] + [g for g, *_ in fine]:  # fill air pockets that do not join the outside
        air, _ = label(np.pad(q.d >= 0, 1, constant_values=q is f))
        rim = np.unique(np.r_[air[1].ravel(), air[-2].ravel(), air[:, 1].ravel(), air[:, -2].ravel(), air[:, :, 1].ravel(), air[:, :, -2].ravel(), air[0, 0, 0]])
        q.d[~np.isin(air[1:-1, 1:-1, 1:-1], rim) & (q.d >= 0)] = -0.5 * q.h
    HEAD_TOP = float(HL.p((0, 0.5, 2.5))[2] - H)
    m = f.to_manifold()
    for g, L, lo, hi in fine:
        box = lambda e: Manifold.cube([float(v) for v in (hi - lo) * L.s + 2 * e], True).transform(np.column_stack([L.R, L.p((lo + hi) / 2)]))  # noqa: B023,E731
        m = (m - box(-0.02)) + (g.to_manifold() ^ box(0.0))
    m = no_specks(m).simplify(config.vox(0.005))
    parts = m.decompose()
    if len(parts) > 1:
        print("nue: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the monkey's skull above the base top (the snake is higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nue.py",
#  "items": [
#   {"id": "detail:nue", "name": "Nue", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/nue.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["arrow", "demon end-tile", "fangs", "monkey face", "shaggy", "snake tail", "storm cloud", "tiger stripes", "tiled roof"],
#     "origin": ["japanese"],
#     "pose": ["stalking over a roof ridge, snake tail rearing over the back"],
#     "race": ["nue"],
#     "role": ["omen"],
#     "weapons": ["bite", "claws", "snake bite"]}}
#  ]}
# ///
