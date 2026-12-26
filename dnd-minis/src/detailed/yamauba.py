"""Yamauba, Medium, 25 mm base: the mountain hag of Japanese folklore, who feeds lost travellers at her lonely hut and then eats
them. This is the hag of the tale "The Ox-driver and the Yamauba": on the pass she demands his salted mackerel, one after
another, then the ox, and then the driver.

Second detail pass, sculpted from scratch:
- Pose: the fish are nearly gone. She squats on a crag with one foot on the skull of the ox, a hatchet-bladed knife cocked
  over her shoulder, a bitten mackerel by the tail in the other fist, leaning out to see who else is coming up the path.
- Head: sunken eyes under a knotted brow, a hooked nose, a mouth split to the ears with stray fangs and a lolling tongue,
  hanging ears.
- Hair: a white mane standing on end, three of its locks ending in the heads of snakes.
- Body: bony arms and shanks, a ragged kimono hitched over the knees, a straw-rope sash with a gourd.
- Base: split crag on the pass, the ox's skull, the driver's upset fish basket with a mackerel spilling out, a picked
  fishbone, his broken lead rope and nose ring.
In FDM the fingers, hair and teeth are thicker and fewer, and the nails, fish markings and wrinkles are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import _fist, _folded, _rock
from detailed.yokai_kit import A, arm, cloth, finish, ground, lay, leg, merge, new_field, on, open_end, robe, rod

META = {"name": "Yamauba", "diam": 25.0, "size": "M", "height": 19.0, "color": (190, 185, 170)}
TAGS = {"category": "monster", "race": "yamauba", "creature_type": "fey", "role": "mountain hag",
        "weapons": ["carving knife"], "gear": ["mackerel", "gourd", "fish basket"], "armor": "none",
        "features": ["wild white hair", "snake-headed locks", "ragged kimono", "splitting grin", "clawed hands"],
        "pose": "squatting on a crag, knife cocked, a bitten mackerel in her fist"}
HEAD_TOP = None

TOP = 4.3  # top of the crag
HEAD = Local((0.0, -5.0, 15.9), rot_matrix(4, -9, 6), 1.28)
CHEST = Local((0.0, -1.7, 12.0), rot_matrix(38, 0, 0), 1.0)
SH_R, EL_R, HD_R = A(-2.7, -1.9, 13.4), A(-6.3, -0.4, 13.7), A(-7.0, -2.0, 17.6)
SH_L, EL_L, HD_L = A(2.7, -1.9, 13.2), A(6.2, -2.4, 11.4), A(6.6, -6.3, 13.0)
KNIFE = _n(A(0.28, -0.35, 1.0))
KN_R, KN_L = A(-4.0, -3.4, 9.6), A(4.0, -2.6, 9.3)
SKULL = Local((-3.3, -6.2, 3.65), rot_matrix(-14, 6, -10), 1.0)


def _body(f):
    pick = config.fdm_pick
    leg(f, A(-1.4, 1.4, 7.6), KN_R, A(-2.9, -3.6, TOP + 2.2), (-0.2, -1.0), TOP + 0.95, 1.05, 0.95)
    leg(f, A(1.4, 1.4, 7.6), KN_L, A(3.3, -2.0, TOP + 1.2), (0.3, -1.0), TOP + 0.05, 1.05, 0.95)
    C = CHEST
    f.add(_limb([A(0, 1.6, 7.6), A(0, 0.9, 9.8), C.p((0, 0.3, 0)), C.p((0, 0.3, 1.8))], [2.0, 1.75, 2.0, 1.5], 7), k=0.3)
    f.add(C.ell((0, 0.2, 0.3), (2.2, 1.55, 2.0)), k=0.4)
    f.add(_limb([SH_R, C.p((0, 0.7, 1.9)), SH_L], [1.0, 1.3, 1.0], 6), k=0.4)
    f.add(_limb([C.p((0, 0.4, 1.7)), HEAD.p((0, 0.8, -0.7))], [1.0, 0.92], 4), k=0.3)
    for s in (-1, 1):
        f.add(_limb([C.p((s * 0.4, -1.0, 1.7)), HEAD.p((s * 0.8, 0.2, -0.9))], [0.32, 0.32], 3), k=0.15)
        f.add(_limb([C.p((s * 0.25, -1.3, 1.65)), C.p((s * 1.4, -1.0, 2.0)), C.p((s * 2.5, -0.1, 1.9))], [0.34] * 3, 5), k=0.15)
    for i in range(pick(3, 2)):  # breastbone and ribs in the open neck
        z = 1.05 - 0.6 * i
        for s in (-1, 1):
            P = [on(f, C.p((0, 0, z)), C.R @ A(s * a, -1, e), 0.0, 2.8) for a, e in ((0.12, -0.1), (0.6, 0.0), (1.1, 0.1))]
            f.add(_limb(P, [pick(0.27, 0.56)] * 2, 5), k=0.14)


def _kimono(f):
    pick = config.fdm_pick
    half = pick(0.4, 0.58)
    # sleeves of the skirt over the thighs, torn off below the knees
    for P, sd in (([A(-1.0, 1.4, 8.2), A(-2.6, -0.9, 9.0), KN_R + A(0.1, 0.1, 0.0), A(-3.8, -4.0, 8.0)], 1), ([A(1.0, 1.4, 8.2), A(2.6, -0.4, 8.8), KN_L + A(0, 0.1, 0.0), A(3.9, -3.0, 7.7)], 4)):
        d = _n(P[3] - P[2])
        f.add(_folded(P, [1.9, 1.85, 1.65, 1.95], [0.05, 0.14, 0.12, 0.2], 7, 0.5, sd, 9, 0.25), k=0.3)
        open_end(f, P[3] + d * 0.1, d, 1.75, 0.6, 0.6, sd, pick(1.2, 1.4))


def _kimono2(f):
    pick = config.fdm_pick
    half = pick(0.4, 0.58)
    C = CHEST
    # back and sides
    f.add(robe([(6.6, 0, 1.9, 2.9, 2.2), (8.4, 0, 1.3, 2.5, 2.1), (10.0, 0, 0.5, 2.15, 2.0)], 9, ((6, 0.25), (10, 0.08)), 0.0, 1), k=0.3)
    f.add(cloth([A(-2.9, -2.3, 14.2), A(-1.5, -0.6, 14.9), A(1.5, -0.6, 14.9), A(2.9, -2.3, 14.2)], [A(-2.2, -0.6, 9.4), A(-1.1, 2.6, 9.4), A(1.1, 2.6, 9.4), A(2.2, -0.6, 9.4)], 0.25, 4, half, 0.0, 0.7, 0.35, (0, 0.8, 0.6), 11), k=0.25)
    for s in (-1, 1):  # crossed fronts, gaping
        f.add(cloth([A(s * 1.2, -1.8, 14.9), A(s * 2.7, -2.7, 14.0)], [A(-s * 0.3, -1.75, 9.5), A(s * 2.2, -0.7, 9.5)], 0.12, 1.5, half, 0.0, s, 0.55, (0, -1, 0.1), 9), k=0.18)
        P = [A(s * 0.7, -0.4, 15.2), A(s * 1.25, -2.4, 14.8), C.p((s * 0.95, -1.95, 0.3)), A(-s * 0.35, -2.15, 9.9)]
        f.add(rod(P, [0.42] * 2, 7), k=0.12)
    # apron of cloth sagging between the knees, tails over the back of the crag
    f.add(cloth([KN_R + A(0.7, 0.4, 0.9), A(-1.2, -1.4, 9.0), A(1.2, -1.2, 9.0), KN_L + A(-0.7, 0.3, 0.9)], [A(-2.4, -4.2, 6.7), A(-0.9, -3.6, 5.0), A(1.0, -3.4, 4.8), A(2.4, -3.4, 6.4)], 0.35, 3, half, 0.8, 0.4, -0.2, (0, -1, 0), 10), k=0.2)
    f.add(cloth([A(-2.3, 2.4, 8.4), A(0, 3.6, 8.4), A(2.3, 2.4, 8.4)], [A(-4.2, 6.6, 3.0), A(0, 8.0, 2.2), A(4.4, 6.4, 3.2)], 0.5, 3, half, 1.0, 1.3, 0.8, (0, 1, 0.6), 11), k=0.25)
    # straw-rope sash
    for dz in (0.0, 0.66):
        f.add(rod([A(2.3 * math.cos(t), 0.75 - 0.35 * dz + 2.2 * math.sin(t), 9.3 + dz + 0.35 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 15)], [0.44, 0.44], 4), k=0.05)
    if not config.FDM:
        for j in range(26):  # lay of the rope
            t = 2 * math.pi * j / 26
            p = A(2.68 * math.cos(t), 0.6 + 2.58 * math.sin(t), 9.62 + 0.35 * math.sin(t))
            f.sub(_limb([p + A(0, 0, 0.7) + A(-math.sin(t), math.cos(t), 0) * 0.22, p - A(0, 0, 0.6) - A(-math.sin(t), math.cos(t), 0) * 0.22], [0.06, 0.06], 2), k=0.08)
    # gourd at her hip
    g = A(3.0, 1.7, 8.9)
    f.add(rod([g + A(-0.6, -0.4, 0.6), g], [0.36, 0.36], 3), k=0.05)
    f.add(rod([g, g + A(0.3, 0.2, -0.7)], [0.42, 0.45], 3), k=0.05)
    f.add(Sphere(g + A(0.45, 0.3, -1.2), 0.75), k=0.12)
    f.add(Sphere(g + A(0.7, 0.45, -2.4), 1.05), k=0.18)


def _sleeve(f, sh, el, hd, seed, drop):
    pick = config.fdm_pick
    d = _n(hd - el)
    m = el + d * 0.6
    f.add(_folded([sh, (sh + el) / 2, el, m], [1.25, 1.35, 1.55, 1.8], [0.05, 0.12, 0.2, 0.2], 6, 0.5, seed, 8, 0.25), k=0.25)
    open_end(f, m - d * 0.05, d, 1.7, 0.7, 0.4, seed, pick(1.2, 1.4))
    f.add(cloth([(sh + el) / 2 + A(0, 0.1, -0.8), el + A(0, 0.1, -1.0), el + d * 0.5 + A(0, 0, -0.9)], drop, 0.3, 1.5, pick(0.4, 0.58), 1.2, seed, 0.3, (0.2, 1, 0)), k=0.25)


def _claws_on_fist(f, hd, ax, out):
    """Long nails standing out from the curled fingers."""
    ax = _n(ax)
    out = _n(A(out) - ax * float(np.dot(out, ax)))
    t = np.cross(ax, out)
    for i in range(config.fdm_pick(4, 0)):
        c = hd + ax * (i - 1.5) * 0.5 + (out * math.cos(3.7) + t * math.sin(3.7)) * 0.66
        f.add(_limb([c, c + out * 0.35 - t * 0.35, c + out * 0.75 - t * 0.35], [0.32, 0.31, 0.29], 3), k=0.06)


def _knife(f):
    """Broad single-edged blade with a square tang wrapped in cord."""
    pick = config.fdm_pick
    d = KNIFE
    n = _n(A(0.35, 0.93, 0.0) - d * float(np.dot(A(0.35, 0.93, 0.0), d)))
    v = np.cross(n, d)
    r = config.r_haft(0.46)
    f.add(Cone(HD_R - d * 1.7, HD_R + d * 1.6, r, r), k=0.05)
    f.add(Sphere(HD_R - d * 1.8, 0.62), k=0.05)
    f.add(Torus(HD_R + d * 1.55, d, 0.42, 0.3), k=0.05)
    c = HD_R + d * 1.6

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        a, b, w = (k[0] * q[0] + k[1] * q[1] + k[2] * q[2] for k in (d, v, n))
        t = np.clip(a / 6.4, 0, 1)
        back = -0.62 - 0.12 * t
        edge = 0.75 + 0.95 * t ** 0.8
        g = smax(smax(b - edge, back - b, 0.06), np.maximum(a - 6.4 + 0.55 * np.clip(back + 1.6 - b, 0, 3) * 0.6, -a - 0.3), 0.12)
        for a0, r0 in ((2.1, 0.3), (4.4, 0.36)):  # nicks
            g = np.maximum(g, pick(1, 0) * (r0 - np.hypot(a - a0, b - edge - 0.08)) + (pick(1, 0) - 1) * 9)
        half = pick(0.42, 0.62) - pick(0.08, 0.03) * np.clip((b - edge + 0.9) / 0.9, 0, 1)
        return smax(g * 0.85, np.abs(w) - half, 0.08) * 0.9
    f.add(Func(fn, np.minimum(c, c + d * 6.6) - 2.4, np.maximum(c, c + d * 6.6) + 2.4), k=0.03)
    _fist(f, HD_R, d, A(-0.7, 0.75, 0), r, 1)
    _claws_on_fist(f, HD_R, d, A(-0.7, 0.75, 0))


def _fish(f, tail, d, n, L, bite=False, k=0.05):
    """Mackerel hanging from its tail at `tail`, head along d, flank facing n."""
    pick = config.fdm_pick
    d = _n(d)
    n = _n(A(n) - d * float(np.dot(n, d)))
    v = np.cross(n, d)  # toward the back
    F = Local(tail, np.stack([v, n, d], 1), L / 6.0)
    f.add(F.ell((0, 0, 3.55), (1.02, 0.7, 2.3)), k=k)
    f.add(rod([F.p((0, 0, 0.6)), F.p((0, 0, 1.6)), F.p((0, 0, 3))], [0.4, 0.5, 0.72], 4), k=0.2)
    f.add(rod([F.p((0, 0, 4.4)), F.p((0.02, 0, 5.4)), F.p((0.05, 0, 5.95))], [0.72, 0.55, 0.36], 4), k=0.2)
    for s in (-1, 1):
        f.add(rod([F.p((0, 0, 0.7)), F.p((s * 0.6, 0, -0.1)), F.p((s * 1.15, 0, -0.8))], [0.36, pick(0.38, 0.56), pick(0.3, 0.56)], 4), k=0.08)
    f.add(rod([F.p((0.75, 0, 3.0)), F.p((1.3, 0, 2.7))], [0.42, pick(0.3, 0.56)], 3), k=0.1)
    if not config.FDM:
        for z, x in ((1.9, 0.62), (1.9, -0.6)):  # finlets
            f.add(rod([F.p((x * 0.6, 0, z)), F.p((x * 1.25, 0, z - 0.3))], [0.32, 0.27], 3), k=0.06)
        for s in (-1, 1):
            f.sub(Torus(F.p((0.0, s * 0.95, 5.1)), n, 0.24 * F.s, 0.07), k=0.03)  # eye
            f.sub(_limb([F.p((0.75, s * 0.42, 4.55)), F.p((0.1, s * 0.78, 4.3)), F.p((-0.75, s * 0.42, 4.55))], [0.08, 0.1, 0.08], 5), k=0.05)  # gill
            for i in range(5):  # stripes of the back
                z = 1.9 + 0.5 * i
                f.sub(_limb([F.p((0.95, s * 0.4, z)), F.p((0.55, s * 0.72, z + 0.18)), F.p((0.2, s * 0.8, z - 0.05))], [0.09, 0.09, 0.05], 4), k=0.05)
    if bite:
        c = F.p((-1.25, 0, 3.4))
        f.sub(Sphere(c, 1.0), k=0.03)
        for a in pick((-0.9, -0.3, 0.3, 0.9), ()):
            f.sub(_limb([c + (v * math.cos(a) + d * math.sin(a)) * 1.0 + n * 1.3, c + (v * math.cos(a) + d * math.sin(a)) * 1.0 - n * 1.3], [0.2, 0.2], 2), k=0.03)


def _head(f):
    L, pick = HEAD, config.fdm_pick
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(L.ell((0, 0.35, 0.6), (1.5, 1.7, 1.5)), 0.2)
    ad(L.ell((0, -0.45, -0.45), (1.3, 1.25, 1.2)), 0.4)
    ad(_limb([L.p((-1.25, 0.1, -0.6)), L.p((-0.9, -0.95, -1.75)), L.p((0, -1.75, -2.1)), L.p((0.9, -0.95, -1.75)), L.p((1.25, 0.1, -0.6))], [0.42, 0.44, 0.5, 0.44, 0.42], 6), 0.25)
    ad(L.ell((0, -0.5, -1.5), (0.95, 0.95, 0.7)), 0.3)
    ad(L.ell((0.05, -2.0, -2.2), (0.36, 0.4, 0.36)), 0.2)  # jutting chin
    # mouth split to the ears
    cut(L.ell((0, -1.35, -1.15), (0.85, pick(0.95, 0.6), pick(0.52, 0.42))), pick(0.08, 0.2))
    for s in (-1, 1):
        cut(_limb([L.p((s * 0.5, -1.75, -1.15)), L.p((s * 1.1, -1.25, -0.95)), L.p((s * 1.6, -0.4, -0.42))], [pick(0.5, 0.36), pick(0.4, 0.3), 0.16], 6), pick(0.06, 0.15))
        ad(_limb([L.p((0, -1.78, -0.6)), L.p((s * 0.75, -1.5, -0.62)), L.p((s * 1.3, -0.75, -0.42)), L.p((s * 1.5, -0.2, -0.12))], [pick(0.28, 0.42), pick(0.28, 0.4), 0.26, 0.22], 6), pick(0.14, 0.3))  # upper lip
        cut(L.ell((s * 0.62, -1.55, 0.3), (0.44, 0.42, 0.36)), 0.14)
        ad(L.sphere((s * 0.62, -1.14, 0.28), 0.4), 0.0)
        cut(L.sphere((s * 0.58, -1.62, 0.26), pick(0.16, 0.2)), 0.02)
        ad(_limb([L.p((s * 0.2, -1.45, 0.05)), L.p((s * 0.62, -1.46, -0.12)), L.p((s * 1.05, -1.1, 0.12))], [0.13, 0.17, 0.12], 5), 0.06)  # bag
        ad(_limb([L.p((s * 0.12, -1.68, 0.55)), L.p((s * 0.6, -1.62, 0.78)), L.p((s * 1.25, -0.95, 0.95))], [0.3, 0.31, 0.2], 6), 0.12)  # brow
        ad(L.ell((s * 1.1, -0.9, 0.0), (0.42, 0.45, 0.32)), 0.18)  # cheekbone
        ad(_limb([L.p((s * 1.5, 0.3, 0.55)), L.p((s * 1.85, 0.35, 0.2)), L.p((s * 1.7, 0.15, -0.9))], [0.42, 0.4, 0.32], 6), 0.12)  # ear
        if not config.FDM:
            cut(_limb([L.p((s * 0.35, -1.85, -0.2)), L.p((s * 0.8, -1.5, -0.32)), L.p((s * 1.3, -0.95, -0.25))], [0.07, 0.09, 0.05], 5), 0.06)
            cut(_limb([L.p((s * 0.12, -1.95, 0.75)), L.p((s * 0.16, -1.8, 1.05))], [0.08, 0.05], 3), 0.05)
    ad(_limb([L.p((0, -1.6, 0.5)), L.p((0.03, -2.2, 0.08)), L.p((0.02, -2.4, -0.42))], [0.2, pick(0.32, 0.5), pick(0.31, 0.52)], 6), 0.12)  # hooked nose
    for s in (-1, 1):
        ad(L.sphere((s * 0.26, -1.95, -0.28), 0.23), 0.08)
    if not config.FDM:
        ad(L.sphere((0.28, -2.15, 0.2), 0.2), 0.05)  # wart
        for z in (1.15, 1.45):
            y = -1.7 * math.sqrt(max(1 - ((z - 0.6) / 1.5) ** 2, 0)) + 0.35
            cut(_limb([L.p((-0.8, y + 0.25, z - 0.1)), L.p((0, y, z + 0.05)), L.p((0.8, y + 0.25, z - 0.1))], [0.05, 0.09, 0.05], 5), 0.06)
    # tongue and the last teeth
    ad(_limb([L.p((0.1, -0.5, -1.35)), L.p((0.2, -1.5, -1.3)), L.p((0.42, -2.2, -1.6)), L.p((0.5, -2.35, -2.3))], [0.46, pick(0.44, 0.56), pick(0.4, 0.56), pick(0.3, 0.56)], 6), 0.06)
    for x, y, z, dz in pick(((-0.7, -1.45, -0.68, -0.62), (-0.25, -1.62, -0.68, -0.4), (0.32, -1.6, -0.68, -0.38), (0.85, -1.35, -0.65, -0.55), (-0.95, -1.2, -1.6, 0.6), (-0.42, -1.6, -1.75, 0.5), (0.98, -1.15, -1.6, 0.5)), ((-0.6, -1.45, -0.7, -0.5),)):
        ad(L.cone((x, y, z), (x, y - 0.02, z + dz), pick(0.27, 0.56), pick(0.22, 0.56)), 0.06)
    f.apply_ops(ops)


def _snake(f, p, d, up):
    """Small snake's head on the end of a lock."""
    pick = config.fdm_pick
    d = _n(d)
    u = _n(A(up) - d * float(np.dot(up, d)))
    S = Local(p, np.stack([np.cross(d, u), d, u], 1), 1.0)
    f.add(S.ell((0, 0.5, 0.05), (0.72, 0.85, 0.46)), k=0.12)
    f.add(S.ell((0, 1.2, 0.12), (0.46, 0.62, 0.34)), k=0.12)
    f.add(_limb([S.p((0, 0.5, -0.25)), S.p((0, 1.45, pick(-0.55, -0.35)))], [0.42, 0.3], 3), k=0.05)
    if not config.FDM:
        f.sub(S.ell((0, 1.6, -0.2), (0.7, 0.75, 0.08), rot_matrix(-14, 0, 0)), k=0.03)
    for s in (-1, 1):
        f.add(S.sphere((s * 0.44, 0.75, 0.36), 0.24), k=0.03)


