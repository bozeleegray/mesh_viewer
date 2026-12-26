"""Guardian Naga, Large, 50 mm base: a goblin has prised the jewel out of its lotus altar, and the guardian has him by the tail.

Detail pass, sculpted from scratch:
- Pose: one heavy coil round the altar, the forepart reared behind it in an S, the great hood spread; the calm, crowned
  human face is turned down on the thief, whom the tail holds wrapped and kicking in the air.
- Body: overlapping keeled scales that shrink with the girth, broad belly scutes, a groove between the two, and three
  temple bands with rows of beads.
- Hood: a curled blade with long ribs and belly scutes in front, scales and a cobra's roundel behind.
- Head: almond eyes under heavy lids, arched brows, lips parted over two fangs, long pierced ears, a tiered crown.
- Goblin: ears back, screaming, one hand shoving at the coil, the other holding the jewel as far away as it will go.
- Base: temple flags, a stepped altar with an open stone lotus and its empty socket, a fluted column stump with a
  creeper, oil lamps, and what the thief dropped: a dagger and a burst sack of coins.
In FDM the scales are larger and shallower, the hood and the goblin's limbs thicker.

Engraved HP 127 (SRD 5.1 Guardian Naga).

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline, PchipInterpolator
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Sphere, rot_matrix, smax, smin
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field

META = {"name": "Guardian Naga", "diam": 50.0, "size": "L", "height": 41.4, "color": (200, 170, 90)}
TAGS = {"category": "monster", "race": "guardian naga", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bite", "spit poison"], "gear": ["crown"], "armor": "none",
        "features": ["serpent body", "cobra hood", "human face", "captured goblin", "lotus altar"],
        "pose": "coiled round an altar, reared, a goblin thief held up in its tail"}
D = META["diam"]
S = None

GOB = Local((13.2, -10.2, 14.6), rot_matrix(10, 12, 24))  # the goblin's waist; it faces its own -y
TURNS = 1.6


def _path():
    """Control points tail tip -> crown of the hood: (point, radius, dorsal direction)."""
    P = []
    for t in np.linspace(0, 1, 12):
        w = math.radians(-50) - 2 * math.pi * TURNS * (1 - t)
        r = 0.62 + 0.9 * t
        u = A(math.cos(w), math.sin(w), 0)
        rad = 1.65 + r + 0.9 * max(0.0, 0.12 - t) / 0.12
        P.append((GOB.p(u * rad + A(0, 0, 2.5 - 5.2 * t)), r, GOB.R @ u))
    P += [(A(*p), r, A(*d)) for p, r, d in (
        ((18.6, -7.8, 7.6), 1.75, (0.9, 0.0, 0.5)), ((19.0, -2.8, 3.6), 2.0, (0.5, 0, 1)), ((17.7, 4.0, 2.4), 2.5, (0.1, 0, 1)),
        ((13.2, 11.2, 2.9), 3.0, (0, 0, 1)), ((5.0, 15.8, 3.4), 3.6, (0, 0, 1)), ((-4.5, 15.6, 3.7), 3.9, (0, 0, 1)),
        ((-12.3, 9.6, 3.9), 4.1, (0, 0, 1)), ((-15.9, 0.2, 4.0), 4.3, (0, 0, 1)), ((-13.0, -9.2, 4.1), 4.4, (0, 0, 1)),
        ((-5.0, -14.2, 4.2), 4.4, (0, 0, 1)), ((3.4, -12.4, 4.5), 4.4, (0, -0.1, 1)), ((8.6, -5.8, 5.4), 4.3, (0.2, -0.1, 1)),
        ((9.6, 1.8, 7.4), 4.2, (0.5, 0.0, 0.9)), ((6.6, 8.2, 11.2), 4.1, (0.65, 0.6, 0.4)), ((2.6, 10.6, 16.6), 3.85, (0.1, 1, 0.1)),
        ((0.8, 10.2, 22.2), 3.5, (-0.30, 1, 0.2)), ((0.8, 8.4, 27.8), 3.1, (-0.38, 1, 0.3)), ((1.4, 5.8, 33.2), 2.6, (-0.42, 1, 0.4)),
        ((2.2, 2.9, 38.0), 1.6, (-0.42, 1, 0.5)), ((2.7, 1.2, 40.2), 0.9, (-0.42, 1, 0.6)))]
    return P


class Serpent:
    """Swept body with scales. s: arc length from the tail tip."""

    def __init__(self, step=0.1):
        P = _path()
        X = np.array([p[0] for p in P])
        u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1) ** 0.7)])
        C = CubicSpline(u, X)
        q = np.linspace(0, u[-1], 6000)
        c = C(q)
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))])
        self.L = s[-1]
        self.s = np.arange(0, self.L, step)
        q = np.interp(self.s, s, q)
        self.c = C(q)
        self.t = C(q, 1)
        self.t /= np.linalg.norm(self.t, axis=1, keepdims=True)
        self.r = PchipInterpolator(u, [p[1] for p in P])(q)
        d = PchipInterpolator(u, np.array([_n(p[2]) for p in P]))(q)
        d -= self.t * (d * self.t).sum(1, keepdims=True)
        self.d = d / np.linalg.norm(d, axis=1, keepdims=True)
        self.side = np.cross(self.d, self.t)
        pick = config.fdm_pick
        self.h0, self.h1 = self.L - 21.5, self.L  # hood
        self.rs = np.where(self.s > self.h0, np.maximum(self.r, np.interp(self.h0, self.s, self.r)), self.r)  # girth that sizes the scales
        self.n = np.where(self.rs > 2.25, pick(26, 15), pick(13, 9))  # scales round the body
        pitch = 2 * math.pi * self.rs / self.n * 1.12
        self.u = np.concatenate([[0], np.cumsum(step / pitch)[:-1]])
        a = np.clip((self.s - self.h0) / (self.h1 - self.h0), 0, 1)
        rise = np.interp(a, [0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.58], [0, 0.13, 0.36, 0.62, 0.84, 0.97, 1.0])
        self.W = 10.6 * np.where(a < 0.58, rise, np.sqrt(np.clip(1 - ((a - 0.58) / 0.42) ** 2, 0, 1)))
        self.W[:-30] = np.convolve(np.pad(self.W, 12, mode="edge"), np.ones(25) / 25, "valid")[:-30]

    def at(self, s):
        i = int(np.clip(round(s / (self.s[1])), 0, len(self.s) - 1))
        return i, self.c[i], np.stack([self.side[i], self.d[i], self.t[i]], 1), self.r[i]

    def shape(self, i, x, y, ax, ds):
        """Distance in the section of sample i at x (to the left), y (dorsal); ax: distance past an end."""
        FDM = config.FDM
        r, W = self.r[i], self.W[i]
        s, u = self.s[i] + ds, self.u[i] + ds * self.n[i] / (2 * math.pi * self.rs[i] * 1.12)
        ph = np.arctan2(x, y)
        rho = np.sqrt(x * x + y * y)
        am = np.clip(r / 4.0, 0.35, 1.0)
        d = rho - r * (1 - 0.07 * np.clip(-np.cos(ph), 0, 1) ** 2)
        flat = np.clip(W / 3.0, 0, 1)  # 1 in the hood

        def diamonds(v, amp):
            p, q = u + v, u - v
            fp, fq = p - np.floor(p), q - np.floor(q)
            e = np.minimum(np.minimum(fp, 1 - fp), np.minimum(fq, 1 - fq))
            e = np.clip(e / 0.3, 0, 1)
            e = e * e * (3 - 2 * e)
            back = 1 - 0.5 * (fp + fq)  # 1 at the free, tailward end
            keel = 0.0 if FDM else 0.2 * np.exp(-((fp - fq) / 0.16) ** 2) * e
            return amp * (e * (0.6 + 0.4 * back) + keel)

        def scutes(amp, n=1.0):
            g = u * n - np.floor(u * n)
            return amp * np.minimum((1 - g) * 1.0 + 0.15, g / 0.12)
        amp = config.fdm_pick(0.27, 0.2) * am
        bel = np.abs(ph) - 2.2
        top = diamonds(ph * self.n[i] / (2 * math.pi), amp)
        low = scutes(amp * 0.95, 0.62)
        k = np.clip(bel / 0.08 + 0.5, 0, 1)
        rel = top * (1 - k) + low * k - 0.8 * amp * np.exp(-(bel / 0.07) ** 2)
        body = d + 0.5 * amp - rel * (1 - flat)
        if W.max() < 0.05:
            return np.where(ax > 0, np.hypot(np.maximum(body, 0), ax) + np.minimum(body, 0), body) * 0.85
        # hood: a blade across the neck, its edges curled forward
        Wm = np.maximum(W, 0.05)
        e = np.clip(np.abs(x) / Wm, 0, 1.3)
        th = config.fdm_pick(0.74, 1.08) + 0.9 * np.clip(1 - e, 0, 1) ** 1.5 * np.clip(Wm / 7, 0, 1)
        yc = 0.5 - 0.034 * x * x
        back = y > yc
        rib = np.abs(np.sin(math.pi * 3.0 * e))
        front = config.fdm_pick(0.2, 0.12) * (1 - rib ** 0.5) * np.clip((e - 0.15) / 0.15, 0, 1)
        central = np.clip((0.45 - e) / 0.06, 0, 1)
        fr = scutes(0.32, 0.62) * central + front * (1 - central) + config.fdm_pick(0.42, 0.15) * np.exp(-((e - 0.95) / 0.05) ** 2)
        bk = diamonds(x / (2 * math.pi * self.rs[i]) * self.n[i], 0.25)
        mark = self._mark(x, s)
        bk = bk * np.clip((mark - 0.32) / 0.2, 0, 1) * (np.hypot(x, s - self.h0 - 0.57 * (self.h1 - self.h0)) > 4.1) + config.fdm_pick(0.5, 0.36) * np.clip(0.5 - mark / 0.2, 0, 1)  # smooth skin round the mark
        rl = np.where(back, bk, fr)
        blade = smax(np.abs(y - yc) * 0.8 - th - rl * np.clip(Wm / 3, 0, 1), (np.abs(x) - Wm) * 0.8, config.fdm_pick(0.6, 1.3))
        inner = body + 0.25 * flat - np.where(y > 0, bk, low * 0.8) * flat
        out = np.where(W > 0.06, smin(blade, inner, 0.7), body)
        return np.where(ax > 0, np.hypot(np.maximum(out, 0), ax) + np.minimum(out, 0), out) * 0.8

    def _mark(self, x, s):
        """Distance to the monocled cobra's mark on the back of the hood: a ring round an eight-petalled lotus."""
        z = s - (self.h0 + 0.57 * (self.h1 - self.h0))
        q, a = np.hypot(x, z), np.arctan2(x, z)
        ring = np.abs(q - 4.1) - config.fdm_pick(0.42, 0.55)
        petal = q - 1.25 - 1.75 * np.abs(np.cos(4 * a)) ** 0.6
        groove = config.fdm_pick(0.22, 0.4) - np.abs(q - 1.1)  # round the heart of the flower
        return np.minimum(ring, np.maximum(petal * 0.6, groove))

    def add_to(self, f, seg=2.4):
        n = max(1, int(self.L / seg))
        cut = np.linspace(0, len(self.s) - 1, n + 1).astype(int)
        for a, b in zip(cut[:-1], cut[1:]):
            lo, hi = max(0, a - 12), min(len(self.s), b + 13)
            idx = np.arange(lo, hi)
            tree = cKDTree(self.c[idx])
            R = max(self.r[idx].max(), 0) + 0.6
            c = self.c[a:b + 1]
            pts = [c - R, c + R]
            w = self.W[a:b + 1, None]
            if w.max() > 0.1:
                for q in (-1, 1):
                    e = c + self.side[a:b + 1] * w * q
                    e2 = e - self.d[a:b + 1] * (0.034 * w * w)
                    pts += [e - 1.4, e + 1.4, e2 - 1.4, e2 + 1.4]
            pts = np.concatenate(pts)
            cap = R + self.W[idx].max() * 1.15 + 1.0

            def fn(X, Y, Z, idx=idx, tree=tree, cap=cap, lo=lo, hi=hi):
                Q = np.stack([q.ravel() for q in np.broadcast_arrays(X, Y, Z)], 1)
                dist, j = tree.query(Q, distance_upper_bound=cap, workers=-1)
                out = np.full(len(Q), 5.0)
                m = np.nonzero(np.isfinite(dist))[0]
                if len(m):
                    i = idx[j[m]]
                    v = Q[m] - self.c[i]
                    ds = (v * self.t[i]).sum(1)
                    end = ((i == 0) & (ds < 0)) | ((i == len(self.s) - 1) & (ds > 0))
                    inner_end = ((i == lo) & (ds < -0.06) & (lo > 0)) | ((i == hi - 1) & (ds > 0.06) & (hi < len(self.s)))
                    q = self.shape(i, (v * self.side[i]).sum(1), (v * self.d[i]).sum(1), np.where(end, np.abs(ds), 0), np.where(end, 0, np.clip(ds, -0.2, 0.2)))
                    out[m] = np.where(inner_end, 5.0, q)
                return out.reshape(np.broadcast_shapes(X.shape, Y.shape, Z.shape))
            f.add(Func(fn, pts.min(0), pts.max(0)))

    def band(self, f, s, w=1.3):
        """Temple band: a flat ring with two rims and a row of beads."""
        i, c, M, r = self.at(s)
        pick = config.fdm_pick
        F = Local(c, M)

        def fn(X, Y, Z):
            q = (X - c[0], Y - c[1], Z - c[2])
            x, y, z = (M[0, k] * q[0] + M[1, k] * q[1] + M[2, k] * q[2] for k in range(3))
            rho = np.sqrt(x * x + y * y) - r
            rim = np.exp(-((np.abs(z) - w) / 0.26) ** 2) * 0.3
            return smax(rho - 0.32 - rim, np.abs(z) - w - 0.25, 0.15) * 0.8
        f.add(Func(fn, c - r - w, c + r + w), k=0.05)
        n = int(2 * math.pi * r / pick(1.15, 1.9))
        for j in range(n):
            a = 2 * math.pi * j / n
            f.add(F.ell((math.cos(a) * (r + 0.35), math.sin(a) * (r + 0.35), 0), pick((0.4, 0.4, 0.55), (0.6, 0.6, 0.75))), k=0.06)


