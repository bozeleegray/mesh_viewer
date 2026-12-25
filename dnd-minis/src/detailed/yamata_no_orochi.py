"""Yamata no Orochi, Large, 50 mm base: the eight-headed, eight-tailed great serpent of the Kojiki, whose body spanned
eight valleys and eight hills, with moss and cypress growing on its back and a belly bloody and inflamed, slain by the
storm god Susanoo after he set out eight vats of strong sake and cut it apart while it slept drunk. Its great body
lies in a stacked coil on a rolling hillside, five of its eight necks arched down so the heads drink from the sake
vats, three reared high, its eight tails fanned out across the hills behind; little Susanoo waits on a rock in front
with his sword.

Built directly as one signed-distance field in the 50 mm frame:
- Body, necks and tails are `_Scaly` tubes: the distance to the nearest centreline sample, with relief laid out in
  the tube's own frame (along the centreline, and round it from the dorsal line): shingled scales in staggered rows,
  belly scutes as broad transverse bands over the ventral third. The coil is rolled outward so its belly shows on the
  outer flank, swollen, with blistered, inflamed scutes and raw cracks between them.
- The coil: one and a half turns, the inner turn heaped on top of the outer, round a hub from which the necks rise;
  dorsal ridge plates down the inner turn; moss mats and cypress trees (trunk and stacked tufted cones) on top.
- Necks: belly scutes underneath and a row of ridge plates on top (a rotation-minimising frame keeps the top on the
  outside of each arch). Each ends in a horned, fanged dragon-serpent head; five snouts dip into the vats' sake.
- Eight tails root along the rear of the outer coil and wind outward over the hills to the rim.
- Eight hooped, staved sake vats; Susanoo (hakama, mizura side loops, beard) holding the Totsuka sword in a raised
  guard on a rock.

Base (rocky): a rolling hillside.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yamata no Orochi", "diam": 50.0, "size": "L", "height": 30.0, "color": (90, 100, 70)}
TAGS = {"category": "monster", "race": "yamata_no_orochi", "creature_type": "dragon", "role": "great serpent",
        "weapons": [], "gear": ["sake vats"], "armor": "none",
        "features": ["eight heads", "eight tails", "scales", "belly scutes", "ridge plates", "inflamed belly",
                     "moss and trees on its back", "cypress trees", "sake vats", "heads drinking sake",
                     "susanoo with sword"],
        "pose": "coiled on a hillside, five heads drinking from the sake vats, three reared"}
HEAD_TOP = None
CC = np.array([0.0, 3.0])  # coil centre (x, y)


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def _resample(P, step=0.2):
    P = np.asarray(P, float)
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    t = np.linspace(0, s[-1], max(2, int(s[-1] / step) + 1))
    return np.stack([np.interp(t, s, P[:, i]) for i in range(3)], 1), t / s[-1]


def _rmf(P, ref0):
    """Rotation-minimising 'up' vectors along P, starting from ref0."""
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    U = np.zeros_like(P)
    u = np.asarray(ref0, float)
    for i in range(len(P)):
        u = u - (u @ T[i]) * T[i]
        u /= np.linalg.norm(u)
        U[i] = u
    return U


class _Scaly(Func):
    """Tube through dense samples P (radii rad, dorsal directions U) with scale relief in its own frame: staggered
    shingled scales (pitch pa along, pc round, depth amp) and, where the angle from the dorsal line exceeds `belly`,
    transverse scutes (pitch pb, depth ab). `inflamed` swells the belly and raises blisters and cracks."""

    def __init__(self, P, rad, U, pa=1.0, pc=1.1, amp=0.2, belly=2.1, pb=0.9, ab=0.25, inflamed=0.0, seed=0):
        self.P = np.asarray(P, float)
        self.r = np.asarray(rad, float)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.asarray(U, float)
        U = U - np.einsum("ij,ij->i", U, self.T)[:, None] * self.T
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.V = np.cross(self.T, self.U)
        self.s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(self.P, axis=0), axis=1))])
        self.tree = cKDTree(self.P)
        self.k = (pa, pc, amp, belly, pb, ab, inflamed)
        self.n1, self.n2 = Noise3(0.55, seed + 11), Noise3(1.6, seed + 12)
        e = self.r.max() + 0.6 + inflamed
        super().__init__(self._d, self.P.min(0) - e, self.P.max(0) + e)

    def _d(self, X, Y, Z):
        shp = np.broadcast_shapes(X.shape, Y.shape, Z.shape)
        Q = np.stack([np.broadcast_to(A, shp).ravel() for A in (X, Y, Z)], 1)
        _, j = self.tree.query(Q, workers=2)
        v = Q - self.P[j]
        r = self.r[j]
        d0 = np.linalg.norm(v, axis=1) - r
        out = d0.copy()
        near = np.abs(d0) < 1.2
        if not near.any():
            return out.reshape(shp)
        jn, vn, rn = j[near], v[near], r[near]
        pa, pc, amp, belly, pb, ab, infl = self.k
        va = np.einsum("ij,ij->i", vn, self.T[jn])
        vu = np.einsum("ij,ij->i", vn, self.U[jn])
        vv = np.einsum("ij,ij->i", vn, self.V[jn])
        ang = np.arctan2(vv, vu)
        aa = np.abs(ang)
        along = self.s[jn] + va
        arc = ang * rn
        row = np.floor(along / pa)
        u = along / pa - row
        q = arc / pc + 0.5 * (row % 2)
        w = q - np.floor(q)
        hs = (0.3 + 0.7 * (1 - u)) * (1 - np.abs(2 * w - 1) ** 3)  # shingled scale, free edge toward the tail
        ub = along / pb - np.floor(along / pb)
        hb = np.sqrt(np.clip(4 * ub * (1 - ub), 0, 1))  # domed transverse scute
        b = _sstep(belly - 0.2, belly + 0.15, aa)
        h = amp * hs * (1 - b) + ab * hb * b
        if infl > 0:
            Qn = Q[near]
            nb = self.n1(Qn[:, 0], Qn[:, 1], Qn[:, 2])
            n2 = self.n2(Qn[:, 0], Qn[:, 1], Qn[:, 2])
            bi = b * _sstep(belly + 0.1, belly + 0.4, aa)
            h = h + bi * (infl * (0.75 + 0.25 * n2) + 0.32 * np.clip(nb - 0.35, 0, None) / 0.65)  # swelling, blisters
            crack = np.clip(1 - np.abs(ub - 0.5) / 0.06, 0, 1) * (n2 > -0.1)  # raw split between scutes
            h = h - bi * 0.22 * crack
        out[near] = d0[near] - h
        return out.reshape(shp)


def _hill_z(x, y, G):
    """Ground height of the rolling hillside (eight hills and valleys round the coil)."""
    z = G - 0.6 + 3.4 * np.exp(-((x - CC[0]) ** 2 / 15.0 ** 2 + (y - CC[1]) ** 2 / 13.0 ** 2))
    for k in range(8):
        a = math.radians(-10 + 25 * k)
        hx, hy = 18.0 * math.cos(a), 18.0 * math.sin(a) + 1.0
        z = z + 1.5 * np.exp(-((x - hx) ** 2 + (y - hy) ** 2) / 10.0)
    return z


def _head(f, p, fwd, s, rf):
    """A horned, fanged serpent-dragon head at p looking along fwd."""
    fwd = _n(fwd)
    side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
    up = _n(np.cross(side, fwd))
    rot = np.stack([side, fwd, up], 1)
    f.add(Ellipsoid(p, (1.3 * s, 1.6 * s, 1.0 * s), rot), k=0.3)  # skull
    f.add(Ellipsoid(p + fwd * 1.8 * s + up * 0.1 * s, (0.8 * s, 1.4 * s, 0.55 * s), rot), k=0.3)  # upper snout
    f.add(Ellipsoid(p + fwd * 1.5 * s - up * 0.75 * s, (0.7 * s, 1.3 * s, 0.35 * s), rot), k=0.2)  # open lower jaw
    for sx in (-1, 1):
        f.add(Ellipsoid(p + side * sx * 0.75 * s + fwd * 0.5 * s + up * 0.6 * s, (0.35 * s, 0.8 * s, 0.3 * s), rot), k=0.1)  # brow ridge
        f.sub(Ellipsoid(p + side * sx * 0.95 * s + fwd * 0.6 * s + up * 0.35 * s, (0.12, 0.3 * s, 0.15), rot), k=0.02)  # slit eye
        hb = p + side * sx * 0.6 * s + up * 0.7 * s - fwd * 0.4 * s
        f.add(Tube(spline([hb, hb - fwd * 1.0 * s + up * 0.6 * s + side * sx * 0.3 * s, hb - fwd * 2.0 * s + up * 0.5 * s + side * sx * 0.4 * s], 2),
                   [0.45 * s, 0.38 * s, 0.32 * s, 0.28, rf(0.22)]), k=0.05)  # backswept horn
        f.add(Cone(p + fwd * 2.6 * s + side * sx * 0.45 * s - up * 0.2 * s, p + fwd * 2.6 * s + side * sx * 0.45 * s - up * 0.8 * s, 0.25, rf(0.15)), k=0.02)  # fangs
    tg = p + fwd * 2.0 * s - up * 0.45 * s
    f.add(Tube([tg, tg + fwd * 1.6 * s - up * 0.3 * s], [0.28, 0.26]), k=0.03)  # forked tongue
    for sx in (-1, 1):
        f.add(Cone(tg + fwd * 1.6 * s - up * 0.3 * s, tg + fwd * 2.1 * s - up * 0.35 * s + side * sx * 0.35 * s, 0.26, rf(0.15)), k=0.02)


def _ridge(f, P, U, rad, step, h, ra, rf, i0=0, i1=None, skip=()):
    """Dorsal ridge plates along samples P[i0:i1], leaning toward the tail."""
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    i1 = len(P) - 1 if i1 is None else i1
    nxt = s[i0]
    for i in range(i0, i1):
        if s[i] < nxt:
            continue
        nxt = s[i] + step
        if any(np.linalg.norm(P[i] - q) < 2.2 for q in skip):
            continue
        u = U[i] - (U[i] @ T[i]) * T[i]
        u /= np.linalg.norm(u)
        f.add(Cone(P[i] + u * rad[i] * 0.7, P[i] + u * (rad[i] + h) - T[i] * h * 0.45, ra, rf(0.22)), k=0.12)


def _cypress(f, p, hgt, rf, nz):
    """A little hinoki cypress: trunk and three stacked, tufted conical tiers."""
    f.add(Tube([p - np.array([0, 0, 0.6]), p + np.array([0, 0, hgt * 0.45])], [0.5, 0.42]), k=0.1)
    for (z, r) in ((0.26, 1.8), (0.5, 1.35), (0.72, 0.9)):
        c = p + np.array([0, 0, z * hgt])
        f.add(Displace(Cone(c, c + np.array([0, 0, 0.36 * hgt]), r, rf(0.3)),
                       lambda X, Y, Z: 0.14 * nz(X * 1.1, Y * 1.1, Z * 1.1), 0.16), k=0.1)


def _susanoo(f, c, fwd, rf):
    """Susanoo, about 10 mm tall, in a wide stance holding the Totsuka sword raised in a guard; c = between his feet."""
    fwd = _n(fwd)
    sd = _n(np.cross(fwd, np.array([0, 0, 1.0])))  # his right
    z = np.array([0, 0, 1.0])
    L = lambda a, b, h: c + sd * a + fwd * b + z * h  # noqa: E731
    lr = max(0.46, rf(0.46))
    for sx, fb in ((1, -1.0), (-1, 1.0)):  # right leg back, left leg forward
        hip, knee, ank = L(0.5 * sx, 0.2 * fb, 4.4), L(0.85 * sx, 0.75 * fb, 2.3), L(1.0 * sx, 1.1 * fb, 0.5)
        f.add(Tube([hip, knee, ank + z * 0.3], [0.8, 0.85, 0.95]), k=0.2)  # hakama leg
        f.add(Ellipsoid(ank - z * 0.25 + fwd * 0.35, (0.4, 0.8, 0.3), np.stack([sd, fwd, z], 1)), k=0.15)  # foot
    f.add(Ellipsoid(L(0, 0, 4.5), (1.05, 0.75, 0.5)), k=0.3)  # hips
    f.add(Ellipsoid(L(0, 0, 6.0), (1.0, 0.65, 1.45)), k=0.35)  # torso
    f.add(Torus(L(0, 0, 4.85), (0, 0, 1), 0.85, 0.22), k=0.05)  # belt
    f.add(Sphere(L(0, 0.05, 8.05), 0.72), k=0.25)  # head
    f.add(Ellipsoid(L(0, 0.45, 7.6), (0.4, 0.3, 0.42)), k=0.15)  # beard
    f.add(Ellipsoid(L(0, -0.15, 8.5), (0.62, 0.6, 0.35)), k=0.15)  # hair
    for sx in (-1, 1):
        f.add(Ellipsoid(L(0.72 * sx, -0.05, 7.75), (0.28, 0.32, 0.5)), k=0.12)  # mizura loop
    shR, shL = L(1.0, 0, 7.15), L(-1.0, 0, 7.15)
    gripA, gripB = L(0.55, 0.75, 7.4), L(0.4, 0.95, 6.75)
    f.add(Tube([shR, L(1.55, 0.2, 6.3), gripA], [lr + 0.05, lr, lr]), k=0.15)
    f.add(Tube([shL, L(-0.6, 0.85, 6.1), gripB], [lr + 0.05, lr, lr]), k=0.15)
    for g in (gripA, gripB):
        f.add(Sphere(g, lr + 0.08), k=0.08)  # fists
    d = _n(fwd * 0.75 + z * 1.0 + sd * 0.15)  # blade raised and slanted toward the serpent
    tsuba = gripA + d * 0.45
    f.add(Tube([gripB - d * 0.5, tsuba], [0.32, 0.32]), k=0.05)  # hilt
    f.add(Torus(gripB - d * 0.75, sd, 0.3, 0.16 if not config.FDM else 0.25), k=0.05)  # ring pommel
    f.add(Ellipsoid(tsuba, (0.55, 0.55, 0.18), np.stack([sd, np.cross(d, sd), d], 1)), k=0.05)  # guard
    bw, bt = 0.5, config.fdm_pick(0.3, 0.5)
    blen = 5.4
    R = np.stack([sd, _n(np.cross(d, sd)), d], 1)
    f.add(Box(tsuba + d * (blen / 2 + 0.1), (bw, bt, blen / 2), r=0.1, R=R), k=0.05)  # straight double-edged blade
    f.add(Cone(tsuba + d * (blen + 0.1), tsuba + d * (blen + 1.0), bw * 0.95, rf(0.15)), k=0.05)  # point


def build(seed=9797):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 33.0), config.vox(0.14))
    nz = Noise3(0.6, seed)
    G = H + 0.2
    hz = lambda x, y: float(_hill_z(x, y, G))  # noqa: E731
    # ---- the rolling hillside
    nh = Noise3(1.3, seed + 5)
    f.add(Func(lambda X, Y, Z: 0.8 * (Z - _hill_z(X, Y, G)) + 0.3 * nh(X, Y, Z * 2.0),
               (-R_top, -R_top, H - 0.7), (R_top, R_top, G + 5.5)), k=0.3)
    # ---- the coil: one and a half turns, the inner turn heaped on the outer
    a0, turns = math.radians(155), 1.55
    ctrl = []
    for i in range(40):
        t = i / 39
        a = a0 - 2 * math.pi * turns * t
        r = 11.2 - 5.4 * t
        x, y = CC[0] + r * math.cos(a), CC[1] + r * math.sin(a)
        rb = 2.7 + 0.7 * math.sin(math.pi * min(1.0, t * 1.6))
        ctrl.append(np.array([x, y, hz(x, y) + 0.55 * rb + 4.3 * _sstep(0.42, 0.72, t)]))
    P, tt = _resample(spline(ctrl, 3), 0.18)
    rad = 2.7 + 0.7 * np.sin(np.pi * np.minimum(1.0, tt * 1.6)) - 0.25 * _sstep(0.85, 1.0, tt)
    roll = math.radians(58)
    rout = np.stack([P[:, 0] - CC[0], P[:, 1] - CC[1], 0 * P[:, 0]], 1)
    rout /= np.linalg.norm(rout, axis=1, keepdims=True)
    U = math.cos(roll) * np.array([0, 0, 1.0]) - math.sin(roll) * rout  # dorsal line tilted in: belly shows outside
    f.add(_Scaly(P, rad, U, pa=1.05, pc=1.15, amp=0.22, belly=1.8, pb=1.0, ab=0.3, inflamed=0.45, seed=seed), k=0.3)
    zt = float(P[-1, 2])
    hub = np.array([CC[0], CC[1] + 0.5, zt + 0.4])
    f.add(Displace(Ellipsoid(hub, (4.6, 4.4, 2.9)), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.18), k=0.8)
    # ---- eight tails rooted along the rear of the outer coil, winding out over the hills to the rim
    for k_ in range(8):
        phi = math.radians(152 - 124 * k_ / 7)
        dr = np.array([math.cos(phi), math.sin(phi)])
        nrm = np.array([-dr[1], dr[0]])
        r0 = 9.4
        lo_, hi_ = r0, 40.0
        for _ in range(40):  # radius from the coil centre at which the tail reaches the rim
            m_ = 0.5 * (lo_ + hi_)
            lo_, hi_ = (m_, hi_) if np.linalg.norm(CC + dr * m_) < R_top - 1.7 else (lo_, m_)
        Lt = lo_ - r0
        pts = []
        for u in np.linspace(0, 1, 9):
            xy = CC + dr * (r0 + Lt * u) + nrm * (1.4 * math.sin(2.6 * math.pi * u + 1.3 * k_) * u)
            rr = 1.55 - 1.0 * u
            pts.append(np.array([xy[0], xy[1], hz(*xy) + 0.55 * rr + (1.2 * (1 - u) ** 2)]))
        Pt, ut = _resample(spline(pts, 3), 0.18)
        if np.linalg.norm(Pt[-1, :2]) > R_top - 1.0:
            keep = np.linalg.norm(Pt[:, :2], axis=1) < R_top - 1.0
            Pt, ut = Pt[keep], ut[keep]
        rt = np.maximum(1.55 - 1.0 * ut, config.r_haft(0.5))
        f.add(_Scaly(Pt, rt, np.tile([0, 0, 1.0], (len(Pt), 1)), pa=0.75, pc=0.8, amp=0.15, belly=2.3, pb=0.7, ab=0.15, seed=seed + k_),
              k=0.35)
    # ---- the sake vats on the low ground in front and to the sides
    vat_ang = [-205, -180, -155, -128, -52, -25, 0, 25]
    vats = []
    Rv, Hv = 2.4, 3.6
    for j, a in enumerate(vat_ang):
        a = math.radians(a)
        xy = np.array([19.4 * math.cos(a), 19.4 * math.sin(a) * 0.95 - 0.5])
        vc = np.array([xy[0], xy[1], hz(*xy) - 0.4])
        vats.append(vc)
        zb, zs, ztp, Ri = vc[2], vc[2] + Hv - 0.6, vc[2] + Hv, Rv - 0.75

        def vat(X, Y, Z, vc=vc, zb=zb, zs=zs, ztp=ztp, Ri=Ri):
            dx, dy = X - vc[0], Y - vc[1]
            rad_ = np.sqrt(dx * dx + dy * dy)
            th = np.arctan2(dy, dx)
            stave = 0.12 * np.clip(1 - np.abs(np.sin(9 * th)) / 0.12, 0, 1)
            bulge = 0.12 * np.sin(np.pi * np.clip((Z - zb) / Hv, 0, 1))
            outer = np.maximum(rad_ - (Rv + bulge - stave), np.maximum(zb - Z, Z - ztp))
            hole = np.maximum(rad_ - Ri, zs - Z)
            return np.maximum(outer, -hole)
        f.add(Func(vat, vc - np.array([Rv + 0.4, Rv + 0.4, 0.2]), vc + np.array([Rv + 0.4, Rv + 0.4, Hv + 0.3])), k=0.05)
        for zz in (0.7, Hv - 0.7):
            f.add(Torus(vc + np.array([0, 0, zz]), (0, 0, 1), Rv + 0.1 * math.sin(math.pi * zz / Hv) + 0.02, 0.28), k=0.02)
    # ---- eight necks from the hub: five arched down into vats, three reared
    s = 1.2
    drink = [0, 1, 2, 4, 6]
    heads = []
    for vi in drink:
        vc = vats[vi]
        o = _n(np.array([vc[0] - hub[0], vc[1] - hub[1], 0]))
        fwd = _n(o * 0.45 + np.array([0, 0, -1.0]))
        tip = np.array([vc[0], vc[1], vc[2] + Hv - 0.75])
        hp = tip - fwd * 3.15 * s
        root = hub + o * 2.6 + np.array([0, 0, 1.6])
        hd = np.linalg.norm((hp - root)[:2])
        apex = root + o * (hd * 0.45) + np.array([0, 0, 0])
        apex[2] = hp[2] + 6.5 + 0.8 * (vi % 2)
        ctrl_n = [root, root + o * 1.2 + np.array([0, 0, 3.0]), apex, hp - fwd * 2.4 + o * 0.2, hp]
        heads.append((ctrl_n, hp, fwd, o))
    rear = [((-4.0, -4.5, 22.0), (-0.35, -1.0, 0.15)), ((2.0, -3.0, 27.5), (0.1, -1.0, 0.4)),
            ((7.5, 0.5, 19.5), (0.75, -0.7, -0.05))]
    for (x, y, zz), fw in rear:
        hp = np.array([x, y, G + zz])
        fwd = _n(fw)
        o = _n(np.array([x - hub[0], y - hub[1], 0]))
        root = hub + o * 2.2 + np.array([0, 0, 2.0])
        mid = root + np.array([0, 0, (hp[2] - root[2]) * 0.55]) + (hp - root) * np.array([0.3, 0.3, 0]) - o * 0.8
        ctrl_n = [root, mid, hp - fwd * 2.6 - np.array([0, 0, 0.8]), hp]
        heads.append((ctrl_n, hp, fwd, o))
    for (ctrl_n, hp, fwd, o) in heads:
        Pn, un = _resample(spline(ctrl_n, 4), 0.15)
        rn = 1.85 - 0.7 * un
        Un = _rmf(Pn, _n(np.array([0, 0, 1.0]) - o * 1.2))
        f.add(_Scaly(Pn, rn, Un, pa=0.7, pc=0.75, amp=0.14, belly=2.2, pb=0.6, ab=0.2, seed=seed + 31), k=0.45)
        _ridge(f, Pn, Un, rn, 1.0, 0.65, 0.42, rf, i0=int(len(Pn) * 0.12), i1=int(len(Pn) * 0.9))
        _head(f, hp, fwd, s, rf)
    # ---- sake in the vats (after the heads, so each drinking snout dips into it)
    for vc in vats:
        f.add(Func(lambda X, Y, Z, vc=vc: np.maximum(np.sqrt((X - vc[0]) ** 2 + (Y - vc[1]) ** 2) - (Rv - 0.6),
                                                     np.abs(Z - (vc[2] + Hv - 0.9)) - 0.35),
                   vc + np.array([-Rv, -Rv, Hv - 1.5]), vc + np.array([Rv, Rv, Hv - 0.3])), k=0.05)
    # ---- dorsal ridge plates on the inner turn, moss and cypress trees on its back
    tree_at = [0.58, 0.7, 0.8, 0.9, 0.45]
    tops = []
    for tq in tree_at + [0.5, 0.63, 0.75, 0.85, 0.95, 0.38]:
        i = int(tq * (len(P) - 1))
        q = f.surface_point(P[i], np.array([0, 0, 1.0]), t_max=8.0)
        if q is not None:
            tops.append((tq, q))
    _ridge(f, P, U, rad, 1.5, 1.0, 0.75, rf, i0=int(len(P) * 0.4), skip=[q for tq, q in tops if tq in tree_at])
    for tq, q in tops:
        f.add(Displace(Ellipsoid(q - np.array([0, 0, 0.2]), (2.3, 1.9, 0.75)), lambda X, Y, Z: 0.22 * nz(X * 0.9, Y * 0.9, Z * 0.9), 0.24), k=0.4)  # moss mat
        if tq in tree_at:
            _cypress(f, q + np.array([0, 0, 0.2]), 6.2 + 1.4 * ((tree_at.index(tq) * 7) % 3) / 2, rf, nz)
    # ---- Susanoo on a rock in front, sword raised, facing the drinking heads
    sp = np.array([0.6, -19.0])
    rz = hz(*sp)
    f.add(Displace(Ellipsoid(np.array([sp[0], sp[1], rz + 0.9]), (3.2, 2.8, 2.0)), lambda X, Y, Z: 0.3 * nz(X * 1.0, Y * 1.0, Z * 1.0), 0.35), k=0.4)
    top = f.surface_point(np.array([sp[0], sp[1], rz]), np.array([0, 0, 1.0]), t_max=5.0)
    _susanoo(f, np.array([sp[0], sp[1], top[2] - 0.25]), np.array([0.25, 1.0, 0]), rf)
    HEAD_TOP = float(G + 27.5 + 1.6 - H)
    # ---- clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    X, Y, Zg = f.grid()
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
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the tallest head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamata_no_orochi.py",
#  "items": [
#   {"id": "detail:yamata_no_orochi", "name": "Yamata no Orochi", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/yamata_no_orochi.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "environment": ["hills"],
#     "features": ["belly scutes", "cypress trees", "eight heads", "eight tails", "heads drinking sake", "inflamed belly", "moss and trees on its back", "ridge plates", "sake vats", "scales", "susanoo with sword"],
#     "gear": ["sake vats"],
#     "origin": ["japanese"],
#     "pose": ["coiled on a hillside, five heads drinking from the sake vats, three reared"],
#     "race": ["yamata_no_orochi"],
#     "role": ["great serpent"]}}
#  ]}
# ///
