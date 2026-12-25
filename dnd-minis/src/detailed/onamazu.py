"""Onamazu, Medium, 25 mm base: the earthquake catfish of Japanese folklore. It lies under the islands and shakes them
when it thrashes, unless the god of Kashima holds it down with the keystone (kaname-ishi). Here, after the
namazu-e prints of 1855, it has broken up through a town: the body curls round the base, the tail lashes over the
roofs, and the god Takemikazuchi stands on the keystone on its neck, sword planted.

Built here (detail pass):
- Body: one swept form from the skull to the tail (`Body`), broad and round behind the head, flat-sided toward the
  tail, with a lateral line, skin folds in the bends, slimy blotches, and a long, low, rayed fin.
- Head: broad and flat, with a gaping mouth, rolled lips, bands of small teeth, a tongue, small lidded eyes, gill
  covers, two long whisker barbels and two on the chin.
- Keystone: a worn boulder with a twisted shimenawa and folded paper shide.
- God: wide stance, hakama, lamellar cuirass, broad sleeves, beard and looped hair, both hands on the pommel.
- Ground: plates of earth split by fissures and tipped up where the fish pushes through; two tiled houses thrown out
  of true, and a leaning torii.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import FAR, Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smin
from detailed.canine import _n
from detailed.hippocampus import _step, _tri
from detailed.undead import Tube
from detailed.unicorn import _curve, _tube

META = {"name": "Onamazu", "diam": 25.0, "size": "M", "height": 15.7, "color": (104, 118, 112)}
TAGS = {"category": "monster", "race": "onamazu", "creature_type": "monstrosity", "role": "earthquake bringer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant catfish", "barbels", "keystone", "cracked earth", "kashima god", "ruined houses", "torii"],
        "pose": "bursting up through a town, pinned by the keystone, tail lashing"}
HEAD_TOP = None

# spine: x, y, z above the base top, half width, half depth, dorsal hint
SPINE = [(-0.7, -7.0, 3.5, 3.5, 2.0, (0, 0, 1)),
         (-0.5, -4.6, 3.5, 3.7, 2.6, (0, 0, 1)),
         (0.3, -1.4, 3.1, 3.2, 2.9, (0, 0, 1)),
         (2.6, 2.4, 2.7, 2.7, 2.8, (0, 0, 1)),
         (2.8, 6.1, 2.4, 2.2, 2.6, (0, 0, 1)),
         (-1.0, 8.3, 2.3, 1.75, 2.3, (0, 0, 1)),
         (-5.4, 6.9, 2.7, 1.35, 1.95, (0, 0, 1)),
         (-8.0, 3.7, 4.6, 1.05, 1.6, (0.25, 0.7, 1)),
         (-8.4, 1.6, 7.8, 0.85, 1.25, (0.8, 0.8, 0.3)),
         (-7.5, 1.0, 10.6, 0.7, 1.0, (1, 0.5, -0.2))]


class Body:
    """The spine as a dense curve with frames; write() puts the swept body and its fin into a field."""

    def __init__(self, H):
        n = 24
        self.P = _curve([(a[0], a[1], a[2] + H) for a in SPINE], n)
        k = np.arange(len(self.P)) / n
        col = lambda j: _curve([(a[j], 0, 0) for a in SPINE], n)[:, 0]  # noqa: E731
        self.a, self.b = col(3), col(4)
        self.s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(self.P, axis=0), axis=1))])
        self.T = np.gradient(self.P, axis=0)
        self.T /= np.linalg.norm(self.T, axis=1)[:, None]
        hint = np.stack([np.interp(k, range(len(SPINE)), [a[5][j] for a in SPINE]) for j in range(3)], 1)
        D = hint - self.T * (hint * self.T).sum(1)[:, None]
        self.D = D / np.linalg.norm(D, axis=1)[:, None]
        self.U = np.cross(self.D, self.T)
        # signed bend, + where the u side is inside the curve
        self.bend = (np.gradient(self.T, axis=0) * self.U).sum(1) / np.gradient(self.s)
        self.knot = self.s[::n]
        self.tree = cKDTree(self.P)

    def write(self, f, seed):
        kn, fp = self.knot, config.fdm_pick
        n1, n2 = Noise3(1.5, seed), Noise3(0.45, seed + 1)
        X, Y, Z = np.meshgrid(*f.axes(), indexing="ij", copy=False)
        for i0 in range(0, f.d.shape[0], 24):
            sl = slice(i0, i0 + 24)
            Q = np.stack([X[sl].ravel(), Y[sl].ravel(), Z[sl].ravel()], 1)
            dist, i = self.tree.query(Q, distance_upper_bound=5.6, workers=-1)
            ok = np.isfinite(dist)
            if not ok.any():
                continue
            i, Q = i[ok], Q[ok]
            q = Q - self.P[i]
            w = (q * self.T[i]).sum(1)
            s = np.clip(self.s[i] + w, 0, self.s[-1])
            w = w - (s - self.s[i])
            u, v = (q * self.U[i]).sum(1), (q * self.D[i]).sum(1)
            a, b = np.interp(s, self.s, self.a), np.interp(s, self.s, self.b)
            k0 = np.sqrt((u / a) ** 2 + (v / b) ** 2 + (w / a) ** 2)
            k1 = np.sqrt((u / a ** 2) ** 2 + (v / b ** 2) ** 2 + (w / a ** 2) ** 2) + 1e-6
            d = k0 * (k0 - 1) / k1
            near = np.abs(d) < 0.6
            un, vn, sn, qn = u[near] / a[near], v[near] / b[near], s[near], Q[near]
            th = np.arctan2(un, vn)
            on = _step(kn[2] - 0.6, kn[2] + 1.0, sn)
            blotch = _step(0.05, 0.2, n1(*qn.T)) * _step(-0.6, 0.1, np.cos(th))  # raised, slimy blotches
            rel = 0.13 * on * blotch + 0.03 * on * n2(*qn.T)
            line = np.exp(-(((np.abs(th) - 1.42) * a[near]) / 0.13) ** 2)  # lateral line, beaded with pores
            rel -= fp(0.15, 0.1) * on * line * (0.65 + 0.35 * np.cos(2 * math.pi * sn / 0.62))
            bend = np.interp(sn, self.s, self.bend) * np.sign(un)
            fold = np.clip((bend - 0.05) / 0.12, 0, 1) * np.clip(np.abs(un) * 1.6 - 0.5, 0, 1)
            rel -= fp(0.26, 0.2) * on * fold * np.exp(-((_tri(sn / 1.05 + 0.1 * vn) - 1) / 0.28) ** 2)  # folds inside the bends
            d[near] -= rel
            for sg, s0, s1, hmax, pitch in ((1, kn[4] - 0.6, kn[9] - 0.2, fp(1.25, 1.0), 0.95), (-1, kn[6] + 1.2, kn[9] - 0.2, fp(1.3, 1.0), 0.95)):
                t = np.clip((s - s0) / (s1 - s0), 0, 1)
                e = sg * v - 0.88 * b
                tri = _tri((s - 0.7 * np.maximum(e, 0)) / pitch)
                hgt = hmax * np.sin(math.pi * t ** 0.8) ** 0.55 * (fp(0.86, 0.97) + fp(0.14, 0.03) * tri)
                tk = fp(0.33, 0.64) + 0.22 * np.clip(1 - e / 0.9, 0, 1) + 0.11 * np.exp(-(((1 - tri) * pitch / 2) / 0.15) ** 2)
                fin = np.maximum(np.maximum(np.abs(u) - tk, (e - hgt) * 0.8), np.maximum(-sg * v, np.abs(w) - 0.3))
                d = smin(d, np.where((t > 0) & (t < 1), fin, 9.0), 0.3)
            blk = f.d[sl].ravel()
            blk[ok] = np.minimum(blk[ok], d)
            f.d[sl] = blk.reshape(f.d[sl].shape)


def fan(c, axis, nrm, L, spread, rays, cup=0.0):
    """Soft-rayed fin with a rounded outline: apex c, opening along axis to +-spread (rad)."""
    c = np.asarray(c, float)
    ax = _n(np.asarray(axis, float))
    nn = np.asarray(nrm, float)
    nn = _n(nn - ax * (nn @ ax))
    sd = np.cross(nn, ax)
    t = config.fdm_pick(0.34, 0.65)

    def fn(X, Y, Z):
        q = [X - c[0], Y - c[1], Z - c[2]]
        p, o, m = (q[0] * e[0] + q[1] * e[1] + q[2] * e[2] for e in (ax, sd, nn))
        r = np.sqrt(p * p + o * o) + 1e-6
        phi = np.arctan2(o, p)
        x = np.clip(phi / spread, -1.2, 1.2)
        tri = _tri((x + 1) * (rays - 1) / 2)
        out = L * (1 - 0.2 * np.abs(x) ** 3) * (config.fdm_pick(0.94, 1.0) + config.fdm_pick(0.06, 0.0) * np.sin(tri * math.pi / 2))
        dr = (1 - tri) * spread / (rays - 1) * r
        th = t + 0.45 * np.clip(1 - r / (0.5 * L), 0, 1) + config.fdm_pick(0.15, 0.08) * np.exp(-(dr / 0.2) ** 2)
        d = smin(-(r - out) * 0.85, -(np.abs(phi) - spread) * np.minimum(r, 2.0) + 0.2, 0.5)  # rounded corners
        return np.maximum(np.abs(m - cup * r * r / L) - th, -d) * 0.85
    e = L + abs(cup) * L * 0.3 + 0.6
    return Func(fn, c - e, c + e)


def head_ops(L):
    """Catfish head; local x left, y back along the skull, z up. The mouth gapes toward -y."""
    fp, rf = config.fdm_pick, config.r_feature
    p = L.p
    ops = [("add", L.ell((0, 0.4, 0.45), (3.8, 3.7, 1.75)), 0.8),  # flat skull
           ("add", L.ell((0, -1.9, 0.55), (3.35, 2.0, 1.15)), 0.5),  # upper jaw
           ("add", L.ell((0, -0.8, -2.15), (3.35, 3.1, 0.95), rot_matrix(19, 0, 0)), 0.5)]  # dropped lower jaw
    ops.append(("sub", L.ell((0, -3.0, -0.85), (2.8, 3.5, 1.35), rot_matrix(9, 0, 0)), 0.15))  # maw
    ops.append(("add", L.ell((0, -1.4, -1.95), (1.25, 2.0, 0.5), rot_matrix(18, 0, 0)), 0.2))  # tongue
    ph = np.linspace(-1.45, 1.45, 25)
    up = [p((3.1 * math.sin(t), -0.9 - 2.75 * math.cos(t), 0.1 + 0.5 * math.cos(t))) for t in ph]
    lo = [p((3.1 * math.sin(t), -0.9 - 2.75 * math.cos(t), -0.9 - 1.35 * math.cos(t))) for t in ph]
    ops += [("add", Tube(up, 0.36 + 0.16 * np.cos(ph)), 0.14), ("add", Tube(lo, 0.38 + 0.16 * np.cos(ph)), 0.14)]
    r = fp(0.38, 0.56)
    for t in np.linspace(-1.05, 1.05, fp(8, 4)):  # bands of small, blunt teeth just inside the lips
        x, y = 2.75 * math.sin(t), -0.85 - 2.35 * math.cos(t)
        ops += [("add", Cone(p((x, y, 0.2 + 0.35 * math.cos(t))), p((x, y + 0.15, -0.42 + 0.35 * math.cos(t))), r * 1.3, r * 0.65), 0.04),
                ("add", Cone(p((x, y, -1.05 - 1.15 * math.cos(t))), p((x, y + 0.15, -0.5 - 1.05 * math.cos(t))), r * 1.25, r * 0.8), 0.04)]
    for x in (-1, 1):
        ops += [("add", Tube([p((x * 3.0, -1.1, 0.2)), p((x * 3.35, -0.4, -0.35)), p((x * 3.0, -1.0, -1.1))], [0.4, 0.5, 0.4]), 0.25),  # corner
                ("add", L.ell((x * 2.35, -1.5, 1.45), (0.72, 0.75, 0.5)), 0.3),  # eye mound
                ("add", L.ell((x * 2.5, -1.5, 1.82), (0.68, 0.66, 0.46), rot_matrix(0, x * 24, 0)), 0.12),  # brow over the eye
                ("add", L.sphere((x * 2.7, -1.86, 1.6), 0.56), 0.04),
                ("sub", L.sphere((x * 3.0, -2.36, 1.68), 0.23), 0.08),  # pupil
                ("sub", L.sphere((x * 0.75, -3.1, 1.45), 0.2), 0.06)]  # nostril
        ops.append(("add", _tube([p((x * 0.75, -2.95, 1.35)), p((x * 0.8, -2.6, 1.6))], rf(0.3), rf(0.25), 3), 0.1))
        ops.append(("add", L.ell((x * 2.75, 1.2, 0.0), (1.2, 1.75, 1.6)), 0.4))  # gill cover
    for x in (-1, 1):  # long, shallow furrows either side of the skull's midline
        ops.append(("sub", _tube([p((x * 0.55, -1.5, 2.12)), p((x * 0.75, 0.2, 2.32)), p((x * 0.6, 2.2, 2.2))], 0.1, 0.1, 6), 0.25))
    a, b = fp(0.5, 0.66), fp(0.31, 0.56)
    for x, W in ((-1, [(-2.6, -2.7, 0.55), (-4.3, -3.6, 1.6), (-5.9, -2.9, 2.9), (-6.9, -1.2, 2.5), (-6.6, 0.0, 1.2)]),
                 (1, [(2.6, -2.7, 0.55), (4.5, -3.7, 1.9), (6.1, -3.2, 3.9), (6.6, -1.8, 5.6), (5.5, -0.9, 6.3)])):
        ops.append(("add", _tube([p(q) for q in W], a, b, 8), 0.2))  # whisker barbels
        C = [(x * 1.3, -2.8, -2.6), (x * 1.7, -3.5, -2.9), (x * 2.5, -3.7, -3.2), (x * 3.2, -3.1, -3.4)]
        ops.append(("add", _tube([p(q) for q in C], fp(0.4, 0.56), fp(0.31, 0.5), 6), 0.15))  # chin barbels
    return ops


def stone_ops(c, seed):
    """The keystone: a worn boulder with a twisted shimenawa and paper shide. c = its foot; returns ops, top."""
    fp = config.fdm_pick
    n1, n2 = Noise3(1.7, seed), Noise3(0.5, seed + 1)
    rx, ry, h = 2.45, 2.3, 4.5
    ell = Ellipsoid(c + (0, 0, h * 0.42), (rx, ry, h * 0.62))

    def rock(X, Y, Z):
        d = np.maximum(ell(X, Y, Z), Z - (c[2] + h - 0.15 + 0.1 * n1(X, Y, Z)))
        return d + 0.2 * n1(X, Y, Z) + 0.05 * n2(X, Y, Z)
    lo, hi = ell.bbox()
    ops = [("add", Func(rock, lo - 0.3, hi + 0.3), 0.12)]
    zr, r0, tw = c[2] + 2.85, fp(0.42, 0.55), 15

    def rope(X, Y, Z):  # three strands laid round a ring
        x, y = X - c[0], Y - c[1]
        ph = np.arctan2(y, x)
        rad = np.sqrt((x / (rx + 0.12)) ** 2 + (y / (ry + 0.12)) ** 2) * (rx + ry + 0.24) / 2
        m, z = rad - (rx + ry + 0.24) / 2, Z - zr
        ps = np.arctan2(z, m)
        return (np.sqrt(m * m + z * z) - r0 * (fp(0.86, 0.94) + fp(0.24, 0.14) * np.abs(np.cos(1.5 * ps + tw * ph / 2)))) * 0.8
    e = np.array([rx + 1.0, ry + 1.0, 0.8])
    ops.append(("add", Func(rope, c * (1, 1, 0) + (0, 0, zr) - e, c * (1, 1, 0) + (0, 0, zr) + e), 0.03))
    for deg in fp((-140, -90, -40, 40, 140), (-150, -90, -30, 90)):  # folded paper, stepping down the stone in a zigzag
        t = math.radians(deg)

        def shide(X, Y, Z, t=t):
            u = ((np.arctan2(Y - c[1], X - c[0]) - t + math.pi) % (2 * math.pi) - math.pi) * rx
            z = Z - zr
            lip, flat = -0.25, FAR
            for j in range(3):  # panels hang to alternate sides, their lower edges slanted
                q = u - (0.24 if j % 2 else -0.24)
                e = z - lip + 0.62 * j + (0.35 if j % 2 else -0.35) * q
                flat = np.minimum(flat, np.maximum(np.abs(q) - fp(0.42, 0.6), np.abs(e + 0.4) - 0.38))
            proud = fp(0.14, 0.1) + fp(0.1, 0.05) * np.floor(np.clip(-(z - lip) / 0.62, 0, 2)) / 2
            return np.maximum(np.maximum(flat, rock(X, Y, Z) - proud), -rock(X, Y, Z) - 0.5) * 0.9
        q = c + (rx * math.cos(t), ry * math.sin(t), zr - c[2] - 1.3)
        ops.append(("add", Func(shide, q - 1.4, q + 1.4), 0.0))
    return ops, c + (0, 0, h - 0.15)


def god_ops(c, yaw):
    """Takemikazuchi, 6.5 mm, standing on c with both hands on the pommel of the planted sword."""
    fp, rf = config.fdm_pick, config.r_feature
    L = Local(c, rot_matrix(0, 0, yaw), fp(1.12, 1.24))
    ops = []
    for x in (-1, 1):
        ops += [("add", L.ell((x * 1.0, -0.35, 0.18), (fp(0.42, 0.5), 0.72, fp(0.32, 0.42))), 0.05),  # boots
                ("add", L.cone((x * 0.95, 0.0, 0.75), (x * 0.42, 0.1, 2.0), 0.68, 0.62), 0.12),  # hakama
                ("add", L.ell((x * 0.95, -0.02, 0.62), (0.72, 0.72, 0.3)), 0.08)]  # gathered cuff
        for k in (-0.35, 0.05, 0.42):  # pleats
            ops.append(("sub", Tube([L.p((x * 1.0 + k, -0.72, 0.75)), L.p((x * 0.5 + k * 0.6, -0.58, 1.9))], [0.09, 0.06]), 0.05))
    ops += [("add", L.ell((0, 0.1, 2.75), (0.85, 0.66, 1.05)), 0.15),  # trunk
            ("add", L.ell((0, 0.1, 2.08), (0.86, 0.72, 0.2)), 0.05)]  # sash
    for k in range(3):  # lamellar cuirass
        ops.append(("add", L.ell((0, 0.05, 2.5 + 0.36 * k), (0.86 - 0.03 * k, 0.72, 0.21)), 0.03))
    for x in (-1, 1):
        sh, el, ha = (x * 0.9, 0.05, 3.35), (x * 1.38, -0.4, 2.65), (x * 0.24, -1.12, 2.62)
        ops += [("add", L.ell((x * 1.0, 0.05, 3.3), (0.52, 0.55, 0.42), rot_matrix(0, x * 25, 0)), 0.08),  # shoulder plate
                ("add", _tube([L.p(sh), L.p(el), L.p(ha)], fp(0.48, 0.56), fp(0.38, 0.52), 4), 0.1),
                ("add", L.ell((x * 1.3, -0.3, 2.3), (fp(0.33, 0.54), 0.55, 0.72), rot_matrix(0, x * -12, 0)), 0.15)]  # hanging sleeve
    ops += [("add", L.sphere((0, -1.14, 2.62), fp(0.4, 0.48)), 0.06),  # hands
            ("add", L.cone((0, -1.14, 2.6), (0, -1.14, 3.15), fp(0.27, 0.42), fp(0.3, 0.42)), 0.03),  # grip
            ("add", L.sphere((0, -1.14, 3.2), fp(0.34, 0.45)), 0.03),
            ("add", L.box((0, -1.14, 2.15), (0.66, fp(0.34, 0.48), fp(0.24, 0.4)), 0.08), 0.03),  # guard
            ("add", L.box((0, -1.14, 0.95), (fp(0.3, 0.42), fp(0.28, 0.42), 1.25), 0.1), 0.03)]  # blade, into the stone
    h = (0, -0.1, 4.25)
    ops += [("add", L.ell(h, (0.6, 0.62, 0.7)), 0.08),
            ("add", L.cone((0, 0.05, 3.5), h, 0.4), 0.1),
            ("add", L.cone((0, -0.5, 3.95), (0, -0.66, 3.3), 0.42, fp(0.24, 0.36)), 0.08),  # beard
            ("add", L.ell((0, -0.72, 4.22), (0.13, 0.16, 0.2)), 0.05),  # nose
            ("add", L.ell((0, -0.58, 4.47), (0.46, 0.2, 0.12)), 0.03),  # brows
            ("add", L.ell((0, 0.12, 4.6), (0.66, 0.66, 0.46)), 0.05),  # hair
            ("add", L.ell((0, 0.2, 5.15), (0.32, 0.36, 0.34)), 0.08)]  # topknot
    for x in (-1, 1):
        ops += [("sub", L.sphere((x * 0.25, -0.76, 4.3), 0.11), 0.02),
                ("add", L.ell((x * 0.64, 0.0, 4.02), (fp(0.28, 0.38), fp(0.3, 0.4), 0.42)), 0.05)]  # looped hair over the ears
    for z, y, w in ((3.1, 0.62, 0.75), (2.5, 0.82, 0.88), (1.9, 0.98, 1.0), (1.3, 1.1, 1.12), (0.7, 1.22, 1.25)):  # cloak
        ops.append(("add", L.ell((0.05, y, z), (w, fp(0.36, 0.44), 0.7), rot_matrix(12, 0, 0)), 0.4))
    for x in (-0.55, 0.0, 0.5):
        ops.append(("sub", _tube([L.p((x * 0.7, 1.12, 3.0)), L.p((x, 1.4, 1.9)), L.p((x * 1.35, 1.66, 0.4))], 0.08, 0.17, 5), 0.1))
    return ops, float(L.p((0, 0.2, 5.49))[2])


def house_ops(c, R, w, l, h):
    """Tiled house: w half width across the ridge (x), l half length along it (y), h wall height. c = floor centre."""
    fp = config.fdm_pick
    L = Local(c, R)
    ops = [("add", L.box((0, 0, h / 2 - 1.0), (w * 0.78, l * 0.84, h / 2 + 1.0), 0.04), 0.02)]
    q = fp(0.35, 0.55)  # half width of a timber
    for x in (-1, 1):  # posts, and shutters between them
        for t in fp((-1, 0, 1), (-1, 1)):
            ops += [("add", L.box((x * w * 0.76, t * l * 0.8, h / 2 - 0.8), (q, q, h / 2 + 0.8), 0.03), 0.02),
                    ("add", L.box((t * w * 0.72, x * l * 0.82, h / 2 - 0.8), (q, q, h / 2 + 0.8), 0.03), 0.02)]
        for t in (-0.4, 0.4):
            for z in fp((0.52,), ()):
                ops.append(("sub", L.box((x * w * 0.8, t * l * 0.8, h * z), (0.2, l * 0.17, h * 0.25), 0.03), 0.02))
        if not config.FDM:
            ops.append(("sub", L.box((-0.36 * w, x * l * 0.86, h * 0.45), (w * 0.13, 0.2, h * 0.36), 0.03), 0.02))  # doorway
    rise, th, pt = w * 0.95, fp(0.85, 1.35), fp(0.62, 0.95)

    def roof(X, Y, Z):
        q = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        x, y, z = (q[0] * R[0, i] + q[1] * R[1, i] + q[2] * R[2, i] for i in range(3))
        t = np.clip(np.abs(x) / (w * 1.12), 0, 1.2)
        sweep = 0.35 * (np.abs(y) / l) ** 3 * t  # upturned corners
        top = h + th + rise * np.maximum(1 - t, 0) ** 1.25 + sweep
        ribs = 0.15 * np.sqrt(np.clip(1 - (2 * _tri(y / pt)) ** 2 / 1.6, 0, 1))
        rows = 0.1 * (t * w * 1.12 / 0.62 - np.floor(t * w * 1.12 / 0.62))
        d = np.maximum((z - top - ribs + 0.07 - rows) * 0.68, h - 0.05 + sweep * 0.8 - z)
        return np.maximum(np.maximum(d, np.abs(x) - w * 1.12), np.abs(y) - l * 1.06)
    e = np.abs(R) @ np.array([w * 1.2, l * 1.15, rise + 1.2]) + 0.2
    m = L.p((0, 0, h + rise * 0.5))
    ops.append(("add", Func(roof, m - e, m + e), 0.0))
    zt = h + th + rise
    ops.append(("add", L.box((0, 0, zt - 0.05), (q + 0.05, l * 1.12, q), 0.1), 0.03))  # ridge
    for y in (-1, 1):
        ops.append(("add", L.ell((0, y * l * 1.1, zt + 0.1), (fp(0.46, 0.62), fp(0.4, 0.55), fp(0.55, 0.62))), 0.04))  # onigawara
        for x in fp((-1, 0, 1), (0,)):  # gable timbers
            ops.append(("add", L.box((x * w * 0.42, y * l * 1.04, h + th * 0.5 + 0.1), (q, 0.2, rise * (0.6 if x == 0 else 0.22)), 0.03), 0.02))
        ops.append(("add", L.box((0, y * l * 0.96, h + 0.12), (w * 0.98, 0.42, q), 0.03), 0.02))
    return ops


def torii_ops(c, R, s=1.0):
    fp = config.fdm_pick
    L = Local(c, R, s)
    r = fp(0.4, 0.58)
    ops = []
    for x in (-1, 1):
        ops += [("add", L.cone((x * 1.75, 0, -0.8), (x * 1.5, 0, 4.0), r * 1.1, r), 0.03),
                ("add", L.cone((x * 1.74, 0, -0.8), (x * 1.72, 0, 0.55), r * 1.5, r * 1.4), 0.03)]
    ops.append(("add", L.box((0, 0, 2.95), (2.2, fp(0.3, 0.48), fp(0.3, 0.45)), 0.05), 0.03))  # nuki
    ops.append(("add", L.box((0, 0, 3.5), (0.3, fp(0.32, 0.5), 0.6), 0.05), 0.03))  # tablet
    K = [L.p((x, 0, 4.25 + 0.05 * x * x)) for x in np.linspace(-2.75, 2.75, 9)]
    for a, b in zip(K[:-1], K[1:]):  # curved lintel
        d = _n(b - a)
        sd = L.R[:, 1]
        M = np.stack([d, sd, np.cross(d, sd)], 1)
        ops.append(("add", Box((a + b) / 2, (np.linalg.norm(b - a) / 2 + 0.1, fp(0.48, 0.6) * s, fp(0.36, 0.48) * s), 0.06, M), 0.02))
    return ops


def ground(H, body, seed):
    """Height z(x, y) of the broken ground: plates tipped up toward the fish, with fissures between them."""
    rng = np.random.default_rng(seed)
    sp = config.fdm_pick(3.8, 4.3)
    g = np.arange(-4, 5) * sp
    pts = np.array([(x, y) for x in g for y in g]) + rng.uniform(-0.95, 0.95, (len(g) ** 2, 2))
    tree, spine = cKDTree(pts), cKDTree(body.P[:-40, :2])
    ds, i = spine.query(pts)
    toward = body.P[i, :2] - pts
    toward /= np.linalg.norm(toward, axis=1)[:, None] + 1e-6
    k = np.exp(-(np.maximum(ds - 2.0, 0) / 2.4) ** 2)
    off = 0.55 + 0.75 * k + rng.uniform(-0.25, 0.25, len(pts))
    tilt = toward * (0.3 * k)[:, None] + rng.uniform(-0.07, 0.07, (len(pts), 2))
    n1, n2, n3 = Noise2(0.7, seed), Noise2(1.1, seed + 1), Noise2(1.1, seed + 2)

    def z(X, Y):
        X, Y = np.broadcast_arrays(X, Y)
        q = np.stack([(X + 0.35 * n2(X, Y)).ravel(), (Y + 0.35 * n3(X, Y)).ravel()], 1)
        d, j = tree.query(q, k=2)
        gap = (d[:, 1] - d[:, 0]).reshape(X.shape)
        j = j[:, 0].reshape(X.shape)
        hp = off[j] + tilt[j, 0] * (X - pts[j, 0]) + tilt[j, 1] * (Y - pts[j, 1]) + 0.07 * n1(X, Y)
        hp = np.clip(hp, 0.3, 2.3)
        r = np.sqrt(X * X + Y * Y)
        hp = hp * (1 - 0.8 * _step(9.4, 11.3, r))
        e = _step(0.25, config.fdm_pick(0.85, 1.4), gap)
        return H - 0.12 + (hp + 0.12) * e
    return z


def build(seed=6969):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    fp = config.fdm_pick
    f = Field((-R_top - 0.6, -R_top - 0.6, H - 0.7), (R_top + 0.6, R_top + 0.6, H + 18.0), config.vox(fp(0.095, 0.098)))
    body = Body(H)
    body.write(f, seed)
    # ---- fish
    hc = np.array([-0.75, -6.3, H + 3.75])
    HL = Local(hc, rot_matrix(-9, 0, -7), 0.92)
    ops = head_ops(HL)
    for x in (-1, 1):  # pectoral fins braced on the ground
        a = body.P[34] + body.U[34] * x * 2.9 * np.sign(body.U[34][0]) + (0, 0, -1.2)
        ops += [("add", Ellipsoid(a, (0.9, 0.9, 0.7)), 0.4),
                ("add", fan(a, (x, 0.05, 0.12), (0, -0.75, 1), 3.4, 0.62, 6, cup=-0.1), 0.25)]
    for _op, prim, _k in ops:
        prim.pad = 1.2  # the ellipsoids understate distance along their flat sides: wider windows, no blend steps
    ops.append(("add", fan(body.P[-3], body.T[-1] + (0.15, 0, 0), body.U[-1], 4.3, 0.72, 8, cup=0.18), 0.35))  # tail fin
    f.apply_ops(ops)
    for x in (-1, 1):  # gill openings: a curved slit cut into the finished skin
        o, g = np.array([-0.3, -3.1, H + 3.3]), []
        for a in np.radians(np.linspace(38, 128, 10)):
            g.append(f.surface_point(o + (0, 0.95 * math.sin(2 * (a - 0.45)), 0), (x * math.sin(a), 0, math.cos(a)), 6.0))
        if all(q is not None for q in g):
            f.sub(Tube(g, 0.1 + 0.15 * np.sin(np.linspace(0.3, 2.9, len(g)))), 0.12)
    # ---- keystone and god
    k = 46
    foot = body.P[k] + body.D[k] * (body.b[k] - 0.7)
    ops, top = stone_ops(foot, seed + 5)
    f.apply_ops(ops)
    ops, HT = god_ops(top - (0, 0, 0.12), -8)
    f.apply_ops([(op, prim, k_ + fp(0.0, 0.14) * (op == "add")) for op, prim, k_ in ops])
    HEAD_TOP = HT - H
    # ---- town
    ops = house_ops(np.array([7.3, -3.6, H + 0.9]), rot_matrix(-7, 17, 12), 2.1, 2.5, 1.9)
    ops += house_ops(np.array([-3.4, 2.7, H + 1.0]), rot_matrix(9, -13, -32), 1.75, 2.0, 1.8)
    ops += torii_ops(np.array([-7.6, -4.2, H + 0.7]), rot_matrix(-6, -13, -38), 0.95)
    f.apply_ops(ops)
    # ---- ground
    X, Y, Z = f.grid()
    zg = ground(H, body, seed + 9)(X[:, :, 0], Y[:, :, 0])[:, :, None]
    r = np.sqrt(X ** 2 + Y ** 2)
    # on FDM the earth packs against whatever stands in it, so no thin wedges are left at the joints
    f.d = smin(f.d, np.maximum((Z - zg) * 0.75, r - (R_top - 0.2)), fp(0.12, 0.55)).astype(np.float32)
    f.d = np.maximum(f.d, np.maximum((H - 0.6) - Z, r - (R - 0.1))).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    if len(parts) > 1:
        print("pieces", [round(q.volume(), 3) for q in parts[:6]])
    return bevel_base(META["diam"]) + m


def measure_height(m):
    """Top of the god's topknot above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/onamazu.py",
#  "items": [
#   {"id": "detail:onamazu", "name": "Onamazu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.7, "preview": "dnd-minis/previews/detail/onamazu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "water"],
#     "features": ["barbels", "cracked earth", "giant catfish", "kashima god", "keystone", "ruined houses", "torii"],
#     "origin": ["japanese"],
#     "pose": ["bursting up through a town, pinned by the keystone, tail lashing"],
#     "race": ["onamazu"],
#     "role": ["earthquake bringer"]}}
#  ]}
# ///