# ------------------------------------------------------------------ head
def _head_frame(S):
    i, c, M, r = S.at(S.h0 + 0.585 * (S.h1 - S.h0))
    f = _n(-M[:, 1] + A(0.0, 0, 0.12))  # looks down on the thief
    z = _n(A(-0.06, 0, 1.0) - f * f[2])
    return Local(c - M[:, 1] * 5.4 + A(0, 0, 0.2), np.stack([np.cross(-f, z), -f, z], 1), 1.2)


def _head(S):
    H, pick, FDM = _head_frame(S), config.fdm_pick, config.FDM
    f = Field(H.c - 9.0, H.c + 9.5, config.vox(0.058))
    lb = lambda P, q, n=6: _limb([H.p(v) for v in P], [v * H.s for v in q], n)  # noqa: E731
    f.add(H.ell((0, 0.6, 1.0), (2.65, 2.9, 2.9)), k=0.3)
    f.add(H.ell((0, -0.5, -1.0), (2.2, 2.1, 2.5)), k=0.7)
    f.add(H.ell((0, -1.35, -3.0), (1.05, 0.95, 0.75)), k=0.7)  # chin
    f.add(lb([(0, 0.8, -1.5), (0, 2.0, -3.2), (0, 3.2, -4.0)], [1.9, 1.9, 1.7]), k=0.7)  # neck
    f.add(lb([(0, 1.0, 0.6), (0, 3.8, 0.8)], [2.3, 1.8]), k=0.6)
    for s in (-1, 1):
        f.add(H.ell((s * 1.45, -1.55, -0.75), (0.85, 0.75, 0.6)), k=0.6)  # cheekbone
        f.sub(H.ell((s * 1.0, -2.75, 0.18), (0.78, 0.55, 0.42)), k=0.35)  # socket
        f.add(H.ell((s * 1.0, -1.98, 0.12), (0.68, 0.52, 0.40), rot_matrix(0, -s * 7, 0)), k=0.05)  # eyeball
        r = pick(0.13, 0.2)
        f.add(lb([(s * 0.36, -2.38, 0.02), (s * 0.68, -2.53, 0.36), (s * 1.1, -2.46, 0.43), (s * 1.75, -1.95, 0.16)], [r, r * 1.25, r * 1.25, r], 7), k=0.06)  # upper lid
        f.add(lb([(s * 0.36, -2.38, 0.0), (s * 0.8, -2.45, -0.24), (s * 1.3, -2.24, -0.2), (s * 1.75, -1.95, 0.14)], [r * 0.8, r * 0.85, r * 0.85, r * 0.8], 7), k=0.06)
        if not FDM:
            f.sub(H.sphere((s * 0.98, -2.56, 0.08), 0.17), k=0.04)  # pupil
        f.add(lb([(s * 0.3, -2.62, 0.62), (s * 0.85, -2.5, 1.02), (s * 1.5, -2.02, 1.02), (s * 1.98, -1.35, 0.62)], [0.18, 0.24, 0.2, 0.12], 7), k=0.12)  # brow
        f.add(H.ell((s * 0.36, -2.75, -1.02), (0.3, 0.35, 0.25)), k=0.12)  # nostril wing
        # long pierced ear
        f.add(lb([(s * 2.5, -0.1, 1.0), (s * 2.95, 0.25, 1.1), (s * 3.0, 0.4, 0.2), (s * 2.7, 0.0, -0.9), (s * 2.65, -0.2, -2.0)], [0.32, 0.38, 0.38, 0.36, 0.42], 8), k=0.12)
        f.add(H.ell((s * 2.45, 0.2, 0.2), (0.45, 0.6, 1.2)), k=0.2)
        f.add(H.ell((s * 2.7, -0.25, -2.6), (0.62, 0.62, 0.72)), k=0.06)
        f.add(H.cone((s * 2.7, -0.25, -3.0), (s * 2.7, -0.25, -3.9), 0.42, pick(0.3, 0.5)), k=0.06)
    f.add(lb([(0, -2.55, 0.65), (0, -2.85, -0.1), (0, -3.2, -0.85)], [0.27, 0.27, 0.4], 6), k=0.18)  # nose
    # mouth: parted lips, two fangs
    f.add(H.ell((0, -2.2, -1.85), (0.95, 0.6, 0.6)), k=0.35)
    f.sub(H.ell((0, -2.85, -1.88), (0.72, 0.6, pick(0.24, 0.2))), k=0.08)
    f.add(lb([(-0.98, -2.2, -1.86), (-0.45, -2.72, -1.6), (0, -2.76, -1.68), (0.45, -2.72, -1.6), (0.98, -2.2, -1.86)], [0.12, 0.21, 0.2, 0.21, 0.12], 10), k=0.07)
    f.add(lb([(-0.92, -2.2, -1.92), (-0.4, -2.62, -2.2), (0.4, -2.62, -2.2), (0.92, -2.2, -1.92)], [0.12, 0.25, 0.25, 0.12], 8), k=0.07)
    if not FDM:
        for s in (-1, 1):
            f.add(H.cone((s * 0.42, -2.68, -1.62), (s * 0.4, -2.72, -2.12), 0.13, 0.06), k=0.02)
    # crown: diadem, then shrinking tiers to a bud
    def tier(z, r, h, k=0.05):
        cc = H.p((0, 0.75, z))
        f.add(Func(lambda X, Y, Z: _drum(X, Y, Z, cc, H.R, r * H.s, h * H.s), cc - (r + h + 0.3) * H.s, cc + (r + h + 0.3) * H.s), k=k)
    tier(2.05, 2.98, 0.42)
    nb = pick(22, 13)
    for i in range(nb):
        a = 2 * math.pi * i / nb
        f.add(H.sphere((3.0 * math.sin(a), 0.75 - 3.0 * math.cos(a), 2.05), pick(0.26, 0.4)), k=0.04)
    for a in np.radians(np.arange(-135, 136, 45)):  # leaves of the diadem
        o = A(math.sin(a), -math.cos(a), 0)
        big = 1.35 if abs(a) < 0.1 else 1.0
        b = A(0, 0.75, 2.4) + o * 2.75
        f.add(FlatCone(H.p(b), H.p(b + o * 0.25 + A(0, 0, 1.35 * big)), 0.72 * big, pick(0.25, 0.55), pick(0.8, 1.3), side=H.R @ np.cross(o, (0, 0, 1.0)), rr=0.2), k=0.08)
        f.add(H.ell(b + o * 0.35 + A(0, 0, 0.35), (0.3, 0.3, 0.4)), k=0.05)
    for z, r, h in ((2.9, 2.35, 0.5), (3.7, 1.9, 0.42), (4.4, 1.5, 0.4), (5.05, 1.1, 0.36)):
        tier(z, r, h)
        m = max(8, int(2 * math.pi * r / pick(0.75, 1.3)))
        for i in range(m):
            a = 2 * math.pi * i / m
            f.add(H.sphere((r * math.sin(a), 0.75 - r * math.cos(a), z + 0.05), pick(0.22, 0.34)), k=0.04)
    f.add(H.cone((0, 0.75, 1.5), (0, 0.75, 5.4), 2.3, 0.8), k=0.05)
    f.add(H.ell((0, 0.75, 5.75), (0.62, 0.62, 0.75)), k=0.1)
    f.add(H.cone((0, 0.75, 6.0), (0, 0.75, 6.9), 0.42, pick(0.22, 0.5)), k=0.15)
    f.add(H.ell((0, -2.35, 2.35), (0.5, 0.4, 0.62)), k=0.04)  # brow jewel
    f.d -= pick(0.0, 0.03)
    f.fill_voids()
    return f.to_manifold()


