"""Apep (Apophis), Large, 50 mm base: the serpent of chaos of Egyptian myth, risen from the waters of the underworld to
swallow the sun. One coil has caught the barque of Ra by the stern; Set stands at the prow and drives his spear up
into its jaw, as he does every night.

Detail pass: sculpted from scratch in place of the enlarged Giant Poisonous Snake with knives in it.
- Body: one long, tapering serpent (`_Serpent`): tail curling out of the water, a coil over the stern, a hump behind and
  a tall neck. Overlapping scales, a raised row along the back and broad belly plates are measured in the frame of the
  spine (`_skin`), so the rows follow every bend.
- Head: heavy jaws open wide, swept brow horns, slit eyes, folds of skin at the corners of the mouth, fangs and teeth,
  forked tongue, plated skin (`_plates`).
- Knives: three, sunk in its back, as the temple texts show it.
- Barque: planked hull with papyrus-flower stem and stern, tilted by the weight of the coil (`_hull`), a shrine with Ra
  in the doorway and the sun disc between two cobras on its roof, a steering oar.
- Water: one height field; rings spread from wherever the body or the hull breaks the surface (`_water`). Lotus.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import binary_fill_holes, distance_transform_edt
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, OpList, Sphere, rot_matrix, smax, smin
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Apep", "diam": 50.0, "size": "L", "height": 40.5, "color": (134, 122, 88)}
TAGS = {"category": "monster", "race": "apep", "creature_type": "monstrosity", "role": "serpent of chaos",
        "weapons": ["bite"], "gear": ["solar barque", "knives", "spear"], "armor": "scale",
        "features": ["serpent", "coils", "fangs", "open mouth", "horns", "stabbed with knives", "god with a spear", "water"],
        "pose": "rearing over the barque it has caught"}
FIG_TOP = None
WATER = 1.3  # mean water level above the base top


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def _limb(pts, rs, n=6):
    """Seamless tapering tube through pts with radii rs."""
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


# ------------------------------------------------------------------ the serpent
# centre line (above the base top) from the tail tip to the back of the head, with the direction its back faces
PATH = [((20.6, -1.5, 11.0), (1, 0.3, 0)), ((21.3, -4.3, 8.6), (1, 0, 0.3)), ((20.6, -8.2, 5.0), (1, -0.2, 0.5)),
        ((18.4, -12.6, 1.9), (0.5, -0.4, 1)), ((14.4, -15.9, 0.9), (0.2, -0.5, 1)), ((10.6, -15.2, 2.6), (0, -1, 0.6)),
        ((9.0, -11.8, 6.3), (0, -0.7, 0.8)), ((8.0, -7.0, 7.9), (0, 0, 1)), ((7.4, -2.2, 6.0), (0, 0.7, 0.8)),
        ((8.6, 1.9, 2.4), (0.2, 0.8, 0.8)), ((12.6, 5.6, 0.7), (0, 0, 1)), ((15.8, 8.8, 1.9), (0.4, 0, 1)),
        ((13.8, 13.2, 5.9), (0.5, 0.3, 1)), ((8.0, 16.6, 9.2), (0, 0.3, 1)), ((1.0, 17.8, 7.4), (-0.3, 0.3, 1)),
        ((-6.0, 17.6, 2.9), (-0.5, 0.3, 1)), ((-12.2, 14.4, 0.9), (-0.2, 0.2, 1)), ((-16.9, 9.4, 1.6), (-0.4, 0, 1)),
        ((-16.6, 3.9, 4.6), (-0.8, -0.2, 0.7)), ((-12.2, 1.6, 9.4), (-0.7, 0.3, 0.6)), ((-6.4, 3.2, 14.4), (-0.4, 0.8, 0.4)),
        ((-1.0, 6.4, 19.6), (-0.1, 1, 0.1)), ((2.4, 7.8, 25.6), (0.3, 1, 0)), ((2.6, 5.4, 31.2), (0.3, 0.8, 0.6)),
        ((0.2, 0.8, 34.0), (0.1, 0.2, 1)), ((-2.6, -3.2, 33.6), (0, 0, 1))]


class _Serpent:
    def __init__(self, H):
        P = np.array(spline([np.array(p) + (0, 0, H) for p, _u in PATH], 16))
        k = np.linspace(0, len(PATH) - 1, len(P))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.L = s[-1]
        self.s = np.arange(0, self.L, 0.12)
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        ks = np.interp(self.s, s, k)
        U = np.stack([np.interp(ks, np.arange(len(PATH)), [_n(u)[i] for _p, u in PATH]) for i in range(3)], 1)
        U -= self.T * np.einsum("ij,ij->i", U, self.T)[:, None]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)
        self.tree = cKDTree(self.P)

    def r(self, s):
        L = self.L
        return (0.55 + 2.0 * _ss(-6, 40, s) + 1.15 * _ss(36, 74, s) - 1.1 * _ss(L - 42, L - 12, s)
                + 0.45 * _ss(L - 9, L, s))

    def at(self, k):
        """Index of the sample nearest control point k (k may be fractional)."""
        a, b = np.array(PATH[int(k)][0]), np.array(PATH[min(int(k) + 1, len(PATH) - 1)][0])
        return int(self.tree.query(a + (b - a) * (k % 1) + (0, 0, self.P[0][2] - PATH[0][0][2]))[1])


def _skin(f, sp):
    """Trunk and scales in one step: every voxel near the spine is measured in the spine's own frame."""
    q = 8
    cs = [f.lo[i] + f.h * (np.arange(0, f.n[i], q) + q / 2) for i in range(3)]
    G = np.stack(np.meshgrid(*cs, indexing="ij"), -1)
    near = sp.tree.query(G.reshape(-1, 3), distance_upper_bound=5.4 + f.h * q)[0].reshape(G.shape[:3]) < 1e6
    idx = np.nonzero(np.repeat(np.repeat(np.repeat(near, q, 0), q, 1), q, 2)[:f.n[0], :f.n[1], :f.n[2]])
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    _, j = sp.tree.query(X, workers=-1)
    v = X - sp.P[j]
    along = np.einsum("ij,ij->i", v, sp.T[j])
    s = sp.s[j] + along
    a, b = np.einsum("ij,ij->i", v, sp.S[j]), np.einsum("ij,ij->i", v, sp.U[j])
    phi = np.arctan2(a, b)  # 0 = back, +-pi = belly
    r = sp.r(s)
    d = np.sqrt((a / 1.04) ** 2 + (b / 0.98) ** 2) - r * (1 + 0.07 * np.exp(-(phi / 0.35) ** 2))
    m = np.abs(d) < 0.9
    s_, p_, r_ = s[m], phi[m], r[m]
    # overlapping keeled scales on an offset lattice, free edge towards the tail
    ps, na = config.fdm_pick(1.55, 1.8), config.fdm_pick(15, 13)
    u, w = s_ / ps, p_ / (2 * np.pi) * na
    best, second = np.full(len(u), 9.0), np.full(len(u), 9.0)
    lip, keel, cr, cc = (np.zeros(len(u)) for _ in range(4))
    r0 = np.floor(u)
    for dr in (-1, 0, 1, 2):
        row = r0 + dr
        off = 0.5 * (row % 2)
        col = np.round(w - off)
        for dc in (-1, 0, 1):
            du, dv = u - row - 0.5, w - (col + dc + off)
            e = np.abs(du) * 0.96 + np.abs(dv)
            t = e < best
            second = np.where(t, best, np.minimum(second, e))
            lip, keel = np.where(t, -du, lip), np.where(t, np.abs(dv), keel)
            cr, cc = np.where(t, row, cr), np.where(t, col + dc + off, cc)
            best = np.where(t, e, best)
    gap = np.clip((second - best) / 0.38, 0, 1)
    g = np.clip(r_ / 2.6, 0.35, 1.15)
    rel = g * (0.20 * (0.5 - gap ** 0.6) - 0.17 * lip - 0.09 * np.clip(1 - keel / 0.16, 0, 1) * gap)
    crest = np.abs(cc) < 0.3  # the row on the spine stands up as blunt saw teeth
    rel -= crest * g * 0.62 * gap ** 0.8 * np.clip(0.62 + lip, 0, 1.1)
    ph = (s_ / config.fdm_pick(1.45, 1.7)) % 1.0  # belly plates
    scute = 0.3 * (ph - 0.5) + 0.05
    scute = np.where(ph < 0.2, scute + 0.3 * (0.2 - ph) / 0.2, scute) * g
    wb = _ss(2.12, 2.24, np.abs(p_))
    d[m] += (rel * (1 - wb) + (scute + 0.12 * (wb < 0.98) * (wb > 0)) * wb) * _ss(0.8, 4.0, s_)
    d = np.where(j == 0, np.sqrt((X - sp.P[0]) ** 2 @ np.ones(3)) - sp.r(0.0), d)
    d = np.where(j == len(sp.P) - 1, np.maximum(d, along), d)
    f.d[idx] = np.minimum(f.d[idx], d * 0.9).astype(np.float32)