def _hair(f, rng):
    """Mane on end: a comb of locks fanned round the back of the head, tips curling."""
    L, pick = HEAD, config.fdm_pick
    f.add(L.ell((0, 0.75, 0.75), (1.75, 1.6, 1.65)), k=0.15)
    rows = pick(((-100, 100, 11, 0.35, 5.0), (-92, 92, 9, 1.1, 6.2), (-75, 75, 7, 1.8, 6.6)), ((-98, 98, 7, 0.45, 4.8), (-80, 80, 5, 1.5, 6.0)))
    n = 0
    for a0, a1, m, back, ln in rows:
        for i in range(m):
            a = math.radians(a0 + (a1 - a0) * i / (m - 1) + rng.uniform(-5, 5))
            o = A(math.sin(a), 0, math.cos(a))
            l = ln * rng.uniform(0.75, 1.1) * (0.72 if abs(a) < 0.35 else 1.0)
            b = 0.35 + 0.55 * back
            side = np.cross(o, (0, 1.0, 0)) * (1 if i % 2 else -1)
            snake = (back == 1.1 and i in (1, 4, 7)) if not config.FDM else (back == 1.5 and i in (0, 4))
            P = [L.p(o * 1.05 + A(0, back - 0.45, 0.6)), L.p(o * 1.75 + A(0, back, 0.6)), L.p(o * (1.7 + l * 0.32) + A(0, back + b * 0.8, 0.5) + side * 0.12), L.p(o * (1.7 + l * 0.55) + A(0, back + b * 1.7, 0.25) - side * 0.2)]
            P.append(P[-1] + (P[-1] - P[-2]) * 0.8 + side * 0.45 + A(0, 0, -0.25))
            for q in range(1, 5):  # keep inside the base's column
                r = np.hypot(P[q][0], P[q][1])
                if r > 11.4:
                    P[q][:2] *= 11.4 / r
            tip = pick(0.29, 0.56) if not snake else 0.42
            f.add(rod(P, [0.8, 1.0, 0.86, 0.58, tip], 8), k=0.12)
            if not config.FDM:
                for s in (-1, 1):
                    w = _n(np.cross(P[2] - P[1], (0, 1.0, 0.2))) * 0.55 * s + A(0, -0.3, 0)
                    f.add(rod([P[1] + w, P[2] + w * 1.1, P[3] + w * 0.8, P[4] * 0.75 + P[3] * 0.25 + w * 0.5], [0.52, 0.5, 0.42, 0.3], 8), k=0.1)
            if snake:
                _snake(f, P[-1], P[-1] - P[-2] + A(0, -0.9, 0), A(0, 0.2, 1.0))
            n += 1
    for i in range(pick(7, 5)):  # and down the back
        x = (i / pick(6, 4) - 0.5) * 2
        P = [L.p((x * 1.1, 1.5, 1.5)), L.p((x * 1.7, 2.6, 0.7)), L.p((x * 2.4, 3.3 + 0.3 * (i % 2), -0.9)), L.p((x * 3.0, 3.5 + 0.7 * (i % 2), -2.6)), L.p((x * 3.8, 4.6, -3.6 - 0.8 * (i % 2)))]
        f.add(rod(P, [0.85, 1.0, 0.9, 0.65, pick(0.3, 0.56)], 8), k=0.15)
        if not config.FDM:
            for s in (-1, 1):
                w = A(0.5 * s, 0.3, 0.1)
                f.add(rod([P[1] + w, P[2] + w * 1.1, P[3] + w, P[4] + w * 0.6 + A(0, 0, 0.5)], [0.5, 0.48, 0.42, 0.3], 8), k=0.1)
    for s in (-1, 1):  # thin locks past the cheeks
        f.add(rod([L.p((s * 1.2, -0.7, 1.5)), L.p((s * 1.75, -0.8, 0.6)), L.p((s * 1.75, -0.7, -0.9)), L.p((s * 2.2, -0.9, -2.3))], [0.42, 0.4, 0.36, pick(0.29, 0.56)], 6), k=0.08)


