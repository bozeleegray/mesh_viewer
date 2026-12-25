"""Mothman, Large, 50 mm base: the winged cryptid of Point Pleasant, a tall, dark, man-shaped figure with
no neck, huge glowing red eyes set in its shoulders, and enormous moth wings. It crouches on the top chord
of a wrecked steel truss bridge and, like any moth, cannot leave the street lamp alone.

Detail pass (modelled from scratch; it was a thin human-kit body with flat oval wings on a bare rail):
- Wings: fore- and hindwing outlines cut as moth wings, with scalloped, torn margins and short tails. Both faces
  are sculpted from a painted relief (`Plate`): branching veins, eyespots, wavy bands and a fringe.
- Body: swept forms in tiers of pointed fur, a deep ruff over the shoulders, a banded moth's abdomen behind.
- Head: two domed eyes with raised facets, palps, a coiled proboscis and feathered antennae.
- Limbs: one clawed hand closes over the lamp's globe, the other grips the beam; talons hook over its edge.
- Base: riveted I-beam on laced columns with gusset plates and braces, a chain of eyebars hanging from the
  broken end, and a slab of the roadway with kerb, lane marks and lamp post tilted into the river. Small
  moths have settled on the lamp post and the steel.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
from skimage.draw import line, polygon

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Prim, Sphere, frame, rot_matrix
from detailed.canine import _n, _smoothstep
from detailed.folk import Torus
from detailed.loft import curve, lock, no_specks
from detailed.tsuchigumo import Furred, cord

META = {"name": "Mothman", "diam": 50.0, "size": "L", "height": 32.0, "color": (112, 104, 108)}
TAGS = {"category": "monster", "race": "mothman", "creature_type": "monstrosity", "role": "omen",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["moth wings", "glowing eyes", "antennae", "fur ruff", "talons", "eyespots", "proboscis"],
        "pose": "crouched on a bridge truss, one hand on a street lamp, wings spread"}
TOP = None

S = 1.2       # scale of the body about the middle of the beam's top
BEAM = 11.0   # top of the beam above the base top
LAMP = np.array([-8.6, -14.4, BEAM + 7.4])  # centre of the lamp's globe, z above the base top
GLOBE = 2.1
POSTS = (-12.5, 12.5)


class Disc(Prim):
    """Flat cylinder with round edges: centre c, axis n, radius R, half thickness t."""

    def __init__(self, c, n, R, t):
        self.c, self.n, self.R, self.t = np.asarray(c, float), _n(n), R, t

    def bbox(self):
        return self.c - self.R - self.t, self.c + self.R + self.t

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        r = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0))
        e = 0.12
        p, q = r - self.R + e, np.abs(a) - self.t + e
        return np.sqrt(np.maximum(p, 0) ** 2 + np.maximum(q, 0) ** 2) + np.minimum(np.maximum(p, q), 0) - e


# ------------------------------------------------------------------ wings and antennae: painted plates
class Plate(Prim):
    """Curved plate with a drawn outline (rows of u, v) in the frame M (columns u, v, n) at o. bend(u, v) is the
    height of its middle surface along n, half(u, v, sd) its half thickness with the relief; sd is the distance to
    the outline, negative inside."""
    G = 0.05

    def __init__(self, o, M, outline, bend, half):
        self.o, self.M, self.bend = np.asarray(o, float), np.asarray(M, float), bend
        self.lo = outline.min(0) - 1.5
        n = np.ceil((outline.max(0) + 1.5 - self.lo) / self.G).astype(int) + 1
        mask = np.zeros(n, bool)
        q = (outline - self.lo) / self.G
        mask[polygon(q[:, 0], q[:, 1], n)] = True
        self.sd = ((distance_transform_edt(~mask) - distance_transform_edt(mask)) * self.G).astype(np.float32)
        U, V = np.meshgrid(*(self.lo[k] + self.G * np.arange(n[k]) for k in (0, 1)), indexing="ij")
        self.h = gaussian_filter(half(U, V, self.sd, self), 1.0).astype(np.float32)
        b = bend(outline[:, 0], outline[:, 1])
        self.pts = self.o + np.c_[outline, b] @ self.M.T
        self.hm = float(self.h.max())

    def near(self, lines, shape):
        """Distance map (mm) from every grid point to the drawn polylines."""
        m = np.ones(shape, bool)
        for ln in lines:
            q = np.clip(np.round((np.asarray(ln) - self.lo) / self.G).astype(int), 0, np.array(shape) - 1)
            for a, b in zip(q[:-1], q[1:]):
                m[line(*a, *b)] = False
        return distance_transform_edt(m) * self.G

    def bbox(self):
        return self.pts.min(0) - self.hm - 1.2, self.pts.max(0) + self.hm + 1.2

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [X - self.o[0], Y - self.o[1], Z - self.o[2]]
        u, v, n = (sum(d[k] * self.M[k, j] for k in range(3)) for j in range(3))
        c = np.stack([(u - self.lo[0]) / self.G, (v - self.lo[1]) / self.G]).reshape(2, -1)
        a = map_coordinates(self.sd, c, order=1, mode="nearest").reshape(X.shape)
        hf = map_coordinates(self.h, c, order=1, mode="nearest").reshape(X.shape)
        r = 0.3
        p, q = a + r, np.abs(n - self.bend(u, v)) - hf + r
        return np.sqrt(np.maximum(p, 0) ** 2 + np.maximum(q, 0) ** 2) + np.minimum(np.maximum(p, q), 0) - r


# outline rows: u outward, v up from the wing root; the outer margin is scalloped between the marked rows
FORE = np.array([(0, 1.6), (3.6, 7.0), (8.0, 12.6), (12.8, 16.8), (17.0, 19.2), (19.8, 19.3), (20.4, 16.0), (19.4, 11.6), (18.4, 7.4), (16.8, 3.4), (11.0, 1.0), (5.0, -0.6), (0, -1.6)])
HIND = np.array([(0, 1.0), (6.0, 2.2), (12.0, 2.6), (16.6, 1.2), (18.2, -2.8), (17.0, -7.2), (13.8, -10.6), (12.6, -13.8), (11.4, -16.6), (9.6, -16.4), (9.2, -13.2), (7.0, -10.6), (3.6, -7.4), (1.0, -3.4), (0, -1.4)])
FORE_VEINS = [[(0, 0.6), (6, 7.6), (12, 13.6), (18.6, 18.6)], [(3, 3.8), (8, 8.0), (13, 12.6), (20.2, 16.2)], [(8, 8.0), (13, 9.8), (19.6, 12.6)],
              [(6, 5.0), (12, 7.2), (19, 9.2)], [(2, 1.6), (6, 5.0), (12, 4.8), (18, 5.8)], [(0, 0), (5, 1.4), (11, 2.6), (16.6, 3.4)]]
HIND_VEINS = [[(0, 0.2), (7, 0.9), (17, 0.4)], [(2, 0), (8, -1.4), (18, -3.4)], [(8, -1.4), (12, -4.2), (17, -7.2)], [(1, -0.6), (6, -4.0), (11, -8.0), (13.8, -10.6)],
              [(6, -4.0), (9, -9.6), (10.6, -16.0)], [(0.5, -1.4), (3.4, -5.4), (7, -10.2)]]
# torn notches: point on the margin, point inside
TEARS = {("F", -1): [((20.6, 13.2), (17.4, 12.0))], ("F", 1): [((19.2, 8.6), (16.0, 8.4)), ((16.2, 19.6), (15.4, 17.0))], ("H", -1): [((18.0, -4.8), (14.8, -4.2))], ("H", 1): [((16.0, -9.0), (13.4, -7.4))]}


def wing_outline(rows, i0, i1, n_scallop, tears):
    """Smooth outline with n_scallop bites between control rows i0 and i1 and V-shaped tears."""
    k = 40
    q = curve(rows, (len(rows) - 1) * k + 1)
    a, b = i0 * k, i1 * k
    t = np.gradient(q, axis=0)
    nrm = np.c_[-t[:, 1], t[:, 0]] / (np.linalg.norm(t, axis=1)[:, None] + 1e-9)  # outward, rows run clockwise
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q[a:b + 1], axis=0), axis=1))]
    x = s / s[-1] * n_scallop
    q[a:b + 1] += nrm[a:b + 1] * (0.75 * np.abs(np.sin(math.pi * x)) ** 0.7 - 0.35)[:, None]
    for m, inn in tears:
        i = int(np.argmin(((q - m) ** 2).sum(1)))
        for j in range(-9, 10):
            if 0 <= i + j < len(q):
                w = 1 - abs(j) / 9.5
                q[i + j] = q[i + j] * (1 - w ** 1.3) + np.array(inn) * w ** 1.3
    return q, q[a:b + 1]


def wing(root, sx, kind):
    fore = kind == "F"
    rows, i0, i1, veins = (FORE, 5, 9, FORE_VEINS) if fore else (HIND, 3, 6, HIND_VEINS)
    out, margin = wing_outline(rows, i0, i1, 6 if fore else 5, TEARS[(kind, sx)])
    phi = math.radians(24 if fore else 19)
    M = np.stack([np.array([sx * math.cos(phi), math.sin(phi), 0.0]), _n((0, 0.12 if fore else -0.10, 1.0)), np.zeros(3)], 1)
    M[:, 1] = _n(M[:, 1] - M[:, 0] * (M[:, 0] @ M[:, 1]))
    M[:, 2] = np.cross(M[:, 0], M[:, 1])
    M[:, 2] *= np.sign(M[1, 2])  # n points to the back
    eye, er = (np.array([13.4, 10.4]), 2.7) if fore else (np.array([12.0, -3.6]), 2.3)
    curves = [curve(v, 60) for v in veins]

    def bend(u, v):  # cupped forward, with a slow ripple running out to the margin
        r = np.sqrt(u * u + v * v)
        return -0.0075 * r * r + 0.35 * np.sin(np.arctan2(v, u + 2.0) * 9.0) * np.clip(r / 20, 0, 1.2) ** 1.5

    def half(U, V, sd, pl):
        r = np.sqrt(U ** 2 + V ** 2)
        base = config.fdm_pick(0.46, 0.6) + 0.55 * np.clip(1 - r / 9.0, 0, 1)
        w = config.fdm_pick(0.27, 0.36)
        e = np.sqrt((U - eye[0]) ** 2 + (V - eye[1]) ** 2)
        vein = 0.3 * np.exp(-(pl.near(curves, U.shape) / w) ** 2) * _smoothstep(er + 0.1, er + 0.5, e)
        dm, j = cKDTree(margin).query(np.c_[U.ravel(), V.ravel()], workers=-1)
        dm, j = dm.reshape(U.shape), j.reshape(U.shape) / len(margin)
        dm = dm + 0.35 * np.sin(j * 2 * math.pi * (6 if fore else 5))
        lines = sum(a * np.exp(-((dm - c) / wd) ** 2) for a, c, wd in ((0.2, 2.6, 0.26), (0.2, 3.7, 0.26), (0.16, 9.2, 0.5)))
        band = -0.13 * _smoothstep(2.7, 2.9, dm) * (1 - _smoothstep(3.4, 3.6, dm))
        off = _smoothstep(er + 0.1, er + 0.7, e)
        fringe = config.fdm_pick(0.11, 0.0) * np.cos(j * 2 * math.pi * (30 if fore else 24)) * (1 - _smoothstep(1.2, 1.9, dm))
        th = np.arctan2(V, U + 3.0)
        dust = config.fdm_pick(0.045, 0.0) * np.cos(th * 90 + 2 * np.sin(r * 1.7)) * _smoothstep(5, 8, r)
        spot = (0.27 * np.exp(-((e - er) / 0.3) ** 2) + 0.24 * np.exp(-((e - er * 0.58) / 0.28) ** 2) + 0.36 * np.sqrt(np.clip(1 - (e / (er * 0.34)) ** 2, 0, 1))
                - 0.1 * (1 - _smoothstep(er * 0.9, er, e)))
        return np.maximum(base + vein + (lines + band + fringe + dust) * off + spot, config.fdm_pick(0.36, 0.52))

    return Plate(root + M[:, 2] * (0.0 if fore else 0.75), M, out, bend, half)


def antenna(p, sx, R):
    """Feathered antenna: a plume with barbs in relief and a toothed edge."""
    L, W, n = 9.6, 1.5, config.fdm_pick(12, 8)
    u = np.linspace(0, 1, 241)
    prof = 0.42 + (W - 0.42) * np.sin(math.pi * np.clip((u - 0.06) / 0.98, 0, 1) ** 0.75) ** 0.8
    tooth = 0.72 + 0.28 * (np.mod(u * n, 1.0))
    e = np.maximum(prof * np.where(u < 0.1, 1, tooth), 0.4)
    out = np.r_[np.c_[u * L, e], np.c_[u * L, -e][::-1]]
    U = _n(R @ np.array([sx * 0.52, 0.12, 0.85]))
    N = _n(np.array([-sx * 0.35, 1.0, 0]) - U * (np.array([-sx * 0.35, 1.0, 0]) @ U))
    M = np.stack([U, np.cross(N, U), N], 1)

    def half(a, b, sd, pl):
        x = np.mod((a - np.abs(b) * 0.75) / L * n, 1.0)
        return config.fdm_pick(0.34, 0.5) + 0.2 * np.abs(np.sin(math.pi * x)) + 0.32 * np.exp(-(b / 0.33) ** 2)

    return Plate(p, M, out, lambda a, b: 0.022 * a * a - 0.15 * a + 0.12 * b * b, half)


# ------------------------------------------------------------------ body
def faceted(c, r):
    """Domed eye with raised facets."""
    n = config.fdm_pick(120, 70)
    i = np.arange(n) + 0.5
    ph, th = np.arccos(1 - 2 * i / n), math.pi * (1 + 5 ** 0.5) * i
    T = cKDTree(np.c_[np.cos(th) * np.sin(ph), np.sin(th) * np.sin(ph), np.cos(ph)])

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, _ = T.query(P / (np.linalg.norm(P, axis=1)[:, None] + 1e-9), k=2, workers=-1)
        return (-0.17 * _smoothstep(0.0, 0.12, d[:, 1] - d[:, 0])).reshape(X.shape)
    return Displace(Sphere(c, r), fn, 0.2)


def digit(pts, r, claw):
    """Finger or toe: three joints with knuckles, then a hooked claw. pts: root, joint, joint, claw tip."""
    a, b, c, t = (np.asarray(p, float) for p in pts)
    ops = [("add", cord([a, b, c], [r, r * 0.92, r * 0.85]), 0.15), ("add", Sphere(b, r * 1.14), 0.12), ("add", Sphere(c, r * 1.08), 0.1)]
    m = (c + t) / 2 + 0.22 * _n((c - b) + 1e-6)
    ops.append(("add", cord([c, m, t], [r * 0.9, r * 0.72, config.r_feature(claw)]), 0.06))
    return ops


def tiers(step, gap=0.05):
    return lambda s, th: (s / step + 0.12 * np.cos(th), np.full_like(s, gap))


def body_ops(H):
    B = H + BEAM
    P = lambda *q: np.array([0, 0, B]) + S * np.asarray(q, float)  # noqa: E731
    row = lambda x, y, z, *r: (*P(x, y, z), *(S * np.array(r)))  # noqa: E731
    N = config.fdm_pick
    back = (0, 1.0, 0.25)
    ops = [("add", Furred([row(0, -1.4, 13.6, 2.5, 1.9, 2.0), row(0, -1.1, 11.8, 3.5, 2.4, 2.6), row(0, -0.3, 9.6, 3.4, 2.3, 2.7), row(0, 1.0, 7.2, 2.5, 1.9, 2.1),
                           row(0, 2.0, 5.0, 2.3, 1.9, 1.8), row(0, 2.4, 3.6, 1.7, 1.5, 1.4)], back, N(15, 10), 0.36, tiers(2.1)), 0.0),
           ("add", Ellipsoid(P(0, 1.3, 11.6), S * np.array([2.0, 1.9, 2.5])), 0.6),
           # moth's abdomen, banded, hanging behind the beam
           ("add", Furred([row(0, 2.6, 4.8, 1.7, 1.7, 1.6), row(0, 4.8, 4.0, 2.1, 1.9, 1.9), row(0, 6.9, 2.0, 2.0, 1.8, 1.8), row(0, 7.9, -0.8, 1.55, 1.4, 1.4), row(0, 7.8, -3.4, 0.75, 0.7, 0.7)],
                          (0, 0.8, 0.6), N(13, 9), 0.36, tiers(1.9, 0.38)), 0.6)]
    for s in (-1, 1):
        ops.append(("add", Ellipsoid(P(s * 3.3, -0.9, 11.7), S * np.array([1.75, 1.8, 1.9])), 0.6))
        k = np.array([s, 1, 1.0])
        leg = lambda *q: row(*(np.array(q[:3]) * k), q[3], q[3], q[3])  # noqa: E731
        side = (s, 0, 0.2)
        ops.append(("add", Furred([leg(1.5, 2.0, 4.6, 1.6), leg(2.6, -0.2, 5.6, 1.85), leg(3.9, -2.8, 6.9, 1.45), leg(4.6, -4.3, 7.4, 1.05)], side, N(10, 7), 0.3, tiers(1.9)), 0.5))
        ops.append(("add", Ellipsoid(P(s * 4.6, -4.25, 7.2), S * np.array([0.85, 0.8, 0.95])), 0.35))
        for i, (dx, dz) in enumerate(((-0.75, 0.3), (0.0, 0.75), (0.75, 0.3), (-0.4, -0.35), (0.4, -0.35))):  # fur over the knee
            ops.append(("add", lock(P(s * 4.6 + dx * 0.8, -4.75 + 0.35 * abs(dx), 7.3 + dz), (dx * 0.4, -0.7, -0.5), 2.5, 0.6, (1.0, 0, 0), (0, 0.15, -1), t=0.42, wob=0.1 * (-1) ** i), 0.12))
        ops.append(("add", Furred([leg(4.65, -4.2, 7.2, 0.95), leg(4.3, -2.7, 5.6, 1.2), leg(3.8, -0.9, 3.6, 0.92), leg(3.4, 0.7, 1.9, 0.66)], side, N(8, 6), 0.28, tiers(1.7)), 0.3))
        # foot: heel, ball, three talons hooked over the front flange and one behind
        heel, ball = P(s * 3.4, 0.75, 1.75), np.array([s * 3.9, -0.55, B + 0.75])
        ops.append(("add", cord([heel, (heel + ball) / 2 + (0, 0, 0.25), ball], [0.8, 0.72, 0.8]), 0.25))
        for a in (-1, 0, 1):
            x = s * 3.9 + a * 1.25
            ops += digit([ball, (x - a * 0.35, -1.5, B + 0.85), (x, -2.25, B + 0.35), (x + a * 0.15, -2.35, B - 1.55)], 0.52, 0.28)
        ops += digit([ball + (0, 0.4, 0), (s * 4.1, 0.9, B + 0.7), (s * 4.2, 1.9, B + 0.4), (s * 4.2, 2.25, B - 1.1)], 0.5, 0.28)
    # arms: right one out to the lamp, left one braced on the beam
    L = LAMP + (0, 0, H)
    wr = L + (0.7, 2.9, 2.5)
    wl = np.array([8.6, 0.2, B + 2.5])
    for sh, el, w in ((P(-3.6, -1.2, 11.6), P(-6.7, -4.0, 9.2), wr), (P(3.6, -0.8, 11.6), P(7.5, 1.2, 7.4), wl)):
        side = _n(np.cross(el - sh, w - el))
        mid, m2 = (sh + el) / 2, el + (w - el) * 0.35
        up = lambda p, r: (*p, r, r, r)  # noqa: E731
        ops.append(("add", Furred([up(sh, 1.75), up(mid, 1.5), up(el, 1.05)], side, N(8, 6), 0.3, tiers(1.9)), 0.45))
        ops.append(("add", Furred([up(el, 1.05), up(m2, 1.2), up(w, 0.72)], side, N(8, 6), 0.28, tiers(1.8)), 0.3))
        ops.append(("add", lock(el, _n(el - (sh + w) / 2), 2.6, 0.7, side, _n(w - sh), t=0.4), 0.15))
    # right hand closing over the globe
    palm = L + np.array([0.15, 0.55, GLOBE + 0.75])
    ops.append(("add", cord([wr, (wr + palm) / 2 + (0, 0, 0.2), palm], [0.8, 0.85, 0.95]), 0.25))
    on = lambda az, po, h: L + (GLOBE + h) * np.array([math.sin(po) * math.sin(az), -math.sin(po) * math.cos(az), math.cos(po)])  # noqa: E731
    for az, r in ((-62, 0.5), (-22, 0.54), (18, 0.54), (58, 0.5)):
        a = math.radians(az)
        ops += digit([palm, on(a, 0.55, 0.75), on(a, 1.15, 0.55), on(a, 1.95, 0.3)], r, 0.28)
    a = math.radians(125)
    ops += digit([palm, on(a, 0.6, 0.7), on(a, 1.1, 0.5), on(a, 1.7, 0.3)], 0.54, 0.28)
    # left hand on the beam
    palm = np.array([8.9, -0.5, B + 0.75])
    ops.append(("add", cord([wl, (wl + palm) / 2 + (0, 0.1, 0.1), palm], [0.75, 0.8, 0.85]), 0.25))
    for i, x in enumerate((7.5, 8.6, 9.7, 10.8)):
        ops += digit([palm, (x * 0.8 + 8.9 * 0.2, -1.45, B + 0.95), (x, -2.25, B + 0.4), (x + 0.1, -2.35, B - 1.7)], 0.48, 0.28)
    ops += digit([palm, (7.6, 0.6, B + 0.75), (7.3, 1.7, B + 0.55), (7.3, 2.2, B - 0.9)], 0.5, 0.28)
    return ops


def ruff(H, rng):
    """Rings of long locks from the crown down over the shoulders, chest and back."""
    B = H + BEAM
    c = np.array([0, -1.2, 0.0])
    ops = []
    N = config.fdm_pick
    #       z     rx   ry   length  n   outward  half width
    for ring, (z, rx, ry, L, n, out, w) in enumerate(((9.6, 3.0, 2.9, 3.2, N(15, 12), 0.35, 0.7), (11.0, 4.3, 3.1, 3.6, N(18, 14), 0.5, 0.75), (12.6, 4.4, 2.9, 3.8, N(18, 14), 0.75, 0.75), (13.9, 3.4, 2.5, 3.8, N(16, 12), 0.9, 0.7))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (ring % 2)) / n
            o = np.array([math.cos(a) , math.sin(a), 0])
            if o[1] > 0.45 and ring < 2:  # wing roots
                continue
            p = np.array([0, 0, B]) + S * (c + (o[0] * rx * 0.9, o[1] * ry * 0.9, z))
            side = np.array([-math.sin(a), math.cos(a), 0])
            ops.append(("add", lock(p, _n(o * out + (0, 0, -0.35)), L * rng.uniform(0.85, 1.2), w, side, _n(o * 0.15 + (0, 0, -1)), t=0.42, wob=rng.uniform(-0.12, 0.12)), 0.14))
    for i, (x, z, L) in enumerate(((-1.5, 9.4, 3.2), (0.0, 9.0, 4.0), (1.5, 9.4, 3.2), (-0.8, 10.6, 3.6), (0.8, 10.6, 3.6))):  # chest tuft
        p = np.array([0, 0, B]) + S * np.array([x, -3.0, z])
        ops.append(("add", lock(p, (x * 0.1, -0.8, -0.8), L, 0.75, (1.0, 0, 0), (0, -0.1, -1), t=0.42, wob=0.1 * (-1) ** i), 0.14))
    return ops


def head_ops(H, rng):
    C, R = np.array([0, 0, H + BEAM]) + S * np.array([0, -3.0, 14.7]), rot_matrix(13, 0, -13)
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    f = [("add", E((0, 0.2, 0.2), (3.5, 2.9, 2.9)), 0.8), ("add", E((0, -1.6, -1.5), (1.5, 1.7, 1.5)), 0.6)]
    d = []
    for s in (-1, 1):
        e = P(s * 1.95, -1.75, 0.35)
        f.append(("sub", Sphere(e, 2.12), 0.15))
        d.append(("add", faceted(e, 1.95), 0.0))
        d.append(("add", lock(P(s * 0.55, -2.9, -1.5), R @ np.array([s * 0.25, -1.0, -0.5]), 2.3, 0.62, R @ np.array([1.0, 0, 0]), R @ np.array([0, -0.2, -1.0]), t=0.5), 0.15))  # palps
        d.append(("add", Sphere(P(s * 0.95, -1.9, 2.6), 0.62), 0.3))  # antenna socket
        d.append(("add", antenna(P(s * 0.95, -1.9, 2.5), s, R), 0.12))
        for i in range(6):  # lashes of fur round the outer rim of the eye
            a = math.radians(-60 + 34 * i)
            o = np.array([s * math.cos(a), 0, math.sin(a)])
            d.append(("add", lock(P(*(np.array([s * 1.95, -0.7, 0.35]) + o * 1.75)), R @ (o + (0, 0.25, 0)), 2.1, 0.55, R @ np.cross(o, (0, 1.0, 0)), R @ (o * 0.3 + np.array([0, 1.0, -0.4])), t=0.42), 0.12))
        for i in range(6):  # scowling brow: a ridge of locks swept up and out over the eyes
            u = i / 5
            d.append(("add", lock(P(s * (0.3 + 3.0 * u), -3.0 + 1.5 * u * u, 1.55 + 1.05 * u), R @ np.array([s * (0.55 + 0.3 * u), -0.75 + 0.5 * u, 0.55]), 2.3, 0.6, R @ np.array([s * 0.6, 0, -0.8]), R @ np.array([s * 0.9, 0.6, 0.25]), t=0.5), 0.14))
    for ring, (z, rad, n) in enumerate(((-0.6, 3.3, 11), (1.2, 3.2, 10), (2.5, 2.1, 7))):  # fur down the back of the head
        for i in range(n):
            b = math.radians(-12 + 204 * (i + 0.5 * (ring % 2)) / (n - 0.5))
            o = np.array([math.cos(b), math.sin(b), 0])
            d.append(("add", lock(P(o[0] * rad, 0.2 + o[1] * rad * 0.82, z), R @ (o * 0.8 + (0, 0, 0.1)), 3.3 * rng.uniform(0.85, 1.15), 0.68, R @ np.array([-o[1], o[0], 0]), R @ (o * 0.3 + np.array([0, 0, -1.0])), t=0.42, wob=rng.uniform(-0.12, 0.12)), 0.13))
    a = np.linspace(0, 2 * math.pi * 1.35, 16)  # coiled proboscis
    rr = 1.4 - 0.62 * a / a[-1]
    d.append(("add", cord([P(0, -2.8, -1.9)] + [P(0, -5.0 - r * math.sin(t), -3.2 + r * math.cos(t)) for t, r in zip(a, rr)], [0.5] + [0.44 - 0.004 * i for i in range(16)]), 0.05))
    for i, x in enumerate((-1.2, -0.4, 0.4, 1.2)):  # crest between the antennae
        d.append(("add", lock(P(x, -1.6 + 0.2 * abs(x), 2.5), R @ np.array([x * 0.2, -0.3, 1.0]), 2.9, 0.55, R @ np.array([1.0, 0, 0]), R @ np.array([x * 0.2, 1.0, 0.0]), t=0.45, wob=0.1 * (-1) ** i), 0.12))
    return f, d, float(P(0, 0.2, 3.1)[2])


# ------------------------------------------------------------------ bridge and river
def rivet(p):
    return ("add", Sphere(p, config.fdm_pick(0.34, 0.45)), 0.02)


def strut(a, b, w, t, nrm):
    """Flat bar from a to b, half width w, half thickness t, broad side facing nrm."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    x = _n(b - a)
    n = _n(np.asarray(nrm, float) - x * (x @ nrm))
    return Box((a + b) / 2, (np.linalg.norm(b - a) / 2, w, t), 0.08, np.stack([x, np.cross(n, x), n], 1))