# ------------------------------------------------------------------ head
class _Head:
    """Frames of the two jaws; coordinates are (left, up, forward) from the hinge, in mm."""

    def __init__(self, sp, H):
        self.c = sp.P[-1] + 0.0
        self.f = _n((-0.50, -0.74, -0.34))
        self.u = _n(np.array([-0.10, 0.0, 1.0]) - self.f * (self.f @ np.array([-0.10, 0.0, 1.0])))
        self.s = np.cross(self.u, self.f)
        M = np.stack([self.s, self.u, self.f], 1)
        self.M = Local(self.c, M)
        self.up = Local(self.c, M @ rot_matrix(-16, 0, 0))
        self.lo = Local(self.c, M @ rot_matrix(37, 0, 0))


def _head(f, hd):
    rf, pick = config.r_feature, config.fdm_pick
    A, B, M = hd.up, hd.lo, hd.M
    V = lambda *q: np.array(q, float)  # noqa: E731
    o = OpList()
    # skull: braincase, cheeks, muzzle
    o.add(M.ell((0, 0.1, -1.6), (3.0, 2.7, 3.6)), 1.2)
    o.add(A.ell((0, 1.0, 1.4), (3.3, 2.0, 4.4)), 1.2)
    o.add(A.ell((0, 0.95, 6.4), (2.35, 1.45, 4.6)), 1.2)
    o.add(A.ell((0, 0.9, 10.0), (1.75, 1.25, 1.9)), 0.9)
    for sx in (-1, 1):
        o.add(M.ell((sx * 2.75, -0.2, -0.9), (1.55, 2.0, 3.0), rot_matrix(0, sx * -8, 0)), 0.9)
        # lower jaw
        o.add(_limb([B.p((sx * 2.9, -0.4, -1.0)), B.p((sx * 2.7, -0.75, 3.2)), B.p((sx * 1.75, -0.7, 7.4)), B.p((sx * 0.5, -0.5, 9.9))],
                    [1.35, 1.15, 0.95, 0.9]), 0.5)
    o.add(B.ell((0, -1.1, 3.6), (2.5, 0.75, 5.6)), 0.6)
    o.add(M.ell((0, -2.1, -2.0), (2.5, 2.0, 3.4)), 1.3)
    f.apply_ops(o.ops)
    # mouth
    o = OpList()
    o.sub(A.ell((0, -1.0, 6.0), (1.55, 1.15, 5.2)), 0.35)
    o.sub(M.ell((0, -0.9, 1.6), (1.9, 1.5, 3.2)), 0.4)
    o.sub(B.ell((0, 0.35, 5.0), (1.55, 0.95, 4.6)), 0.35)
    f.apply_ops(o.ops)
    _plates(f, hd)

    o = OpList()
    for z in (3.2, 4.5, 5.8, 7.1, 8.4):  # ridged palate
        o.add(_limb([A.p((-1.25, -0.15, z - 0.4)), A.p((0, 0.16, z + 0.3)), A.p((1.25, -0.15, z - 0.4))], [rf(0.24)] * 3), 0.12)
    for sx in (-1, 1):
        # brow, eye
        o.add(_limb([A.p((sx * 1.6, 2.0, 5.9)), A.p((sx * 2.5, 2.6, 4.0)), A.p((sx * 2.9, 2.7, 1.9)), A.p((sx * 2.7, 2.7, 0.0))],
                    [0.42, 0.72, 0.85, 0.7]), 0.3)
        eye = A.p((sx * 2.55, 1.45, 3.7))
        o.sub(Sphere(eye + A.R @ V(sx * 0.45, 0, 0.1), 0.95), 0.15)
        o.add(Sphere(eye, 0.92), 0.06)
        o.sub(Cone(eye + A.R @ V(sx * 0.95, 0.5, 0.12), eye + A.R @ V(sx * 0.95, -0.5, 0.12), 0.17), 0.04)
        o.add(_limb([A.p((sx * 2.2, 0.75, 5.0)), A.p((sx * 3.05, 0.42, 3.7)), A.p((sx * 3.1, 0.8, 2.3))], [0.25, 0.36, 0.3]), 0.15)
        # horns swept back from the brow, cheek and jaw
        for a, b, c, r0 in (((2.4, 2.6, 0.6), (3.4, 4.0, -2.4), (3.7, 4.4, -6.2), 0.95),
                            ((3.4, 1.2, -1.0), (4.8, 1.8, -3.2), (5.4, 1.8, -5.6), 0.75),
                            ((3.6, -0.9, -1.6), (4.7, -1.2, -3.4), (5.1, -1.6, -5.2), 0.65)):
            o.add(_limb([M.p((sx * a[0], a[1], a[2])), M.p((sx * b[0], b[1], b[2])), M.p((sx * c[0], c[1], c[2]))],
                        [pick(r0, r0 * 1.15), pick(r0 * 0.75, r0 * 0.9), pick(0.32, 0.46)]), 0.25)
        # nostril with a raised rim, canthal ridge
        o.add(A.ell((sx * 0.95, 1.75, 10.3), (0.55, 0.45, 0.7)), 0.25)
        o.sub(Sphere(A.p((sx * 1.2, 1.85, 10.9)), 0.36), 0.08)
        o.add(_limb([A.p((sx * 1.7, 2.05, 5.4)), A.p((sx * 1.35, 1.95, 7.7)), A.p((sx * 0.95, 1.95, 9.8))], [0.4, 0.36, 0.34]), 0.2)
        # skin stretched between the jaws at the corner of the mouth
        for t, z in ((-0.75, 2.6), (-0.1, 3.5), (0.55, 2.7)):
            o.add(_limb([A.p((sx * 2.35, -0.1, z * 0.95)), M.p((sx * 2.25, -1.4, 1.2 + 0.5 * t)), B.p((sx * 2.3, 0.1, z))],
                        [0.5, pick(0.42, 0.52), 0.5]), 0.35)
        # lips
        o.add(_limb([A.p((sx * 2.75, -0.2, 1.8)), A.p((sx * 2.25, -0.15, 5.6)), A.p((sx * 1.6, -0.1, 9.2)), A.p((sx * 0.5, 0.0, 11.3))],
                    [0.5, 0.5, 0.48, 0.45]), 0.2)
        # fangs and teeth
        root = V(sx * 1.25, -0.1, 9.1)
        o.add(A.ell(root + (0, -0.15, 0), (0.7, 0.62, 0.8)), 0.15)
        o.add(_limb([A.p(root), A.p(root + (0, -1.7, 0.55)), A.p(root + (0, -3.3, 0.3)), A.p(root + (0, -4.5, -0.5))],
                    [pick(0.62, 0.8), pick(0.55, 0.7), pick(0.44, 0.56), pick(0.24, 0.44)]), 0.1)
        for z, l in pick(((3.2, 1.0), (4.6, 1.2), (6.0, 1.35), (7.4, 1.25)), ((3.6, 1.2), (6.2, 1.5))):  # fewer, stouter on FDM
            x = 2.25 - 0.155 * (z - 3.2)
            o.add(Cone(A.p((sx * x, -0.2, z)), A.p((sx * (x - 0.05), -0.4 - l, z - 0.35)), pick(0.46, 0.74), pick(0.2, 0.42)), 0.08)
        for z, l in pick(((3.6, 0.9), (5.0, 1.05), (6.4, 1.2), (7.8, 1.5), (9.2, 1.9)), ((4.2, 1.1), (6.7, 1.4), (9.1, 1.9))):
            x = 2.5 - 0.29 * (z - 3.2)
            o.add(Cone(B.p((sx * x, 0.0, z)), B.p((sx * x, 0.45 + l, z - 0.3)), pick(0.46, 0.74), pick(0.2, 0.42)), 0.08)
    # forked tongue, lying along the lower jaw and curling up over the teeth
    tr = pick(0.5, 0.62)
    fk = B.p((0.2, 2.5, 10.3))
    o.add(_limb([B.p((0, -0.6, 1.5)), B.p((0, 0.1, 5.0)), B.p((0.1, 1.2, 8.0)), fk], [0.95, 0.8, 0.65, tr]), 0.15)
    for sx in (-1, 1):
        o.add(_limb([fk, B.p((0.2 + sx * 0.8, 3.2, 11.8)), B.p((0.2 + sx * 1.7, 4.4, 12.9))], [tr, tr * 0.9, tr * 0.75]), 0.06)
    f.apply_ops(o.ops)