# ------------------------------------------------------------------ the pass
def _ox_skull(g):
    S, pick = SKULL, config.fdm_pick
    g.add(S.ell((0, 0.9, 0.4), (1.55, 1.5, 1.05)), k=0.05)
    g.add(rod([S.p((0, 0.3, 0.45)), S.p((0, -1.5, 0.1)), S.p((0, -3.2, -0.35))], [1.2, 0.85, 0.72], 5), k=0.3)
    for s in (-1, 1):
        g.sub(S.ell((s * 1.15, -0.25, 0.5), (0.42, 0.55, 0.42)), k=0.08)
        g.add(Torus(S.p((s * 1.02, -0.25, 0.5)), S.R @ A(s, -0.15, 0.25), 0.55, 0.2), k=0.08)
        g.sub(S.ell((s * 0.34, -3.35, 0.0), (0.2, 0.62, 0.24)), k=0.05)
        g.add(rod([S.p((s * 1.1, 1.1, 0.8)), S.p((s * 2.3, 1.2, 1.0)), S.p((s * 3.2, 0.7, 1.7)), S.p((s * 3.3, 0.1, 2.7))], [0.72, 0.6, 0.45, pick(0.29, 0.56)], 7), k=0.12)
        if not config.FDM:
            g.sub(_limb([S.p((s * 0.7, -1.2, -0.3)), S.p((s * 0.75, -2.8, -0.75))], [0.12, 0.08], 3), k=0.06)
    g.add(Torus(S.p((0, -3.75, -0.55)), S.R @ A(1, 0.2, 0.2), 0.7, pick(0.3, 0.56)), k=0.04)  # nose ring


