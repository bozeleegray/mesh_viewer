"""Sazae-oni, Medium, 25 mm base: the turban-shell demon of Japanese folklore, a horned turban snail (sazae) that has
lived so long it became a monster. She drifts at sea as a drowning woman, waits to be hauled aboard, and then shows the
sailors what they have rescued.

Second detail pass, sculpted from scratch:
- Pose: the disguise is off. She rears out of her shell on a sea rock, one clawed hand thrown up to strike, the other
  holding by its wet hair the woman's face she wore a moment ago.
- Shell: a true turban spiral. A round tube winds down the axis and widens by a constant factor per turn, so the
  whorls, the sutures and the open mouth follow from one curve; spiral cords, growth ridges, and two rows of hollow,
  curved horns that grow with the shell.
- Head: eyes on thick stalks, swept horns, a roaring mouth with tusks and tongue, a beard of feelers, a mane of kelp.
- Body: muscular chest and arms, a belly ringed like a snail's, a frilled foot gripping the rock.
- Base: split sea rock in a breaking swell, with what is left of the boat: an oar snapped in two, a rower's straw hat;
  her cast-off operculum, kelp, barnacles, limpets and a starfish.
In FDM the fingers, horns and kelp are thicker, and the growth ridges, horn channels, straw and wood grain are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _fist, _rock

META = {"name": "Sazae-oni", "diam": 25.0, "size": "M", "height": 21.1, "color": (118, 122, 108)}
TAGS = {"category": "monster", "race": "sazae-oni", "creature_type": "monstrosity", "role": "deceiver",
        "weapons": [], "gear": ["woman's face"], "armor": "none",
        "features": ["turban shell", "spines", "eye stalks", "horns", "fanged mouth", "clawed arms", "kelp mane", "operculum", "broken oar", "straw hat"],
        "pose": "rearing out of its shell on a sea rock, claws raised, holding up the face it wore"}
HEAD_TOP = None
A = lambda v: np.asarray(v, float)  # noqa: E731

# ---- the shell's frame: axis W to the apex, U to the middle of the mouth, the mouth opens toward -V
W = _n(A([-0.12, 0.45, 0.88]))
V = _n(A([0, 1.0, 0]) - W * W[1])
U = np.cross(V, W)
R0, A0, T0, B = 3.3, 3.75, 11.5, -math.log(0.6) / (2 * math.pi)  # path radius, tube radius, height, shrink rate
MOUTH = A([1.1, 1.3, 7.3])
SC = MOUTH - U * R0

TORSO = Local((-0.1, -2.3, 13.6), rot_matrix(6, -4, -8), 1.1)
HEAD = Local((-0.3, -4.0, 18.7), rot_matrix(8, -5, -8), 1.28)
ELB_R, HAND_R = A([-6.3, -1.6, 15.3]), A([-7.7, -3.6, 19.4])
ELB_L, HAND_L = A([5.9, -2.2, 12.0]), A([7.3, -5.4, 14.8])
FACE = Local(HAND_L + A([0.0, -0.5, -3.7]), rot_matrix(4, 6, -6), 1.0)


# ------------------------------------------------------------------ the shell
def _spiral(t):
    """Centre of the tube, its outward direction and its radius at angle t (0 at the mouth)."""
    s = math.exp(-B * t)
    o = U * math.cos(t) + V * math.sin(t)
    return SC + o * R0 * s + W * T0 * (1 - s), o, A0 * s


def _shell(f):
    pick = config.fdm_pick
    nz = Noise3(1.1, 31)

    def fn(X, Y, Z):
        q = (X - SC[0], Y - SC[1], Z - SC[2])
        x, y, h = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (U, V, W))
        rho, ph = np.sqrt(x * x + y * y), np.arctan2(y, x) % (2 * math.pi)
        n = nz(X, Y, Z)
        best = np.maximum(np.sqrt((x - R0) ** 2 + h * h) - A0, np.abs(y))  # in front of the mouth's plane
        for k in range(6):
            t = ph + 2 * math.pi * k
            s = np.exp(-B * t)
            a, b = rho - R0 * s, h - T0 * (1 - s)
            be = np.arctan2(b, a)
            w = np.clip(1.9 - np.abs(be + 0.15), 0, 1) * np.clip(s * 1.6, 0, 1)
            cord = pick(0.1, 0.07) * np.cos(be * 15) * w
            keel = 0.05 * (np.exp(-((be - 0.62) / 0.13) ** 2) + np.exp(-((be + 0.35) / 0.13) ** 2)) * A0 * s
            grow = pick(0.055, 0.0) * np.abs(np.sin(t * 17 + 0.8 * n + 0.5 * be)) * w
            best = np.minimum(best, np.sqrt(a * a + b * b) - A0 * s - cord - keel - grow + 0.05 * n)
        return best * 0.85
    pts = A([_spiral(t)[0] + e * _spiral(t)[2] * 1.15 for t in np.linspace(0, 8 * math.pi, 120) for e in np.vstack([np.eye(3), -np.eye(3)])])
    f.add(Func(fn, pts.min(0) - 0.3, pts.max(0) + 0.3), k=0.0)
    f.add(Sphere(_spiral(7.2 * math.pi)[0], 0.55), k=0.3)  # worn apex


def _spines(f):
    """Hollow curved horns, two rows on each whorl, each open along the side that faces the mouth."""
    pick = config.fdm_pick
    cuts = []
    for be, sz, off in ((0.62, 1.0, 0.0), (-0.35, 0.72, 0.5)):
        for i in range(pick(23, 19)):
            t = (i + off + 0.35) * 2 * math.pi / pick(9.0, 7.5)
            c, o, r = _spiral(t)
            s = r / A0
            d = o * math.cos(be) + W * math.sin(be)
            p = c + d * r * 0.93
            if t > 4.6 * math.pi or (be < 0 and t > 2 * math.pi) or p[2] < 3.4:
                continue
            tan = -(-U * math.sin(t) + V * math.cos(t))  # toward the mouth
            L = (0.7 + 2.5 * s) * sz
            P = [p, p + d * L * 0.5 + tan * 0.12 * L, p + d * L * 0.88 + W * L * 0.24 + tan * 0.18 * L, p + d * L * 1.02 + W * L * 0.62 + tan * 0.16 * L]
            rr = [0.45 + 0.55 * s * sz, 0.34 + 0.36 * s * sz, pick(0.34, 0.56), pick(0.31, 0.56)]
            f.add(_limb(P, rr, 5), k=0.3)
            if s > 0.4:
                n1 = _n(tan + W * 0.25)
                cuts.append(([P[0] + d * 0.35 + n1 * rr[0] * 0.95, P[1] + n1 * rr[1] * 0.95, P[2] + n1 * 0.36], [0.16 + 0.14 * s, 0.13 + 0.1 * s, 0.08]))
    if not config.FDM:
        for P, rr in cuts:
            f.sub(_limb(P, rr, 5), k=0.08)


def _mouth(f):
    """Opens the tube and gives it a flared outer lip and a smooth inner one."""
    pick = config.fdm_pick
    P = [_spiral(t)[0] + (V * -0.9 if t == 0 else 0) for t in (0, 0.35, 0.8, 1.2)]
    f.sub(_limb(P, [A0 - pick(0.75, 1.5), A0 - pick(0.9, 1.6), A0 - 1.2, 1.2], 5), k=0.1)
    n = 64
    for r, z, th in ((A0 + 0.12, -0.05, pick(0.48, 0.65)), (A0 - 0.45, -0.25, pick(0.38, 0.7))):
        ring = []
        for i in range(n + 1):
            a = 2 * math.pi * i / n
            q = r + (0.14 * abs(math.sin(4.5 * a)) if th > 0.4 else 0)
            ring.append(MOUTH + (U * math.cos(a) + W * math.sin(a)) * q - V * (z + 0.25 * math.cos(a)))
        f.add(_limb(ring, [th] * (n + 1), 2), k=0.12)


# ------------------------------------------------------------------ body
def _body(f):
    pick = config.fdm_pick
    T = TORSO
    # neck of the snail: out of the mouth, up into the chest
    root = [MOUTH + V * 1.5 + A([0.2, 0, -0.4]), MOUTH - V * 1.4 + A([-0.1, -0.6, 0.1]), A([0.35, -2.7, 10.6]), T.p((0, 0.1, -0.6))]
    f.add(_limb(root, [2.5, 2.4, 1.95, 2.1], 8), k=0.0)
    # foot spilling over the lip and down on to the rock
    f.add(_limb([MOUTH + A([0, -0.5, -0.9]), A([0.9, -2.4, 5.2]), A([0.7, -3.4, 3.6])], [2.3, 2.2, 1.9], 6), k=0.8)

    def frill(X, Y, Z):
        x, y = X - 0.6, (Y + 2.6) / 0.88
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        rim = 4.5 + 0.32 * np.sin(9 * a + 0.6 * np.sin(2 * a)) + 0.15 * np.sin(23 * a)
        u = np.clip(r / rim, 0, 1.2)
        top = 3.05 - 0.75 * np.clip(-Y - 5.4, 0, 3) + 2.7 * np.clip(1 - u, 0, 1) ** 1.4 + 0.34 * np.sin(9 * a + 0.6 * np.sin(2 * a)) * u ** 3 + pick(0.05, 0) * np.sin(27 * a) * u ** 2
        return smax((r - rim) * 0.8, (Z - top) * 0.7, 0.45)
    f.add(Func(frill, (-5.2, -7.8, 0.2), (6.4, 2.6, 6.4)), k=0.9)
    # chest
    f.add(T.ell((0, 0.2, 0.2), (2.45, 1.7, 2.1)), k=0.6)
    f.add(T.ell((0, 0.5, 1.35), (2.75, 1.15, 0.95)), k=0.5)
    f.add(_limb([T.p((0, 0.4, 1.4)), HEAD.p((0, 0.7, -0.7))], [1.75, 1.6]), k=0.5)
    for s in (-1, 1):
        f.add(T.ell((s * 1.12, -1.15, 0.75), (1.2, 0.62, 0.88), rot_matrix(0, s * 14, -s * 16)), k=0.22)  # chest
        f.add(_limb([T.p((s * 0.6, -0.6, 1.95)), HEAD.p((s * 0.9, 0.2, -1.0))], [0.42, 0.4]), k=0.2)  # neck cord
        f.add(T.ell((s * 1.3, 1.35, 0.8), (0.95, 0.5, 1.2), rot_matrix(0, -s * 16, s * 14)), k=0.25)  # shoulder blade
        f.sub(_limb([T.p((s * 0.25, -1.75, -0.12)), T.p((s * 1.2, -1.75, -0.2)), T.p((s * 2.2, -1.1, 0.35))], [0.08, 0.17, 0.08]), k=0.15)
        for i in range(pick(3, 0)):  # flank muscles
            f.add(T.ell((s * (2.0 - 0.12 * i), -0.75, -0.35 - 0.55 * i), (0.32, 0.62, 0.26), rot_matrix(-25, 0, -s * 40)), k=0.16)
    f.sub(_limb([T.p((0, -1.85, 1.5)), T.p((0, -1.8, 0.7)), T.p((0, -1.75, -0.1))], [0.1, 0.16, 0.12]), k=0.15)
    # belly rings down to the foot
    C = [T.p((0, -1.35, -0.75)), A([0.2, -4.15, 11.3]), A([0.45, -4.2, 9.9]), A([0.7, -4.0, 8.5]), A([0.8, -4.0, 7.1]), A([0.75, -4.5, 5.8])]
    for i, z in enumerate(np.linspace(0.02, 0.98, 9)):
        j = min(int(z * 5), 4)
        c = C[j] + (C[j + 1] - C[j]) * (z * 5 - j)
        p = f.surface_point(c + A([0, 2.6, 0]), (0, -1.0, 0), 6.0)
        if p is not None:
            f.add(Ellipsoid(p + A([0, 0.32, 0]), (1.55 - 0.02 * abs(i - 4) ** 2, 0.62, 0.44), rot_matrix(12, 0, 0)), k=0.1)


def _tubercles(f, rng):
    """Warty snail skin on the flanks, the shoulders and the back."""
    if config.FDM:
        return
    n = 0
    while n < 95:
        z = rng.uniform(4.8, 16.2)
        a = math.radians(rng.uniform(-62, 242))
        c = A([np.interp(z, (4, 10.6, 13.6, 17), (0.8, 0.35, -0.1, -0.3)), np.interp(z, (4, 10.6, 13.6, 17), (-1.8, -2.6, -2.1, -3.2)), z])
        p = f.surface_point(c, (math.cos(a), math.sin(a), rng.uniform(-0.2, 0.3)), 5.0)
        n += 1
        if p is not None:
            f.add(Sphere(p - _n(p - c) * 0.1, rng.uniform(0.2, 0.36)), k=0.1)


def _arm(f, s, sh, el, hd):
    pick = config.fdm_pick
    d, u = _n(hd - el), _n(el - sh)
    wr = hd - d * 0.9
    bend = _n(np.cross(np.cross(u, d), u))
    f.add(Ellipsoid(sh, (1.35, 1.3, 1.45)), k=0.55)
    f.add(_limb([sh + A([-s * 0.3, 0.2, 0.7]), HEAD.p((s * 0.7, 0.7, -0.9))], [0.75, 0.8]), k=0.6)  # neck muscle
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.15, 0.98, 0.78]), k=0.3)
    f.add(Ellipsoid(sh * 0.5 + el * 0.5 + bend * 0.35, (0.8, 0.8, 1.35), _axes(u)), k=0.2)  # biceps
    f.add(Ellipsoid(sh * 0.45 + el * 0.55 - bend * 0.35, (0.72, 0.72, 1.3), _axes(u)), k=0.2)
    f.add(_limb([el, el * 0.68 + wr * 0.32, wr], [0.8, 0.98, 0.62]), k=0.2)
    o = _n(u - d)  # spur of the elbow
    f.add(_limb([el - o * 0.2, el + o * 1.1, el + o * 1.9 - d * 0.5], [0.72, 0.5, pick(0.31, 0.56)], 6), k=0.25)
    for t in (0.35, 0.6, 0.82):  # tendons and warts of the forearm
        p = el + (wr - el) * t
        q = f.surface_point(p, -bend + A([0, -0.4 + t, 0]), 3.0)
        if q is not None:
            f.add(Sphere(q, 0.3), k=0.12)
    return wr


def _axes(d):
    d = _n(d)
    u = _n(np.cross(d, (0.31, 0.9, 0.2)))
    return np.stack([u, np.cross(d, u), d], 1)


def _claws(f, wr, up, palm):
    """Right hand flung open, four fingers and a thumb hooked into claws."""
    pick = config.fdm_pick
    up = _n(up)
    pn = _n(A(palm) - up * float(np.dot(palm, up)))
    x = np.cross(up, pn)
    H = Local(wr, np.stack([x, -pn, up], 1), 1.12)
    f.add(H.ell((0, 0, 1.0), (1.12, 0.6, 1.15)), k=0.2)
    f.add(H.ell((0.6, -0.4, 0.7), (0.5, 0.42, 0.7)), k=0.15)
    r = pick(0.37, 0.56)
    for i in range(4):
        x0 = -0.93 + 0.62 * i
        a = math.radians(-27 + 18 * i)
        L = (1.7, 2.1, 2.15, 1.8)[i]
        v = A([math.sin(a), 0, math.cos(a)])
        p0 = A([x0, 0, 1.75])
        k1, k2 = p0 + v * L * 0.5 + A([0, 0.28, 0]), p0 + v * L * 0.95 + A([0, -0.2, 0])
        f.add(_limb([H.p(p0 - v * 0.4), H.p(k1), H.p(k2)], [r * 1.1, r * 1.12, r], 5), k=0.05)
        f.add(Sphere(H.p(k1), r * 1.22), k=0.08)
        f.add(Sphere(H.p(k2), r * 1.18), k=0.05)
        f.add(_limb([H.p(k2 + v * 0.1), H.p(k2 + v * 0.75 + A([0, -0.3, 0])), H.p(k2 + v * 1.05 + A([0, -1.2, 0]))], [r * 0.95, pick(0.33, 0.56), pick(0.31, 0.56)], 6), k=0.02)
    T = [(0.6, -0.1, 0.4), (1.5, -0.35, 0.95), (1.9, -0.75, 1.65)]
    f.add(_limb([H.p(q) for q in T], [0.46, r * 1.2, r * 1.05], 5), k=0.1)
    f.add(_limb([H.p(T[2]), H.p((2.0, -1.2, 2.1)), H.p((1.75, -1.8, 2.3))], [r, pick(0.36, 0.56), pick(0.31, 0.56)], 5), k=0.04)


# ------------------------------------------------------------------ head
def _head(f):
    L, pick = HEAD, config.fdm_pick
    f.add(L.ell((0, 0.25, 0.35), (1.75, 1.75, 1.5)), k=0.4)
    f.add(L.ell((0, -0.75, 0.0), (1.55, 1.15, 1.0)), k=0.35)
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    # lower jaw dropped wide
    ad(_limb([L.p((-1.45, 0.0, -0.5)), L.p((-1.25, -1.0, -1.7)), L.p((0, -1.75, -2.15)), L.p((1.25, -1.0, -1.7)), L.p((1.45, 0.0, -0.5))], [0.62, 0.55, 0.62, 0.55, 0.62], 6), 0.3)
    ad(L.ell((0, -0.65, -1.7), (1.3, 1.25, 0.75)), 0.35)
    ad(L.ell((0, -1.6, -2.2), (0.6, 0.45, 0.45)), 0.25)  # chin
    cut(L.ell((0, -1.45, -0.98), (1.14, pick(1.35, 0.95), 0.8), rot_matrix(16, 0, 0)), 0.12)
    for s in (-1, 1):
        ad(L.ell((s * 1.32, -0.35, -0.95), (0.42, 0.85, 0.95), rot_matrix(20, 0, 0)), 0.3)  # cheek stretched by the roar
    # tongue
    ad(_limb([L.p((0, -0.3, -1.45)), L.p((0.05, -1.2, -1.35)), L.p((0.15, -2.1, -1.5)), L.p((0.3, -2.65, -2.15)), L.p((0.3, -2.6, -2.75))], [pick(0.5, 0.65), pick(0.46, 0.65), pick(0.42, 0.62), pick(0.36, 0.58), pick(0.31, 0.56)], 6), pick(0.06, 0.2))
    # snout: nose, flared nostrils, wrinkled bridge, upper lip
    ad(L.ell((0, -1.85, 0.12), (0.52, 0.46, 0.4)), 0.15)
    for s in (-1, 1):
        ad(L.ell((s * 0.46, -1.75, 0.0), (0.36, 0.34, 0.3)), 0.1)
        ad(_limb([L.p((0, -1.85, -0.28)), L.p((s * 0.75, -1.7, -0.22)), L.p((s * 1.35, -1.05, -0.45)), L.p((s * 1.5, -0.4, -0.75))], [0.26, 0.28, 0.27, 0.25], 6), 0.12)
        ad(L.ell((s * 1.3, -0.8, 0.15), (0.52, 0.5, 0.42)), 0.2)  # cheekbone
        ad(_limb([L.p((s * 0.1, -1.6, 0.62)), L.p((s * 0.75, -1.6, 0.85)), L.p((s * 1.5, -0.95, 1.2))], [0.32, 0.42, 0.3], 6), 0.14)  # brow
        if not config.FDM:
            cut(L.sphere((s * 0.4, -2.08, -0.05), 0.15), 0.05)
            cut(_limb([L.p((s * 0.62, -1.85, 0.25)), L.p((s * 1.15, -1.45, -0.05)), L.p((s * 1.5, -0.9, -0.3))], [0.07, 0.12, 0.07], 5), 0.08)
            for z in (0.42, 0.62):
                cut(_limb([L.p((0, -2.1, z)), L.p((s * 0.4, -2.0, z + 0.12))], [0.09, 0.06], 4), 0.06)
      
        st = [L.p((s * 0.75, -0.9, 1.1)), L.p((s * 1.05, -1.2, 2.0)), L.p((s * 1.25, -1.6, 2.75))]
        ad(_limb(st, [0.7, 0.52, 0.46], 7), 0.2)
        for t in pick((0.3, 0.52, 0.74), ()):
            q = st[0] * (1 - t) + st[2] * t + (st[1] - (st[0] + st[2]) / 2) * 4 * t * (1 - t) * 0.5
            ad(Torus(q, _n(st[2] - st[0]), (0.56 - 0.14 * t) * L.s, 0.1), 0.16)
        e = L.p((s * 1.3, -1.75, 3.1))
        E = Local(e, L.R @ rot_matrix(8, 0, s * 12), L.s)
        ad(E.sphere((0, 0, 0), 0.72), 0.12)
        ad(_limb([E.p((-0.6, -0.2, 0.36 + s * 0.2)), E.p((-0.36, -0.6, 0.47 + s * 0.12)), E.p((0.36, -0.6, 0.47 - s * 0.12)), E.p((0.6, -0.2, 0.36 - s * 0.2))], [0.24, 0.29, 0.29, 0.24], 6), pick(0.12, 0.25))  # angry lid
        cut(E.ell((0, -0.8, -0.08), (pick(0.19, 0.26), 0.36, pick(0.36, 0.38))), 0.04)
        # swept horn, ringed
        hp = [L.p(q) for q in ((s * 1.2, 0.2, 1.2), (s * 2.1, 0.5, 1.9), (s * 2.6, 0.9, 2.9), (s * 2.35, 1.0, 3.9))]
        ad(_limb(hp, [0.68, 0.55, 0.42, pick(0.31, 0.56)], 8), 0.15)
        for t in pick((0.12, 0.24, 0.36, 0.48), ()):
            i = t * 3
            j = int(i)
            q = hp[j] + (hp[j + 1] - hp[j]) * (i - j)
            ad(Torus(q, _n(hp[j + 1] - hp[j]), 0.6 - 0.16 * i, 0.15), 0.08)
        # ear fin of three rays
        for a in pick((-20, 8, 36), (-14, 34)):
            b = math.radians(a)
            ad(_limb([L.p((s * 1.45, 0.2, -0.1)), L.p((s * (1.5 + 0.9 * math.cos(b)), 0.5, -0.1 + 0.9 * math.sin(b))), L.p((s * (1.5 + 1.5 * math.cos(b)), 0.75, -0.1 + 1.6 * math.sin(b)))], [pick(0.42, 0.6), pick(0.34, 0.6), pick(0.31, 0.6)], 5), 0.2)
    # teeth: two big tusks from below, fangs above, small ones between
    tr = pick(0.24, 0.48)
    big = pick(1.0, 1.9)
    for x, y, ln, r in ((0.32, -1.78, 0.42, 0.26), (0.8, -1.6, 0.75, 0.29), (1.12, -1.15, 0.45, 0.26)):
        for s in (-1, 1):
            if config.FDM and ln < 0.7:
                continue
            ad(_limb([L.p((s * x, y + 0.1, -0.36)), L.p((s * x * 0.98, y + 0.02, -0.5 - ln))], [r * big, tr], 3), pick(0.04, 0.15))
    for x, y, ln, r in ((0.45, -1.72, 0.38, 0.26), (0.95, -1.5, 1.15, 0.34)):
        for s in (-1, 1):
            if config.FDM and ln < 0.7:
                continue
            ad(_limb([L.p((s * x, y, -1.8)), L.p((s * x * 1.2, y - 0.15, -1.75 + ln * 0.6)), L.p((s * x * 1.15, y - 0.02, -1.75 + ln))], [r * big, r * 0.95 * big, tr], 4), pick(0.05, 0.15))
    f.apply_ops(ops)
    # beard of feelers
    for i, x in enumerate(pick((-1.25, -0.75, -0.25, 0.3, 0.8, 1.25), (-1.0, 0.0, 1.0))):
        y = -1.55 + 0.45 * x * x
        n = (1.4, 2.0, 2.4, 2.2, 1.9, 1.4)[i] if not config.FDM else 1.5
        c = 0.35 * (-1) ** i
        f.add(_limb([L.p((x, y + 0.2, -2.25)), L.p((x + c * 0.5, y - 0.25, -2.4 - n * 0.4)), L.p((x - c * 0.3, y + 0.05, -2.4 - n * 0.75)), L.p((x + c, y - 0.2, -2.4 - n))], [pick(0.36, 0.6), pick(0.32, 0.58), pick(0.31, 0.56), pick(0.31, 0.56)], 6), k=0.08)


def _kelp(P, side, w, ruffle, half, ph=0.0):
    """Strap of kelp along the curve P, blade across `side`, with a ruffled edge."""
    P, side = A(P), _n(side)
    k = np.linspace(0, 1, len(P))
    C = CubicSpline(k, P)

    def fn(u, v):
        p, t = C(u), C(u, 1)
        t = t / np.linalg.norm(t, axis=-1, keepdims=True)
        n = np.cross(t, side)
        n = n / (np.linalg.norm(n, axis=-1, keepdims=True) + 1e-9)
        b = (v - 0.5) * 2
        ww = w * np.sin(math.pi * np.clip(0.18 + 0.8 * u, 0, 1)) ** 0.6
        q = p + side * (b * ww)[..., None] + n * (ruffle * np.abs(b) ** 1.5 * np.sin(15 * u + ph + 1.5 * np.sign(b)))[..., None]
        return q[..., 0], q[..., 1], q[..., 2]
    L = float(np.linalg.norm(np.diff(P, axis=0), axis=1).sum())
    return Sheet(fn, half, L * 1.2)


def _mane(f):
    """Kelp for hair: straps from the crown back over the nape and shoulders."""
    L, pick = HEAD, config.fdm_pick
    h = pick(0.37, 0.58)
    for i, (x, dx, dn, back, w) in enumerate(((-1.25, -1.5, 5.2, 1.5, 0.6), (-0.65, -0.6, 6.0, 2.0, 0.7), (0.0, 0.1, 5.4, 2.3, 0.75), (0.65, 0.8, 6.2, 2.0, 0.7), (1.25, 1.5, 5.0, 1.5, 0.6))):
        p = [L.p((x * 0.6, -0.4, 1.75)), L.p((x, 0.9, 1.75)), L.p((x + dx * 0.3, 1.9, 0.5)), L.p((x + dx * 0.7, 1.7 + 0.3 * back, -1.4)), L.p((x + dx, 1.4 + 0.5 * back, -1.0 - dn * 0.4))]
        f.add(_kelp(p, L.R[:, 0], w, 0.2, h, i * 1.3), k=0.1)
        f.add(_limb(p, [pick(0.36, 0.56)] * 5, 5), k=0.1)


def _face(f):
    """The disguise: a hollow woman's face with closed eyes, hanging by its wet hair."""
    pick = config.fdm_pick
    M = FACE
    f.add(M.ell((0, 0.35, 0), (1.5, 1.0, 1.95)), k=0.0)
    f.add(M.ell((0, -0.1, -0.95), (0.95, 0.75, 0.95)), k=0.35)
    f.sub(M.ell((0, 1.35, -0.1), (1.1, 1.2, 1.5)), k=0.1)  # hollow behind
    ops = [("add", _limb([M.p((0, -0.55, 0.45)), M.p((0, -0.85, -0.12)), M.p((0, -0.95, -0.35))], [0.16, 0.2, 0.25], 5), 0.12)]
    for s in (-1, 1):
        ops += [("sub", M.ell((s * 0.62, -0.72, 0.28), (0.46, 0.2, 0.28)), 0.15),
                ("add", M.ell((s * 0.62, -0.42, 0.24), (0.4, 0.28, 0.24)), 0.05),
                ("add", _limb([M.p((s * 0.24, -0.68, 0.72)), M.p((s * 0.65, -0.62, 0.86)), M.p((s * 1.05, -0.4, 0.7))], [0.12, 0.13, 0.1], 5), 0.08)]
        if not config.FDM:
            ops.append(("sub", _limb([M.p((s * 0.26, -0.66, 0.16)), M.p((s * 0.62, -0.74, 0.04)), M.p((s * 1.0, -0.56, 0.16))], [0.05, 0.07, 0.05], 5), 0.03))
    ops += [("add", M.ell((0, -0.78, -0.92), (0.42, 0.24, 0.26)), 0.08)]
    f.apply_ops(ops)
    if not config.FDM:
        f.sub(_limb([M.p((-0.4, -0.86, -0.88)), M.p((0, -1.04, -0.93)), M.p((0.4, -0.86, -0.88))], [0.05, 0.08, 0.05], 4), k=0.03)
    # hair: gathered in the fist, parted over the brow, hanging in wet locks
    top = HAND_L
    r = pick(0.36, 0.56)
    for i, (x, y, z1, w) in enumerate(((-1.0, -0.35, -3.4, 0.5), (1.0, -0.35, -3.9, 0.5), (-1.35, 0.25, -4.6, 0.5), (1.35, 0.25, -5.0, 0.5), (-0.75, 0.9, -4.0, 0.5), (0.75, 0.9, -4.4, 0.5), (0, 1.1, -5.2, 0.5))):
        s = np.sign(x)
        P = [top + A([0.12 * s, 0, 0.7]), top + A([0.2 * s, 0.1, -0.8]), M.p((x * 0.75, y, 1.65)), M.p((x * 1.35 + 0.05 * s, y + 0.25, 0.3)), M.p((x * 1.2, y + 0.3, -1.6)), M.p((x * 1.3, y + 0.2 + 0.2 * math.sin(i), z1 * 0.75)), M.p((x * 1.05, y + 0.1, z1))]
        if config.FDM and i in (4, 5):
            continue
        f.add(_limb(P, [r, r, w, w, w * 0.95, r * 1.05, pick(0.31, 0.56)], 6), k=0.08)
    for i in range(5):  # the bunch above the fist
        a = i * 1.257
        f.add(_limb([top, top + A([0.25 * math.cos(a), 0.25 * math.sin(a), 0.9]), top + A([1.1 * math.cos(a), 0.9 * math.sin(a), 1.15 + 0.2 * math.sin(3 * a)]), top + A([1.6 * math.cos(a), 1.3 * math.sin(a), 0.5])], [0.4, r, r, pick(0.31, 0.56)], 5), k=0.06)