def _plates(f, hd):
    """Head shields: Voronoi plates with sunk seams, small on the cheeks and larger on the crown, kept out of the mouth."""
    lo, hi = hd.c - 13.5, hd.c + 13.5
    i0, i1 = f._window(lo, hi)
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    D = f.d[sl]
    k = np.nonzero(np.abs(D) < 0.7)
    X = f.lo + f.h * (np.stack(k, 1) + i0)
    q = (X - hd.c) @ hd.M.R
    inside = np.zeros(len(X), bool)  # mouth: between the two jaw planes
    qa, qb = (X - hd.c) @ hd.up.R, (X - hd.c) @ hd.lo.R
    inside |= (qa[:, 1] < -0.1) & (qb[:, 1] > -0.1) & (q[:, 2] > -0.5)
    rng = np.random.default_rng(5)
    cand = rng.uniform(-13, 13, (60000, 3))
    near = f.sample(cand + hd.c)
    cand = cand[np.abs(near) < 0.35]
    pts = []
    for c in cand:  # dart throwing
        l = hd.M.R.T @ c
        sz = 1.45 if (l[1] > 1.2 and l[2] > 0) else 1.15
        if all((c - p) @ (c - p) > sz * sz for p in pts):
            pts.append(c)
    dd, _ = cKDTree(np.array(pts)).query(X - hd.c, k=2)
    gap = np.clip((dd[:, 1] - dd[:, 0]) / 0.5, 0, 1)
    fade = _ss(-6.0, -2.5, q[:, 2]) * ~inside * _ss(-4.2, -3.2, qb[:, 1])  # and off the front of the neck
    D[k] += (0.24 * (0.5 - gap ** 0.6) * fade).astype(np.float32)