def _drum(X, Y, Z, c, R, r, h):
    q = (X - c[0], Y - c[1], Z - c[2])
    x, y, z = (R[0, k] * q[0] + R[1, k] * q[1] + R[2, k] * q[2] for k in range(3))
    return smax(np.sqrt(x * x + y * y) - r, np.abs(z) - h, 0.15)


def _collar(f, S):
    """Pectoral: two strings of beads hung across the front of the neck, with a pendant."""
    pick = config.fdm_pick
    for s0, drop, x1, n, r in ((0.30, 2.6, 4.0, pick(15, 9), pick(0.5, 0.68)), (0.22, 3.4, 3.4, pick(13, 8), pick(0.46, 0.66))):
        for q in np.linspace(-1, 1, n):
            i, c, M, rr = S.at(S.h0 + s0 * (S.h1 - S.h0) - drop * (1 - q * q))
            p = f.surface_point(c + M[:, 0] * q * min(x1, max(S.W[i] * 0.8, rr * 0.8)) + M[:, 1] * 0.2, -M[:, 1], 6.0)
            if p is not None:
                f.add(Sphere(p, r), k=0.05)
                if q == 0 and s0 > 0.25:
                    f.add(Ellipsoid(p - M[:, 2] * 1.0, (0.95, 0.7, 1.2), M), k=0.08)