# ------------------------------------------------------------------ the sea rock and the wreck
def _sea(f, R, seed):
    """Swell running in from the front left, its crests breaking round the rock."""
    pick = config.fdm_pick
    n1, n2 = Noise3(3.2, seed), Noise3(0.9, seed + 1)

    def fn(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        a = np.arctan2(Y - 0.5, X)
        q = np.clip((R - 0.25 - r) / 0.9, 0, 1)
        n = n1(X, Y, 0 * Z)
        w = ((r + 0.9 * n + 0.5 * np.sin(3 * a)) / 2.1) % 1.0
        crest = w ** 2.2 * np.clip((1 - w) / 0.16, 0, 1)
        h = 0.3 + 0.75 * crest + 0.12 * n + pick(0.05, 0) * np.sin(14 * w + 4 * n2(X, Y, 0 * Z)) * (1 - w)
        return (Z - 0.05 - h * q) * 0.65
    f.add(Func(fn, (-R, -R, -0.7), (R, R, 1.6)), k=0.0)


def _foam(f):
    """Breakers curling over where the swell meets the rock."""
    half = config.fdm_pick(0.4, 0.6)
    for a0, r0, h, w in ((192, 10.2, 3.6, 22), (150, 10.1, 2.7, 20), (17, 10.3, 3.0, 22), (62, 10.3, 2.5, 18), (112, 10.4, 2.9, 22)):
        def fn(u, v, a0=a0, r0=r0, h=h, w=w):
            b = (v - 0.5) * 2
            a = np.radians(a0 + w * b * (1 - 0.25 * u))
            k = (1 - 0.75 * np.abs(b) ** 2.2) * (1 + 0.13 * np.sin(8 * b + a0) * u)
            t = u * 3.5  # climbs, then rolls over toward the rock
            c = h * 0.36 * k
            z = np.where(t < 1.6, -0.4 + (h * 0.62 * k + 0.4) * t / 1.6, h * 0.62 * k + c * np.sin(np.clip(t - 1.6, 0, 3)))
            y = np.where(t < 1.6, 0.35 * (1.6 - t), -c * (1 - np.cos(np.clip(t - 1.6, 0, 3))))
            r = r0 + y + 0.1 * np.sin(13 * b)
            return r * np.cos(a), r * np.sin(a), z
        f.add(Sheet(fn, half, 11.0), k=0.35)
        for j in range(6):  # spume at its foot
            t = math.radians(a0 + w * (j - 2.5) / 2.6)
            f.add(Sphere((r0 + 0.25 * (-1) ** j) * A([math.cos(t), math.sin(t), 0]) + A([0, 0, 0.6]), 0.55 + 0.1 * math.sin(3 * j + a0)), k=0.15)


def _at(f, x, y):
    p = f.surface_point(A([x, y, -0.5]), (0, 0, 1.0), 9.0)
    return p if p is not None else A([x, y, 0.3])


def _hat(f):
    """The rower's conical straw hat, washed up on the rock."""
    pick = config.fdm_pick
    H = Local((-6.6, -5.6, 2.15), rot_matrix(24, -16, 0))
    R = 2.7

    def fn(X, Y, Z):
        q = (X - H.c[0], Y - H.c[1], Z - H.c[2])
        x, y, z = (sum(H.R[j, i] * q[j] for j in range(3)) for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        top = 1.5 - 1.5 * (r / R) ** 0.92 + pick(0.07, 0) * np.sin(r * 11) + pick(0.05, 0) * np.sin(24 * a) * np.clip(r, 0, 1)
        return smax(np.maximum(z - top, -z - pick(0.7, 1.15)) * 0.8, r - R - 0.08 * np.sin(17 * a), 0.12)
    f.add(Func(fn, H.c - 3.3, H.c + 3.3), k=0.08)
    f.add(H.sphere((0, 0, 1.45), 0.42), k=0.1)


def _oar(f):
    """An oar snapped in two: the blade end jammed upright in the rock, the loom afloat."""
    pick = config.fdm_pick
    r = config.r_haft(0.46)
    a, b = A([8.6, -4.0, 0.0]), A([9.4, -1.2, 9.6])
    d = _n(b - a)
    e = a + d * 5.2
    f.add(Cone(a, e, r, r), k=0.08)
    K = Local(e + d * 2.0, np.stack([_n(np.cross(d, (0.45, 1, 0))), np.cross(d, _n(np.cross(d, (0.45, 1, 0)))), d], 1))

    def blade(X, Y, Z):
        q = (X - K.c[0], Y - K.c[1], Z - K.c[2])
        x, y, z = (sum(K.R[j, i] * q[j] for j in range(3)) for i in range(3))
        hw = 1.0 * np.clip((z + 2.9) / 1.6, 0.3, 1) ** 0.7
        end = z - (2.1 - 0.5 * np.abs(np.sin(2.6 * x + 0.7)) - 0.35 * x)
        half = pick(0.38, 0.6) + 0.12 * np.exp(-(x / 0.25) ** 2) - pick(0.05, 0) * np.abs(np.sin(7 * x + 0.5 * np.sin(z)))
        return smax(smax(np.abs(x) - hw, np.maximum(end, -z - 2.2), 0.1), np.abs(y) - half, 0.12) * 0.8
    f.add(Func(blade, K.c - 2.9, K.c + 2.9), k=0.1)
    # the other half with its splintered end
    a, b = A([-1.6, -10.6, 0.75]), A([5.6, -8.7, 1.15])
    d = _n(b - a)
    f.add(Cone(a, b, r, r), k=0.05)
    f.add(Cone(b - d * 0.3, b + d * 0.35, r * 1.3, r * 1.3), k=0.1)  # grip
    for q, l in ((A([0, 0.2, 0.15]), 1.0), (A([0, -0.2, 0.05]), 0.7), (A([0, 0, -0.15]), 1.3)):
        f.add(_limb([a + d * 0.3 + q, a + q * 1.3 - d * l], [0.33, pick(0.31, 0.56)], 3), k=0.04)


def _operculum(f):
    """Her front door: a thick limy disc with a spiral, propped against the rock."""
    c = A([3.3, -8.4, 2.35])
    n = _n(A([0.18, -0.85, 0.62]))
    u = _n(np.cross((0, 0, 1.0), n))
    v = np.cross(n, u)
    f.add(Ellipsoid(c, (2.0, 1.9, 0.62), np.stack([u, v, n], 1)), k=0.05)
    P = []
    for t in np.linspace(0.3, 4.6 * math.pi, 60):
        r = 0.12 * t
        P.append(c + (u * math.cos(t) + v * math.sin(t)) * r + n * (0.62 * math.sqrt(max(1 - (r / 1.95) ** 2, 0.02)) + 0.02))
    f.add(_limb(P, [0.2, 0.24, 0.26], 2), k=0.08)


def _shore(f, rng):
    """Life on the rock: barnacles, limpets, a starfish and straps of kelp."""
    pick = config.fdm_pick
    for x, y in ((-6.9, 0.2), (-7.6, -0.9), (-6.3, -1.3), (-7.4, 1.4), (6.2, 5.6), (7.2, 5.2), (6.8, 6.6), (6.7, -6.0), (7.4, -5.4), (-1.6, -7.6), (-2.6, -7.8), (-0.6, -7.9)):
        p = _at(f, x, y)
        s = rng.uniform(0.62, 0.85)
        f.add(Cone(p - A([0, 0, 0.3]), p + A([0, 0, 0.55 * s]), 0.95 * s, 0.62 * s), k=0.06)
        for j in range(pick(6, 0)):
            a = j * math.pi / 3 + x
            o = A([math.cos(a), math.sin(a), 0])
            f.add(_limb([p + o * 0.95 * s, p + o * 0.52 * s + A([0, 0, 0.72 * s])], [0.28, 0.26], 3), k=0.1)
        if not config.FDM:
            f.sub(Cone(p + A([0, 0, 0.62 * s]), p + A([0, 0, 1.6 * s]), 0.2 * s, 0.45 * s), k=0.05)
    for x, y, s in ((7.6, 0.8, 1.0), (-4.6, 7.8, 1.1), (1.8, 9.0, 0.95)):
        p = _at(f, x, y)
        f.add(Cone(p - A([0, 0, 0.35]), p + A([0.15, 0, 0.7 * s]), 1.15 * s, 0.24), k=0.06)
        for j in range(pick(8, 0)):
            a = j * math.pi / 4
            o = A([math.cos(a), math.sin(a), 0])
            f.add(_limb([p + o * 1.05 * s - A([0, 0, 0.1]), p + o * 0.3 + A([0.12, 0, 0.72 * s])], [0.3, 0.24], 3), k=0.12)
    c = _at(f, 6.4, -2.6) + A([0, 0, 0.1])  # starfish
    for j in range(5):
        a = j * 2 * math.pi / 5 + 0.3
        o = A([math.cos(a), math.sin(a), 0])
        q = _at(f, *(c + o * 1.75)[:2])
        f.add(_limb([c + A([0, 0, 0.12]), (c + q) / 2 + A([0, 0, 0.2]), q + A([0, 0, 0.05])], [0.6, 0.48, pick(0.32, 0.56)], 5), k=0.12)
    h = pick(0.37, 0.58)
    for i, (P, w) in enumerate((([(-8.8, 3.2), (-7.4, 4.6), (-5.6, 5.4), (-4.6, 7.0)], 0.75), ([(4.4, 8.6), (5.4, 7.6), (7.6, 7.2), (8.9, 5.4)], 0.8), ([(-3.4, -5.6), (-3.9, -7.0), (-3.3, -8.6), (-4.4, -10.0)], 0.7), ([(-1.5, 9.8), (-0.6, 8.4), (0.4, 7.4), (0.2, 6.2)], 0.75))):
        Q = [_at(f, x, y) + A([0, 0, 0.12 + 0.3 * (j % 2)]) for j, (x, y) in enumerate(P)]
        t = Q[-1] - Q[0]
        f.add(_kelp(Q, np.cross((0, 0, 1.0), t), w, 0.24, h, i), k=0.08)
        f.add(_limb(Q, [pick(0.38, 0.56)] * 4, 5), k=0.1)


def build(seed=7711):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 25.5), config.vox(0.085))
    # ---- sea, rock and wreck
    g = Field((-R, -R, -0.7), (R, R, 11.5), f.h)
    _sea(g, R_top, seed)
    g.add(_rock((0.2, 0.6, 0.4), (8.4, 7.6, 1.5), seed + 1, 18), k=0.08)
    g.add(_rock((0.4, -2.0, 0.6), (6.2, 5.2, 2.2), seed + 2, 16), k=0.08)
    g.add(_rock((-1.6, 4.4, 0.6), (6.6, 4.8, 3.6), seed + 3, 16), k=0.08)
    g.add(_rock((-7.2, 1.0, 0.3), (2.6, 3.2, 2.2), seed + 4, 12), k=0.08)
    g.add(_rock((7.2, -4.2, 0.2), (2.4, 2.4, 1.5), seed + 5, 12), k=0.08)
    g.add(_rock((6.8, 5.6, 0.3), (2.8, 2.6, 2.1), seed + 6, 12), k=0.08)
    _foam(g)
    _shore(g, rng)
    _operculum(g)
    _hat(g)
    _oar(g)
    # ---- shell and demon
    _shell(f)
    _spines(f)
    _mouth(f)
    b = Field((-R, -R, -0.7), (R, R, 25.5), f.h)
    _body(b)
    T = TORSO
    wr = _arm(b, -1, T.p((-2.6, 0.25, 1.15)), ELB_R, HAND_R)
    _arm(b, 1, T.p((2.6, 0.25, 1.15)), ELB_L, HAND_L)
    _tubercles(b, rng)
    _head(b)
    _mane(b)
    _claws(b, wr, _n(HAND_R - ELB_R) + A([-0.05, -0.1, 0.5]), A([0.45, -1.0, -0.1]))
    _face(b)
    _fist(b, HAND_L, (0.05, 0.05, 1.0), HAND_L * A([-0.4, 0, 0]) + A([0, 2.6, 0]), config.fdm_pick(0.5, 0.55), 1)
    f.d = -smax(-f.d, -b.d, 0.1)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.3, 1.85))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:], [tuple(round(v, 1) for v in p.bounding_box()) for p in parts if p.volume() < 300][:8])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the head above the base top (eye stalks, horns, shell and the raised hand excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sazae_oni.py",
#  "items": [
#   {"id": "detail:sazae_oni", "name": "Sazae-oni", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.1, "preview": "dnd-minis/previews/detail/sazae_oni.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["broken oar", "clawed arms", "eye stalks", "fanged mouth", "horns", "kelp mane", "operculum", "spines", "straw hat", "turban shell"],
#     "gear": ["woman's face"],
#     "origin": ["japanese"],
#     "pose": ["rearing out of its shell on a sea rock, claws raised, holding up the face it wore"],
#     "race": ["sazae-oni"],
#     "role": ["deceiver"]}}
#  ]}
# ///