# ------------------------------------------------------------------ barque
BARQUE = Local((0.0, -9.2, 0.0), rot_matrix(0, 0, 17) @ rot_matrix(9, 7, 0))


def _sheer(x):
    return 2.7 + 0.017 * x * x


def _hull(L):
    rim, pick = config.fdm_pick(0.85, 1.05), config.fdm_pick
    c, R = L.c, L.R

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * X + R[1, i] * Y + R[2, i] * Z for i in range(3))
        ax = np.clip(np.abs(x), 0, 13.6)
        top, keel = _sheer(ax), -2.6 + 0.03 * ax ** 2
        q = np.clip((z - keel) / (top - keel), 0, 1.0)
        hw = 4.0 * (1 - (ax / 13.7) ** 2.4) * q ** 0.45 + 0.25
        side = (np.abs(y) - hw) * 0.85
        # planks: clinker strakes, each overlapping the one below, with butt joints
        st = q * 5.0
        k, fr = np.floor(st), st % 1.0
        side = side + 0.2 * (np.where(fr < 0.7, fr / 0.7, (1 - fr) / 0.3) - 0.5) * (np.abs(x) < 12.5)
        jt = np.abs(((x + k * 2.3) / 5.2) % 1.0 - 0.5) * 5.2
        side = side + 0.13 * np.clip(1 - jt / 0.16, 0, 1)
        side = side - 0.34 * np.exp(-((z - top + 0.35) / 0.36) ** 2)  # gunwale
        d = smax(smax(smax(side, z - top, 0.35), np.abs(x) - 13.2, 0.3), (keel - z) * 0.85, 0.3)
        deck = np.maximum(np.maximum((np.abs(y) - (hw - rim)) * 0.85, top - 1.1 - z), np.abs(x) - 11.4)
        pl = np.abs((x / pick(1.15, 1.5)) % 1.0 - 0.5)
        deck = deck - 0.12 * np.clip(1 - (0.5 - pl) / 0.13, 0, 1)  # deck boards
        return smax(d, -deck, 0.2)
    ext = np.abs(R) @ np.array([14, 4.8, 5.5])
    mid = L.p((0, 0, 1.8))
    return Func(fn, mid - ext, mid + ext)


