"""Anubis, Medium, 25 mm base: the jackal-headed god of the dead of Egyptian myth, embalmer and guardian of
tombs, at work on a mummy. He bends over the lion bier for the Opening of the Mouth, the ritual adze at the
dead man's lips and a hand on his chest, and the rite is working: an arm has burst out of the wrappings and
taken the god by the forearm.

Detail pass: sculpted from scratch. He was a smooth mannequin in a statue's stride with a bare, round head.
- Body: a spine that bends (`Bend`), chest, belly, flanks, shoulder blades and a spine furrow; modelled arms,
  legs and jointed hands.
- Head: a long jackal's muzzle with a lip line, nostrils, whisker pits and eyes ringed with kohl, and tall
  cupped ears standing out of a striped three-part wig.
- Dress: a broad collar of bead rows, a pleated kilt with a sash and the bull's tail of a god, arm bands.
- Bier: two lions carry it, with maned heads, forelegs and hocked hind legs on drums, tails curled over the foot.
- Mummy: overlapping bandages, cross straps, a heart scarab, a sunken face with its mouth open.

Base (flagstone): the embalmer's hall. The four sons of Horus wait as canopic jars under the bier; behind
stand rolls of linen, an unguent jar and his own image, a jackal lying on a chest.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. Heights are above the floor; the figure
is lifted onto the base at the end. The mummy lies along x with its head at -x.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, rot_matrix, smax
from detailed.ammit import _jar
from detailed.canine import _basis, _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import fist_ops
from detailed.sobek import Flat, _hammered, _kilt, _limb
from detailed.undead import spline

META = {"name": "Anubis", "diam": 25.0, "size": "M", "height": 30.0, "color": (104, 100, 108)}
TAGS = {"category": "monster", "race": "anubis", "creature_type": "celestial", "role": "guardian of the dead",
        "weapons": ["ritual adze"], "gear": ["lion bier", "canopic jars", "kilt", "broad collar", "arm bands", "jackal shrine"], "armor": "none",
        "features": ["jackal head", "tall ears", "striped wig", "mummy", "black"],
        "pose": "bending over a mummy on a lion bier, adze at its lips, its hand gripping his forearm"}
HEAD_TOP = None
PY = 3.7  # the hips stand this far behind the middle of the base
BY, BZ = -4.0, 7.3  # middle line of the bier and the top of its mattress


def V(*q):
    return np.array(q, float)


class Bend:
    """The torso's bent spine: upright body coordinates (x, y, z) to the world. The hips stay level, the
    belly takes up the lean and everything above z = 20 moves with the chest."""

    def __init__(self, lean, turn, tilt):
        self.z = np.linspace(14.0, 20.0, 25)
        t = (self.z - 14.0) / 6.0
        t = t * t * (3 - 2 * t)
        self.R = [rot_matrix(lean * q, tilt * q, turn * q) for q in t]
        p, self.p = V(0, PY, 14.0), []
        for i, R in enumerate(self.R):
            self.p.append(p.copy())
            p = p + R @ V(0, 0, self.z[1] - self.z[0])

    def rot(self, z):
        return self.R[int(np.clip(round((z - 14.0) / 0.25), 0, 24))]

    def __call__(self, x, y, z):
        i = int(np.clip(round((z - 14.0) / 0.25), 0, 24))
        return self.p[i] + self.R[i] @ V(x, y, z - self.z[i])

    def chest(self, X, Y, Z):
        """World to upright coordinates, for the chest."""
        R, p = self.R[-1], self.p[-1]
        d = (X - p[0], Y - p[1], Z - p[2])
        x, y, z = (sum(R[a, i] * d[a] for a in range(3)) for i in range(3))
        return x, y, z + 20.0


# ------------------------------------------------------------------ the god
def _torso(B):
    E = lambda x, y, z, r, k, R=np.eye(3): ("add", Ellipsoid(B(x, y, z), r, B.rot(z) @ R), k)  # noqa: E731
    lim = lambda pts, rs, k: ("add", _limb([B(*p) for p in pts], rs), k)  # noqa: E731
    ops = [E(0, 0.0, 14.3, (2.45, 1.8, 2.0), 0.0), E(0, -0.1, 16.8, (2.15, 1.55, 2.4), 0.9),
           E(0, 0.05, 20.4, (2.9, 1.9, 2.8), 1.0), E(0, 0.45, 22.9, (3.45, 1.3, 1.2), 0.9),
           lim([(0, 0.4, 22.8), (0, 0.0, 24.5), (0, -0.7, 26.2)], [1.6, 1.25, 1.2], 0.8)]
    for sx in (-1, 1):
        ops += [E(sx * 1.4, -1.3, 21.75, (1.45, 0.8, 1.0), 0.3, rot_matrix(-6, sx * 14, 0)),
                E(sx * 2.3, 0.35, 20.0, (0.85, 1.25, 2.3), 0.5, rot_matrix(0, sx * 10, 0)),
                E(sx * 1.6, 1.45, 21.4, (1.05, 0.62, 1.6), 0.35, rot_matrix(0, sx * 18, 0)),
                E(sx * 0.8, 1.2, 17.8, (0.75, 0.6, 2.2), 0.55),
                E(sx * 1.75, -0.8, 17.4, (0.6, 0.85, 1.6), 0.35, rot_matrix(0, -sx * 12, 0)),
                lim([(sx * 0.7, 0.4, 25.0), (sx * 2.0, 0.35, 23.9), (sx * 3.4, 0.2, 23.2)], [0.75, 0.8, 0.75], 0.5)]
        for i, z in enumerate((19.1, 17.95, 16.8)):
            ops.append(E(sx * 0.6, -1.45 + 0.05 * i, z, (0.62, 0.42, 0.6), 0.16))
    return ops


def _arm(sh, el, wr):
    u, v = _n(el - sh), _n(wr - el)
    out = _n(np.cross(u, v))
    front = _n(np.cross(out, u))  # the inside of the elbow
    return [("add", Ellipsoid(sh + u * 0.55, (1.2, 1.25, 1.7), _basis(u, front)), 0.45),
            ("add", _limb([sh, el], [0.95, 0.7]), 0.4),
            ("add", Ellipsoid(sh + (el - sh) * 0.58 + front * 0.32, (0.72, 0.68, 1.45), _basis(u, front)), 0.22),
            ("add", Ellipsoid(sh + (el - sh) * 0.52 - front * 0.42, (0.7, 0.6, 1.6), _basis(u, front)), 0.22),
            ("add", Sphere(el - front * 0.1, 0.7), 0.25),
            ("add", _limb([el, el + (wr - el) * 0.35, wr], [0.72, 0.84, 0.54]), 0.3),
            ("add", Ellipsoid(el + v * 1.2 + out * 0.25, (0.72, 0.8, 1.35), _basis(v, front)), 0.25)]


def _leg(hp, kn, an, sx):
    t, s = _n(kn - hp), _n(an - kn)
    return [("add", _limb([hp, (hp + kn) / 2, kn], [1.6, 1.38, 0.96]), 0.6),
            ("add", Ellipsoid(hp + (kn - hp) * 0.72 + V(sx * -0.45, -0.35, 0), (0.6, 0.65, 1.2), _basis(t, (0, -1, 0))), 0.25),
            ("add", Ellipsoid(kn + V(0, -0.55, 0.05), (0.62, 0.5, 0.7)), 0.18),
            ("add", _limb([kn, kn + (an - kn) * 0.45, an], [0.93, 0.8, 0.54]), 0.35),
            ("add", Ellipsoid(kn + (an - kn) * 0.31 + V(sx * 0.32, 0.55, 0), (0.58, 0.68, 1.7), _basis(s, (0, 1, 0))), 0.22),  # calf
            ("add", Ellipsoid(kn + (an - kn) * 0.35 + V(-sx * 0.36, 0.5, 0), (0.55, 0.66, 1.7), _basis(s, (0, 1, 0))), 0.22),
            ("add", _limb([kn + V(0, -0.6, -0.9), an + V(0, -0.35, 0.8)], [0.4, 0.3]), 0.25),
            ("add", _limb([an + V(0, 0.55, 2.2), an + V(0, 0.55, 0)], [0.32, 0.28], 2), 0.25)]  # tendon


def _flat_hand(f, wr, c, fwd, palm, thumb):
    """An open hand laid on a surface: palm block, four jointed fingers and a thumb on the side `thumb`."""
    fwd, palm = _n(fwd), _n(palm)
    palm = _n(palm - fwd * (palm @ fwd))
    sd = _n(np.cross(palm, fwd)) * thumb
    r = config.r_feature
    f.add(_limb([wr, c - fwd * 0.3], [0.52, 0.5], 2), k=0.2)
    f.add(Ellipsoid(c, (0.92, 0.42, 1.0), np.stack([sd, np.cross(fwd, sd), fwd], 1)), k=0.2)
    for i, (x, ln) in enumerate(((0.66, 1.0), (0.22, 1.15), (-0.22, 1.08), (-0.64, 0.85))):
        a = c + sd * x + fwd * 0.65 - palm * 0.1
        d = _n(fwd + sd * x * 0.32)
        m = a + d * 0.75 * ln - palm * 0.05
        f.add(_limb([a, m, m + d * 0.7 * ln + palm * 0.3], [r(0.28), r(0.27), r(0.22)], 3), k=0.06)
        f.add(Sphere(a - palm * 0.12, 0.29), k=0.08)
    f.add(_limb([c - fwd * 0.4 + sd * 0.6, c + sd * 1.25 + fwd * 0.2, c + sd * 1.45 + fwd * 0.95 + palm * 0.2], [0.34, r(0.3), r(0.24)], 3), k=0.1)


class Ear(Func):
    """A tall pointed ear cupped to the front. Columns of M: across, front, up; ln the length."""

    def __init__(self, b, M, ln, w):
        t = config.fdm_pick(0.62, 1.0)

        def fn(X, Y, Z):
            d = (X - b[0], Y - b[1], Z - b[2])
            u, v, z = (sum(M[a, i] * d[a] for a in range(3)) for i in range(3))
            q = np.clip(z / ln, 0, 1)
            half = w * np.interp(q, [0, 0.12, 0.3, 0.5, 0.7, 0.88, 1], [0.8, 0.96, 1.0, 0.84, 0.56, 0.27, 0.1]) + 0.1
            v = v - 0.5 * (u / w) ** 2 + 0.2 * q * q  # cupped, the tip leaning back
            rim = 0.13 * np.exp(-((np.abs(u) - half + 0.22) / 0.13) ** 2)
            body = smax(np.abs(u) - half, np.abs(v) - t / 2 - rim * (v > 0), 0.2)
            return smax(body, np.maximum(-0.6 - z, z - ln), 0.2) * 0.75
        c = b + M[:, 2] * ln / 2
        super().__init__(fn, c - ln * 0.68, c + ln * 0.68)


def _wig(B, c, M, s):
    ops = [("add", Ellipsoid(c + M @ V(0, 0.95, -0.15) * s, V(1.72, 1.5, 1.72) * s, M), 0.0)]
    # the fall down the back, then a lappet hanging from each side of the head onto the chest
    top = c + M @ V(0, 1.5, -0.6) * s
    Q = [top, B(0, 1.55, 24.6), B(0, 2.05, 23.0), B(0, 2.15, 21.3)]
    ops.append(("add", _Ribbon(Q, [1.55, 1.8, 1.75, 1.5], [0.85, 0.75, 0.6, 0.5], M[:, 0]), 0.5))
    for sx in (-1, 1):
        Q = [c + M @ V(sx * 1.45, 0.65, -0.1) * s, c + M @ V(sx * 1.6, 0.55, -1.5) * s, B(sx * 1.75, -1.5, 23.4), B(sx * 1.65, -2.3, 21.3)]
        ops.append(("add", _Ribbon(Q, [0.7, 0.85, 0.9, 0.85], [0.75, 0.7, 0.55, 0.45], M[:, 0]), 0.3))
    return ops


class _Ribbon(Func):
    """A flat strip along a curve: half-widths w across `side`, half-thicknesses t."""

    def __init__(self, pts, w, t, side, n=6):
        Q = np.array(spline(pts, n))
        u = np.linspace(0, 1, len(Q))
        w, t = (np.interp(u, np.linspace(0, 1, len(a)), a) for a in (w, t))
        side = _n(side)

        def fn(X, Y, Z):
            out = None
            for i in range(len(Q) - 1):
                a, b = Q[i], Q[i + 1]
                e = b - a
                L = np.linalg.norm(e)
                e = e / L
                sd = _n(side - e * (side @ e))
                nn = np.cross(e, sd)
                d = (X - a[0], Y - a[1], Z - a[2])
                g, x, y = (d[0] * h[0] + d[1] * h[1] + d[2] * h[2] for h in (e, sd, nn))
                q = np.clip(g / L, 0, 1)
                hw, ht = w[i] + (w[i + 1] - w[i]) * q, t[i] + (t[i + 1] - t[i]) * q
                dx = np.maximum(np.abs(x) - np.maximum(hw - ht, 0), 0)
                v = np.sqrt(dx * dx + y * y + (g - q * L) ** 2) - ht
                out = v if out is None else np.minimum(out, v)
            return out
        m = float(max(w.max(), t.max()))
        super().__init__(fn, Q.min(0) - m, Q.max(0) + m)


def _stripes(f, wig, along, pitch):
    """Cut stripes where the wig itself is the surface. `along`(X, Y, Z): the stripe coordinate."""
    lo = np.min([p.bbox()[0] for _o, p, _k in wig], 0) - 1.0
    hi = np.max([p.bbox()[1] for _o, p, _k in wig], 0) + 1.0
    i0, i1 = f._window(lo, hi)
    w = Field(f.lo + i0 * f.h, f.lo + (i1 - 1) * f.h, f.h)
    w.apply_ops(wig)
    n = np.minimum(w.d.shape, i1 - i0)
    sl = tuple(slice(a, a + b) for a, b in zip(i0, n))
    wd, cur = w.d[tuple(slice(0, b) for b in n)], f.d[sl]
    m = (np.abs(cur) < 0.6) & (np.abs(wd - cur) < 0.05)
    X, Y, Z = (np.broadcast_to(A, cur.shape)[m] for A in f.grid(i0, i0 + n))
    cur[m] += (0.14 * np.clip(0.45 + 0.8 * np.sin(2 * np.pi * along(X, Y, Z) / pitch), 0, 1)).astype(np.float32)


def _head(f, c, M, s):
    """The jackal's head. Local -y is forward, z up."""
    L = lambda x, y, z: c + M @ (V(x, y, z) * s)  # noqa: E731
    E = lambda q, r, R=np.eye(3): Ellipsoid(L(*q), V(*r) * s, M @ R)  # noqa: E731
    lim = lambda pts, rs, n=5: _limb([L(*p) for p in pts], [r * s for r in rs], n)  # noqa: E731
    r = config.r_feature
    f.add(E((0, 0.2, 0.25), (1.38, 1.6, 1.3)), k=0.25)
    f.add(lim([(0, -0.6, 0.15), (0, -1.75, -0.12), (0, -2.9, -0.28), (0, -3.95, -0.36)], [1.02, 0.82, 0.66, 0.52]), k=0.4)  # muzzle
    f.add(lim([(0, 0.3, -0.85), (0, -1.4, -0.92), (0, -2.7, -0.98), (0, -3.55, -0.94)], [0.82, 0.6, 0.46, 0.36]), k=0.12)  # jaw
    for sx in (-1, 1):
        f.add(E((sx * 0.85, -0.25, -0.35), (0.6, 0.95, 0.75)), k=0.3)  # cheek
        f.add(E((sx * 0.36, -3.1, -0.45), (0.4, 0.85, 0.42)), k=0.15)  # lip pad
        f.sub(lim([(sx * 0.3, -4.2, -0.78), (sx * 0.72, -3.2, -0.8), (sx * 0.86, -2.0, -0.74), (sx * 1.2, -0.95, -0.42)], [0.12, 0.13, 0.13, 0.11]), k=0.05)  # lip line
        for j in range(3):  # whisker pits
            f.sub(Sphere(L(sx * 0.76, -3.45 + 0.42 * j, -0.32 + 0.1 * (j % 2)), 0.1), k=0.04)
        # eye: a socket, the ball, a heavy lid, and the kohl line running back
        f.sub(E((sx * 0.92, -1.12, 0.42), (0.3, 0.46, 0.28), rot_matrix(0, 0, sx * 28)), k=0.08)
        f.add(E((sx * 0.8, -1.08, 0.4), (0.28, 0.36, 0.24), rot_matrix(0, 0, sx * 28)), k=0.02)
        f.add(lim([(sx * 0.42, -1.72, 0.42), (sx * 0.86, -1.32, 0.74), (sx * 1.2, -0.6, 0.72), (sx * 1.42, 0.05, 0.52)], [0.17, 0.2, 0.18, 0.15]), k=0.06)
        f.add(lim([(sx * 0.6, -1.75, 0.2), (sx * 1.0, -1.1, 0.12), (sx * 1.28, -0.4, 0.2), (sx * 1.45, 0.1, 0.3)], [0.14, 0.16, 0.15, 0.13]), k=0.05)
    f.add(E((0, -4.3, -0.14), (0.46, 0.36, 0.36)), k=0.08)  # nose
    for sx in (-1, 1):
        f.sub(Sphere(L(sx * 0.27, -4.6, -0.1), 0.12 * s), k=0.04)
    f.sub(lim([(0, -1.2, 1.12), (0, -2.0, 0.72)], [0.1, 0.08], 2), k=0.15)  # furrow between the brows
    for sx in (-1, 1):
        ME = M @ rot_matrix(6, sx * 13, 0) @ rot_matrix(0, 0, sx * 14) @ np.diag([1.0, -1.0, 1.0])
        f.add(Ear(L(sx * 0.92, 0.5, 1.0), ME, 4.9, 1.12), k=0.18)


