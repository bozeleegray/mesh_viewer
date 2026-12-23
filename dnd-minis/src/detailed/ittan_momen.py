"""Ittan-momen, Medium, 25 mm base: the flying strip of cotton of Japanese folklore (Kagoshima), a bolt of
white cloth about ten metres long that flutters through the night sky and wraps itself round the faces and
necks of people walking home late. Here it has coiled once round a wooden field post and rears up from it
like a cobra, its free end curling over and down towards the viewer with two narrow eyes in the cloth, its
tail trailing along the ground behind and ending in a frayed hem.

Built directly as one signed-distance field in the 25 mm frame: the cloth is a ribbon of thin rounded boxes
laid along a spline, with a rotation-minimising frame twisted from "width along the post" (where it wraps)
to "width across" (where it rises), a gentle flutter ripple, slack folds and frayed threads at both hems;
the eyes are lidded almonds raised on the face of the free end. A capped field post holds the coil, and a
toppled water bucket lies on the path.

Base (earth): a country path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Func, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ittan-momen", "diam": 25.0, "size": "M", "height": 18.0, "color": (236, 232, 222)}
TAGS = {"category": "monster", "race": "ittan-momen", "creature_type": "fey", "role": "strangler",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["living cloth", "flying", "coils", "narrow eyes", "tsukumogami"],
        "pose": "coiled round a field post, rearing up with its free end curled over"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class _Ribbon(Func):
    """Smooth ribbon of half-thickness t swept along the points Q: at each point a width direction (the hint
    orthogonalised against the tangent) and a half-width; the frame and width interpolate linearly along each
    segment, so neighbouring segments meet without seams."""

    def __init__(self, Q, hints, widths, t, ripple=0.0, seed=0, chunk=None):
        Q = [np.asarray(q, float) for q in Q]
        n = len(Q)
        if chunk is not None:
            self.Q, self.S, self.N, self.W, self.t = Q, list(chunk[0]), list(chunk[1]), list(widths), float(t)
            lo = np.min(Q, 0) - max(widths) - t - 0.3
            hi = np.max(Q, 0) + max(widths) + t + 0.3
            Func.__init__(self, self._d, lo, hi)
            return
        T = [_n(Q[min(i + 1, n - 1)] - Q[max(i - 1, 0)]) for i in range(n)]
        S, N = [], []
        for i in range(n):
            h = np.asarray(hints[i], float)
            sd = _n(h - (h @ T[i]) * T[i])
            S.append(sd)
            N.append(_n(np.cross(sd, T[i])))
        Q = [Q[i] + N[i] * ripple * math.sin(i * 0.8 + seed) for i in range(n)]
        self.Q, self.S, self.N, self.W, self.t = Q, S, N, list(widths), float(t)
        self.segs = []
        lo = np.min(Q, 0) - max(widths) - t - 0.3
        hi = np.max(Q, 0) + max(widths) + t + 0.3
        super().__init__(self._d, lo, hi)

    def _d(self, X, Y, Z):
        d = None
        t = self.t
        for i in range(len(self.Q) - 1):
            a, b = self.Q[i], self.Q[i + 1]
            ba = b - a
            L2 = float(ba @ ba) + 1e-12
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            s_raw = (px * ba[0] + py * ba[1] + pz * ba[2]) / L2
            s = np.clip(s_raw, 0.0, 1.0)
            sd = self.S[i][:, None, None, None] * (1 - s) + self.S[i + 1][:, None, None, None] * s if np.ndim(X) == 3 else None
            if sd is None:
                sd = np.multiply.outer(self.S[i], 1 - s) + np.multiply.outer(self.S[i + 1], s)
                nd = np.multiply.outer(self.N[i], 1 - s) + np.multiply.outer(self.N[i + 1], s)
            else:
                nd = self.N[i][:, None, None, None] * (1 - s) + self.N[i + 1][:, None, None, None] * s
            w = self.W[i] * (1 - s) + self.W[i + 1] * s
            qx, qy, qz = px - ba[0] * s, py - ba[1] * s, pz - ba[2] * s
            u = qx * sd[0] + qy * sd[1] + qz * sd[2]
            v = qx * nd[0] + qy * nd[1] + qz * nd[2]
            over = (s_raw - s) * math.sqrt(L2)
            rr = 0.8 * t
            eu, ev, eo = np.abs(u) - (w - rr), np.abs(v) - (t - rr), np.abs(over)
            out = np.sqrt(np.maximum(eu, 0) ** 2 + np.maximum(ev, 0) ** 2 + eo ** 2)
            dd = out + np.minimum(np.maximum(eu, ev), 0.0) - rr
            d = dd if d is None else np.minimum(d, dd)
        return d


def build(seed=5131):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.07))
    nz = Noise3(0.6, seed)
    G = H + 0.2
    t = 0.4
    # ---- field post, split at the top
    pc = np.array([2.6, 3.4])
    post = lambda X, Y, Z: 0.06 * nz(X, Y, Z)
    f.add(Displace(Cone(np.array([pc[0], pc[1], G - 0.5]), np.array([pc[0], pc[1], G + 9.4]), 1.0, 0.85), post, 0.07), k=0.2)
    f.add(Cone(np.array([pc[0], pc[1], G + 9.3]), np.array([pc[0], pc[1], G + 9.9]), 0.95, 0.5), k=0.15)  # weathered cap
    for a in (20, 140, 260):  # weathered grain grooves
        r = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))]) * 0.98
        f.sub(Cone(np.array([pc[0] + r[0], pc[1] + r[1], G + 0.8]), np.array([pc[0] + r[0] * 0.86, pc[1] + r[1] * 0.86, G + 8.8]), 0.09), k=0.03)
    # ---- the cloth: tail on the ground, one coil round the post, rearing body, curled free end
    rw = 1.0 + t + 0.15  # wrap radius
    pts, hints, widths = [], [], []
    tail = [np.array([-7.2, 7.0, G + 0.35]), np.array([-5.0, 7.6, G + 0.4]), np.array([-2.4, 6.6, G + 0.45]),
            np.array([0.0, 5.4, G + 0.9])]
    for p in tail:
        pts.append(p); hints.append(np.array([0.3, 1.0, 0])); widths.append(1.35)
    for j in range(13):  # coil: angle 150 -> 510 degrees, rising
        a = math.radians(150 + 30 * j)
        pts.append(np.array([pc[0] + rw * math.cos(a), pc[1] + rw * math.sin(a), G + 1.9 + 0.42 * j]))
        hints.append(np.array([0, 0, 1.0])); widths.append(1.35)
    rise = [np.array([pc[0] - 0.4, pc[1] - 2.4, G + 8.4]), np.array([1.2, -0.2, G + 11.6]), np.array([0.4, -1.6, G + 14.6]),
            np.array([0.0, -3.0, G + 16.7]), np.array([-0.1, -4.8, G + 17.3]), np.array([-0.2, -6.3, G + 15.8]),
            np.array([-0.2, -6.7, G + 13.6])]
    for i, p in enumerate(rise):
        pts.append(p); hints.append(_n(np.array([1.0, 0, 0.2 * (1 - i / 6)]))); widths.append(1.4 + 0.25 * i / 6)
    # densify along a spline, carrying hints and widths
    S = spline(pts, 4)
    m = len(S)
    idx = np.linspace(0, len(pts) - 1, m)
    Hs = [_n(np.array([np.interp(u, range(len(pts)), [h[c] for h in hints]) for c in range(3)])) for u in idx]
    Ws = [float(np.interp(u, range(len(pts)), widths)) for u in idx]
    Ws[0] *= 0.9
    rib = _Ribbon(S, Hs, Ws, t, ripple=0.12, seed=seed)
    for j in range(0, m - 1, 5):  # add in short chunks so each is evaluated only near itself
        ch = _Ribbon(rib.Q[j:j + 6], [0] * 6, rib.W[j:j + 6], t, chunk=(rib.S[j:j + 6], rib.N[j:j + 6]))
        f.add(ch, k=0.02)
    segs = []
    for i in range(m - 1):
        c = (rib.Q[i] + rib.Q[i + 1]) / 2
        side, nrm = _n(rib.S[i] + rib.S[i + 1]), _n(rib.N[i] + rib.N[i + 1])
        segs.append((c, side, nrm, _n(rib.Q[i + 1] - rib.Q[i]), 0.5 * (Ws[i] + Ws[i + 1])))
    # slack folds: a few raised creases across the rising body
    for i in range(int(m * 0.62), m - 6, 5):
        c, side, nrm, d, w = segs[i]
        f.add(Cone(c - side * (w - 0.25) + nrm * 0.18, c + side * (w - 0.25) + nrm * 0.18 + d * 0.5, 0.2), k=0.12)
    # frayed threads at both hems
    rng = np.random.default_rng(seed)
    for c, side, nrm, d, w in (segs[0], segs[-1]):
        sgn = -1.0 if c is segs[0][0] else 1.0
        edge = c + d * sgn * 0.6
        for s in np.linspace(-w + 0.25, w - 0.25, 6):
            L = rng.uniform(0.45, 0.85)
            f.add(Cone(edge + side * s, edge + side * (s + rng.uniform(-0.15, 0.15)) + d * sgn * L, rf(0.24), rf(0.22)), k=0.05)
    # ---- the eyes: two narrow lidded almonds on the face of the free end
    c, side, nrm, d, w = segs[-7]
    face = nrm if nrm[1] < 0 else -nrm  # the side looking at the viewer
    for sx in (-1, 1):
        e = c + side * sx * 0.62 + face * (t - 0.05)
        Rm = np.column_stack([side, d, face])
        f.add(Ellipsoid(e, (0.52, 0.24, 0.24), Rm @ rot_matrix(0, 0, sx * 12)), k=0.06)  # lid ridge
        f.sub(Ellipsoid(e + face * 0.12, (0.42, 0.12, 0.14), Rm @ rot_matrix(0, 0, sx * 12)), k=0.03)  # slit
        f.add(Sphere(e + face * 0.02, rf(0.2)), k=0.02)  # pupil
    HEAD_TOP = float(max(p[2] for p in S) + t - H)
    # ---- a toppled water bucket on the path
    bc = np.array([-5.2, -3.6, G + 1.1])
    ax = _n(np.array([1.0, -0.5, 0.05]))
    f.add(Cone(bc - ax * 1.1, bc + ax * 1.1, 1.05, 1.2), k=0.1)
    f.sub(Cone(bc - ax * 0.55, bc + ax * 1.6, 0.42, 0.55), k=0.05)
    for s in (-0.55, 0.65):
        f.add(Torus(bc + ax * s, ax, 1.14 + 0.07 * s, 0.13), k=0.03)  # hoops
    f.add(Tube(spline([bc + ax * 0.9 + np.array([0, 0, 1.15]), bc + ax * 1.8 + np.array([0.2, 0.3, 0.6]),
                       bc + ax * 2.0 + np.array([0, 0, -0.85])], 3), [rf(0.2)] * 7), k=0.04)  # rope handle
    for j, (x, y) in enumerate(((-3.6, -5.6), (-2.2, -6.6), (-1.0, -5.0))):  # spilled water puddle rims
        f.add(Ellipsoid(np.array([x, y, G - 0.05]), (1.2, 0.8, 0.12), rot_matrix(0, 0, 30 * j)), k=0.3)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the rearing cloth above the base top."""
    return HEAD_TOP