def _barque(o, L):
    rf = config.r_feature
    o.add(_hull(L), 0.0)
    for sg, pts in ((-1, [(-11.0, 0, 3.3), (-13.6, 0, 5.2), (-15.3, 0, 7.4), (-15.9, 0, 9.6), (-15.5, 0, 11.2)]),
                    (1, [(11.0, 0, 3.3), (13.2, 0, 5.4), (14.6, 0, 8.6), (14.2, 0, 11.6), (12.6, 0, 13.0)])):
        # stem and stern: papyrus stalks bound with cord, ending in an open flower
        P = [L.p(p) for p in pts]
        o.add(_limb(P, [1.5, 1.15, 0.9, 0.8, 0.8]), 0.5)
        Q = np.array(spline(P, 8))
        for i in (9, 11, 20, 22):
            o.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), np.interp(i, (0, 8, 16, 32), (1.5, 1.15, 0.9, 0.8)), 0.24), 0.05)
        d = _n(Q[-1] - Q[-3])
        W = Local(Q[-1] - d * 0.3, np.stack([L.R[:, 1], np.cross(d, L.R[:, 1]), d], 1))
        o.add(Func(_flower(W), W.p((0, 0, 1.8)) - 3.3, W.p((0, 0, 1.8)) + 3.3), 0.08)
    # shrine: battered walls, torus moulding, cavetto cornice
    z0 = _sheer(0) - 1.3
    S = Local(L.p((0.6, 0, z0)), L.R)
    o.add(S.box((0, 0, 0.3), (3.3, 2.7, 0.5), 0.1), 0.05)
    c, R = S.c, S.R

    def walls(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * X + R[1, i] * Y + R[2, i] * Z for i in range(3))
        g = -0.05 * z + 1.0 * _ss(5.6, 6.9, z) ** 1.6
        d = np.maximum(np.abs(x) - 2.75 - g, np.abs(y) - 2.15 - g)
        flute = 0.09 * np.cos(2 * np.pi * (x + y) / 1.0) * (z > 5.65) * (z < 6.85)
        return np.maximum(smax(d * 0.85 + flute, z - 7.3, 0.2), 0.2 - z)
    ext = np.abs(R) @ np.array([4.0, 3.4, 4.0])
    mid = S.p((0, 0, 3.7))
    o.add(Func(walls, mid - ext, mid + ext), 0.03)
    for sy in (-1, 1):
        o.add(S.cone((-2.55, sy * 1.95, 5.5), (2.55, sy * 1.95, 5.5), 0.3), 0.04)
        for sx in (-1, 1):
            o.add(S.cone((sx * 2.6, sy * 2.0, 0.4), (sx * 2.45, sy * 1.85, 5.5), 0.36), 0.04)
    for sx in (-1, 1):
        o.add(S.cone((sx * 2.55, -1.95, 5.5), (sx * 2.55, 1.95, 5.5), 0.3), 0.04)
    # doorway with Ra standing in it: falcon head under the disc, sceptre
    o.sub(S.box((0, -2.4, 2.8), (1.65, 1.35, 2.35), 0.2), 0.05)
    y = -1.75
    o.add(_limb([S.p((0, y, 0.5)), S.p((0, y, 1.5)), S.p((0, y, 2.5))], [0.72, 0.66, 0.5]), 0.05)
    o.add(S.ell((0, y, 2.95), (0.9, 0.5, 0.55)), 0.15)
    for sx in (-1, 1):
        o.add(_limb([S.p((sx * 0.85, y, 3.1)), S.p((sx * 0.98, y - 0.15, 2.3)), S.p((sx * 0.7, y - 0.65, 1.95))], [0.32] * 3), 0.05)
    o.add(S.ell((0, y - 0.05, 3.8), (0.46, 0.5, 0.45)), 0.08)
    o.add(S.cone((0, y - 0.4, 3.8), (0, y - 0.85, 3.6), 0.28, 0.3), 0.06)
    o.add(S.cone((0.72, y - 0.75, 0.6), (0.72, y - 0.75, 3.6), rf(0.3)), 0.05)
    o.add(S.ell((0, y + 0.1, 4.65), (0.75, 0.42, 0.62)), 0.06)
    for sx in (-1, 1):  # back wall and ends: panelled
        o.sub(S.box((sx * 2.85, 0, 2.9), (0.3, 1.2, 1.9), 0.1), 0.05)
        o.sub(S.box((sx * 1.15, 2.4, 2.9), (0.7, 0.42, 1.9), 0.1), 0.05)
    # the sun disc on the roof, between two rearing cobras
    dc = S.p((0, 0, 10.0))
    Rd = S.R @ rot_matrix(90, 0, 0)
    disc = Local(dc, Rd)
    o.add(Func(_disc(disc, 2.75, 0.72), dc - 3.2, dc + 3.2), 0.0)
    o.add(S.box((0, 0, 7.4), (1.7, 0.95, 0.45), 0.12), 0.1)
    for sx in (-1, 1):
        o.add(_limb([S.p((sx * 1.6, 0, 7.3)), S.p((sx * 3.0, -0.1, 7.7)), S.p((sx * 3.15, 0.0, 9.0)), S.p((sx * 3.0, -0.2, 10.4)), S.p((sx * 3.05, -0.9, 10.9))],
                    [0.5, 0.55, 0.62, 0.5, 0.42]), 0.12)
        o.add(S.ell((sx * 3.1, 0.0, 9.7), (0.85, 0.42, 1.0)), 0.15)
    # steering oar over the stern quarter
    o.add(_limb([L.p((10.6, -3.4, 6.8)), L.p((13.2, -4.6, 0.2))], [config.r_haft(0.48)] * 2), 0.08)
    o.add(Cone(L.p((10.9, -1.6, 3.9)), L.p((11.5, -3.9, 4.6)), 0.5), 0.15)