def _god(f, B, J):
    r = config.r_feature
    ops = _torso(B)
    for sx in (-1, 1):
        ops += _arm(J["sh", sx], J["el", sx], J["wr", sx]) + _leg(J["hip", sx], J["kn", sx], J["an", sx], sx)
    det = []
    for sx, fwd in ((-1, (-0.2, -1.0, 0)), (1, (0.1, -1.0, 0))):
        b, d = bare_foot_ops(J["an", sx], fwd, 0.3, s=0.92)
        ops, det = ops + b, det + d
    f.apply_ops(ops)
    f.apply_ops(det)
    f.sub(_limb([B(0, -2.1, 22.3), B(0, -2.0, 20.4), B(0, -1.9, 18.0), B(0, -1.8, 16.4)], [0.16, 0.16, 0.13, 0.1]), k=0.3)
    f.sub(_limb([B(0, 1.95, 21.5), B(0, 2.0, 19.5), B(0, 1.85, 16.6)], [0.16, 0.14, 0.1]), k=0.4)

    def collar(X, Y, Z):  # bead rows raised out of the skin round the neck
        x, y, z = B.chest(X, Y, Z)
        q = np.sqrt((x / 1.18) ** 2 + ((y - 0.15) * 1.12) ** 2 + (0.72 * (z - 24.6)) ** 2)
        a = np.arctan2(x, -(y - 0.15))
        lift = 0.1 * np.clip((2.95 - q) / 0.1, 0, 1)
        for j, (r0, n) in enumerate(((1.95, 26), (2.36, 30), (2.8, 26))):
            hw = 0.23 if j < 2 else 0.3
            lift = np.maximum(lift, 0.24 * np.sqrt(np.clip(1 - ((q - r0) / hw) ** 2, 0, 1)) * (0.6 + 0.4 * np.abs(np.cos(a * n / 2))))
        return -lift * (np.abs(x) < 3.45) * (z > 20.0)
    m = B(0, 0, 22.8)
    _hammered(f, (m - 4.6, m + 4.6), collar)
    # kilt, belt, sash and the bull's tail
    f.add(Flat(_kilt(0.0, None), V(0, PY, 0), np.eye(3), (1, 1, 1)), k=0.08)
    f.add(Flat(Torus((0, 0, 0), (0, 0, 1.0), 2.05, 0.36), V(0, PY - 0.15, 15.5), rot_matrix(6, 0, 0), (1.24, 1.0, 1.15)), k=0.06)
    for sx, ln in ((-1, 4.4), (1, 3.4)):  # sash ends
        f.add(_Ribbon([V(sx * 0.2, PY - 2.35, 15.5), V(sx * 0.55, PY - 2.95, 15.5 - ln / 2), V(sx * 0.8, PY - 3.35, 15.5 - ln)], [0.36, 0.5, 0.62], [0.4, 0.4, 0.4], (1.0, 0, 0)), k=0.04)
    f.add(Ellipsoid(V(0, PY - 2.45, 15.45), (0.62, 0.42, 0.55)), k=0.05)
    f.add(_limb([V(0, PY + 1.9, 15.4), V(0.1, PY + 2.9, 13.6), V(0.3, PY + 3.5, 10.4), V(0.8, PY + 4.1, 7.2)], [0.46, 0.42, 0.4, 0.42]), k=0.1)
    f.add(_limb([V(0.8, PY + 4.1, 7.4), V(0.95, PY + 4.25, 6.3), V(1.2, PY + 4.3, 4.9)], [0.45, 0.72, r(0.3)]), k=0.12)
    for j in range(5):
        a = 2 * math.pi * j / 5
        o = V(math.cos(a), math.sin(a), 0)
        f.sub(_limb([V(0.85, PY + 4.15, 7.0) + o * 0.62, V(0.95, PY + 4.25, 6.3) + o * 0.76, V(1.15, PY + 4.3, 5.2) + o * 0.5], [0.09, 0.12, 0.09], 3), k=0.05)
    for sx in (-1, 1):  # arm bands and wristlets
        sh, el, wr = J["sh", sx], J["el", sx], J["wr", sx]
        u, v = _n(el - sh), _n(wr - el)
        for t in (-0.32, 0, 0.32):
            f.add(Torus(sh + (el - sh) * 0.64 + u * t, u, 0.98, 0.2), k=0.06)
        for t in (-0.3, 0, 0.3):
            f.add(Torus(wr - v * 0.3 + v * t, v, 0.6, 0.2), k=0.06)


