"""Bulette, Large, 50 mm base: the "land shark" breaching through a halfling's kitchen garden.

Detail pass, sculpted from scratch:
- Pose: the forequarters burst up out of the ground at a slant, one forefoot planted in the vegetable bed, the other
  reared with its digging claws spread, the jaws thrown wide. The farmer stands inside them, one foot against the
  front teeth, his pitchfork jammed upright between tongue and palate.
- Shell: rows of overlapping shingled scutes with keeled crowns, chipped edges and staggered seams; larger plates on the
  skull and lower jaw, plated forelegs with elbow spurs, folded hide on throat and belly.
- Crest: a raised fan of overlapping plates behind the head.
- Head: hooked beak, brow plates over small slit-pupilled eyes, nostrils, ribbed palate, tongue, uneven triangular teeth.
- Base: tilled furrows broken by a rim of heaved earth and upturned slabs of turf, cabbages, pumpkins (one of them beside
  the forefoot), pulled carrots, a trampled picket fence, the farmer's straw hat, and a hen making off.
In FDM the teeth, fork, pickets and fingers are thicker and the fine relief is left out.

Engraved HP 94 (SRD 5.1 Bulette).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n, _smoothstep
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, lay, new_field

META = {"name": "Bulette", "diam": 50.0, "size": "L", "height": 27.1, "color": (156, 142, 118)}
TAGS = {"category": "monster", "race": "bulette", "creature_type": "monstrosity", "role": "burrowing predator",
        "weapons": ["bite", "claws"], "gear": ["pitchfork", "vegetable garden"], "armor": "none",
        "features": ["armour plates", "dorsal crest", "gaping jaws", "digging claws", "erupting from the ground", "halfling in its jaws"],
        "pose": "breaching through a garden, a halfling propping its jaws open with a pitchfork"}
HEAD_TOP = None

YAW = 7.0
HINGE = A(-0.6, -0.6, 19.6)
HF = Local(HINGE, rot_matrix(0, 0, YAW))               # level frame at the hinge: the farmer stands in it
UJ = Local(HINGE, rot_matrix(0, 0, YAW) @ rot_matrix(-31, 5, 0))
LJ = Local(HINGE, rot_matrix(0, 0, YAW) @ rot_matrix(27, 3, 0))
SPINE = [(-0.4, -1.5, 21.0), (0.4, 3.0, 17.2), (1.6, 7.2, 11.2), (2.4, 9.8, 4.6), (2.8, 11.2, -3.0)]
CRATER = A(2.3, 8.2)


def _bump(x, w):
    return np.clip(1 - np.abs(x) / w, 0, 1)


def _in(L, fn, lo, hi):
    """Func given in the local frame L (scale 1), inside the local box lo..hi."""
    c = np.array([L.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    R, o = L.R, L.c

    def g(X, Y, Z):
        q = (X - o[0], Y - o[1], Z - o[2])
        return fn(*(R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3)))
    return Func(g, c.min(0), c.max(0))


def shingles(v, c, size, amp, seed, keel=0.5):
    """Height of overlapping scutes. v: coordinate along the rows (one row per unit, rear edge toward +v), c: coordinate across
    (one scute per unit), size: (row length, scute width) in mm. Each scute rises to a pointed rear edge that lies over the next row."""
    J = np.floor(v)
    out = np.zeros(np.broadcast(v, c).shape)
    for j in (J - 1, J):
        q = c + 0.5 * np.mod(j, 2)
        i = np.floor(q)
        e = np.abs(q - i - 0.5) * 2                      # 0 on the keel, 1 at the seam
        r = np.modf(np.abs(np.sin(i * 12.9898 + j * 78.233 + seed) * 43758.5453))[0]
        t = v - j
        end = 1.32 - 0.42 * e ** 2.2 + 0.10 * (r - 0.5)
        chip = config.fdm_pick(0.045, 0.0) * np.sin(13 * q + 9 * r) * np.sin(7 * q + 4 * r)
        h = amp * (0.12 + 0.88 * np.clip(t / 1.2, 0, 1) ** 0.8) * (0.84 + 0.3 * r)
        h = h + keel * amp * np.clip(1 - e * 1.5, 0, 1) * np.clip(t * 1.4 - 0.1, 0, 1)
        h = h - config.fdm_pick(0.10, 0.0) * np.clip(1 - np.abs(end - t - 0.2) * size[0] / 0.16, 0, 1)   # line inside the rim
        edge = np.minimum((end + chip - t) * size[0], (1 - e) * size[1] * 0.5 - 0.02)
        h = h * _smoothstep(0, 0.42, edge)
        out = np.maximum(out, h)
    return out


def armour(ctrl, ts, w, up, down, dorsal, row, n, amp, seed, belly=None, keel=0.5, start=0.0):
    """Tube along the points ctrl with half width w, height up over and down under the axis (values at ts), covered in shingles.
    belly: angle (degrees from the dorsal line) beyond which the hide is bare and folded."""
    P = A(ctrl)
    u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    S = CubicSpline(u / u[-1], P)
    T = np.linspace(0, 1, 500)
    C, D = S(T), S(T, 1)
    D = D / np.linalg.norm(D, axis=1, keepdims=True)
    N = A(dorsal) - D * (D @ A(dorsal))[:, None]
    N /= np.linalg.norm(N, axis=1, keepdims=True)
    B = np.cross(D, N)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))])
    W, U, V = (np.interp(T, ts, q) for q in (w, up, down))
    tree = cKDTree(C)
    rmax = max(max(w), max(up), max(down)) + 2 * amp + 0.6
    noise = Noise3(1.1, seed)

    def fn(X, Y, Z):
        XX, YY, ZZ = np.broadcast_arrays(X, Y, Z)
        Q = np.stack([XX.ravel(), YY.ravel(), ZZ.ravel()], 1)
        dist, i = tree.query(Q, workers=-1, distance_upper_bound=rmax + 1.5)
        ok = np.isfinite(dist)
        out = np.full(len(Q), 3.0)
        q, i = Q[ok], i[ok]
        r = q - C[i]
        a, b, g = (np.einsum("ij,ij->i", r, F[i]) for F in (B, N, D))
        hh = np.where(b > 0, U[i], V[i])
        d = (np.sqrt((a / W[i]) ** 2 + (b / hh) ** 2) - 1) * np.minimum(W[i], hh)
        th = np.arctan2(a / W[i], b / hh)
        ss = s[i] + np.clip(g, -0.2, 0.2) + start
        rel = shingles(ss / row, th * n / (2 * math.pi) + 0.5, (row, 2 * math.pi * float(np.mean(w)) / n), amp, seed, keel)
        if belly is not None:
            m = np.clip((np.abs(np.degrees(th)) - belly) / 9 + 0.5, 0, 1)
            fold = 0.55 * np.abs(np.sin(math.pi * ss / 1.75 + 0.35 * np.sin(3 * th))) ** 0.6 - 0.1
            rel = rel * (1 - m) + fold * m
        if not config.FDM:
            rel = rel + 0.05 * noise(q[:, 0], q[:, 1], q[:, 2])
        d = np.maximum(d - rel, np.abs(g) - 0.35)          # flat ends
        out[ok] = d * 0.75
        return out.reshape(XX.shape)
    m = rmax
    return Func(fn, C.min(0) - m, C.max(0) + m), S


# ------------------------------------------------------------------ the bulette
_Y = (-15.2, -14.6, -13, -10, -6, -1, 4, 7)
_WU = (1.0, 2.3, 3.7, 5.2, 6.5, 7.5, 7.9, 7.4)
_HU = (1.2, 2.3, 3.5, 4.7, 5.9, 7.0, 7.4, 7.0)
_WL = (0.8, 2.0, 3.3, 4.8, 6.0, 6.8, 7.0, 6.6)
_HL = (0.9, 1.7, 2.4, 3.1, 3.9, 4.8, 5.6, 5.8)


def _dome(ws, hs, sgn, amp, n, row, y0, seed, sharp=2.35):
    pits, lumps = Noise3(0.55, seed), Noise3(1.9, seed + 1)
    rough = config.fdm_pick(1.0, 0.0)

    def fn(x, y, z):
        z = z * sgn
        w, h = np.interp(y, _Y, ws), np.interp(y, _Y, hs)
        a, b = np.abs(x) / w, np.maximum(z, 0) / h
        d = ((a ** sharp + b ** sharp) ** (1 / sharp) - 1) * np.minimum(w, h)
        th = np.arctan2(x / w, np.maximum(z, 0) / h + 1e-6)
        g = np.clip((y - y0) / 0.8, 0, 1)
        rel = shingles((y - y0) / row, th * n / (2 * math.pi) + 0.5, (row, 2 * math.pi * 6 / n), amp, seed, 0.45)
        rel = rel * g * np.clip((z - 0.4) / 0.8, 0, 1)
        d = d - rel - 0.14 * lumps(x, y, z) + rough * 0.13 * np.clip(pits(x, y, z) - 0.25, 0, 1)
        d = d + rough * (1 - g) * 0.12 * np.clip(1 - np.abs(np.mod(y + 0.05 * x * x, 1.1) - 0.55) / 0.2, 0, 1)   # growth lines of the horn
        d = smax(d, -z - 0.7, 0.5)
        return np.maximum(smax(d, _Y[0] + 0.1 - y, 0.8), y - _Y[-1]) * 0.75
    return fn


def _jaws(f, rng):
    pick = config.fdm_pick
    f.add(HF.ell((0, 3.4, 0.3), (6.9, 4.6, 6.0)), k=0.3)
    f.add(_in(LJ, _dome(_WL, _HL, -1, pick(0.75, 0.8), 9, 3.6, -11.8, 7), (-9, -16, -8), (9, 7.2, 1)), k=0.35)
    f.add(_in(UJ, _dome(_WU, _HU, 1, pick(1.0, 1.0), 9, 4.0, -10.6, 3), (-10, -16, -1), (10, 7.2, 10)), k=0.35)
    # mouth
    f.sub(UJ.ell((0, -6.6, -0.6), (4.9, 7.4, pick(2.7, 2.3))), k=0.5)
    f.sub(LJ.ell((0, -6.4, 0.5), (4.6, 7.3, pick(2.3, 2.1))), k=0.5)
    f.sub(HF.ell((0, -2.0, 0.0), (4.7, 4.2, 3.6)), k=0.8)
    f.sub(HF.ell((0, 1.4, -0.4), (2.6, 2.6, 2.2)), k=0.6)            # gullet
    for y in np.arange(-11.6, -4.6, 1.3):                            # ribbed palate
        w = float(np.interp(y, _Y, _WU)) * 0.62
        P = [UJ.p((w * t, y + 0.9 * abs(t), 2.7 * math.sqrt(max(0, 1 - ((y + 0.9 * abs(t) + 6.6) / 7.4) ** 2 - (w * t / 4.9) ** 2)) - 0.5)) for t in np.linspace(-1, 1, 7)]
        f.add(_limb(P, [pick(0.36, 0.5)] * 3, 3), k=0.25)
    f.add(_limb([LJ.p(q) for q in ((0, 1.0, -0.6), (0.2, -4.0, -0.9), (-0.3, -8.0, -1.0), (-0.6, -11.0, -0.3))], [2.0, 2.3, 2.1, 1.3], 8), k=0.4)
    f.sub(_limb([LJ.p(q) for q in ((0, -1.0, 1.55), (0.2, -4.0, 1.5), (-0.3, -8.0, 1.2), (-0.6, -10.5, 1.1))], [0.32] * 4, 6), k=0.35)
    # cheeks: hide stretched between the jaws, and the armoured joint
    for s in (-1, 1):
        for y0, y1, r in ((-1.6, 0.2, 0.95), (-3.4, -1.0, 0.75)):
            f.add(_limb([UJ.p((s * 6.0, y0 - 1.0, 0.2)), HF.p((s * 5.9, y1, 0)), LJ.p((s * 5.5, y0 - 1.0, -0.2))], [r + 0.25, r, r + 0.25], 7), k=0.8)
        c = HF.p((s * 7.3, 1.6, 0.0))
        ax = HF.R @ A(s, -0.1, 0.05)
        f.add(Ellipsoid(c, (2.6, 2.6, 1.5), axes(ax)), k=0.25)
        f.add(Torus(c + ax * 1.0, ax, 1.45, pick(0.36, 0.5)), k=0.12)
        f.add(Sphere(c + ax * 1.0, 0.85), k=0.12)
    # beak: horn hooks down over the lower lip, and a chin plate under it
    f.add(_limb([UJ.p(q) for q in ((0, -11.0, 3.6), (0, -13.4, 2.7), (0, -15.1, 0.9), (0, -15.3, -1.5))], [1.5, 1.7, 1.5, 0.45], 8), k=0.7)
    f.add(_limb([LJ.p(q) for q in ((0, -11.5, -2.4), (0, -13.9, -1.6), (0, -15.0, 0.1), (0, -14.8, 1.4))], [1.4, 1.5, 1.2, 0.45], 8), k=0.6)
    for s in (-1, 1):  # horny lips
        for L, W, z in ((UJ, _WU, -0.2), (LJ, _WL, 0.2)):
            P = [L.p((s * (float(np.interp(y, _Y, W)) - 0.35), y, z)) for y in np.linspace(-14.2, -2.0, 9)]
            f.add(_limb(P, [0.62] * 3, 4), k=0.25)
    # teeth
    m = pick(9, 7)
    for s in (-1, 1):
        for L, W, d, big in ((UJ, _WU, -1, (1, 4)), (LJ, _WL, 1, (0, 3))):
            for i in range(m):
                y = -13.3 + 10.6 * (i + (0.0 if d < 0 else 0.45)) / m
                w = float(np.interp(y, _Y, W)) - 1.05
                l = (2.7 if i in big else 1.75 + 0.35 * rng.uniform(-1, 1)) * (1 - 0.35 * i / m)
                p = L.p((s * w, y, -d * 0.4))
                q = L.p((s * (w - 0.15), y + rng.uniform(-0.15, 0.3), d * l))
                f.add(Cone(p, q, pick(0.74, 0.85), pick(0.2, 0.42)), k=0.1)
    # eyes, brows, nostrils
    for s in (-1, 1):
        e = UJ.p((s * 5.55, -7.0, 3.1))
        o = UJ.R @ _n(A(s * 0.86, -0.42, 0.3))
        f.sub(Ellipsoid(e + o * 0.5, (1.75, 1.2, 1.2), UJ.R @ rot_matrix(0, 0, s * 62)), k=0.3)
        f.add(Sphere(e - o * 0.35, 1.05), k=0.05)
        if not config.FDM:
            up = UJ.R @ A(0, 0.25, 1)
            f.sub(Cone(e + o * 0.72 - up * 0.45, e + o * 0.72 + up * 0.45, 0.16), k=0.03)
        f.add(_limb([UJ.p(q) for q in ((s * 3.9, -10.1, 3.4), (s * 5.3, -8.5, 4.35), (s * 6.4, -6.2, 4.9), (s * 7.3, -3.4, 5.4))], [0.6, 0.95, 1.05, 0.5], 7), k=0.18)
        f.add(_limb([UJ.p(q) for q in ((s * 4.9, -9.0, 2.2), (s * 6.0, -7.0, 1.75), (s * 6.7, -5.0, 2.4))], [0.5, 0.6, 0.5], 5), k=0.2)
        f.sub(UJ.ell((s * 1.75, -13.3, 3.0), (0.45, 0.85, 0.7), rot_matrix(20, 0, s * 30)), k=0.15)


def _body(f):
    pick = config.fdm_pick
    b, S = armour(SPINE, (0, 0.25, 0.55, 1.0), (7.6, 9.0, 10.0, 10.2), (6.9, 8.2, 9.2, 9.6), (6.0, 7.2, 8.2, 8.6),
                  (0, 0.75, 0.75), 4.5, 13, pick(1.15, 1.15), 11, belly=112, start=1.6)
    f.add(b)
    return S


def _crest(f, S):
    """Fan of plates that rises on the shoulders; every plate lies over the one behind it."""
    pick = config.fdm_pick
    p = S(0.30)
    t = _n(S(0.30, 1))
    n = _n(A(0.0, 0.75, 0.75) - t * float(t @ A(0, 0.75, 0.75)))
    M = np.stack([t, n, np.cross(t, n)], 1)
    L = Local(p + n * 1.8, M)
    m = 6

    def fn(a, b, c):
        ph = np.degrees(np.arctan2(a, b))
        rho = np.sqrt(a * a + b * b)
        v = (ph + 38) / 17.0
        j = np.clip(np.floor(v), 0, m - 1)
        fr = np.clip(v - j, 0, 1)
        lim = (13.2, 16.6, 17.4, 16.2, 14.2, 11.6)
        R = np.asarray(lim)[j.astype(int)] - 3.0 * np.abs(fr - 0.38) ** 1.4
        th = 0.95 - 0.045 * (rho - 6) - 0.42 * fr + pick(0.22, 0.12) * np.exp(-((fr - 0.38) / 0.13) ** 2)
        th = np.maximum(th, pick(0.42, 0.58))
        gr = pick(0.05, 0.0) * np.sin(rho * 5.2)
        e = np.maximum(-38 - ph, ph + 38 - 17.0 * m) * math.pi / 180 * rho
        return smax(smax(np.abs(c) - th - gr, rho - R, 0.3), e, 0.3) * 0.7
    f.add(_in(L, fn, (-12, 0.5, -2), (18, 19, 2)), k=0.35)


def _foreleg(f, sh, el, wr, out, seed):
    pick = config.fdm_pick
    f.add(Ellipsoid(sh, (4.6, 5.0, 5.2)), k=1.2)
    a, _ = armour([sh, sh * 0.45 + el * 0.55 + A(0, 0, 0.6), el], (0, 0.6, 1), (4.5, 4.2, 3.5), (4.3, 4.0, 3.3), (4.2, 3.8, 3.3), out, 3.3, 8, pick(0.85, 0.9), seed)
    f.add(a, k=0.3)
    b, _ = armour([el, el * 0.5 + wr * 0.5, wr], (0, 0.45, 1), (3.4, 3.3, 2.5), (3.2, 3.1, 2.4), (3.1, 3.0, 2.3), out, 2.9, 7, pick(0.8, 0.85), seed + 1)
    f.add(b, k=0.3)
    u = _n(el - (sh + wr) / 2)                              # elbow plate and spur
    f.add(Ellipsoid(el + u * 1.2, (3.1, 3.1, 2.3), axes(u)), k=0.3)
    f.add(Cone(el + u * 2.2, el + u * 5.4 + A(0, 0.6, 0.5), 1.5, pick(0.35, 0.5)), k=0.35)


def _paw(f, wr, d, up, spread, curl, L=7.2):
    """Broad digging foot: four toes with knuckle plates and long grooved claws."""
    pick = config.fdm_pick
    d = _n(d)
    up = _n(up - d * float(up @ d))
    sd = np.cross(d, up)
    M = np.stack([sd, d, up], 1)
    f.add(Ellipsoid(wr + d * 1.2, (3.6, 3.0, 2.1), M), k=0.6)
    for i in range(4):
        a = math.radians(spread * (i - 1.5))
        e = d * math.cos(a) + sd * math.sin(a)
        l = L * (0.88, 1.0, 1.0, 0.85)[i]
        b = wr + d * 1.0 + sd * 1.55 * (i - 1.5)
        k1 = b + e * 2.7 + up * 0.35
        f.add(_limb([b, k1], [1.5, 1.3], 3), k=0.2)
        Me = np.stack([np.cross(e, up), e, up], 1)
        for q in (0.4, 1.6, 2.8):                              # three overlapping plates over the toe
            f.add(Ellipsoid(b + e * q + up * 0.95, (1.45, 1.05, 0.72), Me @ rot_matrix(14, 0, 0)), k=0.06)
        P = [k1, k1 + e * l * 0.35 + up * 0.35, k1 + e * l * 0.68 - up * 0.1 * curl * l, k1 + e * l * 0.93 - up * 0.34 * curl * l]
        f.add(_limb(P, [1.12, 1.0, 0.68, pick(0.24, 0.48)], 7), k=0.05)
        if not config.FDM:
            f.sub(_limb([q + up * 1.02 * w for q, w in zip(P[1:], (1.0, 0.86, 0.45))], [0.15, 0.15, 0.1], 5), k=0.08)


# ------------------------------------------------------------------ the farmer
def _farmer(f):
    pick = config.fdm_pick
    L = HF
    r = lambda v: max(v, pick(0.3, 0.5))  # noqa: E731
    lb = lambda P, q, n=6: _limb([L.p(v) for v in P], [r(v) for v in q], n)  # noqa: E731
    hip, ch = A(-0.3, -7.6, -2.3), A(-0.35, -8.7, 1.0)
    # breeches and bare hairy feet
    ftl, ftr = A(LJ.p((2.0, -8.8, 0.55))), A(LJ.p((-1.6, -12.2, 1.35)))
    toL = lambda p: L.R.T @ (p - L.c)  # noqa: E731
    al, ar = toL(ftl) + A(0, 0.5, 0.85), toL(ftr) + A(0, 1.0, 0.5)
    f.add(L.ell(hip, (1.75, 1.45, 1.4)), k=0.1)
    kl, kr = A(2.5, -9.9, -2.1), A(-2.3, -10.4, -1.9)
    for s, k_, a in ((1, kl, al), (-1, kr, ar)):
        f.add(lb([hip + A(s * 0.8, 0, -0.1), k_], [1.2, 1.0], 4), k=0.2)
        c = k_ * 0.45 + a * 0.55
        f.add(lb([k_, c], [1.0, 0.95], 3), k=0.1)
        f.add(Torus(L.p(c), L.R @ _n(a - k_), 0.72, pick(0.3, 0.42)), k=0.06)      # rolled hem
        f.add(lb([c, a], [0.66, 0.58], 3), k=0.08)
    for a, d in ((al, A(0.25, -1, -0.5)), (ar, A(-0.1, -1, 0.75))):
        d = _n(d)
        f.add(lb([a + A(0, 0.2, -0.1), a + d * 1.2, a + d * 2.0], [0.72, 0.72, 0.78], 4), k=0.15)
        for i in range(pick(4, 3)):
            x = (i - pick(1.5, 1.0)) * pick(0.42, 0.55)
            f.add(L.sphere(a + d * 2.55 + A(x, 0, 0.05), pick(0.34, 0.45)), k=0.08)
    # shirt, waistcoat edge, braces
    f.add(lb([hip, (hip + ch) / 2, ch, ch + A(0, -0.1, 0.9)], [1.6, 1.62, 1.72, 1.1]), k=0.25)
    f.add(Torus(L.p(hip + A(0, -0.15, 0.95)), L.R @ _n(ch - hip), 1.5, pick(0.32, 0.45)), k=0.06)
    for s in (-1, 1):
        f.add(lb([hip + A(s * 0.8, -1.35, 0.9), (hip + ch) / 2 + A(s * 0.85, -1.5, 0.2), ch + A(s * 0.95, -1.35, 0.4), ch + A(s * 0.95, -0.2, 1.3)], [0.3] * 4), k=0.05)
    # pitchfork jammed between the jaws
    p0, p1 = toL(LJ.p((3.4, -10.9, -0.6))), toL(UJ.p((2.9, -10.4, -0.4)))
    u = _n(p1 - p0)
    ln = float(np.linalg.norm(p1 - p0))
    q = p0 + u * (ln - 2.7)
    f.add(L.cone(p0, q, pick(0.46, 0.58)), k=0.04)
    f.add(L.sphere(q, pick(0.62, 0.72)), k=0.08)
    f.add(lb([q + A(-1.35, 0, 0.45), q + A(-0.7, 0, 0.05), q, q + A(0.7, 0, 0.05), q + A(1.35, 0, 0.45)], [0.36] * 5), k=0.08)
    for x in pick((-1.35, 0, 1.35), (-1.35, 1.35)):
        f.add(L.cone(q + A(x, 0, 0.3), q + u * 3.3 + A(x, 0, 0), pick(0.34, 0.52), pick(0.3, 0.5)), k=0.05)
    # arms: left on the shaft, right against the palate
    shl, shr = ch + A(1.5, 0.0, 0.35), ch + A(-1.5, 0.0, 0.35)
    gl = p0 + u * ln * 0.52
    ell = A(3.3, -8.4, -0.3)
    f.add(lb([shl, ell], [0.98, 0.9], 3), k=0.15)
    f.add(lb([ell, ell * 0.45 + gl * 0.55], [0.9, 0.95], 3), k=0.08)
    f.add(lb([ell, gl + A(-0.1, 0.55, 0)], [0.6, 0.55], 3), k=0.06)
    f.add(L.sphere(gl + A(0, 0.35, 0), 0.72), k=0.06)
    for i in range(3):
        f.add(Torus(L.p(gl + u * (0.5 * i - 0.5)), L.R @ u, pick(0.5, 0.6), pick(0.27, 0.36)), k=0.05)
    pr = toL(UJ.p((-3.1, -10.2, -0.5)))
    elr = A(-3.4, -8.9, 2.4)
    f.add(lb([shr, elr], [0.98, 0.9], 3), k=0.15)
    f.add(lb([elr, elr * 0.45 + pr * 0.55], [0.9, 0.92], 3), k=0.08)
    f.add(lb([elr, pr], [0.6, 0.55], 3), k=0.06)
    f.add(L.ell(pr + A(0, -0.1, 0.1), (0.75, 0.75, 0.5)), k=0.1)
    for i in range(4):
        x = (i - 1.5) * 0.45
        f.add(lb([pr + A(x, -0.4, 0.15), pr + A(x * 1.5, -1.45, 0.55)], [0.32, 0.29], 3), k=0.05)
    # head, howling
    H = Local(L.p(ch + A(0.3, -1.6, 2.75)), L.R @ rot_matrix(6, -9, 10), 1.06)
    hb = lambda P, q, n=6: _limb([H.p(v) for v in P], [r(v) for v in q], n)  # noqa: E731
    f.add(hb([(0, 0.6, -2.2), (0, 0.2, -1.0)], [0.85, 0.9], 3), k=0.15)
    f.add(H.ell((0, 0.05, 0.25), (1.82, 1.75, 1.8)), k=0.1)
    f.add(H.ell((0, -0.5, -1.15), (1.35, 1.2, 1.15)), k=0.35)
    for s in (-1, 1):
        f.sub(H.sphere((s * 0.72, -1.72, 0.5), 0.5), k=0.12)
        f.add(H.sphere((s * 0.72, -1.32, 0.48), 0.5), k=0.03)
        if not config.FDM:
            f.sub(H.sphere((s * 0.70, -1.86, 0.5), 0.15), k=0.03)
        f.add(hb([(s * 0.3, -1.62, 1.5), (s * 0.8, -1.5, 1.45), (s * 1.35, -1.12, 1.0)], [0.2, 0.2, 0.2], 4), k=0.07)
        f.add(H.ell((s * 1.0, -1.15, -0.25), (0.6, 0.5, 0.48)), k=0.15)
        f.add(FlatCone(H.p((s * 1.5, 0.1, 0.1)), H.p((s * 2.75, 0.7, 1.15)), 0.62, pick(0.25, 0.42), pick(0.65, 0.95), side=H.R @ A(0, 0, 1.0), rr=0.2), k=0.12)
        f.add(hb([(s * 1.62, -0.6, 0.7), (s * 1.6, -0.75, -0.2), (s * 1.45, -0.85, -0.9)], [0.45, 0.42, 0.32], 5), k=0.1)   # sideburns
    f.add(H.ell((0, -1.95, 0.0), (0.48, 0.55, 0.45)), k=0.1)
    f.sub(H.ell((0, -1.7, -1.1), (0.8, 1.0, 0.75)), k=0.08)
    f.add(H.ell((0, -1.1, -1.6), (0.48, 0.6, 0.28)), k=0.05)
    rng = np.random.default_rng(5)
    for i in range(pick(60, 26)):                                                     # curls
        z = rng.uniform(-0.45, 1)
        a = rng.uniform(0, 2 * math.pi)
        q = A(math.cos(a) * math.sqrt(1 - z * z), math.sin(a) * math.sqrt(1 - z * z), z)
        if q[1] < -0.35 and q[2] < 0.66 or (q[2] < 0.1 and q[1] < 0.15):
            continue
        f.add(H.sphere(q * A(1.8, 1.75, 1.8) + A(0, 0.1, 0.3), pick(rng.uniform(0.42, 0.62), 0.68)), k=0.05)


# ------------------------------------------------------------------ the garden
def _ring(X, Y):
    """Distance from the rim of the crater, along the ground."""
    x, y = X - CRATER[0], Y - CRATER[1]
    a = np.arctan2(y, x)
    return np.sqrt((x / 1.02) ** 2 + (y / 0.98) ** 2) - 11.6 - 0.7 * np.sin(5 * a + 1) - 0.4 * np.sin(9 * a), a


def _soil(f, R, seed):
    nz = Noise3(1.5, seed)
    fine = Noise3(0.6, seed + 1)

    def fn(X, Y, Z):
        x, y = X[:, :, :1], Y[:, :, :1]
        q, a = _ring(x, y)
        c = x * math.cos(0.35) + y * math.sin(0.35) + 0.25 * np.sin(0.5 * y)
        far = np.clip((q - 1.0) / 3.0, 0, 1)
        h = heightfield("earth", x, y, seed) * 0.8 + far * 0.62 * np.sin(2 * math.pi * c / 4.4)
        crack = np.clip(1 - np.abs(np.sin(5.5 * a + 0.6 * np.sin(0.9 * q))) * (q + 13) / 0.9, 0, 1) * np.clip(1 - np.abs(q - 3.0) / 4.0, 0, 1)
        h = h + 3.1 * np.exp(-(np.where(q > 0, q / 2.6, q / 3.2)) ** 2) - 1.0 * crack
        lump = np.exp(-(q / 3.6) ** 2)
        h = h + lump * (0.75 * nz(x, y, 0 * x) + config.fdm_pick(0.22, 0.1) * fine(x, y, 0 * x))
        edge = np.clip((R - 0.2 - np.sqrt(x * x + y * y)) / 1.6, 0, 1) ** 0.7
        return (Z - h * edge) * 0.62
    f.add(Func(fn, (-R, -R, -0.7), (R, R, 5.5)), k=0.3)


def _slabs(f, rng):
    """Turf thrown up round the hole: slabs that lean outward, with grass on their upper side, and clods."""
    pick = config.fdm_pick
    for i, deg in enumerate((-148, -118, -92, -64, -38, -8, 22, 158, 184)):
        a = math.radians(deg)
        rr = 11.7 + rng.uniform(-0.3, 0.9)
        x, y = CRATER + A(math.cos(a), math.sin(a)) * rr
        if math.hypot(x, y) > 20.5:
            continue
        o = A(math.cos(a), math.sin(a), 0)
        s = np.cross((0, 0, 1.0), o)
        t = math.radians(rng.uniform(18, 42))                                        # lean away from the hole
        up = _n(o * math.sin(t) + A(0, 0, math.cos(t)) + s * rng.uniform(-0.3, 0.3))
        s = _n(np.cross(up, o))
        M = np.stack([s, up, np.cross(s, up)], 1)
        w, l, th = rng.uniform(2.1, 3.0), rng.uniform(3.0, 4.0), rng.uniform(0.75, 1.0)
        ph = rng.uniform(0, 6)

        def slab(a, b, c, w=w, l=l, th=th, ph=ph):
            g = np.abs(np.sin(1.9 * a + ph)) * 0.7 + 0.2 * np.sin(3.3 * a + 2 * ph)  # torn upper edge
            ww = w - 0.35 * np.sin(1.7 * b + ph) - 0.12 * (b + l)
            layer = pick(0.13, 0.0) * np.sin(5.5 * b + 0.8 * np.sin(1.4 * a + ph)) + 0.2 * np.sin(1.5 * a + ph) * np.sin(1.3 * b)
            return smax(smax(np.abs(a) - ww, np.abs(c) - th - layer, 0.3), np.maximum(b - l + g, -b - l), 0.3) * 0.75
        f.add(_in(Local(A(x, y, 2.5), M), slab, (-3.8, -4.4, -1.6), (3.8, 4.4, 1.6)), k=0.2)
    for i in range(pick(26, 16)):
        a = rng.uniform(0, 2 * math.pi)
        rr = 13.0 + abs(rng.normal(0, 2.6))
        x, y = CRATER + A(math.cos(a), math.sin(a)) * rr
        if math.hypot(x, y) > 22.3:
            continue
        s = rng.uniform(0.5, 1.15)
        p = lay(f, x, y, s * 0.25)
        f.add(Box(p, s * rng.uniform(0.7, 1.15, 3), 0.3 * s, rot_matrix(*rng.uniform(-60, 60, 3))), k=0.12)


def _cabbage(f, x, y, s=1.0, seed=0, tip=0.0):
    pick = config.fdm_pick
    p = lay(f, x, y, 0.9 * s)
    L = Local(p, rot_matrix(tip, tip * 0.5, 50 * seed), s)
    for i in range(6):                                                               # outer leaves, laid open
        a = 2 * math.pi * i / 6 + 0.3 * seed
        o = A(math.cos(a), math.sin(a), 0)
        e = 0.55 if i % 2 else 0.25
        n = _n(A(0, 0, 1.0) - o * e)
        d = _n(o + A(0, 0, e))
        M = np.stack([np.cross(d, n), d, n], 1)
        c = o * 1.55 + A(0, 0, -0.55 + 0.5 * e)
        f.add(L.ell(c, (1.3, 1.35, pick(0.36, 0.55)), M), k=0.08)
        f.add(_limb([L.p(o * 0.6 + A(0, 0, -0.6)), L.p(c + d * 1.1 + n * 0.25)], [pick(0.38, 0.5) * s, pick(0.3, 0.5) * s], 3), k=0.1)

    def head(x, y, z):
        r = np.sqrt(x * x + y * y + z * z) + 1e-6
        a = np.arctan2(y, x) + 1.1 * np.arccos(np.clip(z / r, -1, 1))
        w = np.mod(a * 5 / (2 * math.pi), 1)
        return (r - 1.55 * s - 0.24 * s * w * np.clip((1 - w) / 0.1, 0, 1) - pick(0.05, 0) * np.sin(9 * a) * np.sin(7 * z)) * 0.7
    f.add(_in(Local(L.p((0, 0, 0.35)), L.R), head, A(-2, -2, -2) * s, A(2, 2, 2) * s), k=0.08)


def _pumpkin(f, x, y, s=1.0, tilt=(0, 0, 0), sink=0.0, z=None):
    pick = config.fdm_pick
    p = lay(f, x, y, 1.45 * s - sink)
    L = Local(p, rot_matrix(*tilt))

    def fn(x, y, z):
        q = np.sqrt(x * x + y * y)
        a = np.arctan2(y, x)
        lobe = 1 - 0.17 * (1 - np.abs(np.sin(4.5 * a)) ** 0.6) * np.clip(q / (0.8 * s), 0, 1)
        z = z + 0.5 * s * np.exp(-(q / (0.75 * s)) ** 2) * np.sign(z)
        return (np.sqrt((q / (2.15 * lobe)) ** 2 + (z / 1.65) ** 2) - s) * 1.45
    f.add(_in(L, fn, A(-2.4, -2.4, -2) * s, A(2.4, 2.4, 2) * s), k=0.08)
    f.add(_limb([L.p(A(0, 0, 0.9) * s), L.p(A(0.1, 0, 1.9) * s), L.p(A(0.7, 0.2, 2.5) * s)], [0.55, 0.42, pick(0.42, 0.55)], 4), k=0.15)
    return p


def _carrot(f, x, y, deg, s=1.0):
    pick = config.fdm_pick
    d = A(math.cos(math.radians(deg)), math.sin(math.radians(deg)), 0)
    a, b = lay(f, x, y, 0.45 * s), None
    q = a + d * 3.4 * s
    b = lay(f, q[0], q[1], 0.2)
    f.add(Cone(a, b, pick(0.72, 0.8) * s, pick(0.3, 0.5)), k=0.08)
    for j in (-1, 0, 1):
        e = _n(-d + np.cross((0, 0, 1.0), d) * 0.45 * j)
        c = a + e * 2.3 * s
        c = lay(f, c[0], c[1], 0.35)
        f.add(_limb([a - d * 0.3, (a + c) / 2 + A(0, 0, 0.3), c], [pick(0.36, 0.52), pick(0.34, 0.52), pick(0.48, 0.6)], 4), k=0.1)


def _fence(f, rng):
    """Picket fence along the side of the bed, trampled where the animal came up."""
    pick = config.fdm_pick
    P = [(-9.8, -19.4), (-13.0, -17.3), (-15.9, -14.7), (-18.3, -11.6), (-20.0, -8.2), (-21.1, -4.6), (-21.5, -0.9), (-21.2, 2.9)]
    tops = []
    for i, (x, y) in enumerate(P):
        o = _n(A(x, y, 0))
        s = np.cross((0, 0, 1.0), o)
        lean = (0.05, -0.1, 0.12, 0.35, -0.08, 0.1, -0.05, 0.12)[i]
        side = (0.05, 0.1, -0.12, 0.2, 0.0, -0.08, 0.05, 0.14)[i]
        u = _n(A(0, 0, 1.0) - o * lean * 0.5 + s * side)
        broken = i in (2, 5)
        h = (4.4 if broken else 7.0) + rng.uniform(-0.3, 0.3)
        b = A(x, y, 0.0)
        M = np.stack([s, o, u], 1)
        M[:, 0] = _n(np.cross(M[:, 1], u))
        M[:, 1] = np.cross(u, M[:, 0])
        w, t = pick(0.95, 1.0), pick(0.42, 0.58)

        def slat(a, c, z, h=h, w=w, t=t, broken=broken, i=i):
            if broken:
                top = h - 0.9 * np.abs(np.sin(2.6 * a + i)) - 0.5 * np.sin(5 * a)
            else:
                top = h - 0.95 * np.abs(a)
            g = pick(0.06, 0.0) * np.sin(7 * a + 0.8 * np.sin(1.3 * z + i))
            return smax(smax(np.abs(a) - w, np.abs(c) - t - g, 0.12), np.maximum((z - top) * 0.7, -1 - z), 0.12) * 0.85
        f.add(_in(Local(b, M), slat, (-1.2, -0.8, -1), (1.2, 0.8, 8)), k=0.08)
        tops.append((b, u, h, o))
    for h in (2.2, 4.4):                                                              # rails on the inside
        for i in range(len(P) - 1):
            if (h > 3 and i in (2, 4, 5)):
                continue
            (b0, u0, _, o0), (b1, u1, _, o1) = tops[i], tops[i + 1]
            f.add(Cone(b0 + u0 * h - o0 * 0.62, b1 + u1 * h - o1 * 0.62, pick(0.46, 0.56)), k=0.06)
    return tops


def _hen(f, x, y, deg, s=1.0):
    """Hen running for it, wings out and neck stretched."""
    pick = config.fdm_pick
    g = lay(f, x, y)
    L = Local(g + A(0, 0, 2.5 * s), rot_matrix(0, 0, deg) @ rot_matrix(10, 0, 0), s)
    feet = [lay(f, *(L.p((sd * 0.75, 0.1 + sd * 0.9, 0))[:2]), 0.25) for sd in (-1, 1)]
    f.add(L.ell((0, 0, 0), (1.45, 2.0, 1.45)), k=0.1)
    f.add(_limb([L.p(q) for q in ((0, -1.2, 0.5), (0, -2.1, 1.5), (0, -2.5, 2.3))], [1.1 * s, 0.75 * s, 0.68 * s], 5), k=0.3)
    f.add(L.cone((0, -2.9, 2.35), (0, -3.95, 2.25), 0.42, pick(0.22, 0.42)), k=0.08)
    for y0, z0 in ((-2.75, 3.0), (-2.35, 3.2), (-1.95, 3.0)):
        f.add(L.sphere((0, y0, z0), 0.36), k=0.1)
    f.add(L.ell((0, -2.95, 1.65), (0.32, 0.32, 0.5)), k=0.08)
    for i in range(-2, 3):                                                             # tail
        f.add(FlatCone(L.p((0.25 * i, 1.2, 0.4)), L.p((0.75 * i, 3.1, 2.3 - 0.18 * abs(i))), 0.62 * s, 0.45 * s, pick(0.6, 0.9), side=L.R @ A(0.4, 0, 1), rr=0.2), k=0.1)
    for sd in (-1, 1):
        for i in range(4):                                                             # wing feathers
            a, b = L.p((sd * 1.1, -0.7 + 0.45 * i, 0.55)), L.p((sd * (3.6 - 0.42 * i), -0.5 + 1.0 * i, 2.1 - 0.3 * i))
            f.add(FlatCone(a, b, 0.62 * s, 0.42 * s, pick(0.62, 0.95), side=L.R @ A(0, 1, 0.1), rr=0.2), k=0.1)
        ft = feet[(sd + 1) // 2]
        f.add(_limb([L.p((sd * 0.65, 0.1, -1.1)), ft], [pick(0.5, 0.6), pick(0.36, 0.52)], 3), k=0.12)
        for j in (-1, 0, 1):
            e = L.R @ _n(A(0.6 * j, -1, 0))
            f.add(Cone(ft, A(ft[0] + e[0] * 0.95, ft[1] + e[1] * 0.95, ft[2] - 0.05), pick(0.31, 0.5), pick(0.28, 0.45)), k=0.08)


def _hat(f, x, y, deg):
    pick = config.fdm_pick
    p = lay(f, x, y, 0.5)
    L = Local(p, rot_matrix(12, -7, deg))
    weave = pick(0.07, 0.0)

    def brim(x, y, z):
        q = np.sqrt(x * x + y * y)
        z = z - 0.25 * np.sin(2 * np.arctan2(y, x)) * (q / 3) ** 2
        return smax(q - 3.0, np.abs(z) - pick(0.38, 0.55) - weave * np.sin(q * 9), 0.2) * 0.8
    f.add(_in(L, brim, (-3.2, -3.2, -1.1), (3.2, 3.2, 1.1)), k=0.1)
    f.add(L.ell((0, 0, 0.5), (1.65, 1.6, 1.5)), k=0.15)
    f.sub(L.ell((0, 0, 2.3), (0.45, 1.2, 0.55)), k=0.3)
    f.add(Torus(L.p((0, 0, 0.65)), L.R[:, 2], 1.6, pick(0.33, 0.45)), k=0.06)


def _garden(f, rng):
    _slabs(f, rng)
    _fence(f, rng)
    _pumpkin(f, 9.6, -13.2, 1.0, (14, -18, 0), 0.5)                                    # by the forefoot
    _pumpkin(f, 20.6, -1.2, 0.85, (-12, 10, 40), 0.3)
    _pumpkin(f, -14.6, 3.2 - 12.0, 0.95, (8, 14, 10), 0.3)
    _cabbage(f, 0.4, -13.6, 0.95, 1)
    _cabbage(f, 5.6, -18.6, 1.0, 2, 12)
    _cabbage(f, 19.8, 6.6, 0.95, 3)
    _cabbage(f, -16.6, 11.6, 0.95, 4, -10)
    _carrot(f, 12.4, -18.2, 40)
    _carrot(f, 10.3, -19.6, 15, 0.9)
    _hat(f, -0.6, -19.8, 20)
    _hen(f, -7.4, -14.4, 38, 0.95)


def build(seed=9494):
    global HEAD_TOP
    pick = config.fdm_pick
    D = META["diam"]
    R = base_dims(D)[2]
    rng = np.random.default_rng(seed)
    f = new_field(D, 42.0, pick(0.125, 0.14))
    _soil(f, R, seed)
    _garden(f, rng)
    S = _body(f)
    _crest(f, S)
    _foreleg(f, A(7.6, 3.4, 13.0), A(14.6, 0.6, 9.4), A(14.2, -6.2, 3.6), (0.75, 0.1, 0.7), 21)
    _paw(f, A(14.2, -7.0, 2.7), A(0.12, -1, -0.12), A(0, 0, 1.0), 19, 1.0)
    _foreleg(f, A(-7.4, 3.2, 14.4), A(-14.8, 1.8, 13.0), A(-15.8, -5.0, 18.4), (-0.7, 0.5, 0.7), 31)
    _paw(f, A(-15.8, -5.6, 19.2), A(0.12, -0.72, 0.62), A(-0.1, 0.62, 0.72), 24, 1.25, 7.0)
    _jaws(f, rng)
    HEAD_TOP = float(UJ.p((0, -3, 7.0))[2])
    _farmer(f)
    return finish(f, D)


def measure_height(m):
    """Top of the skull above the base top (crest excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bulette.py",
#  "items": [
#   {"id": "detail:bulette", "name": "Bulette", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.1, "preview": "dnd-minis/previews/detail/bulette.jpg", "hp": 94, "armor_class": 17, "challenge": 5.0, "stat_block": "Bulette (SRD 5.1)", "engraved": "HP 94",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain", "plane-of-earth", "ruins", "urban"],
#     "features": ["armour plates", "digging claws", "dorsal crest", "erupting from the ground", "gaping jaws", "halfling in its jaws"],
#     "gear": ["pitchfork", "vegetable garden"],
#     "pose": ["breaching through a garden, a halfling propping its jaws open with a pitchfork"],
#     "race": ["bulette"],
#     "role": ["burrowing predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