def _basket(g):
    """The driver's fish basket on its side."""
    pick = config.fdm_pick
    c, ax = A(7.4, -4.6, 2.0), _n(A(-0.45, -0.85, -0.12))
    L, r0, r1 = 4.0, 1.6, 2.1
    M = np.stack([_n(np.cross(ax, (0, 0, 1.0))), np.cross(ax, _n(np.cross(ax, (0, 0, 1.0)))), ax], 1)
    b = c - ax * L * 0.55

    def fn(X, Y, Z):
        q = (X - b[0], Y - b[1], Z - b[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        rr, a = np.hypot(x, y), np.arctan2(y, x)
        R = r0 + (r1 - r0) * z / L + 0.12 * np.sin(math.pi * np.clip(z / L, 0, 1))
        weave = pick(0.11, 0.0) * np.sin(z * 5.2) * np.sign(np.sin(a * 9))
        out = smax(rr - R - weave, np.maximum(z - L, -z), 0.15)
        inn = np.maximum(rr - R + pick(0.75, 1.1), 0.9 - z)
        return np.maximum(out, -inn) * 0.75
    e = 3.0
    g.add(Func(fn, np.minimum(b, b + ax * L) - e, np.maximum(b, b + ax * L) + e), k=0.06)
    g.add(Torus(b + ax * L, ax, r1 - 0.15, pick(0.38, 0.56)), k=0.06)
    # shoulder rope trailing off, snapped
    p = b + ax * 0.6 + M[:, 1] * -1.5
    if p[2] < c[2]:
        p = b + ax * 0.6 + M[:, 1] * 1.5
    g.add(rod([p, p + A(1.0, 0.6, 0.2), p + A(1.4, 1.7, -1.2), A(9.2, 1.4, 0.8), A(8.0, 3.4, 0.7), A(8.8, 5.2, 0.6)], [0.42, 0.42, 0.42, 0.42, 0.42, pick(0.36, 0.56)], 7), k=0.06)
    m = b + ax * L
    _fish(g, m - ax * 2.0 + A(0, 0, -0.7), ax + A(0.15, 0, -0.18), A(0.2, 0.0, 1.0), 5.0)


def _bones(g):
    """A mackerel she has finished: head, spine and tail."""
    pick = config.fdm_pick
    a, d = A(-0.6, -9.4, 0.62), _n(A(1.0, -0.12, 0))
    v = A(-d[1], d[0], 0)
    g.add(rod([a, a + d * 3.9], [pick(0.3, 0.56)] * 2, 3), k=0.05)
    g.add(Ellipsoid(a - d * 0.6, (1.0, 0.72, 0.5), np.stack([d, v, A(0, 0, 1.0)], 1)), k=0.06)
    if not config.FDM:
        g.sub(Sphere(a - d * 0.7 + A(0, 0, 0.55), 0.22), k=0.03)
    for i in range(pick(5, 3)):
        c = a + d * (0.75 + pick(0.6, 1.0) * i)
        w = 0.95 - 0.12 * i
        for s in (-1, 1):
            g.add(rod([c, c - d * 0.25 + v * s * w - A(0, 0, 0.12)], [0.32, pick(0.3, 0.56)], 3), k=0.06)
    for s in (-1, 1):
        g.add(rod([a + d * 3.8, a + d * 4.7 + v * s * 0.75], [0.34, pick(0.3, 0.56)], 3), k=0.05)


def _pass(g, R, seed, rng):
    pick = config.fdm_pick
    g.add(ground(R, "earth", seed))
    g.add(_rock((0.2, 0.4, 0.2), (6.6, 6.2, TOP - 0.2), seed + 1, 18), k=0.1)
    g.add(_rock((-1.6, -3.6, 0.0), (5.4, 4.2, 2.4), seed + 2, 16), k=0.1)
    g.add(_rock((3.6, 4.8, 0.0), (4.8, 4.2, 2.8), seed + 3, 16), k=0.1)
    g.add(_rock((-6.8, 3.6, 0.0), (3.4, 3.6, 2.4), seed + 4, 14), k=0.1)
    g.add(_rock((-9.0, -2.2, 0.0), (1.9, 2.0, 1.2), seed + 5, 12), k=0.1)
    _ox_skull(g)
    _basket(g)
    _bones(g)
    for x, y, h in ((-6.4, 8.4, 3.0), (7.6, 7.6, 3.2), (-9.8, 0.8, 2.4), (-8.0, -6.8, 2.4)):  # mountain grass
        for j in range(pick(7, 4)):
            t = 2 * math.pi * j / pick(7, 4) + x
            o = A(math.cos(t), math.sin(t), 0)
            b = lay(g, x + 0.3 * o[0], y + 0.3 * o[1], -0.25)
            q = b + o * h * 0.55 + A(0, 0, h * rng.uniform(0.7, 1.0))
            if np.hypot(q[0], q[1]) > 11.7:
                q[:2] *= 11.7 / np.hypot(q[0], q[1])
            g.add(rod([b, (b + q) / 2 + A(0, 0, 0.35 * h * 0.5), q], [0.42, 0.4, pick(0.28, 0.56)], 5), k=0.1)
    for i in range(16):  # scree
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(8.8, 11.2)
        p = lay(g, r * math.cos(a), r * math.sin(a), 0.05)
        if p[2] < 1.0:
            g.add(_rock(p, A(1, 0.9, 0.7) * rng.uniform(0.45, 0.85), seed + 20 + i, 10), k=0.05)


def build(seed=2525):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    rng = np.random.default_rng(seed)
    f = new_field(META["diam"], 28.0)
    g = new_field(META["diam"], 13.0)
    _pass(g, R_top, seed, rng)
    _kimono(f)
    _body(f)
    _kimono2(f)
    _sleeve(f, SH_R, EL_R, HD_R, 1, [A(-4.2, 0.6, 9.6), A(-6.6, 1.6, 8.9), A(-7.6, 1.0, 10.0)])
    _sleeve(f, SH_L, EL_L, HD_L, 3, [A(4.4, -0.4, 8.6), A(6.6, -1.0, 7.6), A(7.6, -2.8, 8.2)])
    arm(f, SH_R, EL_R, HD_R - _n(HD_R - EL_R) * 0.7)
    arm(f, SH_L, EL_L, HD_L - _n(HD_L - EL_L) * 0.7)
    _head(f)
    _hair(f, rng)
    _knife(f)
    pick = config.fdm_pick
    # the bitten mackerel in her left fist
    _fish(f, HD_L + A(0, 0, 0.25), A(0.06, -0.12, -1.0), A(-0.15, -1.0, 0.1), pick(6.6, 7.4), True)
    _fist(f, HD_L, A(0, 0, 1.0), A(0.3, 1.0, 0), config.fdm_pick(0.42, 0.56), 1)
    _claws_on_fist(f, HD_L, A(0, 0, 1.0), A(0.3, 1.0, 0))
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 0.5, 2.4))[2])
    return m


def measure_height(m):
    """Crown of the head above the base top (standing hair and knife excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamauba.py",
#  "items": [
#   {"id": "detail:yamauba", "name": "Yamauba", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/yamauba.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["clawed hands", "ragged kimono", "snake-headed locks", "splitting grin", "wild white hair"],
#     "gear": ["fish basket", "gourd", "mackerel"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a crag, knife cocked, a bitten mackerel in her fist"],
#     "race": ["yamauba"],
#     "role": ["mountain hag"],
#     "weapons": ["carving knife"]}}
#  ]}
# ///