def _adze(f, hr, tip):
    """The adze of the Opening of the Mouth: a haft held along x with a blade lashed under its end."""
    rh = config.r_haft(0.42)
    d = _n(V(-1.0, -0.12, 0.24))
    e = hr + d * 4.0
    f.add(_limb([hr - d * 2.0, hr, e], [0.5, rh, rh], 3), k=0.0)
    f.add(Sphere(hr - d * 2.1, 0.62), k=0.06)
    b = _n(tip - e)
    f.add(_Ribbon([e - b * 0.75, e + (tip - e) * 0.45 - V(0.3, 0, 0), tip], [0.5, 0.62, 0.72], [0.44, 0.38, config.r_feature(0.31)], (0, 1.0, 0)), k=0.05)
    for t in (-0.42, 0.0, 0.42):  # lashing
        f.add(Torus(e - d * 0.25 + b * t, b, 0.56, 0.17), k=0.03)
    for op, q, k in sum(fist_ops(hr, -d, (0.1, 0.45, 1.0), s=0.95, rh=rh), []):
        f.apply(q, op, k)


# ------------------------------------------------------------------ the bier and the mummy
def _lion(f, y):
    """One side of the bier: a rail that is a lion's body, its head at -x."""
    r = config.r_feature
    f.add(Box(V(0.2, y, 6.45), (9.0, 0.5, 0.55), 0.16), k=0.0)
    for i in range(21):  # carved frieze along the rail
        x = -7.2 + 0.72 * i
        for sg in (-1, 1):
            f.sub(Box(V(x, y + sg * 0.56, 6.45), (0.1 if i % 3 else 0.2, 0.17, 0.32), 0.0), k=0.0)
    f.add(_limb([V(-8.0, y, 6.4), V(-8.75, y, 7.1), V(-9.0, y, 8.1)], [0.8, 0.85, 0.8]), k=0.25)
    # foreleg and hind leg on turned drums
    f.add(_limb([V(-8.3, y, 6.4), V(-8.15, y, 4.6), V(-8.3, y, 3.0), V(-8.25, y, 1.5)], [0.78, 0.6, 0.47, 0.44]), k=0.2)
    f.add(Ellipsoid(V(8.0, y, 6.0), (1.15, 0.68, 0.95)), k=0.2)
    f.add(_limb([V(8.1, y, 6.0), V(7.55, y, 4.6), V(8.55, y, 3.0), V(8.25, y, 1.5)], [0.86, 0.66, 0.46, 0.43]), k=0.2)
    for x in (-8.3, 8.2):
        f.add(Cone(V(x - 0.15, y, 0.0), V(x - 0.15, y, 0.55), 0.95, 0.8), k=0.0)
        f.add(Torus(V(x - 0.15, y, 0.75), (0, 0, 1.0), 0.66, 0.2), k=0.05)
        f.add(Ellipsoid(V(x - 0.3, y, 1.35), (0.85, 0.56, 0.42)), k=0.12)
        for o in (-0.33, 0, 0.33):
            f.add(Sphere(V(x - 0.92, y + o, 1.25), 0.27), k=0.05)
    # head: a ruff of a mane, round ears, muzzle and brow
    c = V(-9.1, y, 8.45)
    f.add(Ellipsoid(c + V(0.25, 0, 0), (0.62, 1.16, 1.2)), k=0.12)
    for j in range(12):
        a = 2 * math.pi * j / 12
        o = V(0, math.cos(a), math.sin(a))
        f.sub(_limb([c + V(-0.35, 0, 0) + o * 0.95, c + V(0.3, 0, 0) + o * 1.22, c + V(0.9, 0, 0) + o * 1.0], [0.1, 0.12, 0.1], 3), k=0.05)
    f.add(Ellipsoid(c + V(-0.3, 0, 0.05), (0.72, 0.8, 0.85)), k=0.08)
    f.add(Ellipsoid(c + V(-0.95, 0, -0.22), (0.45, 0.5, 0.42)), k=0.12)
    f.add(_limb([c + V(-0.75, 0, 0.55), c + V(-1.3, 0, 0.02)], [0.24, 0.22], 2), k=0.08)
    f.sub(_limb([c + V(-1.2, -0.5, -0.38), c + V(-1.48, 0, -0.32), c + V(-1.2, 0.5, -0.38)], [0.09] * 3, 3), k=0.03)
    for sg in (-1, 1):
        f.add(Sphere(c + V(-0.05, sg * 0.72, 0.85), 0.33), k=0.05)
        f.sub(Sphere(c + V(-0.38, sg * 0.75, 0.9), 0.17), k=0.03)
        f.sub(Sphere(c + V(-0.98, sg * 0.42, 0.2), 0.16), k=0.04)
        f.add(_limb([c + V(-0.98, sg * 0.15, 0.4), c + V(-0.75, sg * 0.62, 0.42)], [0.15, 0.14], 1), k=0.05)
    # tail: up over the foot of the bier in an S
    f.add(_limb([V(8.9, y, 6.3), V(9.9, y, 7.0), V(10.1, y, 8.8), V(9.5, y, 10.4), V(9.6, y, 11.6), V(10.0, y, 11.9)], [0.6, 0.5, 0.45, 0.43, 0.46, r(0.4)]), k=0.12)
    f.add(Ellipsoid(V(9.85, y, 11.85), (0.62, 0.5, 0.55)), k=0.1)