def moth(p, n, up, r=1.0):
    """Small moth at rest on a surface with normal n, head toward `up`."""
    n = _n(n)
    v = _n(np.asarray(up, float) - n * (n @ np.asarray(up, float)))
    M = np.stack([np.cross(v, n), v, n], 1)
    P = lambda *q: np.asarray(p, float) + r * (M @ np.asarray(q, float))  # noqa: E731
    t = config.fdm_pick(0.32, 0.6)  # half thickness of the wings
    ops = [("add", Ellipsoid(P(0, 0, 0.35), r * np.array([0.36, 1.1, 0.42]), M), 0.03)]
    for s in (-1, 1):
        ops.append(("add", Ellipsoid(P(s * 0.85, -0.05, 0.12), r * np.array([1.05, 0.62, t]), M @ rot_matrix(0, s * 12, s * 24)), 0.05))
        ops.append(("add", Ellipsoid(P(s * 0.6, -0.75, 0.05), r * np.array([0.75, 0.55, t]), M @ rot_matrix(0, s * 10, -s * 25)), 0.05))
    return ops


def bridge_ops(H):
    B = H + BEAM
    t = config.fdm_pick(0.42, 0.55)
    x0, x1 = -16.4, 18.0
    xm, xl = (x0 + x1) / 2, (x1 - x0) / 2
    ops = [("add", Box((xm, 0, B - t), (xl, 1.75, t), 0.08), 0.0), ("add", Box((xm, 0, B - 3.4 + t), (xl, 1.75, t), 0.08), 0.0), ("add", Box((xm, 0, B - 1.7), (xl, 0.5, 1.6), 0.05), 0.08)]
    for x in np.arange(x0 + 1.0, x1, 1.72):  # rivets along the flanges
        for y in (-1.25, 1.25):
            if abs(abs(x) - 3.9) > 2.2 and not 6.6 < x < 11.8:
                ops.append(rivet((x, y, B)))
        for y in (-1.75, 1.75):
            ops.append(rivet((x, y * 0.72, B - 3.4)))
    for x in (-8.3, -4.2, 4.2, 8.3):  # web stiffeners
        ops.append(("add", Box((x, 0, B - 1.7), (0.35, 1.45, 1.6), 0.05), 0.05))
    # torn ends: jagged bites
    for x, z, y, r in ((x0, B, -1.4, 0.9), (x0 - 0.2, B - 1.6, 0, 1.3), (x0, B - 3.2, 1.2, 1.0), (x0, B, 1.6, 1.2), (x1, B, 1.5, 1.2), (x1 + 0.2, B - 0.2, -0.9, 0.7), (x1, B - 3.3, 1.4, 0.9)):
        r *= config.fdm_pick(1.0, 0.6)
        ops.append(("sub", Ellipsoid((x, y, z), (r * 1.5, r * 0.7, r)), 0.05))
    top = B - 3.4
    for px in POSTS:  # laced columns on concrete footings
        ops.append(("add", Displace(Box((px, 0, H + 0.6), (2.7, 2.7, 1.3), 0.25), lambda X, Y, Z, q=Noise3(1.3, 5): 0.14 * q(X, Y, Z), 0.15), 0.1))
        zc, zh = (H + 1.6 + top) / 2, (top - H - 1.6) / 2 + 0.2
        for s in (-1, 1):
            ops.append(("add", Box((px + s * 1.35, 0, zc), (t, 1.5, zh), 0.06), 0.0))
            n = 4
            zs = np.linspace(H + 2.2, top - 0.2, n + 1)
            for i in range(n):  # zigzag lacing on both faces
                a = 1 if i % 2 else -1
                ops.append(("add", strut((px + a * 1.35, s * 1.35, zs[i]), (px - a * 1.35, s * 1.35, zs[i + 1]), config.fdm_pick(0.42, 0.55), config.fdm_pick(0.34, 0.5), (0, 1.0, 0)), 0.03))
            for i in range(n + 1):
                ops.append(rivet((px + (1.35 if i % 2 else -1.35), s * 1.66, zs[i])))
        ops.append(("add", Box((px, 0, H + 2.1), (2.1, 2.1, t), 0.08), 0.0))
        for a in (-1, 1):
            for b in (-1, 1):
                ops.append(("add", Disc((px + a * 1.75, b * 1.75, H + 2.7), (0, 0, 1), 0.4, 0.35), 0.0))  # anchor bolts
    for s in (-1, 1):  # braces from the column feet to the middle of the beam, gusset plates
        a, b = np.array([s * 11.2, 0, H + 2.6]), np.array([s * 1.6, 0, top + 0.2])
        ops.append(("add", strut(a, b, 0.8, config.fdm_pick(0.4, 0.55), (0, 1.0, 0)), 0.0))
        ops.append(("add", strut(a + (0, 0, -0.65), b + (0, 0, -0.65), 0.75, t, (0, 0, 1.0)), 0.0))
        for u in np.linspace(0.12, 0.88, 7):
            for y in (-1, 1):
                ops.append(rivet(a + (b - a) * u + (0, y * 0.42, 0.15)))
        g = np.array([s * 12.5, 0, B - 3.6])
        for y in (-1, 1):
            ops.append(("add", Box(g + (0, y * 1.85, 0), (2.5, config.fdm_pick(0.36, 0.5), 1.7), 0.2), 0.0))
            for dx in (-1.8, -0.6, 0.6, 1.8):
                for dz in (-1.1, 1.1):
                    ops.append(rivet(g + (dx, y * 2.2, dz)))
    ops.append(("add", Box((0, 0, top - 0.6), (3.0, 0.75, 1.0), 0.2), 0.0))
    for y in (-1, 1):
        for x in (-2.2, -0.75, 0.75, 2.2):
            ops.append(rivet((x, y * 0.75, top - 0.8)))
    # eyebar chain from the broken end down into the river
    J = [np.array([16.4, 0.0, B - 1.7]), np.array([17.2, -7.6, H + 6.0]), np.array([12.4, -15.4, H + 1.4]), np.array([6.6, -20.4, H - 0.4])]
    for i, (a, b) in enumerate(zip(J[:-1], J[1:])):
        n = _n(np.cross(b - a, (0, 0, 1.0)))
        for o in ((-1.05, 1.05) if i % 2 == 0 else (0.0,)):
            q = n * o
            th = 0.46 if o else 0.6
            th = config.fdm_pick(th, max(th, 0.56))
            ops.append(("add", strut(a + q, b + q, 0.66, th, n), 0.0))
            for e in (a, b):
                ops.append(("add", Disc(e + q, n, 1.45, th), 0.12))
    for i, j in enumerate(J[:-1]):
        n = _n(np.cross(J[i + 1] - J[i], (0, 0, 1.0)))
        ops.append(("add", Disc(j, n, 0.72, 2.0), 0.0))  # pins
    return ops


