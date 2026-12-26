"""Biwa-bokuboku, Medium, 25 mm base: the biwa lute spirit of Japanese folklore (Toriyama Sekien), a tsukumogami. An old lute,
put away and forgotten until it woke, walks out of its broken storage box as a blind travelling monk whose head is the lute itself.

Detail pass 2, sculpted from scratch:
- Pose: striding forward and leaning on a long staff, the great fan-shaped plectrum swung up from the stroke it has just struck.
- Head: a full biwa body, flat in front with a raised rim and domed behind, on a finer scale than before: wooden brows over
  heavy-lidded blind eyes, crescent sound holes on the cheeks, strings from the bridge up over the face, a singing mouth under the
  bridge, a wispy beard, frets, and a pegbox bent sharply back with four pegs. Of its four strings one has snapped and curls away.
- Dress: a monk's robe over a longer under-robe, a patched kesa from the left shoulder, a rope sash, hanging sleeves, prayer
  beads on the staff wrist, a straw hat slung on the back; bare legs and feet.
- Base: storeroom floorboards, the burst box with its lid thrown off and the wrapping cloth trailing out, an unrolled
  scroll and an alms bowl with spilled coins.
In FDM the strings are two thick ones, the beads and fingers fewer, and the beard, the coins and the wood grain are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import map_coordinates

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import _folded
from detailed.yokai_kit import A, arm, axes, cloth, finish, leg, merge, new_field, robe, rod
from detailed.yokaikit import straw_hat

META = {"name": "Biwa-bokuboku", "diam": 25.0, "size": "M", "height": 26.7, "color": (140, 95, 60)}
TAGS = {"category": "monster", "race": "biwa_bokuboku", "creature_type": "construct", "role": "tsukumogami",
        "weapons": ["staff"], "gear": ["plectrum", "staff", "straw hat", "prayer beads"], "armor": "none",
        "features": ["lute head", "monk's robes", "musician", "blind"],
        "pose": "striding out of its broken storage box on a staff, plectrum swung up from the strings"}
HEAD_TOP = None

HEAD = Local((-0.1, -4.1, 17.3), rot_matrix(9, 7, 7), 1.12)
SH_R, EL_R, WR_R = A(-2.6, -1.3, 13.5), A(-5.4, -2.2, 11.3), A(-6.0, -5.9, 12.5)
SH_L, EL_L, WR_L = A(2.7, -1.0, 13.6), A(6.0, -0.2, 12.1), A(7.2, -3.2, 14.6)
STAFF = (A(-6.9, -7.2, 0.0), A(-6.2, -6.8, 21.5))
FLOOR = 0.35


# ------------------------------------------------------------------ the lute head
_W = PchipInterpolator((-3.4, -3.25, -2.7, -1.6, -0.3, 1.2, 2.6, 3.7, 4.4, 8.0), (0.0, 0.95, 1.95, 2.62, 2.72, 2.2, 1.35, 0.78, 0.6, 0.55))


def _lute(L, grow=0.0, front=-0.75, dome=1.75, floor=None):
    """Pear-shaped body in the frame L: flat face at y = front, domed back; it runs out into the neck at z = 4.4."""
    s = L.s

    def fn(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = ((L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / s for i in range(3))
        w = np.maximum(_W(np.clip(z, -3.4, 8.0)), 0.02) + grow
        side = (np.abs(x) - w) * 0.75
        k = np.clip(x / w, -1, 1)
        back = y - (0.25 + (dome * np.clip(w / 2.72, 0, 1)) * np.sqrt(1 - k * k) - 0.05)
        if floor is not None:  # the shallow recess of the soundboard
            back = y - floor
        return smax(smax(side, back * 0.7, 0.25), np.maximum(front - y, np.maximum(-3.4 - grow - z, z - 4.4)), 0.1) * s
    e = 6.0 * s
    return Func(fn, L.c - e, L.c + e)


def _head(f):
    L, pick = HEAD, config.fdm_pick
    lb = lambda P, r, n=6: _limb([L.p(q) for q in P], [v * L.s for v in r], n)  # noqa: E731
    F = -0.75  # y of the face
    f.add(_limb([A(0, -1.9, 14.2), L.p((0, 0.7, -2.6)), L.p((0, 0.5, -1.0))], [1.15, 1.05, 1.0], 5), k=0.3)
    f.add(_lute(L), k=0.15)
    # raised rim round the face, seen as the edge of the soundboard
    f.sub(_lute(L, grow=-pick(0.66, 0.88), front=-2.2, floor=-0.55), k=0.06)
    # neck, frets and bent pegbox
    f.add(L.box((0, -0.1, 5.6), (0.58, 0.58, 1.9), 0.22), k=0.12)
    f.add(L.cone((0, 0.15, 3.2), (0, 0.15, 7.2), 0.75, 0.55), k=0.2)
    for z in (3.5, 4.5, 5.5, 6.5):
        f.add(L.box((0, F + 0.02, z), (0.78 if z > 4 else 0.9, 0.3, pick(0.27, 0.4)), 0.08), k=0.04)
    pb = lambda t: A(0, -0.15 + 2.7 * t, 7.3 + 0.75 * t)  # noqa: E731
    f.add(_limb([L.p(pb(0)), L.p(pb(0.5)), L.p(pb(1.0))], [0.72 * L.s, 0.66 * L.s, 0.5 * L.s], 4), k=0.1)
    f.add(L.box((0, -0.35, 7.55), (0.7, 0.35, 0.32), 0.12), k=0.08)  # nut
    f.add(L.sphere(pb(1.12) + A(0, 0, -0.2), 0.6), k=0.15)  # scroll at the end
    for t, s in ((0.2, 1), (0.42, -1), (0.64, 1), (0.86, -1)):
        a = pb(t)
        r = pick(0.28, 0.5)
        f.add(L.cone(a - A(s * 0.8, 0, 0), a + A(s * 1.55, 0, 0.1), r, r), k=0.06)
        f.add(L.ell(a + A(s * 1.75, 0, 0.12), (0.52, pick(0.3, 0.5), 0.46)), k=0.08)  # flat peg head
        f.add(L.sphere(a - A(s * 0.95, 0, 0), pick(0.3, 0.48)), k=0.05)
    # face, carved in the soundboard
    y0 = F + 0.17
    for s in (-1, 1):
        f.sub(L.ell((s * 1.28, y0 - 0.05, 0.55), (0.75, 0.42, 0.5)), k=0.2)  # socket
        f.add(L.ell((s * 1.27, y0 + 0.08, 0.52), (0.82, 0.52, 0.58)), k=0.12)  # blind eye
        f.add(lb([(s * 0.55, y0 - 0.1, 0.4), (s * 0.95, y0 - 0.26, 0.14), (s * 1.45, y0 - 0.26, 0.08), (s * 2.05, y0 - 0.06, 0.32)], pick([0.2, 0.27, 0.27, 0.2], [0.26, 0.34, 0.34, 0.26])), k=0.05)  # heavy lower lid
        f.add(lb([(s * 0.62, y0 - 0.02, 1.15), (s * 0.95, y0 - 0.2, 1.5), (s * 1.45, y0 - 0.16, 1.52), (s * 1.85, y0 + 0.05, 1.15)], [0.22, 0.32, 0.3, 0.18]), k=0.1)  # brow
        P = [(s * (1.72 - 0.52 * math.cos(a)), y0 - 0.1, -0.85 + 0.62 * math.sin(a)) for a in np.linspace(-1.25, 1.25, 7)]
        f.sub(lb(P, [0.08, 0.2, 0.26, 0.28, 0.26, 0.2, 0.08], 3), k=0.04)  # crescent sound hole
        f.add(lb([(s * 0.75, y0 + 0.02, -1.15), (s * 1.05, y0 - 0.08, -1.7), (s * 0.95, y0 + 0.02, -2.3)], [0.18, 0.28, 0.18]), k=0.2)  # crease of the cheek
    # singing mouth under the bridge
    f.sub(L.ell((0, y0 - 0.1, -2.05), (0.62, 0.75, 0.52)), k=0.1)
    f.add(lb([(-0.68, y0 - 0.02, -2.0), (-0.42, y0 - 0.14, -2.5), (0, y0 - 0.2, -2.66), (0.42, y0 - 0.14, -2.5), (0.68, y0 - 0.02, -2.0)], [0.15, 0.22, 0.26, 0.22, 0.15]), k=0.07)
    f.add(L.ell((0, y0 + 0.15, -2.3), (0.36, 0.3, 0.2)), k=0.08)  # tongue
    f.add(L.box((0, y0 - 0.12, -1.35), (0.98, 0.38, pick(0.28, 0.42)), 0.1), k=0.08)  # bridge
    for s in (-1, 1):
        f.add(L.sphere((s * 1.02, y0 - 0.1, -1.3), 0.3), k=0.08)
    # strings
    xs, r = pick((-0.4, 0.0, 0.4), (-0.35, 0.35)), pick(0.16, 0.28)
    for x in xs:
        f.add(lb([(x, y0 - 0.26, -1.3), (x, y0 - 0.06, 0.4), (x, F + 0.04, 3.0), (x * 0.95, F + 0.05, 5.0), (x * 0.9, F + 0.05, 7.6)], [r] * 5, 3), k=0.12)
    q = pick(0.27, 0.5)
    f.add(_limb([L.p((-0.35, F, 7.4)), L.p((-0.9, -1.9, 7.6)), L.p((-2.0, -2.6, 6.6)), L.p((-2.9, -2.0, 5.3)), L.p((-2.4, -1.1, 4.6)), L.p((-1.8, -1.6, 5.1)), L.p((-2.0, -2.1, 5.7))], [q * L.s] * 7, 8), k=0.05)  # the snapped one
    # beard
    for x, ln, w in pick(((-0.5, 1.2, -0.25), (0.0, 1.9, 0.05), (0.5, 1.3, 0.3)), ()):
        b = pick(0.32, 0.6)
        f.add(lb([(x, y0 + 0.1, -2.85), (x * 1.1 + w, y0 - 0.35, -3.3 - ln * 0.4), (x * 0.9 + w * 1.6, y0 - 0.1, -3.2 - ln)], [b * 1.1, b, b * 0.92], 5), k=0.12)
    if not config.FDM:
        for x, z0, z1 in ((-2.0, -2.0, -1.2), (2.25, 1.0, 1.8), (1.15, 2.0, 2.9), (-1.05, 2.0, 3.0), (1.75, -2.6, -1.9)):  # old cracks in the wood
            f.sub(lb([(x, y0 - 0.02, z0), (x + 0.08, y0 - 0.02, (z0 + z1) / 2), (x - 0.02, y0 - 0.02, z1)], [0.05, 0.09, 0.04], 3), k=0.03)
        for x in (-0.95, -0.32, 0.32, 0.95):  # staves of the back
            f.sub(lb([(x * 0.7, 3.0 * 0.5, -2.7), (x * 1.5, 1.97 - 0.33 * abs(x), -0.5), (x * 0.85, 1.35 - 0.2 * abs(x), 2.4)], [0.07, 0.1, 0.05], 5), k=0.05)


# ------------------------------------------------------------------ body and robes
def _body(f):
    pick = config.fdm_pick
    # under-robe, split by the stride
    f.add(_folded([A(0.9, 0.3, 9.6), A(1.7, -2.0, 7.6), A(2.3, -3.8, 5.9), A(2.45, -4.3, 4.2)], [1.9, 2.05, 1.95, 2.1], [0.05, 0.12, 0.18, 0.14], 7, 0.5, 1, 8, 0.4), k=0.35)
    _mouth(f, A(2.4, -4.2, 4.7), A(0.05, -0.1, -1), 2.1, 0.7, 0.35, 1)
    f.add(_folded([A(-0.9, 0.8, 9.6), A(-1.6, 1.9, 6.6), A(-2.05, 3.1, 4.8), A(-2.35, 4.5, 3.6)], [1.9, 2.05, 2.05, 2.15], [0.05, 0.12, 0.18, 0.14], 7, 0.5, 4, 8, 0.4), k=0.35)
    _mouth(f, A(-2.15, 3.6, 4.4), A(-0.12, 0.72, -0.68), 2.1, 0.7, 0.35, 3)
    # legs, after the hems are cut open
    leg(f, A(1.3, 0.0, 8.4), A(2.3, -3.9, 5.7), A(2.3, -4.7, 1.55), (0.15, -1.0), FLOOR, 1.05)
    leg(f, A(-1.3, 1.0, 8.4), A(-2.0, 2.4, 4.6), A(-2.4, 6.1, 1.75), (-0.2, -1.0), FLOOR, 1.05)
    # outer robe
    f.add(robe([(5.6, 0.1, -0.2, 3.75, 3.9), (7.4, 0.0, 0.1, 3.0, 2.95), (9.2, 0.0, 0.1, 2.2, 2.0), (10.6, 0.0, -0.3, 2.25, 1.8), (12.4, 0.0, -0.9, 2.7, 1.9), (13.8, 0.0, -1.5, 2.3, 1.55), (14.7, 0.0, -1.9, 1.35, 1.2)],
               13, ((5, pick(0.3, 0.2)), (9, 0.16), (11, 0.06), (15, 0.03)), pick(0.35, 0.15), 2), k=0.12)
    f.add(_limb([SH_R, A(0, -1.2, 14.0), SH_L], [1.05, 1.2, 1.05], 6), k=0.4)
    # crossed collar
    for s, r in ((1, 0.34), (-1, 0.4)):
        P = [(A(0, -0.9, 14.2), A(s * 0.7, 0.75, 0.75)), (A(0, -1.6, 14.0), A(s, -0.35, 0.5)), (A(0, -1.4, 13.2), A(s * 0.42, -1, 0.1)), (A(0, -0.9, 12.2), A(-s * 0.12, -1, 0)), (A(0, -0.4, 11.0), A(-s * 0.6, -1, 0))]
        pts = [f.surface_point(c, _n(d), 5.0) for c, d in P]
        f.add(_limb([p for p in pts if p is not None], [pick(r, 0.5)] * 5, 8), k=0.08)


def _kesa(f):
    """Patched stole laid over the robe: from the left shoulder across to the right hip, front and back."""
    pick = config.fdm_pick
    d0, lo, h = f.d.copy(), f.lo, f.h
    n = _n(A(-0.78, 0, 0.62))  # the edge runs from the left of the neck down to under the right arm

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = map_coordinates(d0, [((v - o) / h).ravel() for v, o in zip((X, Y, Z), lo)], order=1, mode="nearest").reshape(X.shape)
        edge = (X + 0.7) * n[0] + (Z - 14.7) * n[2] + 0.6
        a = np.arctan2(X, -(Y + 0.4))
        low = 7.0 + 0.9 * np.sin(a + 0.9) - Z
        g = np.zeros_like(X)
        if not config.FDM:  # rice-field patches: long seams with staggered short ones
            u, v = a * 2.6 / 1.45, (Z - 7.0) / 1.9
            c = np.floor(u)
            v = v + 0.5 * np.mod(c, 2)
            su, sv = np.abs(u - np.round(u)) * 1.45, np.abs(v - np.round(v)) * 1.9
            g = 0.2 * np.clip(1 - np.minimum(su, sv) / 0.17, 0, 1)
        rim = pick(0.16, 0.12) * np.clip(1 - np.abs(edge + 0.3) / 0.3, 0, 1)
        return smax(smax(d - pick(0.4, 0.55) + g - rim, edge * 0.9, 0.3), low, pick(0.4, 0.6))
    f.add(Func(fn, (-4.4, -5.0, 6.0), (3.4, 5.0, 14.6)), k=pick(0.08, 0.35))
    # cord and ring that hold it at the left breast
    p = f.surface_point(A(0.6, -1.0, 12.7), (0.55, -1, 0.0), 5.0)
    f.add(Torus(p + A(0.05, -0.1, 0), (0.45, -1, 0.1), 0.55, pick(0.26, 0.48)), k=0.05)
    f.add(rod([p + A(0, -0.1, -0.5), p + A(0.25, -0.45, -1.6), p + A(0.1, -0.5, -2.7)], [0.31, 0.33, 0.4], 5), k=0.08)


def _sash(f):
    r = config.fdm_pick(0.38, 0.55)
    for z, o in ((9.35, 0), (10.0, 0.4)):
        P = []
        for t in np.linspace(0, 2 * math.pi, 25):
            u = A(math.cos(t), math.sin(t), 0)
            c = A(0, 0, z + 0.2 * math.sin(t + o))
            p = f.surface_point(c, u, 5.0)
            P.append(c + u * 2.5 if p is None else p)
        q = np.array(P[:-1])
        for _ in range(4):
            q = 0.5 * q + 0.25 * (np.roll(q, 1, 0) + np.roll(q, -1, 0))
        f.add(_limb(list(q) + [q[0]], [r] * 25, 2), k=0.05)
    k = A(1.35, -2.35, 9.7)
    f.add(Sphere(k, 0.75), k=0.1)
    for q in (((0.3, -0.7, -1.3), (0.2, -1.2, -3.0)), ((0.9, -0.3, -1.1), (1.5, -0.9, -2.4))):
        f.add(rod([k, k + A(q[0]), k + A(q[1])], [r, r, r], 6), k=0.06)
        f.add(Sphere(k + A(q[1]), r * 1.4), k=0.08)


def _mouth(f, p, d, r, depth, wave, seed, wall=1.0):
    """Cuts the end of a cloth tube off at p with a gently waved edge and, on resin, hollows it to `depth`."""
    M = axes(d)

    def loc(X, Y, Z):
        q = (X - p[0], Y - p[1], Z - p[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        return np.sqrt(x * x + y * y), np.arctan2(y, x), z

    def cut(X, Y, Z):
        q, a, z = loc(X, Y, Z)
        return np.maximum((wave * np.sin(3 * a + seed) * np.clip(q / r, 0, 1) - z) * 0.85, np.maximum(q - r - 1.3, z - r - 2.0))
    b = r + 3.4
    f.sub(Func(cut, p - b, p + b), k=config.fdm_pick(0.35, 0.6))
    if not config.FDM:
        def hollow(X, Y, Z):
            q, a, z = loc(X, Y, Z)
            return smax(q - (r - wall), -z - depth, 0.3)
        f.sub(Func(hollow, p - b, p + b), k=0.25)


def _sleeve(f, sh, el, wr, drop, seed):
    """Wide sleeve, its long pocket hanging from the forearm."""
    pick = config.fdm_pick
    d = _n(wr - el)
    m = el + (wr - el) * 0.62
    f.add(_folded([sh, (sh + el) / 2, el, m], [1.15, 1.35, 1.5, 1.5], [0.04, 0.1, 0.1, 0.03], 5, 0.4, seed, 8, 0.25), k=0.3)
    f.add(cloth([(sh + el) / 2 + A(0, 0.1, -0.5), el + A(0, 0, -0.7), m + A(0, 0, -0.5)], [el + drop + (sh - el) * 0.22, el + drop * 1.12 + d * 0.8, m + drop * 0.95 + d * 0.3],
                0.36, 1.6, pick(0.5, 0.62), 0.25, seed, 0.5, np.cross(d, (0, 0, 1.0))), k=0.4)
    _mouth(f, m, d, 1.5, 0.6, 0.08, seed)
    f.add(Torus(m - d * 0.12, d, 1.3, pick(0.34, 0.5)), k=0.12)  # hem


def _fist(f, c, ax, back, rh, thumb=1):
    """Hand closed round a rod of radius rh through c along ax; back: where the back of the hand looks."""
    ax = _n(ax)
    b = _n(A(back) - ax * float(np.dot(back, ax)))
    sd = np.cross(ax, b)
    r = config.fdm_pick(0.34, 0.5)
    f.add(Ellipsoid(c + b * (rh + 0.42), (1.0, 0.6, 0.95), np.stack([ax, b, sd], 1)), k=0.15)
    ring = lambda a, z: c + ax * z + (b * math.cos(a) + sd * math.sin(a)) * (rh + r * 0.8)  # noqa: E731
    for z in config.fdm_pick((-0.87, -0.29, 0.29, 0.87), (-0.75, 0.0, 0.75)):
        f.add(_limb([ring(a, z) for a in np.radians((40, 85, 135, 185, 225))], [r * 1.12, r * 1.05, r, r, r * 0.95], 4), k=0.05)
    f.add(_limb([c + b * (rh + 0.3) - sd * 0.6 + ax * 0.5 * thumb, c - sd * (rh + 0.42) + ax * 0.95 * thumb, c - sd * (rh * 0.5) - b * (rh + 0.4) + ax * 1.35 * thumb], [r * 1.25, r * 1.15, r], 4), k=0.1)


def _arms(f):
    pick = config.fdm_pick
    _sleeve(f, SH_R, EL_R, WR_R, A(-0.3, 0.9, -4.0), 1)
    _sleeve(f, SH_L, EL_L, WR_L, A(0.9, 1.7, -4.3), 4)
    # staff
    a, b = STAFF
    r = config.r_haft(0.45)
    ax = _n(b - a)
    f.add(_limb([a, a * 0.6 + b * 0.4 + A(0.12, 0, 0), b], [r * 1.05, r, r * 1.1], 6), k=0.05)
    for t in (0.22, 0.42, 0.8):
        f.add(Sphere(a + (b - a) * t + A(0.1, 0.02, 0), r * 1.3), k=0.2)  # knots of the wood
    f.add(Ellipsoid(b, (0.85, 0.8, 0.7)), k=0.2)
    f.add(_limb([a, a + ax * 1.2], [r * 1.35, r * 1.35], 2), k=0.05)  # iron shoe
    g = a + (b - a) * 0.605 + A(0.08, 0, 0)
    arm(f, SH_R, EL_R, WR_R)
    f.add(_limb([WR_R, g + A(0.1, 0.8, 0)], [0.58, 0.6], 3), k=0.15)
    _fist(f, g, ax, A(0.45, 1.0, 0), r)
    # prayer beads round the staff wrist
    n = pick(17, 10)
    w = WR_R + _n(EL_R - WR_R) * 0.5
    for i in range(n):
        t = 2 * math.pi * i / n
        z = -1.35 + 1.95 * math.cos(t)
        f.add(Sphere(w + A(0.95 * math.sin(t), 0.1 + 0.2 * math.sin(t), z), pick(0.36, 0.56)), k=0.03)
    f.add(rod([w + A(0, 0.1, -3.4), w + A(0.1, 0.2, -4.5)], [0.34, 0.5], 3), k=0.05)
    # plectrum arm
    arm(f, SH_L, EL_L, WR_L)
    d = _n(A(0.12, -0.42, 1.0))
    c = WR_L + _n(WR_L - EL_L) * 0.95 + A(0, 0, 0.1)
    _fist(f, c, d, _n(A(0.45, 1.0, 0.3)), 0.42)
    side = _n(A(1.0, -0.35, 0) - d * float(np.dot(A(1.0, -0.35, 0), d)))
    nr = np.cross(side, d)
    M = np.stack([side, nr, d], 1)
    t2 = pick(0.42, 0.62)

    def bachi(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        w = np.interp(z, (-1.8, 1.0, 1.9, 3.2, 4.6), (0.42, 0.42, 0.62, 1.5, 2.45))
        return smax(smax((np.abs(x) - w) * 0.8, np.abs(y) - t2, 0.12), np.maximum(-1.9 - z, z - 4.5 - 0.1 * x * x * 0.6), 0.12)
    f.add(Func(bachi, c - 6.0, c + 6.0), k=0.04)
    f.add(Sphere(c - d * 1.8, 0.62), k=0.1)


def _hat(f):
    n = _n(A(0.12, 1.0, 0.3))
    u = _n(np.cross(A(0, 0, 1.0), n))
    R = np.stack([u, np.cross(n, u), n], 1)
    c = A(0.3, 2.3, 11.7)
    f.add(Cone(A(0, -0.4, 11.8), c, 1.4, 1.6), k=0.3)
    straw_hat(f, c, R, 3.5, 2.1)
    q = config.fdm_pick(0.3, 0.52)
    for s in (-1, 1):  # cord to the shoulders
        P = [f.surface_point(A(s * x, y, z), _n(A(e)), 6.0) for x, y, z, e in ((1.0, -0.9, 13.4, (0, 1, 0.6)), (1.0, -1.2, 13.6, (0, 0.2, 1)), (0.9, -1.3, 13.3, (0, -1, 0.5)))]
        P = [p for p in P if p is not None]
        if len(P) == 3:
            f.add(_limb(P, [q] * 3, 6), k=0.06)


# ------------------------------------------------------------------ base
def _floor(R):
    pick = config.fdm_pick
    rng = np.random.default_rng(12)
    w = 3.1
    hs, ph = rng.uniform(-0.09, 0.09, 12), rng.uniform(0, 6, 12)
    bt = rng.uniform(-8, 8, 12)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        u = X * math.cos(0.16) + Y * math.sin(0.16)
        v = -X * math.sin(0.16) + Y * math.cos(0.16)
        i = np.clip(np.floor(u / w + 6).astype(int), 0, 11)
        e = np.abs(u / w - np.round(u / w)) * w
        b = np.abs(v - bt[i])
        h = FLOOR + hs[i] - 0.42 * np.clip(1 - np.minimum(e, b) / pick(0.24, 0.35), 0, 1)
        if not config.FDM:
            x = u / w - np.floor(u / w)
            g = np.abs(np.sin(9.5 * x * math.pi / 2.2 + 0.5 * np.sin(0.5 * v + ph[i]) + ph[i]))
            h = h - 0.13 * np.clip(1 - g / 0.35, 0, 1)
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 0.9, 0, 1)
        return (Z - h * q) * 0.7
    return Func(fn, (-R, -R, -0.7), (R, R, 1.0))


def _base(g):
    pick = config.fdm_pick
    # the storage box, one side burst outward
    B = Local((3.7, 7.1, FLOOR), rot_matrix(0, 0, -24), 1.0)
    X, Y, H, t = 4.1, 1.8, 2.7, pick(0.42, 0.64)
    g.add(B.box((0, 0, H / 2 - 0.2), (X, Y, H / 2 + 0.2), 0.1), k=0.04)
    g.sub(B.box((0, 0, H * 0.5 + 0.95), (X - 2 * t, Y - 2 * t, H * 0.5 + 0.1), 0.1), k=0.05)
    for s in (-1, 1):
        g.add(B.box((s * (X - 0.9), 0, 0.5), (0.42, Y + 0.3, 0.75), 0.1), k=0.05)  # battens
    g.sub(B.box((-1.0, -Y, H), (1.5, 1.0, 1.1), 0.05, rot_matrix(0, 24, 0)), k=0.05)  # burst front
    g.sub(B.box((0.7, -Y, H - 0.1), (0.8, 1.0, 1.0), 0.05, rot_matrix(0, -40, 0)), k=0.05)
    # the lid, thrown off and leaning on the end of the box
    D = Local((-3.5, 9.0, 1.7), rot_matrix(0, -36, 14), 1.0)
    g.add(D.box((0, 0, 0), (2.5, 1.6, pick(0.42, 0.66)), 0.1), k=0.05)
    for x in (-1.7, 1.7):
        g.add(D.box((x, 0, 0.45), (0.4, 1.6, 0.42), 0.1), k=0.05)
    # wrapping cloth trailing out over the broken side
    g.add(cloth([B.p((-1.8, 0.4, 1.5)), B.p((-0.2, 0.5, 1.7)), B.p((1.6, 0.4, 1.5))], [B.p((-1.9, -1.5, 1.95)), B.p((-0.3, -1.6, 1.8)), B.p((0.9, -1.5, 1.9))], 0.25, 2, pick(0.42, 0.58), 0, 1.0, 0.4, (0, 0, 1), 7), k=0.15)
    g.add(cloth([B.p((-1.9, -1.4, 1.95)), B.p((-0.3, -1.5, 1.8)), B.p((0.9, -1.4, 1.9))], [B.p((-1.4, -3.0, 0.25)), B.p((0.4, -4.2, 0.2)), B.p((2.0, -3.4, 0.25))], 0.3, 2, pick(0.42, 0.58), 0.8, 1.0, 0.45, (0, -0.5, 1), 8), k=0.12)
    # splinters of the box
    for x, y, a, ln in ((8.8, 2.6, 60, 1.2), (6.9, 1.2, -20, 0.9)):
        g.add(Box(A(x, y, FLOOR + 0.25), (ln, pick(0.5, 0.6), pick(0.38, 0.56)), 0.08, rot_matrix(6, 5, a)), k=0.04)
    # scroll, half unrolled
    S = Local((-2.5, -9.0, FLOOR), rot_matrix(0, 0, -8), 1.0)

    def sheet(u, v):
        x = -1.6 + 4.2 * u
        return x, -1.25 + 2.5 * v, 0.25 + 0.22 * np.sin(5.5 * u + 0.6)
    P = lambda u, v: [S.c[i] + sum(S.R[i, j] * c for j, c in enumerate(np.broadcast_arrays(*sheet(u, v)))) for i in range(3)]  # noqa: E731
    from detailed.tengu import Sheet
    g.add(Sheet(P, pick(0.33, 0.5), 5.0), k=0.05)
    for x, r in ((-1.9, 0.75), (2.7, 0.5)):
        g.add(S.cone((x, -1.2, r), (x, 1.2, r), r, r), k=0.05)
        g.add(S.cone((x, -1.75, r), (x, 1.75, r), pick(0.32, 0.5)), k=0.05)
    if not config.FDM:
        for j in range(5):  # columns of writing
            x = -0.8 + 0.6 * j
            z = 0.25 + 0.22 * math.sin(5.5 * (x + 1.6) / 4.2 + 0.6) + 0.36
            for y in (-0.7, -0.2, 0.3, 0.75):
                g.sub(S.cone((x, y - 0.13, z), (x + 0.05 * (-1) ** j, y + 0.13, z), 0.12), k=0.02)
    # alms bowl on its side, coins
    n = _n(A(-0.35, -0.75, 0.42))
    c = A(8.0, -3.9, FLOOR + 1.15)
    g.add(Sphere(c, 1.5), k=0.05)
    g.sub(Func(lambda X, Y, Z: (0.45 - ((X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2])), c - 1.9, c + 1.9), k=0.05)
    g.sub(Sphere(c + n * pick(0.3, 0.75), pick(0.92, 0.8)), k=0.08)
    g.add(Torus(c + n * 0.42, n, 1.32, pick(0.3, 0.5)), k=0.08)
    for i, (x, y) in enumerate(pick(((6.6, -6.2), (5.4, -7.6), (7.4, -7.3), (5.9, -9.1)), ())):
        M = Local((x, y, FLOOR + 0.12 + 0.05 * i), rot_matrix(5 * i - 8, 6, 20 * i), 1.0)
        g.add(Torus(M.p((0, 0, 0.1)), M.R[:, 2], 0.6, 0.32), k=0.05)
        g.add(M.cone((0, 0, -0.1), (0, 0, 0.1), 0.45), k=0.0)
        g.sub(M.box((0, 0, 0.6), (0.17, 0.17, 0.42), 0.03), k=0.02)


def build(seed=4949):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    f = new_field(META["diam"], 29.0, 0.08)
    g = new_field(META["diam"], 8.0, 0.08)
    g.add(_floor(R_top))
    _base(g)
    _body(f)
    _kesa(f)
    _sash(f)
    _arms(f)
    _hat(f)
    _head(f)
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 1.0, 8.4))[2])
    return m


def measure_height(m):
    """Top of the pegbox above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/biwa_bokuboku.py",
#  "items": [
#   {"id": "detail:biwa_bokuboku", "name": "Biwa-bokuboku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.7, "preview": "dnd-minis/previews/detail/biwa_bokuboku.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["temple"],
#     "features": ["blind", "lute head", "monk's robes", "musician"],
#     "gear": ["plectrum", "prayer beads", "staff", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["striding out of its broken storage box on a staff, plectrum swung up from the strings"],
#     "race": ["biwa_bokuboku"],
#     "role": ["tsukumogami"],
#     "weapons": ["staff"]}}
#  ]}
# ///