def _flower(L):
    """Open papyrus flower: a fluted bell with a scalloped, hollow rim."""
    c, R = L.c, L.R

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * X + R[1, i] * Y + R[2, i] * Z for i in range(3))
        rr, pt = np.sqrt(x * x + y * y), np.abs(np.cos(4 * np.arctan2(y, x)))
        out = 0.8 + 1.5 * (np.clip(z, 0, 4) / 3.4) ** 1.7 + 0.26 * (pt - 0.6)
        d = np.maximum(np.maximum((rr - out) * 0.75, z - 3.0 - 0.35 * pt), -z)
        return smax(d, (z - 2.35 - 0.2 * rr) * 0.9, 0.2)
    return fn


def _disc(L, r, t):
    c, R = L.c, L.R

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * X + R[1, i] * Y + R[2, i] * Z for i in range(3))
        rr = np.sqrt(x * x + y * y)
        tt = t + 0.12 * np.exp(-((rr - r + 0.35) / 0.25) ** 2) + 0.3 * np.clip(1 - (rr / (r * 0.8)) ** 2, 0, 1)
        return smax(rr - r, np.abs(z) - tt, 0.25)
    return fn


def _kilt(L):
    """Pleated kilt: a flat-bottomed frustum round the hips."""
    c, R = L.c, L.R

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * X + R[1, i] * Y + R[2, i] * Z for i in range(3))
        r = 1.18 - 0.32 * z + 0.07 * np.cos(12 * np.arctan2(y, x))
        return smax((np.sqrt(x * x + (y * 1.1) ** 2) - r) * 0.85, np.abs(z + 0.4) - 1.1, 0.12)
    return fn