def _windings(x, a, seed=0.0):
    """Relief of overlapping bandages, wound one way and then the other. x: along the body, a: round it (mm)."""
    p1 = (x * 0.9 + a * 0.42 + seed) / 0.98
    p2 = (x * 0.9 - a * 0.5 + seed + 0.3) / 1.06
    lap = lambda p: np.minimum(1 - p % 1.0, (p % 1.0) / 0.2)  # noqa: E731  (a soft edge, then a long slope)
    h1, h2 = lap(p1), lap(p2)
    sw = np.sin(x * 1.05 + 0.5 * a + seed)
    t = np.clip(sw / 0.4 * 0.5 + 0.5, 0, 1)
    return 0.24 * (h1 * t + h2 * (1 - t))


def _mummy(f):
    r = config.r_feature
    KX = [-5.2, -4.6, -3.9, -2.4, -0.2, 1.8, 4.6, 7.4, 8.8, 9.3]
    KW = [0.8, 1.35, 2.15, 2.1, 1.6, 1.75, 1.35, 1.0, 1.0, 0.8]
    KH = [0.75, 0.95, 1.15, 1.42, 1.12, 1.25, 1.1, 0.92, 0.95, 0.8]
    xs = np.linspace(-5.2, 9.3, 200)
    from scipy.interpolate import PchipInterpolator
    W, Hh = (np.interp(xs, xs, PchipInterpolator(KX, K)(xs)) for K in (KW, KH))

    def body(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w, h = np.interp(X, xs, W), np.interp(X, xs, Hh)
        y, z = Y - BY, Z - (BZ + h - 0.25)
        q = (np.abs(y / w) ** 2.3 + np.abs(z / h) ** 2.3) ** (1 / 2.3) + 1e-6
        d = (q - 1) * np.minimum(w, h)
        d = d + 0.35 * np.exp(-(y / 0.3) ** 2) * (z > 0) * np.clip((X - 2.6) / 1.5, 0, 1) * 0.6  # between the legs
        a = np.arctan2(z, y) * 1.5
        strap = np.max([np.clip((0.36 - np.abs(X - x0)) / 0.08, 0, 1) for x0 in (0.6, 4.4, 7.2)], 0)
        d = d - np.maximum(_windings(X, a), 0.27 * strap)
        return smax(d, np.maximum(-5.3 - X, X - 9.35), 0.4) * 0.85
    f.add(Func(body, V(-5.4, BY - 2.7, BZ - 0.6), V(9.5, BY + 2.7, BZ + 3.2)), k=0.0)
    # feet, wrapped together and pointing up
    for sg in (-1, 1):
        f.add(_limb([V(8.75, BY + sg * 0.5, BZ + 0.75), V(9.05, BY + sg * 0.56, BZ + 1.8), V(8.75, BY + sg * 0.6, BZ + 3.0)], [0.78, 0.66, 0.5]), k=0.12)
    for j, z in enumerate((1.25, 1.85, 2.45)):
        f.add(Flat(Torus((0, 0, 0), _n(V(0.1, 0.16 * (-1) ** j, 1)), 0.62 - 0.05 * j, 0.22), V(8.98 - 0.1 * j, BY, BZ + z), np.eye(3), (1.0, 1.85, 1.0)), k=0.06)
    # the left arm, still bound across the chest
    f.add(_limb([V(-3.9, BY + 1.7, BZ + 1.7), V(-1.1, BY + 1.75, BZ + 1.7), V(-1.3, BY + 0.3, BZ + 2.45), V(-2.0, BY - 0.9, BZ + 2.55)], [0.75, 0.62, 0.52, 0.5]), k=0.2)
    # head on a pillow, chin toward +x, face up
    c = V(-6.75, BY, BZ + 1.75)
    f.add(Box(V(-6.95, BY, BZ + 0.2), (1.35, 1.75, 0.5), 0.35), k=0.05)
    f.add(_limb([V(-5.9, BY, BZ + 1.35), V(-4.5, BY, BZ + 1.1)], [0.8, 0.9], 2), k=0.2)

    def skull(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        w = 1.24 - 0.2 * np.clip((x + 0.2) / 1.4, 0, 1)
        d = (np.sqrt((x / 1.62) ** 2 + (y / w) ** 2 + (z / 1.38) ** 2) - 1) * 1.2
        face = np.clip((z - 0.55) / 0.3, 0, 1) * np.clip((0.95 - np.abs(y)) / 0.2, 0, 1) * np.clip((x + 1.0) / 0.2, 0, 1)
        return d - _windings(x * 1.0, np.arctan2(z, y) * 1.4, 0.4) * (1 - face)
    f.add(Func(skull, c - 1.9, c + 1.9), k=0.05)
    F = lambda x, y, z: c + V(x, y, z)  # noqa: E731
    for sg in (-1, 1):
        f.sub(Ellipsoid(F(-0.42, sg * 0.48, 1.32), (0.34, 0.33, 0.36)), k=0.08)  # sunken eye
        f.add(_limb([F(-0.8, sg * 0.12, 1.24), F(-0.88, sg * 0.6, 1.1), F(-0.55, sg * 0.98, 0.8)], [0.2, 0.2, 0.18], 3), k=0.08)
        f.add(_limb([F(0.0, sg * 0.95, 0.75), F(0.18, sg * 0.5, 1.22)], [0.24, 0.22], 1), k=0.12)  # cheekbone
    f.add(_limb([F(-0.6, 0, 1.3), F(0.05, 0, 1.58)], [0.2, 0.24], 1), k=0.08)  # nose
    f.add(Ellipsoid(F(0.78, 0, 1.02), (0.62, 0.66, 0.34)), k=0.12)
    f.sub(Ellipsoid(F(0.72, 0, 1.45), (0.36, 0.42, 0.55)), k=0.06)  # the mouth, open
    # heart scarab
    s = V(1.9, BY, BZ + 2.35)
    f.add(Ellipsoid(s, (0.85, 0.66, 0.42)), k=0.05)
    f.add(Ellipsoid(s + V(-0.78, 0, -0.02), (0.36, 0.46, 0.32)), k=0.04)
    f.sub(_limb([s + V(-0.35, 0, 0.42), s + V(0.9, 0, 0.32)], [0.09, 0.09], 1), k=0.03)
    f.sub(_limb([s + V(-0.38, -0.6, 0.25), s + V(-0.36, 0, 0.44), s + V(-0.38, 0.6, 0.25)], [0.09] * 3, 3), k=0.03)
    for sg in (-1, 1):
        for x in (-0.55, 0.05, 0.6):
            f.add(_limb([s + V(x, sg * 0.5, -0.05), s + V(x * 1.35, sg * 0.98, -0.18)], [r(0.2), r(0.18)], 1), k=0.04)
    return c + V(0.72, 0, 0.9)


def _free_arm(f, grip, ax):
    """The arm that has torn loose, its hand round the god's forearm; ax: along his forearm."""
    sh, el = V(-3.7, BY - 1.75, BZ + 1.55), V(-1.0, BY - 3.0, BZ + 3.6)
    back = _n(V(0.25, -1.0, -0.35))
    wr = grip + back * 0.75 - V(0.75, 0, 0.35)
    f.add(_limb([sh, el], [0.72, 0.56], 3), k=0.25)
    f.add(Sphere(el, 0.6), k=0.12)
    f.add(_limb([el, el + (wr - el) * 0.4, wr], [0.56, 0.58, 0.42], 4), k=0.1)
    for a, b, n, q in ((sh, el, 5, 0.66), (el, wr, 5, 0.55)):  # bandages still wound round it
        u = _n(b - a)
        for i in range(n):
            t = (i + 0.7) / (n + 0.3)
            f.add(Torus(a + (b - a) * t, _n(u + V(0.0, 0.28 * (-1) ** i, 0.12)), q - 0.12 * t - 0.12, 0.23), k=0.05)
    for op, p, k in sum(fist_ops(grip, ax, back, s=0.9, rh=0.66), []):
        f.apply(p, op, k)
    # torn ends: one hanging from the elbow over the rail, one across the edge of the mattress
    t = config.fdm_pick(0.31, 0.5)
    f.add(_Ribbon([el + V(0, 0, -0.3), el + V(0.15, -0.35, -1.8), el + V(-0.15, -0.1, -3.6), el + V(0.2, -0.35, -5.2), el + V(0.05, -0.2, -6.4)], [0.42, 0.5, 0.5, 0.52, 0.4], [t] * 5, (1.0, 0.25, 0)), k=0.08)
    y = BY - 2.95
    f.add(_Ribbon([V(4.4, BY - 1.2, BZ + 0.9), V(4.5, BY - 2.2, BZ + 0.25), V(4.6, y - 0.25, 6.7), V(4.4, y - 0.3, 5.2), V(4.8, y - 0.35, 3.6)], [0.5] * 5, [t] * 5, (1.0, 0, 0)), k=0.06)


def _bier(f):
    f.add(Box(V(0.2, BY, 6.55), (9.0, 2.35, 0.75), 0.22), k=0.0)
    for y in (BY - 2.5, BY + 2.5):
        _lion(f, y)
    for x in (-8.3, 8.1):  # stretchers between the legs
        f.add(_limb([V(x, BY - 2.5, 4.2), V(x, BY + 2.5, 4.2)], [0.42, 0.42], 1), k=0.08)


# ------------------------------------------------------------------ the embalmer's hall
def _shrine(f, x, y, turn):
    """The jackal of the tombs lying on a gilded chest, as it lay before Tutankhamun's treasury."""
    r = config.r_feature
    M = rot_matrix(0, 0, turn)
    P = lambda a, b, z: V(x, y, 0) + M @ V(a, b, z)  # noqa: E731
    lim = lambda pts, rs, n=5: _limb([P(*q) for q in pts], rs, n)  # noqa: E731

    def box(q, e, rd=0.0):
        return Box(P(*q), e, rd, M)
    f.add(box((0, 0, 0.35), (1.75, 2.95, 0.4), 0.08), k=0.0)
    f.add(box((0, 0, 1.6), (1.4, 2.6, 1.4), 0.05), k=0.0)
    f.add(box((0, 0, 3.05), (1.5, 2.7, 0.2), 0.05), k=0.0)
    f.add(Flat(Sphere((0, 0, 0), 1.0), P(0, 0, 3.05), M, (1.4, 2.6, 0.5)), k=0.05)
    f.add(box((0, 0, 3.45), (1.72, 2.92, 0.24), 0.06), k=0.0)  # cornice
    for i in range(6):  # pairs of djed pillars and knots, reduced to pierced panels
        for sg in (-1, 1):
            f.sub(box((sg * 1.45, -2.0 + 0.8 * i, 1.75), (0.16, 0.13, 0.75)), k=0.0)
            f.sub(box((sg * 1.45, -2.0 + 0.8 * i, 1.95), (0.16, 0.27, 0.12)), k=0.0)
    for i in range(3):
        for sg in (-1, 1):
            f.sub(box((-0.8 + 0.8 * i, sg * 2.65, 1.75), (0.13, 0.16, 0.75)), k=0.0)
            f.sub(box((-0.8 + 0.8 * i, sg * 2.65, 1.95), (0.27, 0.16, 0.12)), k=0.0)
    z = 3.6
    f.add(lim([(0, 1.7, z + 0.6), (0, 0.4, z + 0.62), (0, -0.7, z + 0.85)], [0.72, 0.62, 0.78]), k=0.0)
    f.add(lim([(0, -0.8, z + 0.9), (0, -1.05, z + 1.8), (0, -1.15, z + 2.55)], [0.7, 0.5, 0.46]), k=0.2)
    f.add(lim([(0, -1.05, z + 2.75), (0, -1.75, z + 2.6), (0, -2.45, z + 2.48)], [0.6, 0.42, 0.33]), k=0.12)
    f.add(Torus(P(0, -1.05, z + 1.75), M @ _n(V(0, -0.2, 1.0)), 0.56, 0.18), k=0.05)  # scarf
    for sg in (-1, 1):
        f.add(lim([(sg * 0.3, -0.85, z + 3.0), (sg * 0.44, -0.8, z + 3.5), (sg * 0.55, -0.75, z + 4.25)], [0.42, 0.4, config.fdm_pick(0.16, 0.42)], 3), k=0.08)
        f.sub(Sphere(P(sg * 0.42, -1.42, z + 2.9), 0.13), k=0.04)
        f.add(lim([(sg * 0.5, -0.6, z + 0.7), (sg * 0.55, -1.0, z + 0.32), (sg * 0.52, -2.4, z + 0.3)], [0.42, 0.34, 0.33]), k=0.1)
        f.add(Ellipsoid(P(sg * 0.6, 1.5, z + 0.6), (0.45, 0.85, 0.66), M), k=0.12)
        f.add(lim([(sg * 0.68, 1.7, z + 0.25), (sg * 0.72, 0.5, z + 0.26)], [0.34, 0.32], 2), k=0.08)
    f.add(lim([(0, 2.2, z + 0.6), (0, 2.95, z + 0.1), (0, 3.15, z - 1.2), (0, 3.1, z - 2.5)], [0.4, 0.38, 0.42, r(0.34)]), k=0.12)


def _linen(f, x, y):
    """Three rolls of linen, one running out over the floor, and an unguent jar."""
    def roll(c, ax, R, L):
        ax = _n(ax)
        M = _basis(ax, (0, 0, 1.0))

        def fn(X, Y, Z):
            d = (X - c[0], Y - c[1], Z - c[2])
            u, v, w = (sum(M[a, i] * d[a] for a in range(3)) for i in range(3))
            q, th = np.hypot(u, v), np.arctan2(v, u)
            spiral = np.abs((q / 0.42 - th / (2 * np.pi)) % 1.0 - 0.5)  # turns on the end faces
            end = L + 0.11 * np.clip((spiral - 0.14) / 0.12, 0, 1)
            return smax(q - R - 0.05 * np.sin(3 * w + th), np.abs(w) - end, 0.1) * 0.8
        return Func(fn, c - (R + L + 0.2), c + (R + L + 0.2))
    a = V(0.75, 0.66, 0)
    o = V(-0.66, 0.75, 0)
    c = V(x, y, 0)
    f.add(roll(c - o * 1.05 + V(0, 0, 1.2), a, 1.1, 1.5), k=0.03)
    f.add(roll(c + o * 1.05 + V(0, 0, 1.2), a, 1.1, 1.5), k=0.03)
    f.add(roll(c + V(0, 0, 2.95), a + o * 0.15, 1.0, 1.4), k=0.03)
    t = config.fdm_pick(0.35, 0.45)
    e = c - o * 1.9
    f.add(_Ribbon([c - o * 1.05 + V(0, 0, 0.45), e + V(0, 0, 0.42), e - o * 1.4 + V(0.3, 0, 0.5), e - o * 2.6 + V(0.9, 0.3, 0.4)], [1.3, 1.3, 1.2, 1.0], [t] * 4, a), k=0.05)


def _unguent(f, x, y):
    p = lambda z: V(x, y, z)  # noqa: E731
    f.add(_limb([p(0.7), p(1.7), p(2.8), p(3.7)], [0.8, 1.15, 0.85, 0.55], 5), k=0.0)
    f.add(Torus(p(4.15), (0, 0, 1.0), 0.58, 0.27), k=0.05)
    f.add(Sphere(p(4.3), 0.55), k=0.05)
    f.add(Torus(p(2.75), (0, 0, 1.0), 0.86, 0.17), k=0.04)


def build(seed=7301):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    f = Field((-12.4, -8.8, -0.7), (12.4, 11.4, 35.0), config.vox(config.fdm_pick(0.105, 0.108)))
    B = Bend(36.0, -7.0, -4.0)
    J = {("sh", -1): B(-3.7, 0.05, 23.0), ("sh", 1): B(3.7, 0.05, 23.0),
         ("hip", -1): V(-1.45, PY + 0.2, 13.9), ("kn", -1): V(-1.85, PY + 0.7, 7.9), ("an", -1): V(-2.0, PY + 3.1, 1.4),
         ("hip", 1): V(1.45, PY - 0.1, 13.9), ("kn", 1): V(1.75, PY - 2.0, 8.0), ("an", 1): V(1.75, PY - 1.9, 1.4)}
    _bier(f)
    mouth = _mummy(f)
    # hands first, then the elbows that reach them
    hr, hl = V(-3.9, BY + 0.5, 14.3), V(-0.55, BY + 0.05, BZ + 3.0)
    J["el", -1] = V(-7.0, 0.6, 17.6)
    J["el", 1] = V(5.6, -0.6, 17.2)
    J["wr", -1] = hr + _n(J["el", -1] - hr) * 1.05
    J["wr", 1] = V(1.35, BY + 0.5, 12.2)
    _god(f, B, J)
    _adze(f, hr, mouth)
    _flat_hand(f, J["wr", 1], hl, V(-1.0, -0.12, -0.28), V(0, 0, -1.0), 1)
    v = _n(J["wr", 1] - J["el", 1])
    _free_arm(f, J["wr", 1] - v * 2.5, v)
    # head
    M, s = rot_matrix(0, 0, -27) @ rot_matrix(30, 0, 0), 1.08
    c = B(0, -1.3, 27.0)
    wig = _wig(B, c, M, s)
    f.apply_ops(wig)
    _stripes(f, wig, lambda X, Y, Z: B.chest(X, Y, Z)[2], 0.84)
    _head(f, c, M, s)
    HEAD_TOP = float((c + M @ V(0, 0.5, 1.75) * s)[2])
    for x, kind in ((-5.0, "man"), (-1.65, "baboon"), (1.7, "jackal"), (5.05, "falcon")):
        g = _Shrunk(f, V(x, BY - 0.2, 0.0), 0.68)
        _jar(g, 0.0, 0.0, 0.0, 0.0, kind)
    _shrine(f, 7.1, 4.5, 8.0)
    _linen(f, -6.6, 4.4)
    _unguent(f, -3.9, 9.0)

    f.d -= config.fdm_pick(0.03, 0.1)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.6 - Z).astype(np.float32)
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Z < 0.4, rr - (R_top - 0.2), rr - (D / 2 - 0.05))).astype(np.float32)
    f.fill_voids()
    fig = f.to_manifold().translate((0, 0, H))
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + fig
    parts = m.decompose()
    if len(parts) > 1:
        print("loose pieces:", [(round(p.volume(), 2), [round(q, 1) for q in p.bounding_box()]) for p in sorted(parts, key=lambda q: -q.volume())[1:]])
    return m


class _Shrunk:
    """A Field that takes parts made at the origin, scales them by s and stands them at c."""

    def __init__(self, f, c, s):
        self.f, self.c, self.s = f, c, s

    def _put(self, p):
        return Flat(p, self.c, np.eye(3), (self.s,) * 3)

    def add(self, p, k=0.0):
        self.f.add(self._put(p), k * self.s)

    def sub(self, p, k=0.0):
        self.f.sub(self._put(p), k * self.s)


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/anubis.py",
#  "items": [
#   {"id": "detail:anubis", "name": "Anubis", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/anubis.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "tomb"],
#     "features": ["black", "jackal head", "mummy", "striped wig", "tall ears"],
#     "gear": ["arm bands", "broad collar", "canopic jars", "jackal shrine", "kilt", "lion bier"],
#     "origin": ["egyptian"],
#     "pose": ["bending over a mummy on a lion bier, adze at its lips, its hand gripping his forearm"],
#     "race": ["anubis"],
#     "role": ["guardian of the dead"],
#     "weapons": ["ritual adze"]}}
#  ]}
# ///
