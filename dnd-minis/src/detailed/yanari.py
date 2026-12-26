"""Yanari, Medium, 25 mm base: the "house rattlers" of Japanese folklore, a gang of small oni that shake, knock and
pry at an old house in the night, which is why it creaks.

Second detail pass, sculpted from scratch, with fewer and much larger oni than before and a house that gives way:
- The ringleader winds up with a banded mallet behind his head to hit the corner post again.
- One hugs the post with arms and legs and shakes it, tongue out; one has burst head first through the paper of the
  shoji; one stamps on the beam, arms flung up, howling; one heaves up a floorboard with an iron bar; the smallest sits
  on the broken wall and beats a cooking pot with a ladle.
- House: a leaning post splitting where it is struck, a snapped and sagging crossbeam, a shoji jumping out of its
  track, a plaster wall fallen off its bamboo lath, a veranda with a sprung board, a stepping stone, wooden clogs
  thrown off it and tiles fallen from the eaves.
In FDM the fingers, horns, lattice and lath are thicker and fewer, and wood grain and stripes are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokaikit import A, axes, finish, ik

META = {"name": "Yanari", "diam": 25.0, "size": "M", "height": 17.2, "color": (150, 70, 60)}
TAGS = {"category": "monster", "race": "yanari", "creature_type": "fiend", "role": "house rattler swarm",
        "weapons": ["mallet", "iron bar"], "gear": ["cooking pot", "ladle", "shoji screen", "wooden clogs"],
        "armor": "none",
        "features": ["swarm of tiny oni", "house corner", "horns", "tusks", "wild hair", "tiger-stripe loincloths",
                     "broken crossbeam", "torn shoji", "fallen plaster", "sprung floorboard", "veranda step"],
        "pose": "swarming over the corner of an old house, hammering, shaking and prying it apart"}

FLOOR = 2.3
POST0, POST1 = A([3.3, 2.0, 0.0]), A([2.5, 2.7, 16.4])  # the corner post leans


# ------------------------------------------------------------------ an oni
def _oni(f, pel, yaw, hands, feet, s=1.0, lean=0.0, roll=0.0, head=(0, 0, 0), horns=2, mouth="howl", seed=0, grip=(0, 0), look=0.0):
    """Pot-bellied little oni. pel = pelvis; yaw 0 faces -Y; lean > 0 bends it forward; hands and feet = world targets
    (right, left; right is -x in its own frame), None to leave out. head = extra rotation. Returns its frame."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    G = Local(pel, rot_matrix(0, 0, yaw), s)
    T = Local(pel, rot_matrix(0, 0, yaw) @ rot_matrix(lean, roll, 0), s)
    fl = lambda r: max(r, pick(0.315, 0.57) / s)  # noqa: E731
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(T.ell((0, 0, 0), (1.12, 0.95, 0.85)), 0.2)
    ad(T.ell((0, -0.32, 0.95), (1.2, 1.12, 1.1)), 0.35)  # belly
    ad(T.ell((0, 0.05, 2.1), (1.28, 0.85, 0.85)), 0.4)
    for q in (-1, 1):
        ad(T.ell((q * 0.55, -0.62, 2.15), (0.6, 0.35, 0.45)), 0.12)
        ad(T.ell((q * 0.6, 0.6, 2.0), (0.6, 0.4, 0.7)), 0.15)
    cut(T.sphere((0, -1.55, 0.85), 0.2), 0.08)
    # loincloth: thick wrap, stripes, flap and knot
    ad(_limb([T.p((1.2 * math.sin(a), -1.1 * math.cos(a) - 0.05, 0.12 + 0.05 * math.sin(3 * a))) for a in np.linspace(0, 2 * math.pi, 19)], [0.4 * s] * 19, 2), 0.08)
    ad(T.box((0, -1.2, -0.55), (0.55, fl(0.3), 0.85), 0.15, rot_matrix(-8, 0, 0)), 0.1)
    for q in (-1, 1):
        ad(_limb([T.p((0, 1.15, 0.15)), T.p((q * 0.7, 1.75, 0.35)), T.p((q * 1.05, 1.95, -0.35))], [fl(0.42) * s, fl(0.38) * s, fl(0.31) * s], 4), 0.08)
    if not config.FDM:
        for i in range(8):
            a = 2 * math.pi * (i + 0.5) / 8
            cut(_limb([T.p((1.62 * math.sin(a), -1.52 * math.cos(a) - 0.05, 0.45)), T.p((1.66 * math.sin(a + 0.14), -1.56 * math.cos(a + 0.14) - 0.05, 0.12)), T.p((1.62 * math.sin(a), -1.52 * math.cos(a) - 0.05, -0.22))], [0.05, 0.14, 0.05], 3), 0.05)
    # legs
    for i, q in enumerate((-1, 1)):
        if feet[i] is None:
            continue
        hp, ft = T.p((q * 0.62, -0.05, -0.25)), A(feet[i])
        kn = ik(hp, ft, 1.55 * s, 1.5 * s, G.R @ A([q * 0.75, -1.0, 0.25]))
        ad(_limb([hp, hp * 0.5 + kn * 0.5, kn], [0.72 * s, 0.72 * s, 0.55 * s], 4), 0.2)
        ad(_limb([kn, kn * 0.6 + ft * 0.4 + (kn - hp) * 0.04, ft], [0.55 * s, 0.6 * s, 0.42 * s], 4), 0.12)
        fw = _n(G.R @ A([q * 0.35, -1, 0]))
        sd = A([-fw[1], fw[0], 0])
        ad(Ellipsoid(ft + fw * 0.35 * s, A([0.85, 0.55, 0.42]) * s, np.stack([fw, sd, A([0, 0, 1])], 1)), 0.12)
        for j in (-1, 0, 1):  # three clawed toes
            b = ft + fw * 0.85 * s + sd * 0.38 * j * s - A([0, 0, 0.08 * s])
            ad(Cone(b, b + (fw * 0.55 + sd * 0.14 * j) * s - A([0, 0, 0.06]), fl(0.33) * s, fl(0.3) * s), 0.04)
    # arms
    for i, q in enumerate((-1, 1)):
        if hands[i] is None:
            continue
        sh, hd = T.p((q * 1.22, 0.05, 2.35)), A(hands[i])
        el = ik(sh, hd, 1.5 * s, 1.55 * s, T.R @ A([q * 1.0, 0.6, -0.6]))
        ad(Sphere(sh, 0.62 * s), 0.25)
        ad(_limb([sh, sh * 0.5 + el * 0.5, el], [0.52 * s, 0.56 * s, 0.42 * s], 4), 0.15)
        ad(_limb([el, el * 0.6 + hd * 0.4, hd], [0.42 * s, 0.52 * s, 0.38 * s], 4), 0.08)
        d = _n(hd - el)
        M = axes(d, T.R @ A([0, 1, 0.2]))
        ad(Ellipsoid(hd + d * 0.25 * s, A([0.52, 0.42, 0.5]) * s, M), 0.1)
        for j in range(pick(4, 3)):  # fingers: spread claws, or closed round a grip
            t = (j - pick(1.5, 1)) * pick(0.3, 0.57)
            b = hd + d * 0.5 * s + M[:, 0] * t * 1.1 * s
            if grip[i]:
                P = [b, b + (d * 0.42 + M[:, 1] * 0.22 * grip[i]) * s, b + (d * 0.35 + M[:, 1] * 0.62 * grip[i]) * s]
            else:
                P = [b, b + (d * 0.5 + M[:, 0] * t * 0.8 + M[:, 1] * 0.12) * s, b + (d * 0.85 + M[:, 0] * t * 1.5 - M[:, 1] * 0.2) * s]
            ad(_limb(P, [fl(0.31) * s, fl(0.3) * s, fl(0.3) * s], 3), 0.03)
        b = hd + (d * 0.1 - M[:, 0] * 0.45) * s
        ad(_limb([b, b + (d * 0.35 - M[:, 0] * 0.35) * s, b + (d * 0.75 - M[:, 0] * 0.4) * s], [fl(0.33) * s, fl(0.31) * s, fl(0.3) * s], 3), 0.05)
    # head: broad, heavy-jawed
    H = Local(T.p((0, -0.45, 3.75)), T.R @ rot_matrix(*head), s * 1.12)
    fh = lambda r: max(r, pick(0.315, 0.57) / H.s)  # noqa: E731
    ad(_limb([T.p((0, 0.05, 2.5)), H.p((0, 0.3, -0.4))], [0.8 * s, 0.85 * s]), 0.3)
    ad(H.ell((0, 0.15, 0.3), (1.55, 1.4, 1.3)), 0.2)
    ad(H.ell((0, -0.35, -0.55), (1.45, 1.15, 0.95)), 0.35)
    if mouth == "howl":
        cut(H.ell((0, -1.35, -0.72), (0.95, 0.95, 0.68)), 0.08)
        ad(_limb([H.p((-1.05, -1.0, -0.65)), H.p((-0.75, -1.35, -1.3)), H.p((0, -1.5, -1.5)), H.p((0.75, -1.35, -1.3)), H.p((1.05, -1.0, -0.65))], [fh(0.27) * H.s] * 5, 4), 0.1)
        ad(_limb([H.p((0, -0.6, -1.05)), H.p((0.05, -1.3, -1.0)), H.p((0.1, -1.55, -0.98))], [0.42 * H.s, 0.4 * H.s, 0.32 * H.s], 4), 0.06)
        tz = -1.15
    else:  # grin, with the tongue out for "tongue"
        cut(_limb([H.p((-1.3, -1.0, -0.25)), H.p((-0.7, -1.5, -0.68)), H.p((0, -1.65, -0.8)), H.p((0.7, -1.5, -0.68)), H.p((1.3, -1.0, -0.25))], [0.12 * H.s, 0.28 * H.s, 0.34 * H.s, 0.28 * H.s, 0.12 * H.s], 5), 0.06)
        if mouth == "tongue":
            ad(_limb([H.p((0.1, -1.1, -0.85)), H.p((0.25, -1.8, -0.95)), H.p((0.4, -2.0, -1.6)), H.p((0.45, -1.9, -2.0))], [0.42 * H.s, 0.42 * H.s, 0.38 * H.s, fh(0.3) * H.s], 5), 0.06)
        else:
            for x in pick((-0.45, 0.0, 0.45), ()):
                ad(H.box((x, -1.42, -0.62), (0.2, 0.25, 0.24), 0.08), 0.02)
        tz = -0.85
    for q in (-1, 1):
        ad(_limb([H.p((q * 0.72, -1.4, tz)), H.p((q * 0.85, -1.62, tz + 0.45)), H.p((q * 0.82, -1.62, tz + 0.95))], [fh(0.32) * H.s, fh(0.31) * H.s, fh(0.28) * H.s], 3), 0.05)  # tusk
        if not config.FDM:
            cut(H.ell((q * 0.62, -1.3, 0.45), (0.56, 0.42, 0.52)), 0.12)
        ad(H.sphere((q * 0.62, -1.1, 0.48), 0.56), 0.04)
        cut(H.sphere((q * 0.6 + look, -1.68, 0.45), 0.22), 0.03)
        ad(_limb([H.p((q * 0.32, -1.32, 0.98)), H.p((q * 0.75, -1.2, 1.3)), H.p((q * 1.25, -0.75, 1.32))], [fh(0.25) * H.s, fh(0.27) * H.s, fh(0.24) * H.s], 4), pick(0.12, 0.3))  # brow
        ad(H.ell((q * 1.05, -0.95, -0.05), (0.45, 0.45, 0.36)), 0.15)
        ad(_limb([H.p((q * 1.4, 0.0, 0.2)), H.p((q * 1.95, 0.15, 0.45)), H.p((q * 2.35, 0.3, 0.95))], [0.45 * H.s, fh(0.38) * H.s, fh(0.28) * H.s], 4), 0.12)  # ear
        ad(H.ell((q * 0.3, -1.5, 0.02), (0.27, 0.28, 0.23)), 0.08)
    ad(H.ell((0, -1.6, 0.12), (0.34, 0.36, 0.3)), 0.1)
    # horns
    for q in ((-1, 1) if horns == 2 else (0,)):
        P = [H.p((q * 0.75, -0.6, 1.2)), H.p((q * 1.05, -0.78, 1.85)), H.p((q * 1.0, -1.05, 2.5))]
        ad(_limb(P, [0.5 * H.s, 0.4 * H.s, fh(0.27) * H.s], 5), 0.08)
        if not config.FDM:
            ad(Torus(P[0] * 0.55 + P[1] * 0.45, _n(P[1] - P[0]), 0.45 * H.s, 0.12), 0.05)
    # wild hair
    n = pick(13, 8)
    for j in range(n):
        a = math.radians(-118 + 236 * j / (n - 1))
        e = rng.uniform(0.15, 1.0) if j % 2 else rng.uniform(-0.5, 0.2)
        d = _n(A([math.sin(a), 0.55 + 0.8 * math.cos(a), e + 0.55]))
        b = A([0, 0.2, 0.55]) + d * A([1.25, 1.1, 1.0])
        ln = rng.uniform(1.0, 1.5)
        ad(_limb([H.p(b - d * 0.2), H.p(b + d * ln * 0.55 + A([0, 0, 0.12])), H.p(b + d * ln + A([0, 0, 0.42]))], [0.52 * H.s, fh(0.42) * H.s, fh(0.28) * H.s], 4), 0.1)
    ad(H.ell((0, 0.45, 0.75), (1.4, 1.25, 1.05)), 0.12)
    f.apply_ops(ops)
    return T, H


