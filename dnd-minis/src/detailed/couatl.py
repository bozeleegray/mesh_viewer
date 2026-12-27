"""Couatl, Medium, 25 mm base: the feathered serpent, come home to find an imp at its egg.

Detail pass, sculpted from scratch:
- Pose: wound once and a half round a small step pyramid, reared up from its top with both wings thrown up and the neck
  bent over, hissing down at the thief it has caught in the end of its tail.
- Head: a broad serpent's head with the jaws wide open on folding fangs, a forked tongue, heavy brow scales and a
  ruff of plumes flared round the neck, as on the carved serpents of Teotihuacan.
- Body: keeled scales in staggered rows, belly scutes, and a mane of feathers down the spine that runs out on the coils.
- Wings: arm and hand under rows of lesser and greater coverts, long flight feathers with quills and barbs.
- Imp: squeezed round the waist and held off the ground, howling, a piece of eggshell still in its hand.
- Base: flagstones, the pyramid with its stairway, panelled tiers and a broken corner, and on top the egg, from which
  the hatchling already looks out; the imp's trident on the paving, marigolds left as an offering.
In FDM there are fewer and thicker feathers, and scales, barbs and the finest carving are left out.

Engraved HP 97 (SRD 5.1 Couatl).

Conventions: millimetres, Z up, the couatl faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Ellipsoid, Func, Local, Noise3, Prim, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Inside
from detailed.loft import curve
from detailed.membrane import Slab
from detailed.rusalka import _limb
from detailed.yokai_kit import A, finish, ground, lay, new_field, rod

META = {"name": "Couatl", "diam": 25.0, "size": "M", "height": 25.0, "color": (90, 150, 120)}
TAGS = {"category": "monster", "race": "couatl", "creature_type": "celestial", "role": "guardian",
        "weapons": ["bite", "constrict"], "gear": [], "armor": "none",
        "features": ["feathered wings", "serpent body", "plume ruff", "fangs", "coils", "hatching egg", "captured imp", "step pyramid"],
        "pose": "reared from its coils round a step pyramid, wings raised, an imp squeezed in its tail"}
HEAD_TOP = None

# centreline of the body from the back of the head to the tail: x, y, z, radius, and the direction of the belly
BODY = [((0.75, -3.1, 23.6), 1.42, (0, -0.5, -1)), ((0.35, -0.6, 24.3), 1.5, (0, -0.5, -1)), ((-0.1, 1.5, 22.6), 1.65, (0, -1, -0.4)),
        ((-0.5, 2.3, 19.2), 1.95, (0, -1, 0)), ((-0.5, 1.7, 15.6), 2.0, (0, -1, 0.1)), ((0.5, 1.7, 12.0), 2.0, (0, -1, 0)),
        ((3.0, 3.4, 9.3), 1.95, (-0.6, -1, -0.6)), ((5.7, 1.7, 7.4), 1.9, (-0.8, -0.2, -1)), ((6.3, -2.4, 5.9), 1.85, (-0.7, 0.3, -1)),
        ((3.7, -6.3, 4.5), 1.8, (-0.4, 0.7, -1)), ((-1.0, -7.8, 3.2), 1.75, (0, 0.7, -1)), ((-5.7, -6.0, 2.2), 1.65, (0.4, 0.5, -1)),
        ((-8.6, -1.6, 1.6), 1.55, (0.3, 0, -1)), ((-8.4, 3.6, 1.4), 1.45, (0.2, -0.2, -1)), ((-5.0, 7.7, 1.3), 1.35, (0, -0.2, -1)),
        ((0.3, 9.2, 1.2), 1.25, (0, -0.2, -1)), ((5.4, 7.8, 1.15), 1.15, (0, 0, -1)), ((9.0, 4.2, 1.3), 1.05, (0, 0, -1)),
        ((10.4, 0.2, 2.8), 0.98, (-0.6, 0, -1)), ((10.6, -3.0, 6.0), 0.92, (-1, 0, 0))]
IMP = A(6.7, -5.7, 11.9)  # its waist
IMP_R = rot_matrix(6, 3, 20)
IMP_D = Local(IMP, IMP_R, 0.95)


def _wound():
    """The end of the tail, one and a half turns round the imp's waist, then up."""
    out = []
    a0 = math.atan2(*(IMP_R.T @ (A(BODY[-1][0]) - IMP))[[1, 0]])
    n = 12
    for i in range(1, n + 1):
        u = i / n
        a = a0 - 2 * math.pi * 1.5 * u
        o = A(math.cos(a), math.sin(a), 0)
        out.append((tuple(IMP_D.p(o * 1.62 + A(0, 0, -1.25 + 2.3 * u))), 0.88 - 0.3 * u, tuple(-(IMP_R @ o))))
    e, d = A(out[-1][0]), _n(A(out[-1][0]) - A(out[-2][0]))
    b = out[-1][2]
    return out + [(tuple(e + d * 0.8 + A(0, 0, 0.9)), 0.55, b), (tuple(e + d * 1.0 + A(0, 0, 2.2)), 0.5, b)]


BODY = BODY + _wound()
HC = A(0.95, -4.2, 23.4)  # hinge of the jaws
HR = rot_matrix(24, 0, 24)
UP = Local(HC, HR @ rot_matrix(-22, 0, 0))
LO = Local(HC, HR @ rot_matrix(24, 0, 0))
PC = A(0.0, 0.9, 0.0)  # foot of the pyramid
TIERS = ((5.9, 0.0, 2.6), (4.7, 2.6, 5.1), (3.55, 5.1, 7.4))
EGG = A(-0.6, -1.15, 9.0)