SLAB_C, SLAB_R = np.array([-8.4, -13.6, 0.9]), rot_matrix(5, 4, 14)


def slab_ops(H):
    """Piece of the roadway: broken edges, kerb, lane marks, reinforcing bars; the lamp post stands on it."""
    c, M = SLAB_C + (0, 0, H), SLAB_R
    P = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    n1, n2 = Noise3(2.6, 11), Noise3(0.9, 12)
    tall = Box(P(0, 0, -1.4), (8.8, 5.6, 6.0), 0.15, M)  # broken on its sides only, then cut off flat at the top

    def slab(X, Y, Z):
        w = (X - c[0]) * M[0, 2] + (Y - c[1]) * M[1, 2] + (Z - c[2]) * M[2, 2]
        return np.maximum(tall(X, Y, Z) + 0.75 * n1(X, Y, 0.35 * Z), w - 1.2 + 0.05 * n2(X, Y, Z))
    ops = [("add", Func(slab, c - (11.5, 9.5, 3.0), c + (11.5, 9.5, 4.0)), 0.0)]
    ops.append(("add", Box(P(-0.4, -4.1, 1.5), (7.6, 0.9, 0.75), 0.18, M), 0.0))  # kerb
    for x in (-4.4, 0.0, 4.4):
        ops.append(("sub", Box(P(x, -4.1, 2.1), (0.16, 1.2, 0.6), 0.0, M), 0.05))
    for x in (-5.4, -0.6, 4.4):  # lane marks
        ops.append(("add", Box(P(x, 3.4, 1.18), (1.5, 0.5, 0.22), 0.06, M), 0.0))
    ops.append(("sub", cord([P(-1.2, -3.1, 1.25), P(1.0, -0.8, 1.25), P(0.8, 1.2, 1.25), P(2.8, 3.0, 1.25), P(3.0, 6.0, 1.25)], [0.3, 0.34, 0.24, 0.32, 0.36]), 0.05))  # crack
    ops.append(("sub", cord([P(0.9, 0.6, 1.25), P(-2.2, 1.6, 1.25), P(-4.0, 1.2, 1.25)], [0.28, 0.26, 0.2]), 0.05))
    r = config.r_haft(0.45)
    for y, dz in ((-1.8, 0.5), (0.4, -0.1), (2.4, 0.7)):  # bent reinforcing bars
        ops.append(("add", cord([P(7.6, y, 0.1), P(9.4, y, 0.1), P(10.8, y + 0.3, 0.3 + dz), P(11.6, y + 0.6, 1.2 + dz)], [r] * 4), 0.05))
    return ops