# ------------------------------------------------------------------ the thief
def _goblin():
    G, pick, FDM = GOB, config.fdm_pick, config.FDM
    f = Field(G.c - A(9.5, 11, 13), G.c + A(9.5, 10, 14), config.vox(0.066))
    lb = lambda P, q, n=6: _limb([G.p(v) for v in P], [max(v, pick(0.3, 0.66)) for v in q], n)  # noqa: E731
    f.add(lb([(0, 0.1, -2.6), (0, -0.1, 0), (0, 0.1, 2.6)], [1.75, 1.75, 2.0]), k=0.3)
    f.add(lb([(-1.9, 0.1, 3.3), (0, 0.2, 3.6), (1.9, 0.1, 3.3)], [0.95, 1.2, 0.95]), k=0.4)
    f.add(lb([(0, 0.0, 3.6), (0, -0.4, 4.9)], [0.9, 0.9]), k=0.3)
    # head thrown back, screaming at the face above
    h = Local(G.p((0, -0.6, 6.3)), G.R @ rot_matrix(-24, 0, -12), 1.0)
    f.add(h.ell((0, 0.25, 0.35), (1.95, 1.85, 1.6)), k=0.3)
    f.add(h.ell((0, -0.7, -0.75), (1.35, 1.2, 1.0)), k=0.4)
    f.sub(h.ell((0, -1.75, -0.85), (0.82, 0.95, 0.72)), k=0.12)
    f.add(_limb([h.p(q) for q in ((-0.9, -1.2, -0.7), (-0.6, -1.6, -1.55), (0, -1.75, -1.75), (0.6, -1.6, -1.55), (0.9, -1.2, -0.7))], [0.25, 0.27, 0.3, 0.27, 0.25], 8), k=0.1)
    f.add(h.ell((0, -1.2, -1.2), (0.4, 0.6, 0.25), rot_matrix(-15, 0, 0)), k=0.06)  # tongue
    for x in (-0.5, 0.5):
        f.add(h.cone((x, -1.72, -1.5), (x, -1.75, -1.02), pick(0.17, 0.26), pick(0.07, 0.18)), k=0.03)
        f.add(h.cone((x * 0.9, -1.72, -0.25), (x * 0.9, -1.78, -0.62), pick(0.15, 0.25), pick(0.07, 0.18)), k=0.03)
    f.add(_limb([h.p(q) for q in ((0, -1.4, 0.45), (0, -2.35, 0.15), (0, -2.75, -0.3))], [0.32, 0.42, 0.3], 6), k=0.15)  # nose
    for s in (-1, 1):
        f.add(h.ell((s * 0.78, -1.32, 0.5), (0.5, 0.42, 0.48)), k=0.05)
        if not FDM:
            f.sub(h.sphere((s * 0.78, -1.78, 0.52), 0.16), k=0.04)
        f.add(_limb([h.p(q) for q in ((s * 0.3, -1.6, 0.95), (s * 0.8, -1.65, 1.18), (s * 1.45, -1.1, 0.85))], [0.2, 0.26, 0.2], 5), k=0.1)
        side = h.R @ A(0, -0.55, 0.83)
        f.add(FlatCone(h.p((s * 1.5, 0.2, 0.3)), h.p((s * 4.9, 1.6, 1.5)), 1.0, pick(0.28, 0.62), pick(0.85, 1.4), side=side, rr=pick(0.3, 0.45)), k=0.2)
        f.sub(FlatCone(h.p((s * 2.1, -0.15, 0.4)), h.p((s * 3.9, 0.85, 1.05)), 0.42, 0.1, 0.42, side=side, rr=0.12), k=0.12)
    for i, (x, y) in enumerate(((0, 0.2), (-0.35, 0.9), (0.3, 1.4))):  # tuft
        f.add(h.cone((x * 0.5, y, 1.6), (x * 1.6, y + 1.5, 2.6 - 0.4 * i), 0.45, pick(0.16, 0.6)), k=0.15)
    # right arm: shoving at the coil; left arm: the jewel held high and away
    f.add(lb([(-1.9, 0.1, 3.3), (-3.9, -0.5, 3.5), (-3.5, -2.2, 2.2)], [0.8, 0.68, 0.6], 3), k=0.2)
    for x in (-0.55, 0, 0.55):
        f.add(lb([(-3.4 + x * 0.5, -2.2, 2.1), (-2.9 + x, -2.95, 1.9), (-2.6 + x * 1.2, -3.2, 1.2)], [0.4, 0.34, 0.27], 5), k=0.08)
    el, wr = A(3.9, -0.6, 4.3), A(3.7, -1.9, 7.6)
    f.add(lb([(1.9, 0.1, 3.3), el, wr], [0.8, 0.66, 0.56], 3), k=0.2)
    f.add(G.sphere(wr, 0.72), k=0.15)
    jc = wr + A(0.1, -0.3, 1.9)
    f.add(Func(lambda X, Y, Z: _gem(X, Y, Z, G.p(jc), G.R, pick(1.4, 1.25)) - pick(0.22, 0.52), G.p(jc) - 2.6, G.p(jc) + 2.6), k=0.02)
    for a in (20, 110, 200, 300):
        o = A(math.cos(math.radians(a)), math.sin(math.radians(a)), 0)
        f.add(lb([wr + o * 0.4 + A(0, 0, 0.2), wr + o * 1.35 + A(0.2, -0.15, 1.0), wr + o * 1.45 + A(0.3, -0.25, 1.9)], [0.4, 0.33, 0.26], 5), k=0.05)
    # kicking legs in ragged breeches
    for s, kn, an, toe in ((-1, (-2.0, -2.6, -4.6), (-2.2, -1.2, -7.4), (-2.6, -3.7, -8.2)), (1, (1.6, -0.5, -5.6), (2.0, 2.4, -7.0), (2.4, 2.4, -9.8))):
        hip = A(s * 0.9, 0, -2.6)
        kn, an, toe = A(kn), A(an), A(toe)
        f.add(lb([hip, kn], [1.25, 0.98], 3), k=0.3)
        f.add(lb([kn, kn * 0.4 + an * 0.6, an], [0.92, 0.75, 0.55], 4), k=0.15)
        f.add(lb([kn + (an - kn) * 0.28 + A(0, 0, 0.1), kn + (an - kn) * 0.36], [1.12, 1.0], 2), k=0.08)  # breeches hem
        d = _n(toe - an)
        w = _n(np.cross(d, A(0, 1, 0.3)))
        f.add(lb([an - d * 0.5, an + d * 1.5], [0.68, 0.72], 3), k=0.2)
        for q in (-0.6, 0, 0.6):
            f.add(lb([an + d * 1.3 + w * q * 0.8, an + d * 2.7 + w * q * 1.5], [0.44, 0.34], 3), k=0.08)
    # belt, crossed strap and knife sheath
    f.add(_limb([G.p((1.85 * math.cos(a), 0.1 + 1.85 * math.sin(a), -2.9)) for a in np.linspace(0, 2 * math.pi, 17)], [pick(0.33, 0.5)] * 17, 2), k=0.05)
    f.add(G.box((0, -1.95, -2.9), (0.5, 0.3, 0.45), 0.12), k=0.04)
    f.add(_limb([G.p((2.0 * math.cos(a), 0.1 + 2.0 * math.sin(a), 1.7 + 1.7 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 17)], [pick(0.36, 0.5)] * 17, 2), k=0.05)
    f.fill_voids()
    return f.to_manifold()


def _gem(X, Y, Z, c, R, r):
    """Brilliant: octagonal girdle, crown and pavilion."""
    q = (X - c[0], Y - c[1], Z - c[2])
    x, y, z = (R[0, k] * q[0] + R[1, k] * q[1] + R[2, k] * q[2] for k in range(3))
    d = np.maximum(z - 0.62 * r, -z - 1.1 * r)
    for a in np.arange(8) * math.pi / 4:
        u = x * math.cos(a) + y * math.sin(a)
        d = np.maximum(d, np.maximum(u * 0.75 + z * 0.66 - r * 0.86, u * 0.79 - z * 0.61 - r * 0.8))
    return d


# ------------------------------------------------------------------ temple
def _altar(f):
    pick = config.fdm_pick
    c = A(-3.2, -2.2, 0)
    M = rot_matrix(0, 0, 18)
    for z0, z1, w in ((-0.4, 1.8, 5.4), (1.8, 3.4, 4.7), (3.4, 7.6, 3.6), (7.6, 8.6, 4.3)):
        f.add(Box(c + A(0, 0, (z0 + z1) / 2), (w, w, (z1 - z0) / 2 + 0.05), 0.18, M), k=0.05)
    for a in range(4):  # panels with a boss
        Q = rot_matrix(0, 0, 18 + 90 * a)
        f.sub(Box(c + Q @ A(0, -3.7, 5.5), (2.5, 0.42, 1.45), 0.12, Q), k=0.08)
        f.add(Ellipsoid(c + Q @ A(0, -3.3, 5.5), (1.0, 0.6, 1.0), Q), k=0.06)
    top = c + A(0, 0, 8.6)
    f.add(Ellipsoid(top + A(0, 0, 0.5), (3.0, 3.0, 1.2)), k=0.1)
    for ring, (n, rr, up, L, w) in enumerate(((pick(12, 8), 3.0, 0.45, 2.3, pick(1.05, 1.3)), (pick(10, 6), 2.3, 1.15, 2.2, pick(0.95, 1.2)))):  # stone lotus
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * ring) / n
            o = A(math.cos(a), math.sin(a), 0)
            b = top + o * (rr - 0.9) + A(0, 0, 0.7 + 0.45 * ring)
            f.add(FlatCone(b, b + _n(o + A(0, 0, up)) * L, w, pick(0.3, 0.7), pick(0.88, 1.4), side=np.cross(o, (0, 0, 1.0)), rr=0.25), k=0.06)
    f.add(Cone(top, top + A(0, 0, 2.1), 1.9, 1.75), k=0.1)
    f.sub(Ellipsoid(top + A(0, 0, 2.95 + 0.6), (1.35, 1.35, 1.7)), k=0.06)  # empty socket