class Feather(Prim):
    """A feather: a thin blade along p0 + d L u + bend L u^2, broad in the plane square to nrm; quill rib and barbs (resin).
    w: half width; root: width of the root as a fraction of w; cup: how far the edges curl away from nrm."""

    def __init__(self, p0, d, L, w, nrm, bend=(0, 0, 0), t=None, barbs=True, cup=0.0, root=0.55):
        u = np.linspace(0, 1, 9)[:, None]
        self.c = A(p0) + _n(d) * L * u + A(bend) * L * u * u
        self.w, self.nr, self.L, self.cup, self.root = w, _n(nrm), L, cup, root
        self.t = t or config.fdm_pick(0.37, 0.6)
        self.barbs = barbs and not config.FDM

    def bbox(self):
        m = self.w + self.t + self.cup
        return self.c.min(0) - m, self.c.max(0) + m

    def __call__(self, X, Y, Z):
        X, Y, Z = (np.asarray(a, np.float32) for a in np.broadcast_arrays(X, Y, Z))
        best = np.full(X.shape, 1e9, np.float32)
        U, V, W, E = (np.zeros(X.shape, np.float32) for _ in range(4))
        n = len(self.c) - 1
        for i in range(n):
            a, e = self.c[i], self.c[i + 1] - self.c[i]
            ln = np.linalg.norm(e)
            T = e / ln
            N = _n(self.nr - T * (self.nr @ T))
            B = np.cross(T, N)
            q = (X - a[0], Y - a[1], Z - a[2])
            s = q[0] * T[0] + q[1] * T[1] + q[2] * T[2]
            sc = np.clip(s, 0, ln)
            r = sum((q[k] - sc * T[k]) ** 2 for k in range(3))
            m = r < best
            best[m] = r[m]
            U[m] = (i + sc[m] / ln) / n
            E[m] = (s - sc)[m]
            V[m] = (q[0] * B[0] + q[1] * B[1] + q[2] * B[2])[m]
            W[m] = (q[0] * N[0] + q[1] * N[1] + q[2] * N[2])[m]
        k = 0.62
        y = np.clip(U / k, 0, 1)
        prof = self.root + (1 - self.root) * y * y * (3 - 2 * y)
        av = np.abs(V)
        th = self.t * (1 - 0.06 * np.clip(av / self.w, 0, 1))
        if self.barbs:
            th = th + 0.13 * np.exp(-(V / 0.13) ** 2)
            ph = (U * self.L + 0.9 * av) / 0.62
            th = th - 0.06 * np.abs(np.sin(math.pi * ph)) ** 6 * np.clip((av - 0.12) / 0.1, 0, 1)
        W = W + self.cup * (V / self.w) ** 2
        # outline: straight sides, then half an ellipse
        a, b = self.L * (1 - k), self.w
        s = (U - k) * self.L + np.maximum(E, 0)
        k0 = np.sqrt((s / a) ** 2 + (av / b) ** 2)
        k1 = np.sqrt((s / a ** 2) ** 2 + (av / b ** 2) ** 2) + 1e-6
        o = np.where(s > 0, np.where(k0 < 0.2, -b * 0.8, k0 * (k0 - 1) / k1), av - self.w * prof)
        return (np.sqrt(np.maximum(o + self.t, 0) ** 2 + W * W + np.minimum(E, 0) ** 2) - th) * 0.85


def _loc(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3)]