def lamp_ops(H):
    x, y, zg = LAMP + (0, 0, H)
    z0 = H + 1.6
    zt = zg - GLOBE - 0.5
    D = lambda z, r, t: ("add", Disc((x, y, z), (0, 0, 1), r, t), 0.05)  # noqa: E731

    def shaft(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - x, Y - y, Z)
        t = np.clip((Z - z0) / (zt - z0), 0, 1)
        r = 1.05 - 0.28 * t + 0.09 * np.cos(8 * np.arctan2(Y, X)) * _smoothstep(z0 + 3.2, z0 + 3.8, Z) * config.fdm_pick(1.0, 0.7)
        return np.maximum(np.sqrt(X ** 2 + Y ** 2) - r, np.maximum(z0 - 1 - Z, Z - zt))
    ops = [("add", Func(shaft, (x - 1.3, y - 1.3, z0 - 1), (x + 1.3, y + 1.3, zt)), 0.0), D(z0 + 0.3, 2.0, 0.6), D(z0 + 1.3, 1.6, 0.6), D(z0 + 2.4, 1.3, 0.8), D(z0 + 3.5, 1.5, 0.32), D(z0 + 7.2, 1.2, 0.32),
           D(zt - 0.9, 1.15, 0.3), D(zt - 0.1, 1.5, 0.4), D(zt + 0.6, 1.85, 0.35)]
    for i in range(6):
        a = i * math.pi / 3
        ops.append(rivet((x + 1.6 * math.cos(a), y + 1.6 * math.sin(a), z0 + 0.95)))
    ops.append(("add", Sphere((x, y, zg), GLOBE), 0.05))
    for i in range(4):  # cage of the globe
        a = math.radians(20 + 45 * i)
        ops.append(("add", Torus((x, y, zg), (math.cos(a), math.sin(a), 0), GLOBE + 0.05, config.fdm_pick(0.24, 0.36)), 0.03))
    ops.append(("add", Torus((x, y, zg), (0, 0, 1), GLOBE + 0.05, config.fdm_pick(0.26, 0.38)), 0.03))
    return ops