def _set(o, L, target):
    """Set at the prow, both hands on the spear whose point is in the serpent's jaw."""
    pick = config.fdm_pick
    foot = lambda x, y: L.p((x, y, _sheer(x) - 1.15))  # noqa: E731
    fa, fb = foot(-5.6, 0.7), foot(-8.6, -0.5)
    z = np.array([0, 0, 1.0])
    hip = (fa + fb) / 2 + z * 4.7
    fd = _n((target - hip) * (1, 1, 0))
    sd = np.cross(z, fd)  # his left
    chest = hip + z * 2.8 + fd * 0.35
    neck = chest + z * 1.35 + fd * 0.15
    for ft, sg in ((fa, 1), (fb, -1)):
        kn = (ft + hip) / 2 + fd * 0.65 + z * 0.2 + sd * sg * 0.1
        o.add(_limb([hip + (ft - hip) * 0.1, kn, ft + z * 0.4], [0.8, 0.62, 0.5]), 0.1)
        o.add(Cone(ft + z * 0.22 - fd * 0.2, ft + z * 0.12 + fd * 1.0, 0.5, 0.42), 0.1)
    K = Local(hip, np.stack([sd, fd, z], 1))
    o.add(Func(_kilt(K), hip - 2.2, hip + 2.2), 0.0)
    o.add(Torus(hip + z * 0.62, z, 0.86, 0.26), 0.05)
    o.add(K.box((0, 1.12, -0.45), (0.34, 0.26, 1.0), 0.12, rot_matrix(14, 0, 0)), 0.05)  # apron
    o.add(_limb([hip + z * 0.4, (hip + chest) / 2, chest], [0.76, 0.78, 0.95]), 0.15)
    o.add(_limb([chest - sd * 0.95 + z * 0.45, chest + sd * 0.95 + z * 0.45], [0.72, 0.72], 2), 0.3)
    # spear
    grip = chest + fd * 1.55 + z * 0.5
    ax = _n(target - grip)
    rh = config.r_haft(0.45)
    o.add(Cone(grip - ax * 5.2, target, rh), 0.03)
    for sg, at in ((1, 2.3), (-1, -1.6)):
        hand, sh = grip + ax * at, chest + sd * sg * 1.35 + z * 0.55
        el = (hand + sh) / 2 + sd * sg * 0.75 - z * 0.55
        o.add(_limb([sh, el, hand], [0.62, 0.5, 0.46]), 0.12)
        o.add(Sphere(hand, 0.72), 0.08)
    # head: long down-curved snout, tall square-topped ears, wig
    hc = neck + z * 1.05 - fd * 0.15
    look = _n(fd + z * 0.12 - sd * 1.7)  # head turned, so the profile shows from the front
    top = _n(z - look * (z @ look))
    hs = np.cross(top, look)
    o.add(_limb([neck - z * 0.5, hc], [0.6, 0.66]), 0.1)
    o.add(Ellipsoid(hc, (0.82, 1.0, 0.88), np.stack([hs, look, top], 1)), 0.1)
    o.add(_limb([hc + look * 0.5, hc + look * 1.6 + top * 0.1, hc + look * 2.6 - top * 0.35], [0.66, 0.5, pick(0.4, 0.5)]), 0.1)
    for a in (-0.62, 0.0, 0.62):  # wig, in three locks
        o.add(_limb([hc - look * 0.35 + top * 0.2 + hs * a * 0.6, hc - look * 0.95 - top * 0.6 + hs * a, neck - look * 0.95 - z * 0.75 + hs * a * 1.3],
                    [0.55, 0.5, 0.42]), 0.05)
    for sg in (-1, 1):  # ears: widening to a square-cut top
        ea = _n(top + hs * sg * 0.3 - look * 0.28)
        ew = _n(look - ea * (look @ ea))
        E = np.stack([np.cross(ew, ea), ew, ea], 1)
        b = hc + top * 0.5 + hs * sg * 0.42 - look * 0.15
        o.add(Cone(b, b + ea * 1.4, pick(0.36, 0.5)), 0.08)
        o.add(Box(b + ea * 1.6, np.array([pick(0.36, 0.5), 0.55, 1.0]), 0.12, E), 0.1)
    return ax


def _spearhead(o, p, ax):
    """The point, driven up into the lower jaw."""
    o.add(Cone(p, p + ax * 1.0, 0.62, 0.8), 0.05)
    o.add(Cone(p + ax * 1.0, p + ax * 2.9, 0.8, config.fdm_pick(0.25, 0.42)), 0.02)


# ------------------------------------------------------------------ knives, lotus, water
def _knife(o, sp, i, lean, s=1.0):
    """Broad temple knife sunk in the serpent's back at sample i: curved blade, bound grip, pommel."""
    T, U, S = sp.T[i], sp.U[i], sp.S[i]
    up = _n(U + T * lean[0] + S * lean[1])
    wd = _n(T - up * (T @ up))
    F = np.stack([np.cross(wd, up), wd, up], 1)
    K = Local(sp.P[i] + _n(U + S * lean[1] * 0.6) * sp.r(sp.s[i]) * 0.97, F, s)
    pick = config.fdm_pick
    for z, y, w in ((-0.8, 0.25, 1.05), (0.1, 0.1, 1.15), (1.0, 0.0, 1.15), (1.8, 0.0, 1.0)):
        o.add(K.ell((0, y, z), (pick(0.42, 0.6), w, 0.95)), 0.12)
    o.add(K.box((0, 0, 2.7), (0.55, 1.35, 0.36), 0.15), 0.06)
    o.add(K.cone((0, 0, 2.8), (0, 0, 5.4), 0.52, 0.58), 0.05)
    for z in (3.4, 4.0, 4.6):
        o.add(K.cone((0, 0, z - 0.08), (0, 0, z + 0.08), 0.7), 0.04)
    o.add(K.ell((0, 0, 5.8), (0.72, 0.95, 0.55)), 0.06)
    for a in range(0, 360, 60):  # torn scales round the wound
        e = F[:, 0] * math.cos(math.radians(a)) * 1.0 + F[:, 1] * math.sin(math.radians(a)) * 1.6
        o.add(Ellipsoid(K.c + e * s - up * 0.1, (0.5, 0.5, 0.45), F), 0.15)