def _frames(n=1400):
    """Dense centreline: points, radii, tangents, back (away from the belly) and side."""
    C = curve([(*p, r, *_n(b)) for p, r, b in BODY], n)
    T = np.gradient(C[:, :3], axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    B = -C[:, 4:]
    B -= np.sum(B * T, 1)[:, None] * T
    B /= np.linalg.norm(B, axis=1)[:, None]
    return C[:, :3], C[:, 3], T, B, np.cross(T, B)


# ------------------------------------------------------------------ serpent
def _body(f, F):
    C, R, T, B, S = F
    for i in range(0, len(C) - 1, 60):
        j = min(i + 60, len(C) - 1)
        f.add(_limb(list(C[i:j + 1:12]) + ([C[j]] if (j - i) % 12 else []), [R[i], R[(i + j) // 2], R[j]], 3), k=0.05)


def _scales(f, F):
    """Keeled scales in staggered rows as relief of the skin; broad scutes along the belly."""
    C, R, T, B, S = F
    if config.FDM:
        amp_s, amp_b = 0.0, 0.16
    else:
        amp_s, amp_b = 0.17, 0.2
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    tree = cKDTree(C)
    ix = np.nonzero(np.abs(f.d) < 0.55)
    P = f.lo + f.h * np.stack(ix, 1)
    _, i = tree.query(P)
    v = P - C[i]
    L = cum[i] + np.einsum("ij,ij->i", v, T[i])
    b, s = np.einsum("ij,ij->i", v, B[i]), np.einsum("ij,ij->i", v, S[i])
    a = np.arctan2(s, b)  # 0 on the back, +-pi on the belly
    r = R[i]
    grow = np.r_[0, np.cumsum(np.diff(cum) / (0.42 * (0.5 * (R[1:] + R[:-1])) ** 0.8 * 1.15))]
    dens = np.interp(L, cum, grow)
    girth = np.clip(r / 1.5, 0.55, 1)
    ncol = 18
    # diamond lattice: the two families of oblique lines
    p, q = dens, a / (2 * math.pi) * ncol
    row = np.floor(p)
    out = np.full(len(P), -1.0)
    for o in (-1, 0, 1):  # nearest scale among three rows; each is a leaf with its free tip toward the tail
        rr = row + o
        qq = q - 0.5 * (rr % 2)
        dq = qq - np.round(qq)
        x = p - rr
        e = 1 - np.sqrt((dq / 0.56) ** 2 + ((x - 0.35) / 0.95) ** 2)
        h = np.where(e > 0, 0.35 + 0.65 * np.clip(x + 0.3, 0, 1.3) / 1.3 * np.clip(e / 0.22, 0, 1) + 0.28 * np.exp(-(dq / 0.1) ** 2) * np.clip(e / 0.4, 0, 1), -1)
        out = np.maximum(out, h * np.where(e > 0, np.clip(e / 0.12, 0, 1), 1))
    sc = np.clip(out, 0, 1.2) - 0.5
    z = dens * 0.8
    z = z - np.floor(z)
    be = np.clip(z / 0.8, 0, 1) - np.clip((z - 0.8) / 0.2, 0, 1) - 0.5  # scutes: rising to a lip, then a step
    w = np.clip((np.abs(a) - 2.25) / 0.12, 0, 1)
    edge = np.exp(-((np.abs(a) - 2.25) / 0.09) ** 2)
    fade = girth * np.clip((L - 0.4) / 1.0, 0, 1) * np.clip((0.55 - np.abs(f.d[ix])) / 0.3, 0, 1)
    f.d[ix] -= (fade * (amp_s * sc * (1 - w) + amp_b * be * w - 0.1 * edge)).astype(np.float32)


def _mane(f, F):
    """Feathers lying back down the spine, thinning out along the coils."""
    C, R, T, B, S = F
    pick = config.fdm_pick
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    s, row = 3.4, 0
    while s < config.fdm_pick(43.0, 42.0):
        i = int(np.searchsorted(cum, s))
        g = float(np.interp(s, (0, 14, 26, 47), (1.0, 1.0, 0.72, 0.42)))
        for o in ((-0.42, 0.42) if row % 2 else (-0.85, 0.0, 0.85)):
            if s > 27 and abs(o) > 0.5:
                continue
            n = B[i] * math.cos(o) + S[i] * math.sin(o)
            ln = 3.3 * g * (1 - 0.16 * abs(o))
            f.add(Feather(C[i] + n * (R[i] * 0.93), T[i] + n * 0.2, ln, max(pick(0.78, 1.0) * g, pick(0.55, 0.88)), n + T[i] * -0.2, n * 0.1 + S[i] * 0.08 * o, cup=0.12), k=0.06)
        s += pick(1.35, 1.9) * (0.45 + 0.55 * g)
        row += 1


def _head(f):
    pick = config.fdm_pick
    U, L = UP, LO
    zu = lambda X, Y, Z: -_loc(U, X, Y, Z)[2]  # noqa: E731
    zl = lambda X, Y, Z: _loc(L, X, Y, Z)[2]  # noqa: E731
    f.add(_limb([A(BODY[0][0]), A(BODY[0][0]) * 0.4 + HC * 0.6 + HR @ A(0, 0, 0.15), HC + HR @ A(0, -0.6, 0.1)], [1.45, 1.6, 1.35], 5), k=0.5)
    f.add(Inside(U.ell((0, -0.7, 0.2), (2.15, 2.5, 1.75)), zu, 0.25), k=0.35)
    f.add(Inside(U.ell((0, -3.4, 0.05), (1.45, 2.9, pick(1.35, 1.5))), zu, 0.25), k=0.45)
    f.add(Inside(L.ell((0, -2.7, 0.1), (1.6, 3.4, pick(1.45, 1.6))), zl, 0.25), k=0.35)
    f.add(L.ell((0, 0.0, -0.35), (1.75, 1.8, 0.95)), k=0.4)
    for s in (-1, 1):
        f.add(U.ell((s * 1.5, 0.1, 0.3), (1.0, 1.7, 1.0), rot_matrix(0, 0, s * 10)), k=0.4)  # venom glands
        f.add(L.ell((s * 1.2, -0.6, -0.25), (0.75, 1.5, 0.7)), k=0.3)
    if not config.FDM:  # small keeled scales over the cheeks and crown
        for J in (U, L):
            w = f._window(J.c - 7, J.c + 7)
            sl = tuple(slice(*q) for q in zip(*w))
            x, y, z = _loc(J, *f.grid(*w))
            on = (np.abs(f.d[sl]) < 0.4) & ((z > 0.12) if J is U else (z < -0.12)) & (y > -4.6) & (y < 1.6)
            a = np.arctan2(x * 1.0, (z + 0.5) * (1 if J is U else -1)) / 0.36
            p = y / 0.52
            m = np.full(p.shape, 9.0)
            for o in (0, 1):  # two interleaved lattices
                pp, aa = p - 0.5 * o, a - 0.5 * o
                m = np.minimum(m, np.hypot((pp - np.round(pp)) * 1.0, (aa - np.round(aa)) * 1.0))
            f.d[sl] -= (on * 0.13 * (np.clip((0.56 - m) / 0.2, 0, 1) - 0.6)).astype(np.float32)
    # inside of the mouth
    f.sub(U.ell((0, -2.9, -0.1), pick((1.0, 2.6, 0.55), (0.7, 2.2, 0.38))), k=0.15)
    f.sub(L.ell((0, -2.8, 0.2), pick((1.0, 2.6, 0.52), (0.7, 2.2, 0.42))), k=0.15)
    f.sub(Ellipsoid(HC + HR @ A(0, -0.9, 0), pick((1.1, 1.5, 0.85), (0.8, 1.3, 0.6)), HR), k=0.3)
    # stretched skin at the corners
    for s in (-1, 1):
        a, b = U.p((s * 1.55, -1.0, 0.2)), L.p((s * 1.45, -1.0, -0.15))
        f.add(_limb([a, (a + b) / 2 + HR @ A(-s * 0.15, 0.35, 0), b], [0.55, pick(0.45, 0.56), 0.55], 4), k=0.2)
        # lips
        for J, w, l, y0, z in ((U, 1.42, 5.0, -1.1, 0.12), (L, 1.5, 4.85, -1.1, -0.1)):
            f.add(_limb([J.p((s * w * math.cos(t) ** 0.7, y0 - l * math.sin(t), z + (0.16 * math.sin(2 * t) if J is U else 0))) for t in np.linspace(0.02, 1.565, 9)], pick([0.38, 0.36, 0.34], [0.52, 0.52, 0.5]), 3), k=0.12)
        # fangs, and a few small teeth
        f.add(_limb([U.p((s * 0.78, -4.6, 0.1)), U.p((s * 0.8, -4.75, -0.95)), U.p((s * 0.74, -4.25, -2.1))], [pick(0.45, 0.58), pick(0.37, 0.55), pick(0.25, 0.52)], 5), k=0.12)
        for y in pick((-3.4, -2.5, -1.7), ()):
            f.add(U.cone((s * 1.1, y, 0.05), (s * 1.06, y + 0.2, -0.72), 0.33, 0.24), k=0.06)
        for y in pick((-4.6, -3.6, -2.7), (-4.3,)):
            f.add(L.cone((s * (1.15 if y > -4 else 0.8), y, 0.0), (s * (1.1 if y > -4 else 0.76), y + 0.2, pick(0.85, 0.9)), pick(0.34, 0.5), pick(0.24, 0.46)), k=0.06)
        # eye under a heavy brow scale
        e = A(s * 1.32, -2.05, 1.02)
        f.sub(U.sphere(e + A(s * 0.28, -0.12, 0.02), 0.62), k=0.12)
        f.add(U.sphere(e, 0.68), k=0.03)
        if not config.FDM:
            f.sub(U.ell(e + A(s * 0.62, -0.2, 0.0), (0.24, 0.17, 0.45), rot_matrix(0, 0, s * 18)), k=0.03)
        f.add(_limb([U.p((s * 0.75, -3.35, 1.1)), U.p((s * 1.25, -2.4, 1.72)), U.p((s * 1.75, -1.3, 1.7)), U.p((s * 2.1, 0.0, 1.55))], [0.3, 0.46, 0.5, 0.34], 5), k=0.12)
        f.add(_limb([U.p((s * 1.35, -2.85, 0.55)), U.p((s * 1.82, -2.0, 0.42)), U.p((s * 1.95, -1.2, 0.75))], [0.24, 0.3, 0.24], 5), k=0.12)
        # nostril and the scroll of the snout
        f.sub(U.ell((s * 0.6, -5.55, 0.75), (0.2, 0.34, 0.22)), k=0.08)
        f.add(_limb([U.p((s * 0.3, -4.0, 1.25)), U.p((s * 0.5, -5.1, 1.2)), U.p((s * 0.42, -5.95, 0.95))], [0.28, 0.36, 0.26], 4), k=0.15)
        if not config.FDM:
            for y, z in ((-4.9, 0.55), (-4.0, 0.62), (-3.2, 0.6)):  # heat pits along the lip
                q = f.surface_point(U.p((s * 0.4, y, z)), U.R @ A(s, 0, 0.0), 3.0)
                if q is not None:
                    f.sub(Sphere(q, 0.17), k=0.06)
    f.add(_limb([U.p((0, -5.3, 1.0)), U.p((0, -6.05, 1.5)), U.p((0, -5.75, 2.15))], [0.55, 0.45, pick(0.32, 0.5)], 5), k=0.2)  # nose horn
    # head shields
    if not config.FDM:
        for a, b in (((0, -4.2, 2), (0, 0.6, 2.4)), ((-1.1, -1.7, 2), (1.1, -1.7, 2)), ((-0.8, -3.2, 2), (0.8, -3.2, 2)), ((-1.4, 0.0, 2), (1.4, 0.0, 2))):
            pts = [f.surface_point(U.p((A(a) * (1 - t) + A(b) * t) * A(1, 1, 0) + A(0, 0, 0.4)), U.R[:, 2], 3.0) for t in np.linspace(0, 1, 6)]
            pts = [p for p in pts if p is not None]
            if len(pts) > 2:
                f.sub(_limb(pts, [0.1, 0.1], 3), k=0.06)
    # tongue
    t = [L.p((0, -1.4, 0.0)), L.p((0.0, -3.2, 0.45)), L.p((-0.1, -4.9, 1.15)), L.p((-0.35, -6.2, 1.2))]
    f.add(_limb(t, [0.55, pick(0.44, 0.58), pick(0.38, 0.57)], 5), k=0.1)
    for s in (-1, 1):
        f.add(rod([t[-1] - L.R @ A(0, -0.3, 0), t[-1] + L.R @ A(s * 0.45, -0.7, 0.1), t[-1] + L.R @ A(s * 0.95, -1.3, 0.6)], [0.36, 0.32, 0.28], 4), k=0.06)


def _ruff(f, F):
    """Two rings of plumes round the neck behind the head."""
    pick = config.fdm_pick
    c = HC + HR @ A(0, 1.15, 0.15)
    for y, L, w, sweep, n, off in ((0.55, 5.2, 0.95, 0.62, pick(15, 11), 0.0), (0.0, 3.5, 0.8, 0.45, pick(15, 11), 0.5)):
        for i in range(n):
            a = 2 * math.pi * (i + off) / n
            o = HR @ A(math.sin(a), 0, math.cos(a))
            back = HR @ A(0, 1.0, 0)
            up = 0.5 + 0.5 * math.cos(a)
            ln = L * (0.66 + 0.34 * up ** 0.8) * (1 + 0.05 * (-1) ** i)
            d = _n(o + back * sweep)
            f.add(Feather(c + back * y + o * 1.15, d, ln, w * (0.85 + 0.15 * up), back - o * sweep, back * 0.17, cup=0.1, root=0.6), k=0.07)


# ------------------------------------------------------------------ wings
def _wing(f, s, sh, el, wr, tip, back, open_=0.0):
    """Raised wing; its surface is the plane of the arm turned out to the side."""
    pick = config.fdm_pick
    e1 = _n(A(s * 1.0, back, 0))      # outward
    ez = A(0, 0, 1.0)
    nr = _n(np.cross(e1, ez))        # normal of the wing plane
    nr = nr if nr[1] < 0 else -nr    # its front face
    J = curve([sh, el, wr, tip], 61)

    def fit(p, d, L, b=0.0):  # shorten the feather to stay over the base
        while np.hypot(*(p + d * L + A(0, b * L, 0))[:2]) > 11.75 and L > 1.5:
            L -= 0.1
        return L
    u_ = lambda j: (60 - j) / 48  # noqa: E731
    rows = []
    # flight feathers: (place on the arm 0..1, angle above the horizontal, length)
    n = pick(15, 10)
    for i in range(n):
        u = i / (n - 1)
        j = 60 - 48 * u ** 0.9
        ang = math.radians(88 - open_ - (148 - open_) * u ** 0.95)
        rows.append((j, ang, float(np.interp(u, (0, 0.12, 0.3, 0.6, 1), (10.2, 10.6, 9.2, 7.6, 5.2))), pick(0.98, 1.2), -0.05, 0.03 * (1 if i % 2 else -1)))
    for j, ang, L, w, z, dz in rows:
        p = J[int(round(j))]
        d = e1 * math.cos(ang) + ez * math.sin(ang)
        sweep = 0.26 * (1 - u_(j))
        L = fit(p, d, L, sweep)
        tl = nr * 1.0 + np.cross(nr, d) * 0.2 * s  # each overlaps the next
        f.add(Feather(p - nr * 0.15, d, L, w, tl, A(0, sweep, 0.0) + ez * -0.03, cup=0.06, root=0.7), k=0.05)
    for face, sg in ((nr, 1), (-nr, -1)):
        for m, a0, a1, L0, L1, w, lift in ((pick(12, 8), 84, -54, 5.4, 3.3, 0.95, 0.32), (pick(11, 7), 80, -48, 3.0, 2.1, 0.8, 0.62)):
            for i in range(m):  # greater and lesser coverts, front and back
                u = (i + 0.3) / m
                p = J[int(round(59 - 46 * u))]
                ang = math.radians(a0 - open_ + (a1 - a0 + open_) * u)
                d = e1 * math.cos(ang) + ez * math.sin(ang)
                f.add(Feather(p + face * lift * 0.9, d - face * 0.05, fit(p, d, L0 + (L1 - L0) * u), pick(w, w * 1.25), face + np.cross(nr, d) * 0.18 * s, (0, 0.12 * (1 - u), 0), cup=0.1, root=0.7), k=0.05)
    f.add(_limb(list(J[::6]), [1.35, 0.95, 0.85, 0.72, 0.5], 3), k=0.25)
    f.add(Ellipsoid(sh * 0.7 + el * 0.3, (1.5, 1.3, 1.2)), k=0.5)
    f.add(Sphere(wr, 0.95), k=0.3)
    f.add(_limb([wr, wr + ez * 0.9 - e1 * 0.55 + nr * 0.3, wr + ez * 2.0 - e1 * 0.55 + nr * 0.4], [0.6, 0.55, pick(0.32, 0.5)], 4), k=0.12)  # alula
    if not config.FDM:  # small scale-like feathers over the arm
        for i in range(1, 58, 3):
            for face in (nr, -nr):
                t = _n(J[i + 1] - J[i - 1])
                o = np.cross(face, t)
                o = o if o @ (e1 - ez) > 0 else -o
                r = float(np.interp(i, (0, 10, 25, 60), (1.25, 1.0, 0.72, 0.6)))
                for k in ((-0.75, 0.0, 0.8) if i < 16 else (-0.35, 0.35)):
                    n = _n(face * math.cos(k) + o * math.sin(k))
                    f.add(Feather(J[i] + n * r, t * 0.75 + o * 0.55 + n * 0.1, 1.75 if i < 25 else 1.35, 0.62, n - t * 0.1, cup=0.12, barbs=False), k=0.05)


# ------------------------------------------------------------------ imp and the end of the tail
def _imp(f):
    pick = config.fdm_pick
    D = IMP_D
    lm = lambda q, r, n=5, k=0.1: f.add(_limb([D.p(x) for x in q], [max(x * D.s, pick(0.33, 0.56)) for x in r], n), k=k)  # noqa: E731
    f.add(D.ell((0, 0, 1.7), (1.35, 1.0, 1.25)), k=0.0)
    f.add(D.ell((0, -0.1, 0.0), (0.95, 0.85, 1.4)), k=0.4)
    f.add(D.ell((0, 0, -1.6), (1.1, 0.95, 0.9)), k=0.35)
    if not config.FDM:
        for z in (1.2, 1.65, 2.1):  # ribs
            for s in (-1, 1):
                lm([(s * 0.15, -0.95, z + 0.1), (s * 0.8, -0.8, z), (s * 1.3, -0.1, z + 0.25)], [0.18, 0.2, 0.18], 4, 0.12)
    # head thrown back
    G = Local(D.p((0.0, -0.45, 4.15)), D.R @ rot_matrix(-20, 0, -42), D.s * 1.24)
    f.add(_limb([D.p((0, 0, 2.5)), G.p((0, 0.2, -0.7))], [0.6, 0.6], 3), k=0.25)
    f.add(G.ell((0, 0.1, 0.35), (1.3, 1.3, 1.2)), k=0.12)
    f.add(G.ell((0, -0.65, -0.55), (0.85, 0.85, 0.85)), k=0.3)
    f.add(G.ell((0, -0.7, -1.05), (0.84, 0.95, 0.72)), k=0.2)  # dropped jaw
    f.sub(G.ell((0, -1.5, -0.66), pick((0.48, 0.75, 0.4), (0.4, 0.4, 0.34))), k=0.07)
    f.add(_limb([G.p((0, -0.6, -1.05)), G.p((0.05, -1.4, -1.05)), G.p((0.2, -2.0, -1.4))], pick([0.34, 0.34, 0.28], [0.5, 0.52, 0.5]), 4), k=0.06)
    for s in (-1, 1):
        f.sub(G.ell((s * 0.52, -1.15, 0.38), (0.38, 0.32, 0.36)), k=0.1)
        f.add(G.sphere((s * 0.52, -1.0, 0.36), pick(0.36, 0.42)), k=0.03)
        f.add(_limb([G.p((s * 0.12, -1.3, 0.55)), G.p((s * 0.55, -1.25, 0.88)), G.p((s * 1.1, -0.75, 1.0))], [0.24, 0.28, 0.22], 4), k=0.08)
        f.add(_limb([G.p((s * 0.7, -0.3, 1.1)), G.p((s * 1.15, -0.2, 1.9)), G.p((s * 1.1, 0.35, 2.7))], [pick(0.46, 0.58), pick(0.38, 0.55), pick(0.25, 0.52)], 5), k=0.1)  # horns
        f.add(_limb([G.p((s * 1.1, 0.1, 0.2)), G.p((s * 1.9, 0.25, 0.55)), G.p((s * 2.65, 0.5, 0.75))], [pick(0.5, 0.6), pick(0.44, 0.58), pick(0.27, 0.54)], 4), k=0.1)  # ears
        if not config.FDM:
            f.add(G.cone((s * 0.3, -1.3, -0.25), (s * 0.3, -1.38, -0.62), 0.17, 0.12), k=0.03)
    f.add(_limb([G.p((0, -1.15, 0.4)), G.p((0, -1.75, 0.1)), G.p((0, -1.75, -0.12))], [0.24, 0.32, 0.26], 4), k=0.08)
    # arms: one shoves at the coil, the other waves its loot
    lm([(-1.2, 0, 2.3), (-2.4, -0.2, 1.4), (-1.75, -1.2, 0.75)], [0.52, 0.42, 0.36], 6, 0.2)
    for i in range(3):
        lm([(-1.75, -1.2, 0.75), (-1.5 + 0.4 * i, -1.65, 0.75), (-1.3 + 0.45 * i, -1.65, 0.25)], [0.33, 0.3, 0.27], 4, 0.05)
    lm([(1.2, 0, 2.3), (2.1, -0.2, 3.0), (2.0, -1.0, 4.4)], [0.52, 0.42, 0.36], 6, 0.2)
    h = A(2.0, -1.05, 4.6)
    for i in range(3):
        lm([h, h + A(-0.35 + 0.35 * i, -0.45, 0.35), h + A(-0.4 + 0.42 * i, -0.2, 0.95)], [0.36, 0.31, 0.28], 4, 0.05)
    f.add(Inside(D.ell(h + A(0, 0.15, 0.75), (0.95, pick(0.5, 0.62), 0.95)), lambda X, Y, Z: _loc(D, X, Y, Z)[2] - 6.0 + 0.4 * np.abs(((_loc(D, X, Y, Z)[0] * 1.6) % 2) - 1), 0.05), k=0.04)  # the shell
    # legs kicking
    for s, kn, an, toe in ((-1, (-1.5, -1.5, -2.6), (-1.5, -0.6, -4.3), (-0.2, -0.9, -0.5)), (1, (1.2, -1.2, -3.0), (0.9, 0.5, -4.4), (0.3, -0.5, -0.8))):
        kn, an, t = A(kn), A(an), _n(toe)
        lm([(s * 0.65, -0.1, -1.7), kn], [0.72, 0.5], 4, 0.25)
        lm([kn, kn * 0.6 + an * 0.4 + A(0, 0.15, 0), an], [0.48, 0.46, 0.34], 4, 0.1)
        lm([an, an + t * 1.1], [0.4, 0.42], 3, 0.15)
        for x in (-0.4, 0.0, 0.4):
            lm([an + t * 0.9 + A(x * 0.7, 0, 0), an + t * 1.75 + A(x * 1.3, 0, 0)], [0.32, 0.24], 3, 0.05)
    # crumpled bat wings, pinned by the coil
    for s in (-1, 1):
        a, b = A(s * 0.7, 0.7, 2.2), A(s * 1.7, 1.7, 4.3)
        tips = [A(s * 2.7, 1.9, 3.1), A(s * 2.5, 1.9, 1.7), A(s * 1.5, 1.6, 0.7)]
        lm([a, (a + b) / 2 + A(0, 0.2, 0), b], [0.42, 0.36, 0.34], 4, 0.08)
        for t in tips:
            lm([b, (b + t) / 2 + A(s * 0.15, 0.1, 0.1), t], [0.33, 0.31, 0.3], 4, 0.05)
        for p, q in zip([*tips], [*tips[1:], a]):
            f.add(Slab(D.p(b), D.p(p), D.p(q), pick(0.62, 1.04)), k=0.06)


def _tail(f, F):
    """Fan of plumes at the end of the tail."""
    pick = config.fdm_pick
    tip = F[0][-1]
    out = _n(A(tip[0], tip[1], 0))
    ax = _n(A(0.05, 0.25, 1.0))
    side = _n(np.cross(ax, out))
    for i in range(pick(7, 5)):
        x = (i / (pick(7, 5) - 1) - 0.5) * 2
        dd = _n(ax + side * x * 0.95)
        L = 4.0 - 1.0 * abs(x)
        while np.hypot(*(tip + dd * L)[:2]) > 11.8 and L > 1.5:
            L -= 0.1
        f.add(Feather(tip - dd * 0.4, dd, L, pick(0.8, 0.95), out + side * 0.15, -out * 0.08, cup=0.08), k=0.08)


# ------------------------------------------------------------------ pyramid, egg, ground
def _pyramid(f, seed):
    pick = config.fdm_pick
    P = Local(PC, np.eye(3))
    n1 = Noise3(1.3, seed + 3)

    def tiers(X, Y, Z):
        x, y, z = _loc(P, X, Y, Z)
        d = None
        m = np.maximum(np.abs(x), np.abs(y))
        lat = np.where(np.abs(x) > np.abs(y), y, x)
        for hw, z0, z1 in TIERS:
            h = (z - z0) / (z1 - z0)
            # talud: a sloping foot; tablero: a framed, recessed panel; a cornice
            w = hw - 0.05 - pick(0.25, 0.2) * np.clip(h, 0, 0.35) / 0.35
            pan = (np.abs(h - 0.52) < 0.17) & (np.abs(lat) < hw - 0.95)
            w = w - pick(0.2, 0.0) * pan
            w = np.where(z > z1 - pick(0.72, 1.1), hw, w)
            if not config.FDM:  # step frets in the panels
                c = lat / 0.8
                k = np.abs(c - np.round(c))
                w = w + 0.2 * (pan & (k < 0.3) & (np.abs(h - 0.52) < 0.11 - 0.2 * (k > 0.15)))
                jn = np.abs((lat + 0.7 * (z0 > 2)) / 2.1 - np.round((lat + 0.7 * (z0 > 2)) / 2.1)) * 2.1
                w = w - 0.09 * (jn < 0.09) * ~pan
            q = np.maximum(m - w, np.maximum(z0 - 0.6 - z, z - z1))
            d = q if d is None else np.minimum(d, q)
        return (d + 0.07 * n1(X, Y, Z)) * 0.8
    e = TIERS[0][0] * 1.45
    f.add(Func(tiers, (PC[0] - e, PC[1] - e, -0.6), (PC[0] + e, PC[1] + e, 7.6)), k=0.12)
    # broken corners
    for c, r in (((-6.1, -5.2, 3.3), 1.9), ((-5.0, 5.7, 5.6), 1.4), ((3.6, 3.5, 7.6), 0.9), ((-3.6, -3.6, 7.5), 0.9)):
        g = Noise3(0.9, seed + int(r * 10))
        c = P.p(c)
        f.sub(Func(lambda X, Y, Z, c=c, r=r, g=g: (np.abs(X - c[0]) + np.abs(Y - c[1]) + np.abs(Z - c[2])) * 0.62 - r + 0.3 * g(X, Y, Z), c - r * 1.7, c + r * 1.7), k=0.05)
    # stairway up the front, with balustrades
    y0, y1, n = -8.6, -3.3, 9
    for i in range(n):
        ya, zt = y0 + (y1 - y0) * i / n, 7.4 * (i + 1) / n
        f.add(P.box((0, (ya + y1 + 1) / 2, zt / 2 - 0.3), (1.55, (y1 + 1 - ya) / 2, zt / 2 + 0.3), 0.06), k=0.03)
    for s in (-1, 1):
        for i in range(24):
            t = i / 23
            y, z = y0 + 0.2 + (y1 - y0) * t, 7.4 * t + 0.5
            f.add(P.box((s * 1.9, y + 0.2, z / 2 - 0.2), (0.42, 0.22, z / 2 + 0.35), 0.05), k=0.0)


def _egg(f, rng):
    """The egg in a nest of plumes; the hatchling looks out."""
    pick = config.fdm_pick
    E = Local(EGG, rot_matrix(-8, 10, 0), 1.0)
    n = pick(10, 8)
    for i in range(n):
        a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / n
        o, q = A(math.cos(a), math.sin(a), 0), A(-math.sin(a), math.cos(a), 0)
        f.add(Feather(A(EGG[0], EGG[1], 7.45) + o * 0.6, o + q * 0.35 + A(0, 0, 0.12 + 0.2 * (i % 2)), rng.uniform(2.2, 2.7), pick(0.62, 0.8), A(0, 0, 1) - o * 0.2 + q * 0.25,
                      q * 0.12 + A(0, 0, 0.1), cup=-0.08), k=0.05)

    def shell(X, Y, Z):
        x, y, z = _loc(E, X, Y, Z)
        a = np.arctan2(y, x)
        r = np.sqrt((x / 1.4) ** 2 + (y / 1.4) ** 2 + (z / 1.85) ** 2)
        d = (r - 1) * 1.4
        rim = 0.55 + 0.28 * np.abs(((a * 7 / (2 * math.pi)) % 1) * 2 - 1) * 2
        return np.maximum(d, (z - rim) * 0.8)
    f.add(Func(shell, EGG - 2.1, EGG + 2.1), k=0.06)
    f.sub(E.ell((0, 0, 1.2), pick((0.9, 0.9, 0.65), (0.6, 0.6, 0.4))), k=0.05)
    # hatchling
    b = [E.p((0.1, 0.2, 0.2)), E.p((0.1, 0.35, 1.5)), E.p((0.05, -0.05, 2.45))]
    f.add(_limb(b, [0.72, 0.6, 0.55], 5), k=0.1)
    H = Local(b[-1], rot_matrix(4, 0, -8), 1.0)
    f.add(H.ell((0, -0.25, 0.15), (0.95, 1.05, 0.75)), k=0.12)
    f.add(H.ell((0, -1.0, 0.0), (0.55, 0.75, 0.42)), k=0.2)
    for s in (-1, 1):
        f.add(H.sphere((s * 0.62, -0.72, 0.38), pick(0.36, 0.42)), k=0.04)
        for x, z, ln in ((0.55, 1.0, 1.35), (1.0, 0.25, 1.2)):
            f.add(Feather(H.p((s * 0.35, 0.35, 0.25)), H.R @ A(s * x, 0.35, z), ln + 0.3, pick(0.55, 0.62), H.R @ A(0, -1, 0.35), barbs=False, root=0.8), k=0.06)
    f.add(Feather(H.p((0, 0.3, 0.4)), H.R @ A(0, 0.35, 1), 1.75, pick(0.55, 0.62), H.R @ A(0, -1, 0.4), barbs=False), k=0.06)
    if not config.FDM:
        f.sub(_limb([H.p((-0.62, -0.7, -0.08)), H.p((0, -1.85, -0.05)), H.p((0.62, -0.7, -0.08))], [0.09, 0.09], 5), k=0.04)


def _litter(f, rng):
    pick = config.fdm_pick
    # the imp's trident across the paving at the foot of the stair
    a, b = lay(f, 9.6, -5.0) + A(0, 0, 0.45), lay(f, 3.2, -10.2) + A(0, 0, 0.45)
    d = _n(b - a)
    sd = _n(np.cross(d, (0, 0, 1)))
    f.add(rod([a, (a + b) / 2, b], [0.42, 0.42], 3), k=0.12)
    f.add(rod([b - sd * 1.05, b, b + sd * 1.05], [0.42, 0.42], 3), k=0.08)
    for x in (-1.0, 0.0, 1.0):
        f.add(rod([b + sd * x, b + sd * x * 1.1 + d * (1.7 + 0.5 * (x == 0))], [0.42, pick(0.32, 0.5)], 3), k=0.06)
    # marigolds
    for x, y, r in ((-4.0, -10.0, 1.05), (-6.2, -8.9, 0.85), (-10.6, 1.4, 0.8), (9.9, 5.2, 0.8), (-7.6, 8.2, 0.95), (-1.2, -10.9, 0.75)):
        g = lay(f, x, y) + A(0, 0, 0.2)
        f.add(Ellipsoid(g, (r * 0.8, r * 0.8, 0.45)), k=0.08)
        for m, rr, z, tilt in ((9, 0.72, 0.1, 15), (6, 0.42, 0.36, 40)):
            for i in range(m):
                t = 360 * (i + 0.5 * (m == 6)) / m
                M = rot_matrix(0, 0, t) @ rot_matrix(0, -tilt, 0)
                f.add(Ellipsoid(g + M @ A(r * rr, 0, 0) + A(0, 0, z), (0.42 * r, 0.34 * r, pick(0.31, 0.42)), M), k=pick(0.04, 0.1))
        f.add(Sphere(g + A(0, 0, 0.55), 0.3 * r), k=0.05)
    # blocks fallen from the pyramid
    for x, y, z, e in ((-7.8, -7.6, 20, 0.8), (7.9, -8.2, 50, 0.6), (-10.2, -3.6, 35, 0.6)):
        g = lay(f, x, y)
        f.add(Box(g + A(0, 0, e * 0.5), (e, e * 0.75, e * 0.7), 0.12, rot_matrix(12, 8, z)), k=0.05)


def build(seed=9797):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    f = new_field(META["diam"], 42.0, 0.1)
    R = base_dims(META["diam"])[2]
    F = _frames()
    _body(f, F)
    _scales(f, F)
    for s in (-1, 1):
        t = 0.6 * (s > 0)
        _wing(f, s, A(-0.5 + s * 1.1, 2.9, 18.6), A(-0.3 + s * 3.7, 4.9, 19.6 - t), A(-0.2 + s * 4.6, 4.2, 26.4 - t), A(-0.2 + s * 5.2, 3.9, 29.4 - t), 0.38 if s > 0 else -0.06, 9.0 if s > 0 else 0.0)
    _mane(f, F)
    _ruff(f, F)
    _head(f)
    p = f.surface_point(UP.p((0, -0.8, 0.8)), (0, 0, 1), 3.0)
    HEAD_TOP = float(p[2]) if p is not None else META["height"]
    f.add(ground(R, "flagstone", seed, 0.1), k=0.1)
    _pyramid(f, seed)
    _egg(f, rng)
    _litter(f, rng)
    _imp(f)
    _tail(f, F)
    return finish(f, META["diam"], config.fdm_pick(0.009, 0.01))


def measure_height(m):
    """Top of the skull above the base top (ruff and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/couatl.py",
#  "items": [
#   {"id": "detail:couatl", "name": "Couatl", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/couatl.jpg", "hp": 97, "armor_class": 19, "challenge": 4.0, "stat_block": "Couatl (SRD 5.1)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["astral-plane", "desert", "forest", "grassland", "jungle", "urban"],
#     "features": ["captured imp", "coils", "fangs", "feathered wings", "hatching egg", "plume ruff", "serpent body", "step pyramid"],
#     "immunity": ["bludgeoning", "piercing", "psychic", "slashing"],
#     "origin": ["latin american"],
#     "pose": ["reared from its coils round a step pyramid, wings raised, an imp squeezed in its tail"],
#     "race": ["couatl"],
#     "resistance": ["radiant"],
#     "role": ["guardian"],
#     "weapons": ["bite", "constrict"]}}
#  ]}
# ///