def river(H, seed):
    """Running water, broken into rings and streaks round the footings and the slab."""
    a, b = Noise2(3.4, seed), Noise2(1.3, seed + 1)

    def top(X, Y):
        w = 0.25 * np.sin(0.95 * (Y + 0.35 * X) + 2.2 * a(X * 0.5, Y)) + 0.10 * np.sin(2.3 * (Y + 0.2 * X) + 2.5 * b(X * 0.6, Y))
        for px in POSTS:
            d = np.maximum(np.maximum(np.abs(X - px), np.abs(Y)) - 2.7, 0) * 0.5 + np.maximum(np.hypot(X - px, Y) - 3.0, 0) * 0.5
            f = np.exp(-d / 2.2)
            w = w * (1 - 0.8 * f) + 0.32 * np.cos(d * 3.4) * f
        q = np.stack([X - SLAB_C[0], Y - SLAB_C[1]])
        c, s = math.cos(math.radians(14)), math.sin(math.radians(14))
        u, v = np.abs(c * q[0] + s * q[1]) - 8.8, np.abs(-s * q[0] + c * q[1]) - 5.6
        d = np.hypot(np.maximum(u, 0), np.maximum(v, 0))
        f = np.exp(-d / 1.8)
        return H + 0.4 + w * (1 - 0.8 * f) + 0.3 * np.cos(d * 3.6) * f

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        r = np.sqrt(X ** 2 + Y ** 2)
        t = top(X, Y)
        t = t + (H - 0.3 - t) * _smoothstep(22.4, 23.8, r)
        return 0.75 * (Z - t)
    return Func(fn, (-24, -24, H - 0.6), (24, 24, H + 1.4))