def _column(f, rng):
    pick = config.fdm_pick
    c, r = A(-14.4, 15.0, 0), 2.35
    nf = pick(12, 9)
    f.add(Box(c + A(0, 0, 0.5), (3.0, 3.0, 0.85), 0.2, rot_matrix(0, 0, 44)), k=0.05)
    f.add(Torus(c + A(0, 0, 1.6), (0, 0, 1), 2.35, 0.5), k=0.08)
    f.add(Torus(c + A(0, 0, 2.4), (0, 0, 1), 2.2, 0.35), k=0.08)

    def fn(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        a = np.arctan2(y, x)
        rho = np.sqrt(x * x + y * y)
        fl = 0.3 * np.abs(np.sin(nf * a / 2)) ** 0.7
        brk = 13.0 + 0.42 * x - 0.3 * y + 0.4 * np.sin(2.3 * x + 1) * np.cos(2.9 * y) + 0.1 * np.sin(5 * x + 3 * y)
        joint = 0.22 * np.exp(-((Z - 7.4) / 0.14) ** 2)
        return smax((rho - r + 0.3 - fl + joint) * 0.8, (Z - brk) * 0.55, 0.12)
    f.add(Func(fn, c - A(3, 3, 0.3), c + A(3, 3, 17)), k=0.05)
    P = []
    for t in np.linspace(0, 1, 15):  # creeper
        a = math.radians(-120) + t * 7.0
        P.append(c + A(math.cos(a) * 2.5, math.sin(a) * 2.5, 1.0 + 11.2 * t))
    f.add(_limb(P, [pick(0.42, 0.58)] * 15, 3), k=0.08)
    for i in range(1, 15):
        o = _n((P[i] - c) * A(1, 1, 0))
        for q in (-1, 1):
            t = np.cross(o, (0, 0, 1.0)) * q
            b = P[i] + o * 0.2
            f.add(FlatCone(b, b + t * 1.25 + A(0, 0, 0.35 * q) + o * 0.2, pick(0.62, 0.9), pick(0.25, 0.55), pick(0.8, 1.3), side=np.cross(o, t), rr=0.2), k=0.08)


def _things(f, rng):
    pick = config.fdm_pick
    for x, y, s in ((-19.0, -9.6, 1.0), (-13.6, -16.6, 1.1), (-7.6, -20.3, 1.0)):  # oil lamps
        g = lay(f, x, y, 0, 2.0)
        f.add(Ellipsoid(g + A(0, 0, 0.35), (1.5 * s, 1.5 * s, 0.8 * s)), k=0.1)
        f.add(Torus(g + A(0, 0, 0.85 * s), (0, 0, 1), 1.3 * s, pick(0.3, 0.52)), k=0.06)
        f.add(_limb([g + A(0, 0, 0.7), g + A(0.1, 0, 1.7), g + A(-0.1, 0.1, 2.5), g + A(0.2, 0, 3.5)], [pick(0.5, 0.7), pick(0.72, 0.85), pick(0.5, 0.7), pick(0.15, 0.52)], 8), k=0.12)
    # sack burst open under the thief
    g = lay(f, 9.6, -17.8, 0, 2.0)
    f.add(Ellipsoid(g + A(0, 0, 0.8), (2.0, 1.6, 1.4), rot_matrix(0, 0, 25)), k=0.2)
    f.add(_limb([g + A(-1.3, -0.5, 1.0), g + A(-2.5, -0.9, 0.9)], [0.7, 0.95], 3), k=0.2)
    f.add(Torus(g + A(-1.75, -0.65, 0.95), A(-1, -0.35, 0), 0.72, pick(0.24, 0.4)), k=0.05)
    n = 0
    while n < pick(34, 12):  # coins
        x, y = rng.normal((13.5, -15.6), (3.4, 2.2))
        if math.hypot(x, y) > 21.6 or math.hypot(x, y) < 14:
            continue
        p = lay(f, x, y, 0.12, 2.6)
        if p[2] > 2.2:
            continue
        N = _n(A(rng.normal(0, 0.28), rng.normal(0, 0.28), 1))
        R, h = pick(0.85, 1.0), pick(0.3, 0.45)
        Q = axes(N)
        f.add(Func(lambda X, Y, Z, p=p, Q=Q, R=R, h=h: _drum(X, Y, Z, p, Q, R, h), p - 1.2, p + 1.2), k=0.02)
        n += 1
    # dagger
    g = lay(f, 1.6, -20.3, 0.25, 2.0)
    d = _n(A(1.0, 0.12, 0))
    f.add(FlatCone(g, g + d * 4.0, 0.62, pick(0.12, 0.35), pick(0.6, 0.95), side=np.cross(d, (0, 0, 1.0)), rr=0.15), k=0.03)
    f.add(_limb([g - np.cross(d, (0, 0, 1.0)) * 1.1, g + np.cross(d, (0, 0, 1.0)) * 1.1], [pick(0.33, 0.5)] * 2, 2), k=0.05)
    f.add(_limb([g, g - d * 1.9], [pick(0.36, 0.52)] * 2, 2), k=0.05)
    f.add(Sphere(g - d * 2.1, 0.55), k=0.05)


def build():
    global S
    rng = np.random.default_rng(127)
    f = new_field(D, 43.5, config.fdm_pick(0.1, 0.115))
    f.add(ground(base_dims(D)[0], "flagstone", 5, relief=config.fdm_pick(1.0, 0.6)))
    _altar(f)
    _column(f, rng)
    _things(f, rng)
    S = Serpent()
    S.add_to(f)
    k = int(np.argmax(S.r > 2.25))
    for s in (S.s[k], S.L * 0.47, S.L - 35.0):
        S.band(f, s, 1.2 if s < S.L * 0.4 else 1.5)
    _collar(f, S)
    m = finish(f, D, config.vox(0.019))
    up = (0, 0, base_dims(D)[1])
    del f
    for part in (_head(S), _goblin()):  # on finer grids of their own
        m = m + part.simplify(config.vox(0.006)).translate(up)
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), tuple(round(v, 1) for v in p.bounding_box())) for p in parts][:8])
        m = max(parts, key=lambda p: p.volume())
    return m


def measure_height(m):
    """Top of the hood above the base top."""
    return m.bounding_box()[5] - base_dims(D)[1]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/guardian_naga.py",
#  "items": [
#   {"id": "detail:guardian_naga", "name": "Guardian Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 41.4, "preview": "dnd-minis/previews/detail/guardian_naga.jpg", "hp": 127, "armor_class": 18, "challenge": 10.0, "stat_block": "Guardian Naga (SRD 5.1)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "desert", "forest", "jungle", "mountain", "ruins", "temple"],
#     "features": ["captured goblin", "cobra hood", "human face", "lotus altar", "serpent body"],
#     "gear": ["crown"],
#     "immunity": ["poison"],
#     "pose": ["coiled round an altar, reared, a goblin thief held up in its tail"],
#     "race": ["guardian naga"],
#     "role": ["guardian"],
#     "weapons": ["bite", "spit poison"]}}
#  ]}
# ///
