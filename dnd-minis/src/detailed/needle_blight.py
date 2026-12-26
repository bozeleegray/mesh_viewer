"""Needle Blight, Medium, 25 mm base: a dead fir that hunts, caught in the middle of a volley.

Detail pass, sculpted from scratch:
- Pose: one root-foot up on a fallen trunk, the other dug in behind, its body wound up. The left arm is cocked back over
  the shoulder with a handful of needles, the right claw reaches out along the throw, the head is thrust forward, howling.
- Body: twisted fir wood (`twig_blight.Bark`): furrowed bark that runs along every limb, knotholes, snapped branch stubs,
  sinewy side strands on the trunk, long twig claws and gripping root toes.
- Needles: real fir boughs (`_bough`): a stem with rows of stiff needles raked toward its tip. They lie in tiers down its
  hunched back like hackles, hang from both arms as ragged sleeves and stand up as a crest. Fir cones hang among them.
- Face: a splintered mask with beads of resin for eyes deep in slanted hollows, heavy brows that fork into twigs, a snapped twig for a nose, a maw of splinters and a
  beard of needles.
- Base: forest floor with needle litter, a rotten trunk with a splintered end, year rings and bracket fungus, toadstools, a fallen cone, and the round
  shield of the last traveller, dug into the ground and shot full of needles.
In FDM the needles are thicker, fewer and further apart, the hands have three fingers, and the litter is left out.

Engraved HP 11 (Needle Blight, Monster Manual 2014).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.twig_blight import Bark
from detailed.undead import spline
from detailed.yokai_kit import finish, ground, lay, new_field

META = {"name": "Needle Blight", "diam": 25.0, "size": "M", "height": 22.0, "color": (166, 150, 116)}
TAGS = {"category": "monster", "race": "needle blight", "creature_type": "plant", "role": "skirmisher",
        "weapons": ["claws", "needles"], "gear": [], "armor": "none",
        "features": ["needles", "fir boughs", "fir cones", "bark", "resin eyes", "root feet"],
        "pose": "one foot on a fallen trunk, arm cocked back to hurl needles"}
HEAD_TOP = None


def A(*v):
    return np.array(v, float)


UP = A(0, 0, 1)
PEL, WAIST, CHEST, HUMP = A(0.7, 1.7, 10.4), A(0.9, 1.3, 12.8), A(0.3, -0.1, 15.6), A(0.0, -0.6, 17.8)
HD = Local((-0.9, -4.3, 18.7), rot_matrix(-9, -7, -13), 1.2)
SH = {-1: A(-2.9, -1.5, 16.9), 1: A(3.2, -0.1, 17.3)}
ARM = {-1: (SH[-1], A(-6.2, -1.9, 14.2), A(-5.7, -5.2, 15.5)), 1: (SH[1], A(7.1, 1.9, 18.0), A(7.3, 0.4, 22.9))}
LEG = {-1: (A(-0.6, 1.1, 10.2), A(-3.9, -2.9, 9.6), A(-4.0, -3.7, 5.0)), 1: (A(1.8, 2.0, 10.0), A(4.3, 1.9, 6.2), A(4.5, 5.9, 1.5))}
LOG = (A(-9.3, -2.2, 1.6), A(0.6, -6.6, 1.4), 2.15)  # fallen trunk: ends, radius


def _pt():
    """Radius at the point of a needle or claw."""
    return config.fdm_pick(0.32, 0.55)


def _needle(f, p, d, L, r=0.36):
    f.add(Cone(p, p + _n(d) * L, config.fdm_pick(r, 0.64), config.fdm_pick(0.32, 0.5)), k=0.12)


def _bough(f, pts, up, L=2.3, r=0.42, rows=3, step=0.86, rake=0.62, droop=0.0):
    """Fir bough through pts: a stem and rows of needles raked toward its tip, two at the sides and one along the top
    (`up`), the longest a third of the way along. droop: how far the side needles hang."""
    Q = np.array(spline([np.asarray(p, float) for p in pts], 14))
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    f.add(_limb(pts, [config.fdm_pick(r, 0.62), config.fdm_pick(r * 0.85, 0.6), config.fdm_pick(0.31, 0.58)], 5), k=0.12)
    step = step * config.fdm_pick(1.0, 1.9)
    n = max(2, int(s[-1] / step))
    at = lambda t: A(*[np.interp(t, s, Q[:, i]) for i in range(3)])  # noqa: E731
    for i in range(1, n + 1):
        t = s[-1] * i / n
        p, T = at(t), _n(at(min(t + 0.05, s[-1])) - at(max(t - 0.15, 0)))
        U = _n(up - T * (up @ T))
        S = np.cross(T, U)
        u = t / s[-1]
        l = L * (0.62 + 0.38 * math.sin(math.pi * min(1, 0.25 + 0.85 * u))) * (1 - 0.3 * u)
        for sg in (-1, 1):
            _needle(f, p + T * 0.2 * sg, T * rake + S * sg * 0.85 + U * (0.12 - droop), l)
        if rows > 2 and i % 2 == 0:
            _needle(f, p, T * rake + U * 0.6, l * 0.8)
    _needle(f, at(s[-1]), T, L * 0.6)


def _fir_cone(f, c, d, L=2.6, w=0.85):
    """Fir cone hanging from c along d: a spindle of scales in a spiral."""
    u, v, d = frame(d)
    f.add(Ellipsoid(c + d * L * 0.5, (w * 0.82, w * 0.82, L * 0.52), np.stack([u, v, d], 1)), k=0.1)
    n = config.fdm_pick(26, 12)
    for i in range(n):
        t = (i + 0.5) / n
        a = 2.39996 * i
        o = u * math.cos(a) + v * math.sin(a)
        q = w * 0.92 * math.sqrt(max(0.0, 1 - (2 * t - 0.92) ** 2 * 0.85))
        M = np.stack([np.cross(d, o), d, o], 1)
        f.add(Ellipsoid(c + d * L * t + o * (q - 0.16), (0.42, 0.42, 0.26), M @ rot_matrix(28, 0, 0)), k=0.04)


def _stub(f, p, d, L, r, seed=0):
    """Snapped branch stub with a hollow break."""
    d = _n(d)
    f.add(_limb([p - d * 0.4, p + d * L], [r * 1.35, r], 3), k=0.25)
    if not config.FDM:
        f.sub(Sphere(p + d * (L + r * 0.95), r * 0.62), k=0.08)


# ------------------------------------------------------------------ the body
def _wood(f, seed):
    B = lambda pts, rs, i, k=0.35, **kw: f.add(Bark(pts, rs, seed + 7 * i, **kw), k=k)  # noqa: E731
    B([PEL - UP * 0.9, PEL, WAIST, CHEST, HUMP], [1.5, 1.95, 1.5, 2.35, 2.0], 0, 0.3, n=11, twist=0.2, amp=0.24, knots=((0.62, 1.2, 0.8),))
    B([HUMP - A(0.1, -0.5, 1.2), HUMP + A(-0.3, -1.3, 0.6), HD.p((0, 0.9, -0.6))], [1.9, 1.6, 1.25], 1, 0.6, n=9, amp=0.2)
    # sinews: roots that wind up the trunk from the hips to the shoulders
    for i, (a0, a1, r) in enumerate(((-150, -20, 0.52), (-95, 60, 0.45), (-30, 120, 0.5), (60, 200, 0.5), (150, 280, 0.46))):
        pts = []
        for t in np.linspace(0, 1, 6):
            o = PEL * (1 - t) + HUMP * t if t in (0, 1) else A(*[np.interp(t, (0, 0.33, 0.7, 1), [q[j] for q in (PEL, WAIST, CHEST, HUMP)]) for j in range(3)])
            a = math.radians(a0 + (a1 - a0) * t)
            p = f.surface_point(o, A(math.cos(a), math.sin(a), 0), 5.0)
            pts.append(o if p is None else p - A(math.cos(a), math.sin(a), 0) * 0.12)
        f.add(_limb(pts, [r * 1.2, r, r * 0.9, r * 1.1], 5), k=0.1)
    for sx in (-1, 1):
        sh, el, wr = ARM[sx]
        B([CHEST * 0.4 + HUMP * 0.6, sh, sh * 0.5 + el * 0.5 + A(0, 0, 0.35), el], [1.5, 1.35, 0.95, 0.9], 3 + sx, 0.6, n=7, amp=0.2)
        B([el - _n(wr - el) * 0.4, el * 0.55 + wr * 0.45 + A(0.25 * sx, 0.3, 0), wr], [0.98, 0.9, 0.68], 7 + sx, 0.25, n=6, amp=0.18)
        hp, kn, an = LEG[sx]
        B([hp, hp * 0.5 + kn * 0.5 + A(0.2 * sx, 0, 0.4), kn], [1.6, 1.3, 1.05], 11 + sx, 0.6, n=8, amp=0.22, knots=((0.62, 0.4, 0.6),))
        B([kn + _n(kn - an) * 0.3, kn * 0.5 + an * 0.5 + A(0.1 * sx, 0.45, 0), an], [1.12, 0.95, 0.8], 15 + sx, 0.25, n=7, amp=0.2)
    _stub(f, ARM[1][1] + A(0.4, 0.4, -0.3), A(0.7, 0.5, -0.6), 1.0, 0.45)
    _stub(f, ARM[-1][1] + A(-0.5, 0.2, 0), A(-0.8, 0.6, -0.1), 1.0, 0.45)
    _stub(f, LEG[-1][1] + A(-0.2, -0.6, 0.3), A(-0.4, -0.8, 0.5), 0.9, 0.5)
    _stub(f, LEG[1][1] + A(0.6, -0.4, 0.2), A(0.8, -0.6, 0.35), 0.9, 0.48)


def _feet(f, seed):
    """Root toes: gripping over the fallen trunk in front, splayed and dug in behind."""
    an = LEG[-1][2]
    a, b, r = LOG
    ax = _n(b - a)
    out = _n(np.cross(ax, UP))
    out = out if out[1] < 0 else -out
    o = a + ax * ((an - a) @ ax)
    ring = lambda t, s, e: o + ax * s + (out * math.sin(math.radians(t)) + UP * math.cos(math.radians(t))) * (r + e)  # noqa: E731
    tip = config.fdm_pick(0.33, 0.58)
    for s0, s1, t1 in ((-0.55, -2.1, 78), (-0.15, -0.6, 100), (0.2, 0.9, 98), (0.6, 2.4, 74)):
        f.add(_limb([an + A(0, 0, 0.2), ring(16, s0, 0.45), ring(t1 * 0.55, (s0 + s1) / 2, 0.42), ring(t1, s1, 0.05)], [0.72, 0.62, 0.5, tip], 5), k=0.15)
    for s1 in (-0.9, 1.1):
        f.add(_limb([an, ring(-25, s1 * 0.5, 0.35), ring(-68, s1, 0.05)], [0.7, 0.55, tip], 5), k=0.15)
    an = LEG[1][2]
    for i, (t, L) in enumerate(((-150, 3.0), (-108, 3.6), (-62, 3.4), (-15, 3.0), (60, 2.6), (128, 2.7))):
        d = A(math.cos(math.radians(t)), math.sin(math.radians(t)), 0)
        s = np.cross(UP, d) * (0.4 if i % 2 else -0.4)
        q = A(an[0], an[1], 0)
        f.add(_limb([an + UP * 0.5, q + d * 1.0 + UP * 0.95, q + d * L * 0.65 + s + UP * 0.5, q + d * L + UP * 0.05], [0.8, 0.68, 0.52, tip], 5), k=0.18)


def _claw(f, wr, fw, palm, spread, curl, L):
    """Four long jointed twigs and a thumb; palm: the way the hand closes."""
    fw = _n(fw)
    palm = _n(palm - fw * (palm @ fw))
    s = np.cross(fw, palm)
    o = wr + fw * 0.7
    f.add(Ellipsoid(o, (1.0, 0.62, 1.05), np.stack([s, palm, fw], 1)), k=0.3)
    q = config.fdm_pick(0.4, 0.6)
    ends = []
    for i in range(config.fdm_pick(4, 3)):
        t = (i - config.fdm_pick(1.5, 1.0)) * config.fdm_pick(1.0, 1.4)
        d = _n(fw + s * t * spread)
        a = o + s * t * 0.5 + fw * 0.3
        b = a + d * L * 0.42 - palm * 0.12
        c = b + _n(d + palm * curl * 0.7) * L * 0.36
        e = c + _n(d * 0.6 + palm * curl * 1.5) * L * 0.36
        f.add(_limb([a, b], [q * 1.1, q], 2), k=0.1)
        f.add(Sphere(b, q * 1.2), k=0.06)
        f.add(_limb([b, c], [q, q * 0.9], 2), k=0.05)
        f.add(Sphere(c, q * 1.08), k=0.05)
        f.add(Cone(c, e, q * 0.9, _pt()), k=0.05)
        ends.append(e)
    d = _n(fw * 0.5 - s * 0.9 + palm * 0.5)
    a = o - s * 0.6
    b = a + d * L * 0.4
    f.add(_limb([a, b], [q * 1.15, q], 2), k=0.12)
    f.add(Sphere(b, q * 1.15), k=0.05)
    f.add(Cone(b, b + _n(d + fw * 0.9 + palm * 0.7) * L * 0.42, q, _pt()), k=0.05)
    return o, s, palm


def _mantle(f, rng):
    """Tiers of boughs down the hunched back, the lowest first so that each tier lies over the next."""
    axis = [(0.0, HUMP + A(-0.2, -0.3, 0.2)), (0.33, CHEST + A(0, 0.3, 0.8)), (0.66, CHEST * 0.5 + WAIST * 0.5), (1.0, WAIST - UP * 0.6)]
    at = lambda t: A(*[np.interp(t, [q[0] for q in axis], [q[1][i] for q in axis]) for i in range(3)])  # noqa: E731
    tiers = config.fdm_pick(((1.0, 5, 62, 4.6), (0.7, 6, 82, 5.0), (0.38, 6, 98, 5.2), (0.08, 6, 104, 4.8)),
                            ((1.0, 3, 50, 4.6), (0.6, 4, 80, 5.0), (0.1, 4, 95, 4.8)))
    for t, n, wide, L in tiers:
        o = at(t)
        for i in range(n):
            a = math.radians(90 + (i - (n - 1) / 2) * 2 * wide / (n - 1) * 0.92 + rng.uniform(-5, 5))
            d = A(math.cos(a), math.sin(a), 0)
            p = f.surface_point(o, _n(d + UP * 0.15), 3.6)
            if p is None:
                p = o + d * 1.8
            p = p if np.linalg.norm(p - o) < 3.0 else o + d * 2.2
            l = L * rng.uniform(0.88, 1.1)
            lift = 0.75 + rng.uniform(-0.1, 0.15)
            pts = [p - d * 0.7 + UP * 0.2, p + d * l * 0.3 + UP * l * 0.10 * lift, p + d * l * 0.62 - UP * l * 0.16, p + d * l * 0.85 - UP * l * 0.42]
            _bough(f, pts, _n(UP * 0.8 + d * 0.5), L=2.35, r=0.42, droop=0.05)


def _sleeve(f, a, b, n, L, rng, lean):
    """Boughs hanging from the limb a-b."""
    for i in range(n):
        t = (i + 0.5) / n
        p = a * (1 - t) + b * t
        d = _n(-UP + lean * (0.6 + 0.3 * (i % 2)) + rng.normal(0, 0.12, 3))
        l = L * rng.uniform(0.85, 1.1)
        o = _n(lean - UP * (lean @ UP))
        _bough(f, [p, p + d * l * 0.5 + o * 0.5, p + d * l], o, L=1.9, r=0.4, droop=0.0)


def _head(f, rng, seed):
    L = HD
    lim = lambda pts, rs, n=5: _limb([L.p(p) for p in pts], [r * L.s for r in rs], n)  # noqa: E731
    f.add(Bark([L.p(p) for p in ((0, 1.0, -0.9), (0, 0.1, 0.0), (0, 0.2, 1.3), (0.15, 0.6, 2.4))], [1.45, 1.7, 1.55, 0.9], seed + 40, n=10, amp=0.17, twist=0.05), k=0.35)
    f.add(L.ell((0, -0.75, -1.0), (1.2, 1.15, 1.35)), k=0.4)
    f.add(L.ell((0, -0.75, -2.05), (0.95, 0.95, 0.6)), k=0.3)  # jaw
    for sx in (-1, 1):
        f.add(lim([(sx * 1.45, -0.6, 0.0), (sx * 1.3, -1.15, -0.75), (sx * 1.02, -1.3, -1.75), (sx * 0.4, -1.5, -2.45)], [0.42, 0.42, 0.42, 0.44]), k=0.12)  # cheek and jaw strands
        f.add(lim([(sx * 0.1, -1.75, 0.34), (sx * 0.72, -1.78, 0.8), (sx * 1.45, -1.05, 1.15), (sx * 2.15, -0.5, 1.6), (sx * 2.5, -0.2, 2.6)], [0.38, 0.46, 0.42, 0.36, config.fdm_pick(0.3, 0.52)]), k=0.08)  # brow, growing out into a twig
        f.add(lim([(sx * 0.3, -1.55, -0.56), (sx * 0.85, -1.45, -0.62), (sx * 1.4, -0.9, -0.1)], [0.25, 0.28, 0.25]), k=0.06)
        f.sub(L.ell((sx * 0.7, -1.95, 0.06), (0.58, 1.05, 0.4), rot_matrix(0, -sx * 28, 0)), k=0.05)  # slanted hollows with a bead of resin glinting in each
        f.add(L.sphere((sx * 0.68, -1.26, 0.02), config.fdm_pick(0.3, 0.36)), k=0.02)
        f.add(lim([(sx * 2.0, -0.6, 1.45), (sx * 2.7, -0.5, 1.6), (sx * 3.3, -0.3, 1.4)], [0.36, 0.34, config.fdm_pick(0.29, 0.52)]), k=0.06)
    # maw
    f.sub(L.ell((0, -2.0, -1.58), (0.92, 1.25, 0.74)), k=0.08)
    f.add(lim([(0, -1.5, 0.25), (0, -1.95, -0.25), (0.1, -2.75, -0.35)], [0.34, 0.34, 0.3]), k=0.08)  # twig nose
    m = config.fdm_pick(5, 3)
    for i in range(m):
        x = (i - (m - 1) / 2) * 1.2 / (m - 1)
        y = -1.72 + 0.55 * x * x
        for z0, z1, on in ((-0.68, -1.3, i % 2 == 0), (-2.35, -1.75, i % 2 == 1)):
            if on:
                f.add(L.cone((x, y, z0), (x * 0.95, y - 0.05, z1), 0.3, config.fdm_pick(0.25, 0.3)), k=0.04)
    # beard
    for i in range(config.fdm_pick(9, 5)):
        x = (i - (config.fdm_pick(9, 5) - 1) / 2) * config.fdm_pick(0.27, 0.5)
        p = L.p((x, -1.25 + 0.25 * x * x, -2.4))
        _needle(f, p, L.R @ A(0.35 * x, -0.25 + 0.15 * (i % 2), -1), 1.9 - 0.4 * abs(x) + 0.35 * (i % 2), 0.36)
    # crest
    for x, y, z, dx, dy, dz, l in config.fdm_pick(
            ((0, -0.2, 1.5, 0.0, 0.25, 1, 3.4), (-0.7, 0.2, 1.3, -0.45, 0.4, 1, 3.0), (0.7, 0.2, 1.3, 0.45, 0.4, 1, 3.1), (0.1, 0.9, 1.3, 0.1, 0.9, 0.8, 3.4), (-0.9, 0.8, 0.6, -0.8, 0.9, 0.4, 2.8), (0.9, 0.8, 0.6, 0.8, 0.9, 0.4, 2.8)),
            ((0, 0.0, 1.5, 0.0, 0.3, 1, 3.2), (-0.8, 0.5, 1.1, -0.7, 0.7, 0.7, 2.8), (0.8, 0.5, 1.1, 0.7, 0.7, 0.7, 2.8))):
        d = L.R @ _n(A(dx, dy, dz))
        p = L.p((x, y, z))
        _bough(f, [p, p + d * l * 0.55 + L.R @ A(0, 0.2, 0), p + d * l + L.R @ A(0, 0.55, 0)], _n(L.R @ A(0, -1, 0.3)), L=1.8, r=0.4)


# ------------------------------------------------------------------ the base
def _log(f, seed):
    a, b, r = LOG
    f.add(Bark([a, a * 0.5 + b * 0.5 + A(0.1, -0.15, 0.1), b], [r * 0.95, r, r * 0.92], seed, n=17, twist=0.02, amp=0.26, knots=((0.62, 2.4, 0.95),)), k=0.15)
    d = _n(b - a)
    u, v, _ = frame(d)
    # splintered end at b
    f.sub(Func(lambda X, Y, Z: -((X - b[0]) * d[0] + (Y - b[1]) * d[1] + (Z - b[2]) * d[2]) + 0.25, b - 2.9, b + 2.9), k=0.05)
    f.sub(Ellipsoid(b, (1.35, 1.35, 1.1), np.stack([u, v, d], 1)), k=0.1)
    n = config.fdm_pick(13, 8)
    for i in range(n):
        t = 2 * math.pi * i / n
        o = u * math.cos(t) + v * math.sin(t)
        p = b + o * (r * 0.74) - d * 0.5
        if p[2] > 0.1:
            f.add(Cone(p, p + d * (1.3 + 0.8 * math.sin(3.1 * i + 1)) + o * 0.1, 0.5, _pt()), k=0.08)
    f.sub(Func(lambda X, Y, Z: (X - a[0]) * d[0] + (Y - a[1]) * d[1] + (Z - a[2]) * d[2] + 0.3, a - 3.2, a + 3.2), k=0.06)
    for q in config.fdm_pick((0.5, 0.95, 1.4), (0.75, 1.45)):  # year rings
        f.sub(Torus(a - d * 0.3, d, q, config.fdm_pick(0.11, 0.17)), k=0.05)
    # bracket fungus on the front face
    for s, z, w in ((3.0, 1.7, 1.15), (4.7, 2.3, 0.9), (8.6, 1.5, 1.1)):
        c = a + d * s
        o = _n(A(d[1], -d[0], 0))
        o = o if o[1] < 0 else -o
        q = c * A(1, 1, 0) + o * math.sqrt(max(0.1, r * r - (z - c[2]) ** 2)) + UP * z
        M = np.stack([d, o, UP], 1)
        f.add(Ellipsoid(q, (w, w * 0.85, config.fdm_pick(0.36, 0.55)), M @ rot_matrix(8, 0, 0)), k=0.08)
        f.add(Ellipsoid(q + UP * 0.25, (w * 0.62, w * 0.5, 0.36), M), k=0.05)


def _shield(f, rng):
    """Round shield dug into the ground, planks, iron rim and boss, bristling with needles."""
    n = _n(A(0.22, -0.84, 0.5))
    c = A(6.1, -4.7, 2.2)
    u = _n(np.cross(UP, n))
    v = np.cross(n, u)
    M = np.stack([u, v, n], 1)
    L = Local(c, M)
    R, th = 3.2, config.fdm_pick(0.42, 0.62)

    def disc(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        rr = np.sqrt(x * x + y * y)
        z = z + 0.045 * rr * rr  # domed
        g = np.abs((x / 1.12 + 0.5) % 1.0 - 0.5) * 1.12  # plank seams
        d = np.abs(z) - th + config.fdm_pick(0.2, 0.18) * np.clip(1 - g / 0.16, 0, 1) * (rr < R - 0.4)
        notch = 0.75 - np.sqrt((x + 2.3) ** 2 + (y - 2.6) ** 2)  # a bite out of the rim
        return smax(smax(d, rr - R, 0.12), notch, 0.1) * 0.85
    f.add(Func(disc, c - R - 0.4, c + R + 0.4), k=0.06)
    z = lambda r: -0.045 * r * r  # noqa: E731
    pts = [L.p((R * math.cos(t), R * math.sin(t), z(R))) for t in np.linspace(math.radians(152), math.radians(152 + 325), 40)]
    f.add(_limb(pts, [config.fdm_pick(0.42, 0.62)] * 2, 2), k=0.05)
    f.add(L.ell((0, 0, 0.2), (1.0, 1.0, 0.75)), k=0.05)
    f.add(Torus(L.p((0, 0, th - 0.02)), n, 1.12, config.fdm_pick(0.24, 0.32)), k=0.05)
    for i in range(6):
        t = i * math.pi / 3 + 0.3
        f.add(L.sphere((1.72 * math.cos(t), 1.72 * math.sin(t), th - 0.16), 0.27), k=0.03)
    for i, (x, y) in enumerate(((-1.6, 1.6), (-0.6, 2.3), (0.7, 1.7), (1.9, 1.3), (-2.3, 0.2), (2.4, -0.3), (1.3, 2.6), (-1.7, -1.1), (1.2, -1.7))):
        if config.FDM and i % 2:
            continue
        p = L.p((x, y, 0.1))
        d = _n(n + (u * x + v * y) * 0.1 + UP * 0.35 + rng.normal(0, 0.2, 3))
        f.add(Cone(p, p + d * rng.uniform(1.9, 2.8), config.fdm_pick(0.38, 0.62), _pt()), k=0.05)


def _floor(f, rng, R):
    c = A(6.1, -4.0, 0)
    f.add(Ellipsoid(c, (3.3, 1.6, 0.75), rot_matrix(0, 0, 20)), k=0.4)  # earth thrown up by the shield
    for x, y, r in ((9.6, 2.6, 0.75), (8.9, 4.0, 0.5), (-6.5, 7.6, 0.85), (-7.7, 6.6, 0.55), (0.6, 9.8, 0.6), (9.6, -1.0, 0.5)):
        f.add(Ellipsoid(lay(f, x, y), (r, r * 0.8, r * 0.7), rot_matrix(10, 5, 40 * x)), k=0.08)
    if not config.FDM:
        for i in range(110):  # needle litter
            t, q = rng.uniform(0, 2 * math.pi), (R - 1.9) * math.sqrt(rng.uniform(0.02, 1))
            p = lay(f, q * math.cos(t), q * math.sin(t), 0.02)
            if p[2] < 0.9:
                b = rng.uniform(0, 2 * math.pi)
                e = lay(f, p[0] + 1.2 * math.cos(b), p[1] + 1.2 * math.sin(b), 0.02)
                if e[2] < 0.9:
                    f.add(Cone(p, e, 0.26, 0.22), k=0.08)
    # toadstools
    for x, y, h, w in ((-3.2, 8.2, 2.3, 1.15), (-1.7, 9.0, 1.6, 0.9), (-4.4, 9.0, 1.4, 0.8)):
        p = lay(f, x, y)
        f.add(Ellipsoid(p + UP * h, (w, w, w * 0.62), rot_matrix(8, -6, 0)))
        f.sub(Ellipsoid(p + UP * (h - 0.62 * w), (w * 0.8, w * 0.8, w * 0.42)), k=0.05)
        f.add(_limb([p - UP * 0.2, p + UP * h * 0.6 + A(0.1, 0, 0), p + UP * h], [0.5, config.fdm_pick(0.38, 0.55), 0.42], 3), k=0.15)


def build(seed=1679):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 31.0, config.fdm_pick(0.096, 0.092))
    _wood(f, seed)
    _mantle(f, rng)
    for sx, lean, n in ((-1, A(-0.3, 0.55, 0), (2, 3)), (1, A(0.5, 0.75, 0), (3, 3))):
        sh, el, wr = ARM[sx]
        _sleeve(f, sh * 0.6 + el * 0.4, el, config.fdm_pick(n[0], 1), 3.6, rng, lean)
        _sleeve(f, el, wr * 0.85 + el * 0.15, config.fdm_pick(n[1], 2), 3.3, rng, lean)
    _claw(f, ARM[-1][2], A(-0.1, -1, 0.2), A(0.3, 0, -1), 0.5, 0.6, 3.3)
    fw, palm = _n(A(0.05, -0.35, 1)), A(-0.3, -1, -0.2)
    o, s, pl = _claw(f, ARM[1][2], fw, palm, 0.38, 0.9, 3.2)
    for i in range(config.fdm_pick(5, 3)):  # the needles about to fly
        t = (i - config.fdm_pick(2, 1)) * config.fdm_pick(0.36, 0.7)
        p = o + pl * 0.75 + s * t * 0.5
        d = _n(A(-0.25, -1, 0.1) + s * t * 0.75 + UP * 0.22 * (i % 2))
        f.add(Cone(p - d * 1.4, p + d * 3.6, config.fdm_pick(0.38, 0.6), _pt()), k=0.05)
    for p, d in ((ARM[1][1] + A(-0.9, -0.2, -0.7), A(-0.1, 0, -1)), (ARM[-1][1] + A(0.6, -0.4, -0.5), A(0.05, -0.1, -1)), (WAIST + A(-1.7, 0.7, 0.4), A(-0.3, 0.1, -1))):
        f.add(_limb([p + UP * 0.6, p, p + _n(d) * 0.5], [0.4, config.fdm_pick(0.34, 0.56), 0.45], 3), k=0.15)
        _fir_cone(f, p + _n(d) * 0.3, d)
    _head(f, rng, seed)
    HEAD_TOP = float(HD.p((0, 0.3, 2.2))[2])
    f.d -= config.fdm_pick(0.03, 0.05)
    # ---- floor
    _log(f, seed + 90)  # before the ground, which closes round its sawn end
    f.add(ground(R, "earth", seed, 0.1), k=0.12)
    _feet(f, seed)
    _shield(f, rng)
    p = lay(f, 0.6, -9.6, 0.4)
    _fir_cone(f, p, A(1, 0.25, 0.02), 2.7, 0.9)
    _floor(f, rng, R)
    return finish(f, D, 0.008)


def measure_height(m):
    """Top of the head stump above the base top (crest excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/needle_blight.py",
#  "items": [
#   {"id": "detail:needle_blight", "name": "Needle Blight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/needle_blight.jpg", "hp": 11, "armor_class": 12, "challenge": 0.25, "stat_block": "Needle Blight (Monster Manual 2014)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["piercing"],
#     "environment": ["forest"],
#     "features": ["bark", "fir boughs", "fir cones", "needles", "resin eyes", "root feet"],
#     "pose": ["one foot on a fallen trunk, arm cocked back to hurl needles"],
#     "race": ["needle blight"],
#     "role": ["skirmisher"],
#     "weapons": ["claws", "needles"]}}
#  ]}
# ///