def sculpt(H, seed):
    global TOP
    rng = np.random.default_rng(seed)
    f = Field((-24.4, -24.4, H - 0.9), (24.4, 24.4, H + 46.0), config.vox(config.fdm_pick(0.125, 0.13)))
    f.add(river(H, seed))
    f.apply_ops(slab_ops(H))
    f.apply_ops(bridge_ops(H) + lamp_ops(H))
    B = H + BEAM
    root = np.array([0, 0, B]) + S * np.array([0, 2.6, 11.4])
    g = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)  # the figure, on the same grid
    g.d = g.d[:f.d.shape[0], :f.d.shape[1], :f.d.shape[2]]
    g.apply_ops([("add", wing(root + (s * 0.4, 0, dz), s, k), 0.25) for s in (-1, 1) for k, dz in (("H", -1.6), ("F", 0.0))])
    for s in (-1, 1):  # fur over the wing roots
        for i in range(5):
            p = root + (s * (0.9 + 0.55 * i), 0.2 + 0.2 * i, 3.2 - 1.6 * i)
            g.add(lock(p, (s * 0.9, 0.75, 0.25), 3.4, 0.7, (0, 0.3, 1.0), (s * 0.8, 0.3, -0.6), t=0.5), 0.2)
    for z, xs in ((-3.4, (-0.8, 0.8)), (-1.4, (-1.5, 0.0, 1.5)), (0.6, (-0.8, 0.8)), (2.4, (-1.5, 0.0, 1.5))):  # and down the seam between them
        for x in xs:
            g.add(lock(root + (x, 1.0 + 0.25 * abs(x), z + 0.8), (x * 0.25, 0.9, -0.2), 3.5, 0.75, (1.0, 0, 0), (x * 0.1, 0.25, -1), t=0.5, wob=0.08), 0.18)
    g.apply_ops(body_ops(H))
    g.apply_ops(ruff(H, rng))
    flesh, det, TOP = head_ops(H, rng)
    TOP -= H
    g.apply_ops(flesh)
    g.apply_ops(det)
    f.d = np.minimum(f.d, g.d)
    lx, ly, _ = LAMP
    ms = moth((lx - 0.55, ly - 0.75, H + 11.6), (-0.6, -0.8, 0), (0, 0, 1), 0.95) + moth((lx + 0.9, ly - 0.2, H + 8.0), (0.97, -0.2, 0), (0.3, 0, 1), 0.85) + moth((-10.6, -0.3, B), (0, 0, 1), (0.5, 1, 0), 1.15) \
        + moth((14.2, 0.2, B), (0, 0, 1), (-0.8, 0.6, 0), 1.0) + moth((-13.9, 0.2, H + 6.6), (-1, 0, 0), (0, 0.3, 1), 1.0)
    f.apply_ops(ms)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 23.8, f.d.shape)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    parts = m.decompose()
    loose = sorted(round(p.volume(), 2) for p in parts)[:-1]
    if loose:
        print("loose pieces dropped:", loose)
    return max(parts, key=lambda p: p.volume())


def build(seed=1966):
    D = META["diam"]
    _, H, _ = base_dims(D)
    base, _ = textured_base(D, "rocky", seed=seed)
    m = sculpt(H, seed)
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01)
    return no_specks(base + m, n=400)


def measure_height(m):
    """Crown of the head above the base top (wings and antennae excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mothman.py",
#  "items": [
#   {"id": "detail:mothman", "name": "Mothman", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/mothman.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["antennae", "eyespots", "fur ruff", "glowing eyes", "moth wings", "proboscis", "talons"],
#     "pose": ["crouched on a bridge truss, one hand on a street lamp, wings spread"],
#     "race": ["mothman"],
#     "role": ["omen"],
#     "weapons": ["claws"]}}
#  ]}
# ///
