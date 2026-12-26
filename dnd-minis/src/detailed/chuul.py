"""Chuul, Large, 50 mm base: it senses magic, and it has found some. Reared up in a drowned temple, it lifts a gnome wizard to
its feelers by the waist, his wand still in his hand.

Detail pass, sculpted from scratch:
- Pose: the shell reared almost upright on six long legs, one of them planted on a fallen column. The slender pincer holds the
  gnome up and out to the front; the heavy crusher gapes on the other side. The tail comes down behind and curls round to its fan.
- Shell: a broad carapace with a keel, a neck groove and gill grooves, spines along its rim, warts and barnacles; a plated
  breast with the hips set into it; legs in five joints with collars, crests and spines; blunt molars in the crusher, saw teeth in the cutter.
- Head: a hooked beak of shell over two stalked eyes, side-working jaws, and a beard of feelers. One has the gnome by the ankle.
- Gnome: pointed hat bent back, beard, nose and open mouth, robe, one hand shoving at the pincer, boots kicking.
- Base: flagstones under shallow water with rings round the feet, a fallen fluted column and the stump it broke from, weed, the
  gnome's open spellbook and an older skull, and under the body a helmet, a sword and coins.
In FDM the feelers, teeth and spines are thicker and fewer.

Engraved HP 93 (SRD 5.1 Chuul).

Conventions: millimetres, Z up, the chuul faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline, PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.skeleton_mage import _skull
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field, on, rod

META = {"name": "Chuul", "diam": 50.0, "size": "L", "height": 33.4, "color": (96, 116, 92)}
TAGS = {"category": "monster", "race": "chuul", "creature_type": "aberration", "role": "brute",
        "weapons": ["pincers", "tentacles"], "gear": [], "armor": "none",
        "features": ["carapace", "pincers", "tentacles", "segmented tail", "many legs", "captive gnome wizard"],
        "pose": "reared up in a drowned temple, lifting a gnome wizard in one pincer"}
HEAD_TOP = None

CAR = Local((0.0, 3.4, 19.4), rot_matrix(-60, 0, 0))   # carapace: -y to the head, +z out of the back
HD = Local((0.0, -2.0, 28.6), rot_matrix(-4, 0, -7), 1.12)
GRIP = A(-10.6, -12.6, 29.0)                           # middle of the gnome's waist
GN = Local(GRIP, rot_matrix(-12, 13, -8))
D_CUT, S_CUT = _n(A(0.10, -0.97, 0.16)), 1.0
WR_R = GRIP - D_CUT * 10.4 * S_CUT
EL_R = A(-15.4, 4.6, 21.0)
D_CR, S_CR = _n(A(0.10, -0.46, 0.88)), 1.14
WR_L, EL_L = A(14.8, -3.4, 21.6), A(14.4, 4.2, 16.4)
COL_A, COL_B, COL_R = A(-0.4, -18.4, 2.7), A(17.4, -10.6, 2.9), 3.0
LEGS = [  # side, hip (carapace frame), knee, ankle, tip
    (-1, (-4.9, -2.8, -2.9), (-9.6, -7.0, 16.4), (-10.0, -12.0, 8.6), (-8.0, -14.6, 0.3)),
    (1, (4.9, -2.8, -2.9), (10.2, -7.4, 16.8), (10.4, -12.4, 11.4), (8.6, -14.8, 5.4)),
    (-1, (-5.2, 1.4, -2.6), (-13.6, -1.0, 15.0), (-19.0, -3.4, 8.0), (-20.6, -5.0, 0.3)),
    (1, (5.2, 1.4, -2.6), (13.6, -0.6, 13.8), (19.2, -2.2, 8.0), (20.8, -3.4, 0.3)),
    (-1, (-4.7, 5.4, -2.0), (-12.4, 7.4, 13.2), (-17.6, 8.6, 7.4), (-19.4, 8.6, 0.3)),
    (1, (4.7, 5.4, -2.0), (12.2, 7.4, 12.0), (17.6, 7.6, 7.4), (20.0, 6.6, 0.3))]


class Cyl(Cone):
    """Flat-ended cylinder (a frustum) from a (radius ra) to b (radius rb); `Cone` is round-ended."""

    def __call__(self, X, Y, Z):
        ba = self.b - self.a
        L = float(np.linalg.norm(ba)) + 1e-12
        n = ba / L
        px, py, pz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        t = px * n[0] + py * n[1] + pz * n[2]
        radial = np.sqrt(np.maximum(px * px + py * py + pz * pz - t * t, 0.0))
        dr = radial - (self.ra + (self.rb - self.ra) * np.clip(t / L, 0.0, 1.0))
        dz = np.abs(t - 0.5 * L) - 0.5 * L
        return np.minimum(np.maximum(dr, dz), 0.0) + np.sqrt(np.maximum(dr, 0.0) ** 2 + np.maximum(dz, 0.0) ** 2)


def _in(L, fn, lo, hi):
    """Distance function given in the frame L (scale included), over the local box lo..hi."""
    c = [L.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]

    def g(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        return fn(*[(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3)]) * L.s
    return Func(g, np.min(c, 0), np.max(c, 0))


def _spine(f, p, d, h, r, k=0.12):
    """Thorn standing on the surface point p."""
    d = _n(d)
    pick = config.fdm_pick
    f.add(Cone(p - d * 0.4, p + d * h * pick(0.88, 0.75), max(r * 1.1, pick(0.42, 0.62)), pick(0.2, 0.48)), k=k)


# ------------------------------------------------------------------ shell
_W = PchipInterpolator((-10, -8.5, -6, -2, 2, 6, 8.6, 10), (2.6, 3.9, 5.5, 7.0, 7.3, 6.5, 5.2, 4.2))
_H = PchipInterpolator((-10, -8.5, -5, 0, 5, 8.6, 10), (2.0, 3.0, 4.7, 5.5, 5.0, 3.9, 3.2))


def _carapace(f, rng):
    pick = config.fdm_pick
    n1 = Noise3(1.5, 5)
    f.add(CAR.ell((0, 0.2, -1.6), (5.2, 9.0, 4.4)), k=0.0)  # the animal under the shell

    def shell(x, y, z):
        yc = np.clip(y, -10, 10)
        w, h = _W(yc), _H(yc)
        ax = np.abs(x)
        d = (np.sqrt((x / w) ** 2 + (np.maximum(z + 1.0, 0) / (h + 1.0)) ** 2) - 1) * np.minimum(w, h) * 0.9
        d = d - 0.55 * np.exp(-(x / 0.7) ** 2) * np.clip((y + 9) / 3, 0, 1)  # keel
        g = lambda t, q: np.clip(1 - (t / q) ** 2, 0, 1) ** 2  # noqa: E731
        d = d + 0.6 * g(y + 3.4 - 0.055 * x * x, 0.75) * np.clip((ax - 0.2) / 0.6, 0.35, 1)  # neck groove
        d = d + 0.42 * g(ax - 2.7 - 0.02 * (y - 3) ** 2, 0.6) * np.clip((y + 2.2) / 1.2, 0, 1)  # gill grooves
        d = d - 0.35 * np.exp(-((ax - 1.9) / 0.9) ** 2 - ((y + 6.0) / 1.7) ** 2)  # swellings behind the eyes
        d = d - 0.3 * np.exp(-((y - 7.9) / 0.5) ** 2)  # rolled hind edge
        d = d + 0.10 * n1(x, y, z)
        return smax(smax(d, -1.3 - z, 0.5), np.abs(y) - 9.0, 0.6) * 0.8
    f.add(_in(CAR, shell, (-8.2, -9.6, -1.8), (8.2, 9.6, 7.2)), k=0.12)
    for s in (-1, 1):  # rolled rim, its spines growing toward the head
        Y = np.linspace(-8.2, 8.0, 12)
        f.add(_limb([CAR.p((s * (_W(y) - 0.1), y, -0.9)) for y in Y], [0.62] * 12, 5), k=0.25)
        for i, y in enumerate(np.linspace(-6.4, 7.2, pick(8, 6))):
            p = CAR.p((s * (_W(y) + 0.25), y, -0.8))
            _spine(f, p, CAR.R @ A(s, -0.55, 0.25), 2.3 if i % 2 == 0 else 1.5, 0.68, 0.25)
    for i, y in enumerate(np.linspace(-6.6, 7.4, pick(8, 6))):  # thorns on the keel
        _spine(f, on(f, CAR.p((0, y, 0)), CAR.R[:, 2]), CAR.R @ A(0, -0.35, 1), 1.5 - 0.05 * i, 0.62, 0.25)
    for i in range(pick(90, 34)):  # warts, larger toward the head
        x, y = rng.uniform(-1, 1), rng.uniform(-7.6, 7.4)
        p = f.surface_point(CAR.p((x * _W(y) * 0.9, y, -0.6)), CAR.R @ A(x * 0.35, 0, 1), 9.0)
        if p is not None:
            f.add(Sphere(p, max(rng.uniform(0.24, 0.5) * (1 - 0.03 * y), pick(0.2, 0.42))), k=0.08)
    for cx, cy, n in ((-4.0, 4.4, 6), (3.6, 0.6, 5), (4.6, 5.6, 4)):  # barnacles
        for j in range(pick(n, 3)):
            x, y = cx + rng.uniform(-1.3, 1.3), cy + rng.uniform(-1.3, 1.3)
            u = CAR.R @ _n(A(x * 0.16, 0, 1))
            p = f.surface_point(CAR.p((x, y, 0)), u, 9.0)
            if p is None:
                continue
            r = rng.uniform(0.6, 0.85)
            f.add(Cone(p - u * 0.2, p + u * 0.55, r * 1.15, r * 0.75), k=0.06)
            f.sub(Sphere(p + u * (0.75 + r * 0.6), r * 0.62), k=0.05)


def _breast(f):
    """Plates of the underside, each pair wider toward the middle legs, with a seam between them."""
    for i, (y, w) in enumerate(((-6.2, 2.4), (-3.6, 3.2), (-0.9, 3.7), (1.9, 3.7), (4.6, 3.3), (7.0, 2.7))):
        for s in (-1, 1):
            f.add(CAR.ell((s * w * 0.52, y, -5.2 + 0.03 * y * y), (w * 0.62, 1.55, 1.25), rot_matrix(10, s * 14, -s * 10)), k=0.1)


def _tail(f):
    """Seven rings of shell, spined at their lower corners, and a fan of five blades."""
    pick = config.fdm_pick
    P = np.array([CAR.p((0, 7.2, -0.6)), (0.0, 11.4, 9.6), (0.6, 15.0, 6.2), (3.4, 17.6, 3.7), (7.6, 18.4, 2.7), (11.6, 17.2, 2.1)])
    u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    S = CubicSpline(u, P)
    f.add(_limb(list(P), [3.6, 3.1, 2.7, 2.3, 1.9, 1.5], 7), k=0.4)
    n = 7
    for i in range(n):
        q = i / (n - 1)
        c, t = S(u[-1] * (0.1 + 0.86 * q)), _n(S(u[-1] * (0.1 + 0.86 * q), 1))
        up = _n(A(0, 0.35, 1.0) - t * (A(0, 0.35, 1.0) @ t))
        sd = np.cross(t, up)
        M = np.stack([sd, t, up], 1)
        w, h, L = 5.0 - 2.4 * q, 3.7 - 1.7 * q, 2.0 - 0.6 * q
        f.add(Ellipsoid(c, (w, L * 1.15, h), M), k=0.08)
        rim = [c + t * L * 0.62 + sd * w * 1.0 * math.sin(a) + up * h * 0.98 * math.cos(a) for a in np.linspace(-1.9, 1.9, 13)]
        f.add(_limb(rim, [pick(0.42, 0.6)] * 13, 3), k=0.12)
        _spine(f, c + up * h * 0.97 + t * L * 0.4, up + t * 0.8, 1.7 - 0.7 * q, 0.75, 0.3)
        for s in (-1, 1):
            f.add(FlatCone(c + sd * s * w * 0.8 - up * 0.4, c + sd * s * (w + 1.0) - up * h * 0.75 + t * 1.3, 1.25, pick(0.28, 0.5), pick(0.8, 1.15), side=t, rr=0.25), k=0.15)
    e, t = S(u[-1]), _n(S(u[-1], 1) * A(1, 1, 0.0))
    sd = np.cross(t, A(0, 0, 1.0))
    for j, a in enumerate((-66, -34, 0, 34, 66)):
        a = math.radians(a)
        d = t * math.cos(a) + sd * math.sin(a)
        L = 5.0 if j == 2 else 5.4
        z = 1.75 if j == 2 else 1.35 if j in (1, 3) else 0.95
        b = A(e[0], e[1], z + 0.35)
        q = b + d * L - A(0, 0, 0.55)
        f.add(FlatCone(b + d * 0.6, q, 0.9, 1.75, pick(0.85, 1.15), side=np.cross(d, A(0, 0, 1.0)), rr=0.3), k=0.1)
        f.add(_limb([b + A(0, 0, 0.4), q + A(0, 0, 0.42)], [0.42, 0.3], 3), k=0.15)
        if not config.FDM:
            for v in (-0.75, -0.4, 0.4, 0.75):  # rays
                sv = np.cross(d, A(0, 0, 1.0)) * v
                f.sub(_limb([b + d * 2.6 + sv * 1.0 + A(0, 0, 0.42), q + d * 1.6 + sv * 1.7 + A(0, 0, 0.42)], [0.08, 0.16], 2), k=0.05)


# ------------------------------------------------------------------ limbs
def _joint(f, a, b, ra, rb, rng, crest=None, n=0, k=0.15):
    """One tube of shell: waisted at a, swollen to a collar at b, a crest of n spines along `crest`."""
    d = _n(b - a)
    m = a + (b - a) * 0.55
    f.add(_limb([a, m, b], [ra, 0.5 * (ra + rb), rb], 5), k=k)
    f.add(Torus(b - d * rb * 0.25, d, rb * 0.92, rb * 0.36), k=0.08)
    f.add(Sphere(b + d * rb * 0.35, rb * 0.92), k=0.06)
    if crest is not None:
        c = _n(crest - d * (crest @ d))
        for i in range(n):
            t = (i + 0.7) / (n + 0.3)
            p = f.surface_point(a + (b - a) * t, c, max(ra, rb) + 1.4)
            if p is not None:
                _spine(f, p, c + d * 0.5, 1.25 * rb ** 0.5, 0.42 * rb ** 0.5)
        for s in (-1, 1):  # furrow either side of the crest
            v = _n(c * 0.55 + np.cross(c, d) * s)
            P = [f.surface_point(a + (b - a) * t, v, max(ra, rb) + 1.2) for t in (0.2, 0.5, 0.8)]
            if all(p is not None for p in P):
                f.sub(_limb(P, [0.1, 0.24, 0.1], 3), k=0.12)


def _leg(f, hip, kn, an, tip, rng):
    pick = config.fdm_pick
    r = 1.62
    up = A(0, 0, 1.0)
    cx = hip + (kn - hip) * 0.2
    f.add(_limb([hip, cx], [2.15, 1.75], 3), k=0.3)
    f.add(Torus(cx, _n(kn - hip), 1.45, 0.5), k=0.1)
    _joint(f, cx, kn, r * 0.92, r * 1.02, rng, up, pick(5, 4))
    _joint(f, kn, kn + (an - kn) * 0.42, r * 0.8, r * 0.86, rng, up, pick(2, 1))
    _joint(f, kn + (an - kn) * 0.42, an, r * 0.74, r * 0.74, rng, up + (an - kn) * A(0.1, 0.1, 0), pick(3, 2))
    out = _n((an - hip) * A(1, 1, 0))
    m = an * 0.45 + tip * 0.55 + out * 0.9
    f.add(_limb([an, m, tip], [r * 0.7, r * 0.56, pick(0.42, 0.62)], 7), k=0.12)  # the pointed last joint
    for t in pick((0.3, 0.55), (0.4,)):
        p = f.surface_point(an + (m - an) * t * 1.6, out + up * 0.2, 2.5)
        if p is not None:
            _spine(f, p, out + up * -0.3, 0.8, 0.36)


def _pincer(f, wr, d, u, s, gape, crusher, rng):
    """Claw from the wrist along d; the movable finger opens toward -u by `gape` degrees."""
    pick = config.fdm_pick
    d = _n(d)
    u = _n(u - d * (u @ d))
    L = Local(wr, np.stack([u, np.cross(d, u), d], 1), s)
    fat = 1.22 if crusher else 1.0
    f.add(L.sphere((0, 0, 0.3), 1.75), k=0.2)
    f.add(L.ell((0.3, 0, 3.9), (3.25 * fat, 2.2 * fat, 3.9)), k=0.35)
    f.add(L.ell((1.5, 0, 5.4), (2.0 * fat, 1.8 * fat, 2.6)), k=0.5)
    for q in (-1, 1):  # moulding of the palm
        f.add(_limb([L.p(v) for v in ((-1.0, q * 1.7 * fat, 2.0), (0.4, q * 2.1 * fat, 4.4), (1.9, q * 1.55 * fat, 6.8))], [0.5 * s, 0.75 * s, 0.6 * s], 5), k=0.45)
        f.sub(_limb([L.p(v) for v in ((-1.9, q * 1.75 * fat, 3.2), (-0.8, q * 2.1 * fat, 5.4), (0.2, q * 1.85 * fat, 7.0))], [0.15 * s, 0.32 * s, 0.2 * s], 5), k=0.3)
    tip = pick(0.42, 0.62)
    fix = [(1.7, 0, 6.0), (3.35, 0, 8.6), (3.4, 0, 11.2), (1.5, 0, 14.2)]
    mov = [(-1.7, 0, 6.2), (-3.5, 0, 8.4), (-3.7, 0, 11.2), (-1.4, 0, 14.4)]
    h, a = A(-1.7, 0, 6.2), math.radians(gape)
    turn = lambda q: h + A((q[0] - h[0]) * math.cos(a) - (q[2] - h[2]) * math.sin(a), q[1], (q[0] - h[0]) * math.sin(a) + (q[2] - h[2]) * math.cos(a))  # noqa: E731
    mov = [turn(A(q)) for q in mov]
    f.add(L.ell(h, (1.55 * fat, 1.9 * fat, 1.45)), k=0.12)  # hinge
    for q in (-1, 1):
        f.add(L.sphere(h + A(0, q * 1.75 * fat, 0), 0.62), k=0.1)
    for P, inward, rr in ((fix, -1, (1.95, 1.6, 1.2)), (mov, 1, (1.6, 1.5, 1.15))):
        W = [L.p(q) for q in P]
        f.add(_limb(W, [rr[0] * s * fat, rr[1] * s * fat ** 0.7, rr[2] * s, tip], 9), k=0.25)
        S = CubicSpline((0, 1, 2, 3), np.array(P))
        n = pick(6, 4) if crusher else pick(9, 5)
        for i in range(n):
            t = (0.95 + 1.6 * i / n) if crusher else 0.55 + 2.05 * (i + 0.3) / n
            c, tg = S(t), _n(S(t, 1))
            v = _n(np.cross(A(0, 1.0, 0), tg) * -inward)
            w = L.R @ v
            if w @ (L.R @ (A(-inward * 4.0, 0, 0))) > 0:
                w = -w
            p = f.surface_point(L.p(c), w, 3.2 * s)
            if p is None:
                continue
            if crusher:
                f.add(Ellipsoid(p - w * 0.25, A(0.85, 1.15, 0.72) * s * (1.1 - 0.1 * i), L.R), k=0.1)
            else:
                f.add(Cone(p - w * 0.3, p + w * pick(0.62, 0.5), pick(0.42, 0.6), pick(0.16, 0.45)), k=0.06)
        for i in range(pick(6, 4)):  # knobs along the outer edge
            t = 0.15 + 2.1 * i / pick(5, 3)
            c, tg = S(t), _n(S(t, 1))
            w = L.R @ _n(np.cross(A(0, 1.0, 0), tg))
            if w @ (L.R @ A(-inward * 1.0, 0, 0)) < 0:
                w = -w
            p = f.surface_point(L.p(c), w, 3.4 * s)
            if p is not None:
                _spine(f, p, w + L.R @ tg * 0.5, 0.95, 0.5)
    for i in range(pick(26, 12)):  # warts on the palm
        w = rng.uniform(0, 2 * math.pi)
        v = L.R @ _n(A(math.cos(w), math.sin(w), rng.uniform(-0.5, 0.5)))
        p = f.surface_point(L.p((0.4, 0, rng.uniform(2.2, 6.0))), v, 5.0 * s)
        if p is not None:
            f.add(Sphere(p, max(rng.uniform(0.22, 0.42), pick(0.2, 0.42))), k=0.08)


def _arms(f, rng):
    pick = config.fdm_pick
    for s, el, wr in ((-1, EL_R, WR_R), (1, EL_L, WR_L)):
        sh = CAR.p((s * 4.6, -5.2, -2.4))
        out = A(s * 0.7, 0.5, 0.5)
        b = 1.0 if s < 0 else 1.12
        m = sh + (el - sh) * 0.3
        f.add(_limb([sh, m], [2.4, 1.8 * b], 3), k=0.4)
        f.add(Torus(m, _n(el - sh), 1.6 * b, 0.5), k=0.1)
        _joint(f, m, el, 1.4 * b, 2.15 * b, rng, out, pick(4, 3))
        d = wr - el
        _joint(f, el, el + d * 0.8, 1.45 * b, 2.1 * b, rng, out + A(0, 0, 0.3), pick(3, 2))
        o = _n(el - (sh + wr) / 2)  # elbow plate with three thorns
        f.add(Ellipsoid(el + o * 0.9, (1.95 * b, 1.95 * b, 1.35), axes(o)), k=0.12)
        for i in range(3):
            v = _n(o + (axes(o)[:, 0] * math.cos(2.1 * i) + axes(o)[:, 1] * math.sin(2.1 * i)) * 0.7)
            _spine(f, on(f, el, v, 0.0, 4.5), v, 1.5, 0.7, 0.2)
    _pincer(f, WR_R, D_CUT, A(-1.0, 0, 0.12), S_CUT, 0, False, rng)
    _pincer(f, WR_L, D_CR, A(1.0, 0.15, 0.0), S_CR, 26, True, rng)


# ------------------------------------------------------------------ head
def _head(f):
    pick = config.fdm_pick
    L = HD
    f.add(_limb([CAR.p((0, -5.5, 0.6)), L.p((0, 2.2, 0.3))], [4.7, 4.1], 3), k=0.8)
    f.add(L.ell((0, 0.3, -0.2), (3.5, 3.0, 2.9)), k=0.5)
    f.add(L.ell((0, 1.0, 1.5), (4.3, 4.3, 1.9), rot_matrix(16, 0, 0)), k=0.2)  # brow shield, running back over the neck
    f.add(_limb([L.p(q) for q in ((0, 3.6, 2.9), (0, 0.6, 3.4), (0, -2.2, 2.7), (0, -4.0, 1.2), (0, -4.7, -0.5))], [0.9, 1.05, 1.0, 0.8, pick(0.38, 0.6)], 7), k=0.4)  # beak
    for s in (-1, 1):
        f.add(_limb([L.p(q) for q in ((s * 2.8, 1.2, 1.6), (s * 4.6, 0.6, 2.6), (s * 5.6, -0.7, 3.9), (s * 5.5, -2.2, 5.0))], [1.3, 1.05, 0.7, pick(0.28, 0.52)], 7), k=0.35)  # horn of the shield
        for x, y, z, h in ((1.7, -2.0, 2.7, 1.0), (1.9, 0.6, 3.4, 1.2), (2.1, 3.2, 3.2, 1.3), (3.9, 2.6, 2.2, 1.2)):
            _spine(f, L.p((s * x, y, z)), L.R @ A(s * 0.5, -0.4, 0.8), h, 0.52, 0.2)
        e = L.p((s * 2.45, -3.0, 0.35))
        f.sub(Sphere(e, 1.15), k=0.25)  # socket
        f.add(_limb([L.p((s * 1.8, -1.2, 0.2)), e], [0.85, 0.7], 3), k=0.1)
        f.add(Sphere(e, 0.92), k=0.05)
        # heavy lid of shell, slanting down to the beak
        f.add(_limb([L.p((s * 0.7, -3.4, 0.75)), L.p((s * 1.9, -3.75, 1.2)), L.p((s * 3.5, -2.7, 1.9)), L.p((s * 4.2, -0.8, 2.0))], [0.55, 0.68, 0.7, 0.6], 6), k=0.2)
        f.add(_limb([L.p((s * 3.7, -1.2, -0.4)), L.p((s * 2.9, -2.7, -1.2)), L.p((s * 1.5, -3.3, -1.1))], [0.7, 0.62, 0.5], 5), k=0.25)  # cheek ridge
        for i in range(pick(16, 7)):  # warts over the crown and neck
            t = i / pick(16, 7)
            q = f.surface_point(L.p((0, 2.0 + 1.5 * t, 0.6 - 2.6 * t)), L.R @ A(s * abs(math.sin(2.4 * i)), 0.25 + 0.6 * abs(math.cos(2.4 * i)), 0.15 + 0.5 * math.sin(5.1 * i)), 8.0)
            if q is not None:
                f.add(Sphere(q, pick(0.28, 0.44) + 0.16 * abs(math.sin(3.7 * i))), k=0.1)
        # side-working jaws: upright sickles, their points meeting under the beak
        f.add(_limb([L.p(q) for q in ((s * 2.7, -1.6, -1.6), (s * 2.6, -3.1, -2.7), (s * 1.7, -4.1, -3.7), (s * 0.45, -4.5, -3.9))], [1.2, 1.0, 0.7, pick(0.28, 0.5)], 7), k=0.12)
        for x, y, z in pick(((1.75, -3.8, -3.0), (1.1, -4.2, -3.35)), ((1.5, -4.0, -3.1),)):
            f.add(L.cone((s * x, y, z), (s * (x - 0.35), y - 0.25, z + 0.8), 0.36, pick(0.14, 0.4)), k=0.06)


def _feelers(f, rng):
    pick = config.fdm_pick
    ank = GN.p((-1.5, -0.9, -7.7))
    ax = _n(GN.R @ A(-0.1, 0.2, -1.0))
    M = axes(ax)
    m = HD.p((-0.9, -1.9, -2.7))
    wrap = [ank + ax * (0.8 - 0.62 * i / 2) + (M[:, 0] * math.cos(w) + M[:, 1] * math.sin(w)) * 1.45
            for i, w in enumerate(np.linspace(0.6, 0.6 + 3.1 * math.pi, 14))]
    P = [m, A(-2.6, -7.8, 21.6), A(-5.4, -11.0, 18.4)] + wrap
    f.add(rod(P, [1.05, 0.9, 0.78] + list(np.linspace(0.72, 0.45, 14)), 8), k=0.12)
    if not config.FDM:
        S, R = CubicSpline(range(5), np.array(P[:5])), PchipInterpolator(range(4), (1.05, 0.9, 0.78, 0.72))
        for t in np.arange(0.5, 2.75, 0.17):
            v, tg = A(0.1, -1.0, 0.35), _n(S(t, 1))
            v = _n(v - tg * (v @ tg))
            c = on(f, S(t), v, -0.05, 2.0)
            f.add(Sphere(c, 0.42), k=0.04)
            f.sub(Sphere(c + v * 0.38, 0.24), k=0.03)
    lines = [
        ((-2.0, -2.0, -2.2), [(-4.6, -7.0, 24.0), (-6.0, -8.8, 20.6), (-5.0, -8.6, 17.0), (-6.6, -9.8, 14.2), (-8.0, -11.4, 15.0), (-7.4, -12.0, 16.6)]),
        ((-0.3, -2.1, -2.9), [(-1.2, -8.0, 21.8), (-2.6, -8.6, 17.4), (-1.4, -9.8, 13.4), (-2.8, -11.4, 10.8), (-4.4, -12.4, 11.6), (-4.2, -12.2, 13.0)]),
        ((0.5, -2.1, -2.9), [(1.0, -8.2, 22.2), (0.4, -10.0, 18.0), (1.8, -10.6, 14.4), (1.4, -12.6, 11.6), (2.8, -14.2, 11.4), (3.8, -13.6, 12.8)]),
        ((1.2, -1.9, -2.8), [(3.2, -7.6, 22.2), (3.6, -8.2, 18.0), (5.4, -9.8, 15.0), (4.8, -11.6, 13.0), (5.8, -12.8, 14.2)]),
        ((2.0, -2.0, -2.2), [(5.2, -7.2, 24.4), (7.4, -9.4, 22.0), (8.0, -11.0, 18.6), (9.8, -12.2, 18.6), (10.0, -11.6, 20.4)]),
        ((1.2, -1.6, -2.8), [(2.0, -5.4, 20.6), (1.0, -6.8, 16.0), (2.2, -7.2, 12.4), (0.8, -8.4, 9.6), (-0.6, -9.6, 10.0)]),
        ((-1.2, -1.6, -2.8), [(-2.4, -5.6, 20.2), (-3.6, -6.8, 16.0), (-2.2, -7.4, 12.0), (-3.6, -8.4, 9.2), (-5.2, -9.4, 9.8)])]
    if config.FDM:
        lines = lines[:5]
    for a, Q in lines:
        P = [HD.p(a)] + [A(q) for q in Q]
        n = len(P)
        rs = np.linspace(pick(0.92, 1.0), pick(0.4, 0.6), n)
        f.add(rod(P, rs, 8), k=0.12)
        if not config.FDM:  # suckers on the side turned to the viewer
            S, R = CubicSpline(range(n), np.array(P)), PchipInterpolator(range(n), rs)
            for t in np.arange(1.0, n - 1.25, 0.21):
                v = A(0.25, -1.0, -0.1)
                tg = _n(S(t, 1))
                v = _n(v - tg * (v @ tg))
                c = S(t) + v * R(t) * 0.92
                f.add(Sphere(c, R(t) * 0.46), k=0.04)
                f.sub(Sphere(c + v * R(t) * 0.42, R(t) * 0.26), k=0.03)


# ------------------------------------------------------------------ the gnome
def _gnome(f):
    L, pick = GN, config.fdm_pick
    lb = lambda P, r, n=6: _limb([L.p(q) for q in P], [max(v, pick(0.3, 0.5)) for v in r], n)  # noqa: E731
    f.add(lb([(0, 0.1, -2.2), (0, 0, 0), (0, -0.1, 2.4), (0, 0, 4.0)], [2.15, 2.0, 2.2, 1.6]), k=0.1)

    def skirt(x, y, z):  # robe blown open below the belt
        a = np.arctan2(y, x)
        r = 2.1 + 0.36 * np.maximum(-z - 0.8, 0) + 0.24 * np.sin(8 * a + 0.4 * z) * np.clip(-z / 3, 0, 1)
        q = np.sqrt(x * x + (y * 1.08) ** 2)
        d = smax(q - r, np.maximum(z + 0.6, -5.3 - 0.35 * np.sin(3 * a + 1) - z), 0.3)
        return smax(d, -np.maximum(q - r + pick(0.75, 1.15), z + 3.9), 0.15) * 0.8
    f.add(_in(L, skirt, (-4.4, -4.4, -6.0), (4.4, 4.4, 0)), k=0.15)
    for s, kn, an, toe in ((-1, (-1.7, -1.5, -5.4), (-1.5, -0.9, -8.4), (-1.9, -3.4, -9.4)), (1, (1.5, -2.6, -4.9), (2.6, -3.0, -7.6), (3.2, -5.4, -7.6))):
        f.add(lb([(s * 1.0, 0, -2.6), kn, an], [1.15, 0.95, 0.75]), k=0.15)
        a = A(an)
        f.add(lb([a + A(0, 0, 0.7), a + A(0, 0.1, -0.6)], [1.12, 1.05], 3), k=0.08)  # boot top
        f.add(lb([a + A(0, 0.3, -0.7), (a + A(toe)) / 2 + A(0, 0, -0.35), toe, A(toe) + A(0, -0.2, 0.95)], [1.0, 0.85, 0.6, 0.42], 7), k=0.15)
    # arms: one shoves at the pincer, one still has the wand
    f.add(lb([(1.7, 0, 3.4), (3.9, -0.4, 2.9), (4.0, -2.3, 1.2)], [1.0, 0.95, 1.1]), k=0.2)
    f.add(L.sphere((4.0, -2.8, 0.7), 0.78), k=0.08)
    for i in range(3):
        f.add(lb([(3.6 + 0.45 * i, -3.0, 0.7), (3.5 + 0.5 * i, -3.6, 0.0), (3.4 + 0.5 * i, -3.5, -0.6)], [0.3, 0.29, 0.27], 4), k=0.05)
    f.add(lb([(-1.7, 0, 3.4), (-3.9, -0.6, 3.8), (-4.6, -1.7, 6.4)], [1.0, 0.95, 1.2]), k=0.2)
    f.add(L.sphere((-4.75, -1.95, 7.3), 0.82), k=0.08)
    w0, w1 = A(-4.3, -1.5, 5.9), A(-5.6, -3.0, 11.4)
    f.add(L.cone(w0, w1, pick(0.42, 0.58), pick(0.36, 0.55)), k=0.05)
    for i in range(3):  # fingers round the wand
        c = w0 + (w1 - w0) * (0.2 + 0.085 * i)
        f.add(Torus(L.p(c), L.R @ _n(w1 - w0), pick(0.5, 0.6), pick(0.27, 0.34)), k=0.06)
    f.add(L.sphere(w1 + A(-0.1, -0.2, 0.7), 0.95), k=0.1)  # lit tip in a ring of sparks
    for i in range(pick(6, 5)):
        a = 2 * math.pi * i / pick(6, 5)
        u = _n(A(math.cos(a), 0.25, math.sin(a)))
        b = w1 + A(-0.1, -0.2, 0.7)
        f.add(L.cone(b + u * 0.6, b + u * 1.95, 0.45, pick(0.2, 0.48)), k=0.08)
    # head
    H = Local(L.p((0, -0.5, 6.1)), L.R @ rot_matrix(-8, 0, 14), 1.08)
    f.add(H.ell((0, 0.1, 0.2), (2.0, 1.95, 2.0)), k=0.2)
    f.add(H.ell((0, -0.7, -0.9), (1.55, 1.2, 1.1)), k=0.3)
    for s in (-1, 1):
        f.sub(H.sphere((s * 0.78, -1.95, 0.42), 0.55), k=0.15)
        f.add(H.sphere((s * 0.78, -1.5, 0.4), 0.52), k=0.03)
        f.add(_limb([H.p(q) for q in ((s * 0.3, -2.05, 1.0), (s * 0.95, -1.98, 1.42), (s * 1.6, -1.35, 1.15))], [0.34, 0.4, 0.28], 5), k=0.08)  # brows flying up
        f.add(H.ell((s * 1.0, -1.45, -0.35), (0.62, 0.5, 0.5)), k=0.2)
        f.add(FlatCone(H.p((s * 1.7, 0.0, 0.2)), H.p((s * 3.7, 0.7, 1.1)), 0.8, pick(0.25, 0.45), pick(0.65, 1.0), side=H.R @ A(0, 0, 1.0), rr=0.2), k=0.12)
        f.add(_limb([H.p(q) for q in ((s * 0.2, -2.05, -0.75), (s * 1.1, -1.9, -0.8), (s * 2.0, -1.5, -1.6), (s * 2.5, -1.7, -2.3))], [0.42, 0.42, 0.34, pick(0.2, 0.42)], 6), k=0.06)  # moustache
    f.add(H.ell((0, -2.35, -0.05), (0.62, 0.8, 0.58)), k=0.12)  # nose
    B = [(-1.7, -0.5, -0.9), (-1.2, -1.2, -1.4), (-0.5, -1.55, -1.8), (0.5, -1.55, -1.8), (1.2, -1.2, -1.4), (1.7, -0.5, -0.9)]
    for i, b in enumerate(B):  # beard in locks
        x = b[0]
        f.add(_limb([H.p(b), H.p((x * 0.85 + 0.3, b[1] - 0.6, b[2] - 1.5)), H.p((x * 0.45 + 0.6, -2.0, -5.0 + 0.55 * abs(x)))], [0.85, 0.75, pick(0.28, 0.45)], 6), k=0.1)
    f.sub(H.ell((0, -2.1, -1.35), (0.62, 0.75, 0.55)), k=0.08)  # shouting
    # hat
    f.add(H.ell((0, 0.35, 1.35), (3.35, 3.2, 0.5), rot_matrix(14, 0, 0)), k=0.1)
    f.add(_limb([H.p(q) for q in ((0, 0.3, 1.4), (0.1, 0.8, 3.4), (0.7, 1.6, 5.4), (2.0, 2.5, 6.7), (3.5, 2.7, 6.3))], [2.15, 1.65, 1.15, 0.75, pick(0.35, 0.5)], 8), k=0.12)
    f.add(Torus(H.p((0.02, 0.5, 2.05)), H.R @ A(0.05, 0.25, 1), 2.0, pick(0.32, 0.5)), k=0.06)
    f.add(H.box((0.0, -1.65, 2.6), (0.55, 0.3, 0.5), 0.1, rot_matrix(12, 0, 0)), k=0.05)  # buckle
    f.add(Torus(L.p((0, 0, -0.55)), L.R[:, 2], 2.0, pick(0.36, 0.5)), k=0.06)  # belt


# ------------------------------------------------------------------ drowned temple
def _fluted(a, b, r, n=14, cut=None):
    """Fluted column from a to b, its faces broken off unevenly."""
    M = axes(b - a, (0.2, 0.1, 1.0) if abs(_n(b - a)[2]) < 0.9 else (0.3, 0.9, 0.1))
    H = float(np.linalg.norm(b - a))
    n1 = Noise3(2.2, 11)

    def fn(X, Y, Z):
        q = (X - a[0], Y - a[1], Z - a[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        w = np.arctan2(y, x)
        rad = np.sqrt(x * x + y * y)
        fl = np.abs(np.sin(0.5 * n * w))
        d = rad - r + 0.42 * fl ** 1.5
        for j in (0.36, 0.72):  # joints of the drums
            d = d + 0.35 * np.clip(1 - np.abs(z - j * H) / 0.28, 0, 1)
        e = 0.9 * n1(X, Y, Z)
        return smax(d, np.maximum(-z + e * 0.7, z - H + e), 0.12) * 0.75
    m = r + 1.0
    return Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def _floor(f, R):
    f.add(ground(R, "flagstone", 9393), k=0.0)
    tips = [A(t[4][:2]) for i, t in enumerate(LEGS) if i != 1]
    n1 = Noise3(7.0, 21)

    def water(X, Y, Z):  # shallow water over the lower flags, ringed round every foot
        h = 0.30 + 0.0 * X
        for t in tips:
            r = np.sqrt((X - t[0]) ** 2 + (Y - t[1]) ** 2)
            h = h + 0.26 * np.cos(2 * math.pi * (r - 0.5) / 1.55) * np.exp(-(r / 4.2) ** 2)
        h = h + 0.05 * np.sin(1.1 * X + 0.5 * np.sin(0.9 * Y)) * np.cos(0.8 * Y)
        h = h - 0.55 * np.clip((n1(X, Y, 0 * X) - 0.22) / 0.25, 0, 1)
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 0.9, 0, 1)
        return (Z - h * q) * 0.75
    f.add(Func(water, (-R, -R, -0.7), (R, R, 1.2)), k=0.08)


def _ruin(f, rng):
    pick = config.fdm_pick
    f.add(_fluted(COL_A, COL_B, COL_R), k=0.1)
    f.add(_fluted(A(-11.6, 16.6, 1.4), A(-11.2, 16.4, 8.6), 3.1), k=0.1)
    f.add(Box(A(-11.6, 16.6, 0.7), (4.1, 4.1, 0.8), 0.2, rot_matrix(0, 0, 32)), k=0.05)
    f.add(Torus(A(-11.6, 16.6, 1.75), (0, 0, 1), 3.2, 0.55), k=0.08)
    for x, y, r, a in ((-16.4, 13.0, 1.5, 20), (-6.6, 19.4, 1.7, 50), (19.6, -7.4, 1.4, 35), (-4.0, 13.4, 1.3, 10), (15.6, 1.4, 1.2, 60)):
        f.add(Box(A(x, y, r * 0.35), (r, r * 0.8, r * 0.7), 0.25, rot_matrix(rng.uniform(-18, 18), rng.uniform(-18, 18), a)), k=0.08)
    _skull(f, Local(lay(f, -17.6, -10.6, 1.5), rot_matrix(-8, 14, -52), 1.0))
    # under the body: a drum that rolled free, the last visitor's helmet and sword, coins
    f.add(_fluted(A(-3.4, 2.0, 1.5), A(1.4, 4.6, 1.7), 2.5), k=0.1)
    c = A(3.4, -5.6, 0.0)
    f.add(Ellipsoid(c + A(0, 0, 0.7), (2.1, 2.4, 2.0), rot_matrix(14, -10, 25)), k=0.05)
    f.add(Torus(c + A(0, 0, 0.75), _n(A(0.2, 0.2, 1)), 2.25, pick(0.42, 0.55)), k=0.08)
    f.add(_limb([c + q for q in (A(0.9, -2.2, 1.1), A(0.35, -0.9, 2.7), A(-0.3, 0.7, 2.8), A(-0.9, 2.2, 1.1))], [pick(0.4, 0.55)] * 4, 5), k=0.08)
    a, d = A(-3.6, -4.2, 0.75), _n(A(0.8, -0.62, 0))
    v = np.cross(d, A(0, 0, 1.0))
    f.add(FlatCone(a, a + d * 8.6, 0.8, 0.4, pick(0.75, 1.0), side=v, rr=0.2), k=0.05)
    f.add(_limb([a - v * 1.9, a, a + v * 1.9], [0.48, 0.52, 0.48], 3), k=0.06)
    f.add(Cone(a, a - d * 2.2, 0.48), k=0.05)
    f.add(Sphere(a - d * 2.6, 0.75), k=0.06)
    for i in range(pick(16, 9)):
        x, y = -8.6 + rng.normal() * 1.7, -5.0 + rng.normal() * 1.9
        f.add(Cyl(lay(f, x, y, -0.15), lay(f, x, y, -0.15) + _n(A(rng.normal() * 0.2, rng.normal() * 0.2, 1)) * 0.42, 0.72), k=0.03)
    # spellbook, open on its back
    B = Local(A(-4.4, -20.2, 1.0), rot_matrix(16, 0, 9))
    f.add(Ellipsoid(B.c + A(0, 0.9, -0.5), (3.2, 1.6, 0.9)), k=0.2)
    f.add(B.box((0, 0, 0.0), (3.7, 2.5, pick(0.35, 0.5)), 0.12), k=0.05)
    for s in (-1, 1):
        f.add(B.ell((s * 1.75, 0, 0.35), (1.8, 2.6, 0.62)), k=0.03)
        f.add(B.box((s * 1.75, 0, 0.3), (1.65, 2.25, 0.5), 0.15), k=0.12)
        if not config.FDM:
            for j in range(5):
                f.sub(_limb([B.p((s * 0.6, 1.5 - 0.7 * j, 0.95)), B.p((s * (2.9 if j % 3 else 2.3), 1.5 - 0.7 * j, 0.88))], [0.13, 0.13], 2), k=0.04)
    f.sub(_limb([B.p((0, -2.4, 0.95)), B.p((0, 2.4, 0.95))], [0.25, 0.25], 2), k=0.05)
    # weed over stone and stump
    for k, P in enumerate(([(-14.4, 13.4), (-13.0, 14.8), (-11.4, 15.6), (-9.0, 15.4), (-7.0, 14.4), (-5.4, 15.6)], [(-13.0, 19.6), (-12.4, 17.6), (-13.6, 15.6), (-15.6, 15.0), (-17.4, 15.4)], (0.3, 0.5), (0.74, 0.52))):
        Q = []
        M = axes(COL_B - COL_A, (0, 0, 1.0))
        if len(P) == 2:  # over the fallen column, from its back to the floor in front
            for i, w in enumerate(np.linspace(-1.9, 1.75, 15)):
                c = COL_A + (COL_B - COL_A) * (P[0] + 0.035 * math.sin(1.7 * i))
                q = f.surface_point(c, A(0, 0, math.cos(w)) + _n(np.cross(M[:, 2], A(0, 0, 1.0))) * math.sin(w), 4.0)
                Q += [] if q is None else [q]
            P = []
        for i in range(len(P) - 1):
            for t in (0, 0.34, 0.67):
                x, y = A(P[i]) + (A(P[i + 1]) - A(P[i])) * t
                Q.append(lay(f, x, y, 0.05, 11.0))
        r = pick(0.5, 0.62)
        for i in range(len(Q) - 1):
            d = Q[i + 1] - Q[i]
            f.add(Cone(Q[i], Q[i + 1], r), k=0.15)
            v = _n(np.cross(d, A(0, 0, 1.0))) * (1 if i % 2 else -1)
            e = Q[i] + v * 1.4 + d * 0.5 if not P else lay(f, *(Q[i] + v * 1.5 + d * 0.5)[:2], 0.05, 11.0)
            if np.linalg.norm(e - Q[i]) < 2.6:
                f.add(Cone(Q[i], e, r * 1.1, r * 0.8), k=0.2)


def build(seed=9393):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 47.0, config.fdm_pick(0.115, 0.13))
    _floor(f, R)
    _ruin(f, rng)
    fig = new_field(D, 47.0, config.fdm_pick(0.115, 0.13))
    _carapace(fig, rng)
    _breast(fig)
    _tail(fig)
    for s, h, kn, an, tip in LEGS:
        _leg(fig, CAR.p(h), A(kn), A(an), A(tip), rng)
    _head(fig)
    HEAD_TOP = float(on(fig, HD.p((0, 0.4, 1.0)), (0, 0, 1.0))[2])
    _arms(fig, rng)
    _gnome(fig)
    _feelers(fig, rng)
    f.d = np.minimum(f.d, fig.d)
    del fig
    f.d -= config.fdm_pick(0.03, 0.07)
    return finish(f, D, config.vox(0.0155))


def measure_height(m):
    """Top of the brow above the base top (horns, pincers and the gnome excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chuul.py",
#  "items": [
#   {"id": "detail:chuul", "name": "Chuul", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.4, "preview": "dnd-minis/previews/detail/chuul.jpg", "hp": 93, "armor_class": 16, "challenge": 4.0, "stat_block": "Chuul (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "plane-of-water", "underdark", "water"],
#     "features": ["captive gnome wizard", "carapace", "many legs", "pincers", "segmented tail", "tentacles"],
#     "immunity": ["poison"],
#     "pose": ["reared up in a drowned temple, lifting a gnome wizard in one pincer"],
#     "race": ["chuul"],
#     "role": ["brute"],
#     "weapons": ["pincers", "tentacles"]}}
#  ]}
# ///