# ------------------------------------------------------------------ the house
def _plank(c, e, R, seed, grain=0.045, wear=0.05):
    """Squared timber: local x is the grain. Worn, slightly uneven."""
    c, e, R = A(c), A(e), A(R)
    b = Box(c, e, 0.14, R)
    n1, n2 = Noise3(0.9, seed), Noise3(0.32, seed + 1)
    g = 0.0 if config.FDM else grain

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        return b(X, Y, Z) + wear * n1(X, Y, Z) + (g * n2(x * 0.12, y, z) * 1.6 if g else 0)
    lo, hi = b.bbox()
    return Func(fn, lo - 0.1, hi + 0.1)


def _split(f, c, d, n, w, seed, r0=0.55):
    """Broken end of a timber: long splinters along d, spread over the half widths w (two vectors)."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    for i in range(n):
        o = w[0] * rng.uniform(-0.85, 0.85) + w[1] * rng.uniform(-0.8, 0.8)
        f.add(Cone(A(c) + o - d * 0.5, A(c) + o * 1.1 + d * rng.uniform(0.7, 1.9), pick(r0, 0.6), pick(0.3, 0.57)), k=0.06)


def _house(f, rng, R):
    pick = config.fdm_pick
    # yard: flagstones
    def yard(X, Y, Z):
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 0.8, 0, 1)
        return (Z - 0.02 - (0.1 + heightfield("flagstone", X[:, :, :1], Y[:, :, :1], 5)) * q) * 0.8
    f.add(Func(yard, (-R, -R, -0.7), (R, R, 1.4)))
    # veranda boards run to the front; the edge is uneven
    y0, w = -5.2, pick(2.32, 2.9)
    xs = np.arange(-11.6 + w / 2, 11.8, w)
    for i, x in enumerate(xs):
        e = 0.35 * math.sin(2.7 * i)
        if abs(x - 6.6) < w * 0.52:  # the sprung board: the back half stays, the front half is prised up below
            f.add(_plank((x, 5.0, FLOOR - 0.45), (6.0, w / 2 - 0.1, pick(0.45, 0.56)), rot_matrix(0, 0, 90), 60 + i), k=0.0)
            continue
        f.add(_plank((x, 3.4 + e / 2, FLOOR - 0.45 + 0.06 * math.sin(5 * i)), (8.6 - e / 2, w / 2 - 0.1, pick(0.45, 0.56)), rot_matrix(0, 0, 90), 60 + i), k=0.0)
    f.add(Box((0, 4.0, FLOOR - 0.85), (12, 8.3, 0.42), 0.1))  # joists and the dark under the boards
    f.add(Box((0, 4.6, 0.6), (12, 8.0, 1.0), 0.1))
    f.add(_plank((0, y0 + 0.75, FLOOR - 1.2), (11.6, pick(0.45, 0.65), pick(0.45, 0.6)), np.eye(3), 90), k=0.05)
    for x in (-8.2, -2.8, 2.8, 8.0):  # posts on footing stones
        f.add(Box((x, y0 + 0.75, 0.9), (0.55, 0.5, 1.0), 0.1))
        f.add(Ellipsoid((x, y0 + 0.75, 0.3), (1.1, 1.0, 0.5)), k=0.1)
    # stepping stone and thrown clogs
    f.add(Box((-2.6, -7.9, 0.5), (2.5, 1.3, 0.75), 0.35, rot_matrix(0, 0, 4)), k=0.08)
    for c, rz, tip in (((-3.4, -7.8, 1.65), 65, 0), ((0.9, -8.9, 0.95), -28, 78)):
        G = Local(c, rot_matrix(tip, 0, rz))
        f.add(G.box((0, 0, 0.2), (1.35, 0.62, pick(0.33, 0.6)), 0.2), k=0.04)
        for x in (-0.6, 0.55):
            f.add(G.box((x, 0, -0.22), (pick(0.27, 0.57), 0.6, 0.42), 0.08), k=0.03)
        f.add(_limb([G.p((-0.3, -0.5, 0.4)), G.p((0.35, -0.2, 0.75)), G.p((0.8, 0, 0.42))], [pick(0.27, 0.57)] * 3, 4), k=0.04)
        f.add(_limb([G.p((-0.3, 0.5, 0.4)), G.p((0.35, 0.2, 0.75)), G.p((0.8, 0, 0.42))], [pick(0.27, 0.57)] * 3, 4), k=0.04)
    # corner post, split where it is struck
    d = _n(POST1 - POST0)
    M = np.stack([d, _n(np.cross((0, 1, 0), d)), np.cross(d, _n(np.cross((0, 1, 0), d)))], 1)
    f.add(_plank((POST0 + POST1) / 2, (float(np.linalg.norm(POST1 - POST0)) / 2, 1.05, 1.05), M, 33, 0.07), k=0.05)
    hit = POST0 + d * 9.2
    f.sub(Ellipsoid(hit + A([-1.25, -0.4, 0]), (0.55, 0.8, 0.8)), k=0.1)
    for a, ln in ((70, 3.4), (112, 2.6), (-75, 3.6), (-108, 2.4)):
        t = math.radians(a)
        P = [hit + A([-1.05, -0.5, 0]), hit + A([-1.12, -0.5 + 0.35 * math.cos(t) * ln * 0.5, math.sin(t) * ln * 0.5]), hit + A([-1.05, -0.5 + 0.5 * math.cos(t) * ln, math.sin(t) * ln])]
        f.sub(_limb(P, [pick(0.26, 0.3), 0.2, 0.08], 5), k=0.04)
    for j, v in enumerate(((-1.0, -0.6, 0.7), (-1.1, -0.5, -0.4), (-0.9, -1.0, 0.1))):  # splinters standing off
        b = hit + A([-1.0, -0.75 + 0.4 * j, 0.5 - 0.5 * j])
        f.add(Cone(b, b + A(v) * 0.9, pick(0.36, 0.57), pick(0.3, 0.57)), k=0.05)
    # crossbeam: whole over the post to the right, snapped and sagging to the left
    zb = 16.2
    f.add(_plank((5.6, 2.9, zb + 0.1), (4.9, 1.0, 0.95), rot_matrix(0, 1.5, 0), 34, 0.07), k=0.05)
    sag = rot_matrix(0, -11, 0)
    f.add(_plank((-4.1, 3.0, zb - 1.95), (5.0, 1.0, 0.95), sag, 35, 0.07), k=0.05)
    _split(f, (0.7, 3.0, zb - 1.0), _n(A([1, 0, 0.35])), pick(9, 5), (A([0, 0.9, 0]), A([0, 0, 0.8])), 3)
    _split(f, (0.9, 2.9, zb + 0.2), A([-1, 0, 0.15]), pick(7, 4), (A([0, 0.9, 0]), A([0, 0, 0.8])), 4)
    # joist ends lying on the beam
    for x, z in ((-7.6, zb - 1.75), (7.9, zb + 0.95)):
        f.add(_plank((x, 2.6, z + 0.5), (2.4, 0.62, 0.62), rot_matrix(0, 0, 90), 36), k=0.05)
    # left: shoji in its frame, tilted out of the track
    T = Local((-5.1, 3.6, FLOOR + 5.1), rot_matrix(5, 5, 0))
    th = pick(0.36, 0.56)
    W, Ht = 4.1, 5.3
    paper = T.box((0, 0.1, 0), (W, th, Ht), 0.05)
    f.add(paper)
    HX, HZ = -1.6, 0.9
    hole = Local(T.p((HX, 0, HZ)), T.R)
    f.sub(Ellipsoid(hole.c, (1.95, 1.6, 2.0), T.R), k=0.05)
    for x in (-W, W):
        f.add(T.box((x, 0, 0), (0.48, 0.62, Ht + 0.3), 0.1), k=0.03)
    for z in (-Ht, Ht):
        f.add(T.box((0, 0, z), (W + 0.4, 0.62, 0.48), 0.1), k=0.03)
    f.add(T.box((0, -0.05, -Ht + 1.6), (W, 0.5, 1.3), 0.05), k=0.03)  # board at the foot
    bar = pick(0.3, 0.57)
    for x in pick((-2.45, -0.8, 0.85, 2.45), (-1.4, 1.4)):
        for a, b in ((-Ht + 2.8, Ht),):
            if abs(x - HX) < 1.6:  # snapped at the hole
                f.add(T.cone((x, -0.25, a), (x * 1.0, -0.35, -1.0 - 0.3 * abs(x)), bar), k=0.03)
                f.add(T.cone((x, -0.25, b), (x * 1.0, -0.5, 2.3 + 0.2 * abs(x)), bar), k=0.03)
            else:
                f.add(T.cone((x, -0.25, a), (x, -0.25, b), bar), k=0.03)
    for z in pick((-1.5, 0.35, 2.2, 4.1), (-1.0, 3.6)):
        for s in (-1, 1):
            q = HX + s * math.sqrt(max(0.0, 1 - ((z - HZ) / 2.1) ** 2)) * 1.9
            f.add(T.cone((s * W, -0.25, z), (q if abs(z - HZ) < 2 else 0, -0.3, z), bar), k=0.03)
    for j in range(pick(9, 6)):  # torn paper curling out
        a = 2 * math.pi * j / pick(9, 6) + 0.2
        o = A([math.cos(a), 0, math.sin(a)])
        f.add(_limb([hole.p(o * 1.95), hole.p(o * 1.75 + A([0, -0.7, 0])), hole.p(o * 2.2 + A([0, -1.25, 0]))], [pick(0.42, 0.55), pick(0.36, 0.57), pick(0.3, 0.57)], 4), k=0.08)
    # right: plaster on bamboo lath, the top broken away
    nz = Noise3(1.3, 77)
    yw = 3.2

    def edge(x):
        return FLOOR + 8.6 - 0.62 * (x - 4) + 0.5 * np.sin(2.1 * x) + 0.3 * np.sin(5.3 * x)

    def wall(X, Y, Z):
        n = nz(X, Y, Z)
        d = np.maximum(np.abs(Y - yw) - 0.55 - 0.05 * n, np.maximum(3.5 - X, X - 10.6))
        return np.maximum(d, (Z - edge(X)) * 0.7)
    f.add(Func(wall, (3.4, yw - 0.8, FLOOR - 0.6), (10.8, yw + 0.8, FLOOR + 10.5)), k=0.03)
    # fallen plaster shows the lath
    for sy in (-1, 1):
        cut = Ellipsoid((6.9 - 0.8 * sy, yw + sy * 0.85, FLOOR + 5.4), (2.0, pick(0.55, 0.42), 2.1))
        f.sub(cut, k=0.04)
    r = pick(0.3, 0.57)
    for x in pick((4.9, 5.9, 6.9, 7.9, 8.9), (5.4, 7.0, 8.6)):
        f.add(Cone((x, yw - 0.12, FLOOR + 2.5), (x + 0.15 * math.sin(3 * x), yw - 0.12, edge(x) + pick(1.2, 0.9) + 0.5 * math.sin(4 * x)), r), k=0.03)
    for z in pick((3.7, 4.8, 5.9, 7.0), (4.2, 6.2)):
        f.add(Cone((4.4, yw - 0.3, FLOOR + z), (9.3, yw - 0.3, FLOOR + z + 0.1), r), k=0.03)
    if not config.FDM:
        for P in ([(4.6, 1.2), (5.0, 2.3), (4.7, 3.3), (5.2, 4.2)], [(9.4, 1.0), (8.8, 2.0), (9.2, 3.0), (8.6, 3.8)]):
            for sy in (-1, 1):
                f.sub(_limb([(x, yw + sy * 0.6, FLOOR + z) for x, z in P], [0.08, 0.16, 0.14, 0.18], 4), k=0.05)
    f.add(_plank((7.2, yw - 0.1, FLOOR + 0.55), (3.6, 0.8, 0.5), np.eye(3), 37), k=0.03)
    # rubble under it and fallen tiles
    for i in range(12):
        x, y = rng.uniform(4.4, 9.4), rng.uniform(4.3, 6.5) if i % 2 else rng.uniform(0.9, 1.9)
        q = rng.uniform(0.6, 0.95)
        f.add(Box((x, y, FLOOR + 0.25), (q, q * 0.85, q * 0.75), 0.25, rot_matrix(*rng.uniform(-40, 40, 3))), k=0.05)
    for c, rz, tl in (((-7.4, 7.6, FLOOR + 0.5), 20, 9), ((-4.4, 8.4, FLOOR + 0.6), -35, -12), ((-6.0, 6.6, FLOOR + 1.15), 70, 14), ((1.4, 7.6, FLOOR + 0.5), 10, 6)):
        G = Local(c, rot_matrix(tl, 0, rz))

        def tile(X, Y, Z, G=G):
            q = (X - G.c[0], Y - G.c[1], Z - G.c[2])
            x, y, z = (G.R[0, i] * q[0] + G.R[1, i] * q[1] + G.R[2, i] * q[2] for i in range(3))
            h = 0.24 * np.sin(math.pi * x / 1.3)
            return smax(np.abs(z - h) * 0.9 - pick(0.5, 0.72), np.maximum(np.abs(x) - 1.55, np.abs(y) - 1.35), 0.3)
        f.add(Func(tile, A(c) - 2.3, A(c) + 2.3), k=0.06)


def _mallet(f, a, b, s=1.0):
    pick = config.fdm_pick
    d = _n(b - a)
    f.add(Cone(a, b, pick(0.4, 0.62), pick(0.42, 0.62)), k=0.08)
    M = axes(d, (0, 1, 0.1))
    u = M[:, 0]
    f.add(Cone(b - u * 1.35 * s, b + u * 1.35 * s, 1.05 * s), k=0.05)
    f.sub(Box(b + u * 2.35 * s, (0.6 * s, 2, 2), 0, np.stack([u, M[:, 1], d], 1)), k=0.06)
    f.sub(Box(b - u * 2.35 * s, (0.6 * s, 2, 2), 0, np.stack([u, M[:, 1], d], 1)), k=0.06)
    for q in (-1, 1):
        f.add(Torus(b + u * q * 1.0 * s, u, 1.02 * s, pick(0.24, 0.3)), k=0.04)


def _gang(f):
    pick = config.fdm_pick
    F = FLOOR
    # the ringleader, winding up; he faces the post, his grin turned to the viewer
    h1, h2 = A([-1.8, -1.3, F + 11.2]), A([-0.6, -1.6, F + 10.7])
    _mallet(f, A([0.9, -1.9, F + 10.0]), A([-3.8, -0.8, F + 12.3]), 1.15)
    _oni(f, A([-1.1, -3.0, F + 2.9]), 48, (h1, h2), ((-3.2, -2.5, F + 0.45), (0.5, -4.3, F + 0.45)), 1.22, lean=-10, roll=-8, head=(4, 0, -34), mouth="grin", seed=1, grip=(1, 1))
    # the shaker, wrapped round the post
    p = POST0 + _n(POST1 - POST0) * 7.6
    _oni(f, p + A([0.35, -2.1, -0.4]), 168, (p + A([1.5, 0.3, 3.0]), p + A([-1.3, 0.4, 3.6])), (p + A([1.35, 0.1, -2.6]), p + A([-1.35, -0.1, -2.0])), 1.0, lean=-14, head=(-14, 0, 142), mouth="tongue", seed=2, horns=1)
    # through the shoji
    c = A([-7.0, 2.7, F + 5.4])
    _oni(f, c, 6, (c + A([-2.6, -2.6, 0.2]), c + A([2.4, -3.0, 1.9])), (c + A([-1.0, 2.9, -1.0]), c + A([1.3, 3.0, 0.4])), 1.0, lean=48, head=(-46, 6, 0), mouth="howl", seed=3)
    # stamping on the beam
    c = A([-3.4, 2.7, 17.95])
    _oni(f, c, -8, (c + A([-3.0, -0.5, 4.3]), c + A([3.6, -0.9, 3.4])), (c + A([-1.6, -0.5, -0.9]), c + A([0.9, 0.0, -2.0])), 0.95, lean=-4, roll=8, head=(-8, 6, 0), mouth="howl", seed=4)
    # prising up the board
    x = 6.6
    b0, b1 = A([x, 0.6, F - 0.2]), A([x - 0.1, -4.9, F + 1.9])
    d = _n(b1 - b0)
    M = np.stack([d, _n(np.cross((0, 0, 1), d)), np.cross(d, _n(np.cross((0, 0, 1), d)))], 1)
    f.add(_plank((b0 + b1) / 2, (3.0, pick(1.05, 1.35), pick(0.4, 0.57)), M, 70), k=0.03)
    f.add(Box((x, -2.0, 0.9), (0.6, 0.6, 1.2), 0.1), k=0.03)
    tip, end = A([x - 0.9, -4.5, F + 0.55]), A([x + 3.3, -6.3, F + 4.7])
    e = _n(end - tip)
    f.add(_limb([tip + A([-0.9, 0.3, 0.35]), tip, tip * 0.6 + end * 0.4, end], [pick(0.36, 0.57)] * 4, 6), k=0.05)
    c = A([8.5, -3.3, F + 2.0])
    _oni(f, c, 38, (tip + e * 4.6, tip + e * 3.5), ((7.5, -3.3, F + 0.4), (9.6, -2.6, F + 0.4)), 0.9, lean=8, head=(0, 0, -30), mouth="grin", seed=5, horns=1, grip=(1, 1))
    # the smallest, on the wall with a pot and a ladle
    c = A([7.4, 2.9, F + 8.6])
    pot = c + A([-1.6, -1.9, 1.5])
    f.add(Ellipsoid(pot, (1.25, 0.95, 1.25), rot_matrix(20, 0, 15)), k=0.06)
    if not config.FDM:
        f.sub(Ellipsoid(pot + A([0.25, 1.0, 0.1]), (0.6, 0.5, 0.6)), k=0.05)
    f.add(Torus(pot + A([0.02, -0.1, 0]), _n(A([0.2, -1, 0.3])), 1.15, pick(0.24, 0.3)), k=0.05)
    l0, l1 = c + A([1.5, -1.3, 3.0]), c + A([0.2, -2.3, 5.1])
    f.add(Cone(l0, l1, pick(0.31, 0.57)), k=0.04)
    f.add(Ellipsoid(l1, (0.75, 0.6, 0.6)), k=0.05)
    _oni(f, c, 4, (pot + A([-0.5, 0.75, 0.4]), l0 * 0.8 + l1 * 0.2), (c + A([-0.9, -1.35, -1.9]), c + A([1.0, -1.3, -1.7])), 0.85, lean=4, head=(-4, 6, 8), mouth="howl", seed=6, grip=(0, 1))


def build(seed=8989):
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 27.5), config.vox(0.088))
    _house(f, rng, R_top)
    X, Y, _Z = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X * X + Y * Y) - 11.3).astype(np.float32)  # a square edge to the veranda
    b = Field((-R, -R, -0.7), (R, R, 27.5), f.h)
    _gang(b)
    f.d = -np.maximum(-f.d, -b.d)
    return finish(f, META["diam"], "yanari", config.vox(0.006))


def measure_height(m):
    """Top of the crossbeam above the base top (the oni on it excluded)."""
    return META["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yanari.py",
#  "items": [
#   {"id": "detail:yanari", "name": "Yanari", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.2, "preview": "dnd-minis/previews/detail/yanari.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["urban"],
#     "features": ["broken crossbeam", "fallen plaster", "horns", "house corner", "sprung floorboard", "swarm of tiny oni", "tiger-stripe loincloths", "torn shoji", "tusks", "veranda step", "wild hair"],
#     "gear": ["cooking pot", "ladle", "shoji screen", "wooden clogs"],
#     "origin": ["japanese"],
#     "pose": ["swarming over the corner of an old house, hammering, shaking and prying it apart"],
#     "race": ["yanari"],
#     "role": ["house rattler swarm"],
#     "weapons": ["iron bar", "mallet"]}}
#  ]}
# ///