def _lotus(o, x, y, z, s, rng):
    c = np.array([x, y, z])
    for n, r, h, t in ((8, 1.75, 1.0, 0.0), (6, 1.05, 1.9, 0.4), (3, 0.4, 2.2, 0.2)):
        for i in range(n):
            a = 2 * np.pi * (i + t) / n
            e = np.array([math.cos(a), math.sin(a), 0])
            v = _n(e * (r + 0.25) + (0, 0, h))
            b = np.cross((0, 0, 1.0), e)
            o.add(Ellipsoid(c + v * 0.95 * s + (0, 0, 0.15), np.array([0.62, config.fdm_pick(0.34, 0.5), 1.35]) * s,
                            np.stack([b, np.cross(v, b), v], 1)), 0.05)


def _pad(x, y, z, r, yaw):
    """Lotus leaf floating on the water: raised rim, radial veins, a notch."""
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - x, Y - y, Z - z)
        rr, a = np.sqrt(X * X + Y * Y), np.arctan2(Y, X) - yaw
        a = (a + np.pi) % (2 * np.pi) - np.pi
        h = 0.3 + 0.3 * _ss(r - 0.8, r, rr) + 0.09 * np.cos(a * 11)
        d = smax(rr - r, np.maximum(Z - h, -0.9 - Z), 0.2) * 0.85
        return np.maximum(d, (0.32 - np.abs(a)) * np.minimum(rr, 2.0) * (np.abs(a) < 1.5) - 9 * (np.abs(a) >= 1.5))
    return Func(fn, (x - r, y - r, z - 1), (x + r, y + r, z + 1))


def _water(f, H, R_top, sp, seed):
    """Height field: swell and chop, with rings and a lip of foam round everything standing in the water."""
    X, Y, Z = f.grid()
    x, y = X[:, :, 0], Y[:, :, 0]
    k = int(round((H + WATER - f.lo[2]) / f.h))
    # horizontal distance to what breaks the surface, from the slice of the field at water level
    di = distance_transform_edt(f.d[:, :, k] > 0) * f.h
    a, b, c = Noise2(6.0, seed), Noise2(1.7, seed + 1), Noise2(0.6, seed + 2)
    q = 2 * np.pi * (di / 2.3 + 0.35 * a(x, y))
    h = WATER + 0.28 * a(x, y) + 0.16 * b(x, y) + (0.42 * np.exp(-di / 7.0) + 0.06) * (np.cos(q + 0.35 * np.sin(q)))
    foam = np.exp(-(di / 0.75) ** 2)
    h = h + foam * (0.45 + 0.35 * b(x, y) + 0.22 * c(x, y))
    rr = np.sqrt(x * x + y * y)
    h = h * np.clip((R_top - 0.2 - rr) / 1.5, 0, 1) ** 0.5
    d = np.maximum((Z - H - h[:, :, None]) * 0.72, rr[:, :, None] - (R_top - 0.2))
    f.d = smin(f.d, d.astype(np.float32), 0.12).astype(np.float32)


# ------------------------------------------------------------------ build
def build(seed=4711):
    global FIG_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 41), config.vox(0.155))
    sp = _Serpent(H)
    hd = _Head(sp, H)
    _skin(f, sp)
    _head(f, hd)
    boat = Local(BARQUE.c + (0, 0, H + 1.3), BARQUE.R)
    o = OpList()
    _barque(o, boat)
    jaw = hd.lo.p((0.0, -1.6, 7.2))
    ax = _set(o, boat, jaw)
    _spearhead(o, hd.lo.p((0.0, -0.6, 7.2)), ax)
    for k, lean, s in ((13.1, (-0.35, 0.25), 1.0), (15.2, (0.4, -0.45), 0.9), (21.5, (-0.45, 0.35), 0.95)):
        _knife(o, sp, sp.at(k), lean, s)
    f.apply_ops(o.ops)
    _water(f, H, R_top, sp, seed)
    o = OpList()
    rng = np.random.default_rng(seed)
    for x, y, r, yw in ((-3.6, -19.6, 2.5, 0.6), (1.6, -20.6, 1.8, 2.4), (-8.0, -19.8, 1.6, 4.0), (-19.8, -4.6, 2.2, 1.2)):
        o.add(_pad(x, y, H + WATER + 0.25, r, yw), 0.06)
    _lotus(o, -5.9, -18.2, H + WATER + 0.15, 1.0, rng)
    _lotus(o, -20.2, -1.6, H + WATER + 0.15, 0.85, rng)
    f.apply_ops(o.ops)
    f.d -= config.fdm_pick(0.03, 0.1)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.1)).astype(np.float32)
    solid = f.d < 0  # no sealed air pockets
    f.d[binary_fill_holes(solid) & ~solid] = -f.h
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


def measure_height(m):
    """Top of the reared head above the base top."""
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/apep.py",
#  "items": [
#   {"id": "detail:apep", "name": "Apep", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.5, "preview": "dnd-minis/previews/detail/apep.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert"],
#     "features": ["coils", "fangs", "god with a spear", "horns", "open mouth", "serpent", "stabbed with knives", "water"],
#     "gear": ["knives", "solar barque", "spear"],
#     "origin": ["egyptian"],
#     "pose": ["rearing over the barque it has caught"],
#     "race": ["apep"],
#     "role": ["serpent of chaos"],
#     "weapons": ["bite"]}}
#  ]}
# ///
