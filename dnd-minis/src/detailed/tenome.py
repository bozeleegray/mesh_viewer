"""Tenome, Medium, 25 mm base: the hand-eyes of Japanese folklore, the ghost of a blind man robbed and murdered in a field,
who hunts at night for his killers. His face has no eyes; an eye has opened in the palm of each hand.

Second detail pass, sculpted from scratch:
- Pose: he has heard you. A long, low lunge out of the pampas grass, one palm thrust at the viewer and the other flung up
  to look over the plumes, the blind face stretched forward in a howl.
- Hands: oversized and long-fingered, with a bulging eye between heavy lids in each palm.
- Head: bald and wrinkled, skin grown over the sockets, hollow cheeks, a hooked nose, stumps of teeth, a wisp of beard.
- Dress: a torn robe fallen off one shoulder over his ribs, knotted rope sash, sleeves and tails streaming in the wind.
- Base: a night field: pampas bent by the wind, and the scene of the murder: his snapped staff, a skull in the grass and
  the emptied purse with its square-holed coins.
In FDM the fingers and grass are thicker and fewer, and the teeth, wrinkles and the tassels of the plumes are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Local, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _hand, _limb
from detailed.tengu import _folded
from detailed.yokai_kit import A, arm, cloth, finish, ground, lay, leg, merge, new_field, on, open_end, robe, rod

META = {"name": "Tenome", "diam": 25.0, "size": "M", "height": 19.4, "color": (176, 166, 150)}
TAGS = {"category": "monster", "race": "tenome", "creature_type": "undead", "role": "avenger",
        "weapons": [], "gear": ["broken staff", "purse"], "armor": "none",
        "features": ["eyes in the palms", "eyeless face", "gaunt", "tattered robe"],
        "pose": "lunging out of the pampas grass, one palm thrust forward and one raised to see"}
HEAD_TOP = None

HEAD = Local((-0.2, -5.0, 16.7), rot_matrix(-6, 7, -5), 1.22)
CHEST = Local((0.1, -1.9, 12.9), rot_matrix(32, 0, -6), 1.0)
SH_R, EL_R, WR_R = A(-2.7, -2.7, 14.0), A(-6.0, -4.0, 12.1), A(-6.3, -7.0, 14.0)
SH_L, EL_L, WR_L = A(2.8, -1.7, 14.1), A(6.2, -0.4, 15.2), A(7.3, -1.9, 19.0)


def _body(f):
    pick = config.fdm_pick
    leg(f, A(-1.2, 0.3, 8.6), A(-2.6, -4.3, 6.0), A(-2.6, -4.6, 1.3), (-0.12, -1.0), 0.25, 1.05)
    leg(f, A(1.3, 1.2, 8.4), A(2.8, 2.6, 4.4), A(3.0, 6.6, 1.5), (0.25, -1.0), 0.25, 1.05)
    # chest, bare on the right side
    C = CHEST
    f.add(_limb([A(0, 0.8, 8.8), A(0.1, -0.2, 11.0), C.p((0, 0, 0.4)), C.p((0, 0.2, 2.0))], [1.75, 1.6, 2.0, 1.5], 7), k=0.3)
    f.add(C.ell((0, 0, 0.3), (2.35, 1.6, 2.2)), k=0.4)
    f.add(_limb([SH_R, C.p((0, 0.35, 2.0)), SH_L], [1.0, 1.15, 1.0], 6), k=0.4)
    f.add(_limb([C.p((0, 0.3, 1.9)), HEAD.p((0, 0.9, -0.6))], [1.05, 0.95], 4), k=0.35)
    for s in (-1, 1):
        f.add(_limb([C.p((s * 0.4, -1.2, 1.75)), HEAD.p((s * 0.9, 0.3, -0.7))], [0.32, 0.32], 3), k=0.15)  # neck cords
        f.add(_limb([C.p((s * 0.25, -1.45, 1.75)), C.p((s * 1.4, -1.15, 2.05)), C.p((s * 2.5, -0.1, 1.9))], [0.34] * 3, 5), k=0.15)  # collarbones
    for i in range(pick(5, 4)):  # ribs
        z = 1.15 - pick(0.62, 0.78) * i
        for s in (-1, 1):
            P = [on(f, C.p((0, 0, z)), C.R @ A(s * a, -b, e)) for a, b, e in ((0.15, 1, -0.12), (0.7, 0.8, 0.0), (1.0, 0.15, 0.15))]
            f.add(_limb(P, [pick(0.26, 0.56), pick(0.3, 0.56), 0.24], 5), k=0.14)
    f.sub(_limb([C.p((0, -1.75, 1.3)), C.p((0, -1.85, -0.9))], [0.14, 0.2], 3), k=0.15)
    for i in range(6):  # spine
        f.add(Sphere(on(f, C.p((0, 0, 1.6 - 0.75 * i)), C.R @ A(0, 1, 0.1)), 0.42), k=0.15)


def _skirt(f):
    pick = config.fdm_pick
    half = pick(0.38, 0.58)
    # skirt: hitched over the front thigh, dragged out along the back leg
    for P, sd in (([A(-0.8, 0.4, 9.6), A(-1.7, -1.8, 8.1), A(-2.5, -3.9, 6.6), A(-3.0, -5.2, 5.4)], 1), ([A(0.8, 0.9, 9.6), A(2.0, 1.9, 7.0), A(2.7, 2.9, 4.9), A(3.0, 4.0, 3.2)], 3)):
        d = _n(P[2] - P[1])
        f.add(_folded(P, [1.8, 2.0, 2.25, 2.5], [0.05, 0.12, 0.2, 0.24], 7, 0.5, sd, 8, 0.25), k=0.35)
        open_end(f, P[2] + d * 0.5, d, 2.3, 1.2, 0.8, sd)
    f.add(robe([(7.4, 0.1, 0.8, 2.6, 2.35), (9.0, 0.0, 0.6, 2.25, 1.95), (10.4, 0.05, 0.0, 2.05, 1.75)], 9, ((7, 0.25), (11, 0.08))), k=0.35)


def _robe(f):
    pick = config.fdm_pick
    half = pick(0.38, 0.58)
    # upper robe: over the left shoulder, slipped off the right one to the waist
    f.add(cloth([A(0.0, -3.5, 14.9), A(1.7, -3.7, 14.6), A(3.1, -2.3, 14.8), A(3.0, -0.4, 14.9), A(0.8, 0.4, 14.9)],
                [A(-1.2, -2.0, 10.0), A(1.2, -2.0, 9.8), A(2.4, -0.3, 9.6), A(1.8, 1.8, 9.4), A(-0.3, 2.3, 9.6)], 0.3, 4, half, 0.0, 0.4, -0.5, (0.1, 1, 0)), k=0.18)
    f.add(rod([A(0.8, 0.9, 14.9), A(1.3, -1.9, 15.4), A(0.7, -3.75, 14.4), A(-0.6, -3.4, 12.2), A(-1.5, -2.0, 10.2)], [0.45, 0.42, 0.42, 0.42, 0.4], 7), k=0.15)
    f.add(_folded([A(-1.0, -1.9, 10.7), A(-2.4, -0.4, 10.6), A(-1.6, 1.6, 10.9), A(0.4, 2.1, 11.2)], [0.55, 0.95, 0.95, 0.6], [0.1, 0.2, 0.2, 0.1], 6, 0.5, 2, 8), k=0.2)  # fallen half
    # tails streaming back
    for x0, x1, x2, x3, z, y, sd in ((-2.0, 0.3, -4.6, -0.6, 4.4, 9.4, 0.3), (0.0, 2.2, 0.2, 4.4, 5.9, 9.0, 2.0)):
        f.add(cloth([A(x0, 1.7, 9.6), A((x0 + x1) / 2, 2.3, 9.6), A(x1, 1.7, 9.6)], [A(x2, y - 1.0, z - 0.8), A((x2 + x3) / 2, y, z), A(x3, y - 0.6, z - 0.3)],
                    0.5, 2, half, 1.2, sd, 1.0, (0, 0.4, 1)), k=0.15)
    # rope sash with its knot
    for dz, r in ((0.0, 0.42), (0.62, 0.42)):
        f.add(rod([A(0.05 + 2.35 * math.cos(t), 0.3 - 0.35 * dz + 2.05 * math.sin(t), 9.7 + dz + 0.25 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 13)], [r, r], 4), k=0.05)
    kn = A(1.0, -1.9, 9.9)
    f.add(Sphere(kn, 0.72), k=0.1)
    f.add(rod([kn, kn + A(0.5, -0.5, -1.4), kn + A(1.4, 0.0, -3.0)], [0.42, 0.4, 0.42], 6), k=0.06)
    f.add(rod([kn, kn + A(-0.4, -0.6, -1.2), kn + A(0.2, -0.7, -2.4)], [0.42, 0.4, 0.42], 6), k=0.06)


def _sleeve(f, sh, el, wr, tip, seed):
    """Wide sleeve fallen back to the elbow of a raised arm, its torn mouth streaming."""
    pick = config.fdm_pick
    d = _n(wr - el)
    m = el + d * 0.9
    f.add(_folded([sh * 0.8 + el * 0.2, (sh + el) / 2 + A(0, 0, -0.2), el, m], [1.3, 1.5, 1.7, 1.9], [0.05, 0.12, 0.2, 0.2], 6, 0.5, seed, 8, 0.25), k=0.25)
    open_end(f, el + d * 0.75, d, 1.75, 0.7, 0.4, seed, pick(1.2, 1.3))
    f.add(cloth([(sh + el) / 2 + A(0, 0.2, -0.8), el + A(0, 0.2, -1.0), m + A(0, 0.1, -0.7)], [tip + (sh - el) * 0.45, tip, tip + d * 1.2], 0.35, 1.5, pick(0.38, 0.58), 1.0, seed, 0.5, (0.3, 1, 0)), k=0.3)


def _eye_hand(f, wr, d, palm, thumb, curls, s):
    pick = config.fdm_pick
    d = _n(d)
    pn = _n(A(palm) - d * float(np.dot(palm, d)))
    sd = np.cross(pn, d)
    f.apply_ops(_hand(wr, d, palm, curls, 0.3, s, thumb))
    M = np.stack([sd, pn, d], 1)
    E = Local(wr + d * 0.98 * s + pn * 0.36 * s, M, s)  # local: x across, y out of the palm, z to the fingers
    f.add(E.ell((0, 0, 0), (0.98, 0.42, 0.98)), k=0.15)  # swollen palm
    f.sub(E.ell((0, 0.44, 0), (0.72, 0.24, 0.46)), k=0.08)
    f.add(E.sphere((0, pick(0.08, 0.36), 0), pick(0.54, 0.56)), k=0.0)
    f.sub(E.sphere((0, pick(0.72, 1.0), 0), pick(0.19, 0.25)), k=0.02)
    for q in (-1, 1):  # lids
        f.add(_limb([E.p((-0.86, 0.3, 0)), E.p((-0.42, 0.55, q * pick(0.4, 0.54))), E.p((0.0, 0.63, q * pick(0.52, 0.7))), E.p((0.42, 0.55, q * pick(0.4, 0.54))), E.p((0.86, 0.3, 0))], [pick(0.16, 0.24) * s] + [pick(0.215, 0.3) * s] * 3 + [pick(0.16, 0.24) * s], 5), k=pick(0.12, 0.3))


def _head(f):
    L, pick = HEAD, config.fdm_pick
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(L.ell((0, 0.35, 0.7), (1.55, 1.85, 1.6)), 0.2)
    ad(L.ell((0, -0.5, -0.4), (1.2, 1.2, 1.35)), 0.4)
    # howling jaw
    ad(_limb([L.p((-1.05, 0.1, -0.7)), L.p((-0.85, -0.9, -2.0)), L.p((0, -1.55, -2.45)), L.p((0.85, -0.9, -2.0)), L.p((1.05, 0.1, -0.7))], [0.42, 0.42, 0.48, 0.42, 0.42], 6), 0.25)
    ad(L.ell((0, -0.4, -1.75), (0.85, 0.9, 0.7)), 0.3)
    cut(L.ell((0, -1.45, -1.32), (0.62, pick(0.95, 0.6), pick(0.78, 0.65))), pick(0.1, 0.2))
    ad(L.ell((0, -0.95, -1.95), (0.42, 0.6, 0.28)), 0.12)  # tongue
    ad(_limb([L.p((-0.75, -1.15, -0.95)), L.p((0, -1.6, -0.6)), L.p((0.75, -1.15, -0.95))], [0.2, 0.26, 0.2], 5), 0.12)  # lip
    for s in (-1, 1):
        cut(L.ell((s * 0.62, -1.62, 0.22), (0.52, 0.42, 0.42)), 0.2)  # sockets, skinned over
        ad(L.ell((s * 0.62, -1.02, 0.2), (0.42, 0.28, 0.32)), 0.2)
        ad(_limb([L.p((s * 0.1, -1.62, 0.7)), L.p((s * 0.7, -1.5, 0.95)), L.p((s * 1.25, -0.85, 0.65))], [0.26, 0.32, 0.2], 6), 0.12)  # brow
        ad(_limb([L.p((s * 0.7, -1.4, -0.35)), L.p((s * 1.2, -0.75, -0.2)), L.p((s * 1.4, 0.1, 0.0))], [0.32, 0.33, 0.2], 5), 0.15)  # cheekbone
        cut(L.ell((s * 1.18, -0.75, -1.05), (0.28, 0.5, 0.5)), 0.25)
        ad(L.ell((s * 1.55, 0.35, 0.05), (0.3, 0.48, 0.72), rot_matrix(12, 0, s * 25)), 0.12)  # ear
        ad(L.ell((s * 1.55, 0.2, -0.65), (0.28, 0.3, 0.42)), 0.1)
        if not config.FDM:
            cut(L.ell((s * 1.8, 0.2, 0.12), (0.16, 0.2, 0.36)), 0.06)
            cut(_limb([L.p((s * 0.3, -1.42, 0.1)), L.p((s * 0.62, -1.4, 0.05)), L.p((s * 0.95, -1.2, 0.12))], [0.06, 0.08, 0.05], 4), 0.04)  # sealed lids
            cut(_limb([L.p((s * 0.38, -1.75, -0.45)), L.p((s * 0.85, -1.4, -0.85)), L.p((s * 1.0, -1.0, -1.5))], [0.07, 0.09, 0.06], 5), 0.07)
    ad(_limb([L.p((0, -1.5, 0.6)), L.p((0, -2.05, 0.05)), L.p((0, -2.1, -0.4))], [0.2, pick(0.27, 0.4), pick(0.27, 0.42)], 5), 0.12)  # hooked nose
    for s in (-1, 1):
        ad(L.sphere((s * 0.24, -1.78, -0.35), 0.22), 0.08)
    if not config.FDM:
        for z in (1.2, 1.55, 1.9):  # forehead
            y = -1.85 * math.sqrt(max(1 - ((z - 0.7) / 1.6) ** 2, 0)) + 0.33
            cut(_limb([L.p((-0.75, y + 0.2, z - 0.08)), L.p((0, y, z + 0.06)), L.p((0.75, y + 0.2, z - 0.08))], [0.05, 0.09, 0.05], 5), 0.06)
    for x, z0, dz in pick(((-0.35, -0.72, -0.42), (0.18, -0.68, -0.36), (0.3, -2.05, 0.42), (-0.22, -2.1, 0.36)), ()):
        ad(L.cone((x, -1.38, z0), (x, -1.4, z0 + dz), pick(0.2, 0.56), pick(0.15, 0.56)), 0.05)
    f.apply_ops(ops)
    for x, ln in pick(((-0.5, 0.7), (0.0, 1.2), (0.5, 0.8)), ((0.0, 0.8),)):  # beard
        f.add(_limb([L.p((x, -1.6, -2.6)), L.p((x + 0.15, -1.75, -2.8 - ln * 0.5)), L.p((x + 0.6, -1.4, -2.8 - ln))], [pick(0.3, 0.56), pick(0.3, 0.56), pick(0.28, 0.56)], 5), k=0.08)


def _pampas(g, x, y, h, a, seed, leaves=3):
    """Tussock with plumes: stems bow with the wind (toward a), plumes hang in one-sided tassels."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    w = A(math.cos(a), math.sin(a), 0)
    v = np.cross((0, 0, 1.0), w)
    for i, k in enumerate(pick((-1, 1), (0,))):
        b = A(x, y, -0.2) + v * 0.45 * k
        H = h * (1.0 if i == 0 else 0.8)
        P = [b, b + A(0, 0, H * 0.4) + v * 0.2 * k + w * 0.1, b + A(0, 0, H * 0.7) + v * 0.5 * k + w * 0.6]
        q = [P[-1], P[-1] + A(0, 0, H * 0.17) + w * 0.6, P[-1] + A(0, 0, H * 0.29) + w * 1.5, P[-1] + A(0, 0, H * 0.33) + w * 2.7]
        r = pick(0.4, 0.56)
        g.add(rod(P + [q[1]], [r, r, r, r], 5), k=0.1)
        g.add(rod(q, [0.44, 0.66, 0.6, pick(0.33, 0.56)], 7), k=0.1)
        for j in range(pick(12, 0)):  # tassels lying along the plume, tips free
            t = j / 13.0
            c = q[0] * (1 - t) ** 2 + 2 * t * (1 - t) * (q[1] * 1.0 + A(0, 0, 0.35)) + t * t * q[3]
            s = (-1) ** j
            u = _n(q[2] - q[0])
            g.add(rod([c, c + v * s * 0.5 + u * 0.7, c + v * s * 0.72 + u * 1.5 + w * 0.25 - A(0, 0, 0.12)], [0.33, 0.33, 0.3], 4), k=0.1)
    for j in range(pick(leaves + 2, leaves)):
        t = rng.uniform(0, 2 * math.pi)
        o = A(math.cos(t), math.sin(t), 0) + w * 0.8
        L = rng.uniform(0.4, 0.62) * h
        b = A(x, y, 0.0) + o * 0.3
        while np.hypot(*(b + o * 0.9 * L)[:2]) > 11.6:
            o = o * 0.8 - A(x, y, 0) * 0.03
        g.add(rod([b, b + o * 0.25 * L + A(0, 0, 0.6 * L), b + o * 0.6 * L + A(0, 0, 0.62 * L), b + o * 0.85 * L + A(0, 0, 0.35 * L)], [pick(0.42, 0.56), pick(0.42, 0.56), pick(0.36, 0.56), pick(0.29, 0.56)], 6), k=0.1)


def _murder(g):
    """What the robbers left: the snapped staff, a skull, the emptied purse and its coins."""
    pick = config.fdm_pick
    r = config.r_haft(0.45)
    for a, b in ((A(1.2, -10.4, 0.7), A(5.0, -7.7, 0.8)), (A(6.0, -7.4, 0.6), A(9.7, -3.4, 1.5))):
        g.add(Cone(a, b, r, r), k=0.06)
    d = _n(A(3.8, 2.7, 0.1))
    for o in ((0, 0.15, 0.2), (0.1, -0.2, 0.05)):
        g.add(rod([A(4.8, -7.8, 0.8) + A(o), A(4.8, -7.8, 0.8) + A(o) * 1.6 + d * 0.9], [0.32, pick(0.28, 0.56)], 3), k=0.04)
    g.add(Sphere(A(9.6, -3.5, 1.5), 0.68), k=0.08)
    # skull on its side
    S = Local(lay(g, 7.6, -0.6, 1.0), rot_matrix(12, 24, 42), 1.0)
    g.add(S.ell((0, 0.4, 0.3), (1.25, 1.5, 1.25)), k=0.05)
    g.add(S.ell((0, -0.85, -0.45), (0.78, 0.7, 0.75)), k=0.25)
    for s in (-1, 1):
        g.sub(S.ell((s * 0.5, -1.25, 0.1), (0.36, 0.5, 0.34)), k=0.06)
        g.add(S.ell((s * 0.85, -0.7, -0.35), (0.3, 0.6, 0.2)), k=0.1)
    g.sub(S.ell((0, -1.6, -0.35), (0.17, 0.3, 0.26)), k=0.05)
    for x in pick((-0.42, 0, 0.42), ()):
        g.sub(S.cone((x - 0.2, -1.6, -0.8), (x - 0.2, -1.6, -1.3), 0.07), k=0.03)
    # purse and coins
    p = lay(g, -8.0, -6.2, 0.35)
    g.add(Ellipsoid(p, (1.5, 1.15, 0.62), rot_matrix(0, 0, 30)), k=0.12)
    m = p + A(1.4, 0.9, 0.05)
    g.add(Torus(m, (0.8, 0.5, 0.35), 0.62, pick(0.28, 0.56)), k=0.1)
    g.add(rod([m, m + A(0.4, 1.1, 0.1), m + A(-0.6, 1.8, -0.1), m + A(0.1, 2.5, -0.1)], [pick(0.28, 0.56)] * 2, 6), k=0.06)
    for x, y, t in ((-5.9, -8.0, 8), (-4.4, -9.5, -10), (-7.0, -8.6, 0), (-0.8, -10.6, 6), (-6.0, -6.4, 14)):
        q = lay(g, x, y, 0.12)
        C = Local(q, rot_matrix(t, t * 0.6, t * 5), 1.0)
        g.add(Cone(C.p((0, 0, -0.1)), C.p((0, 0, 0.12)), 0.5, 0.5), k=0.0)
        g.add(Torus(C.p((0, 0, 0.1)), C.R[:, 2], 0.66, 0.34), k=0.06)
        if not config.FDM:
            g.sub(C.box((0, 0, 0.7), (0.17, 0.17, 0.42), 0.03), k=0.02)


def build(seed=6161):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    f = new_field(META["diam"], 26.5)
    g = new_field(META["diam"], 16.0)
    g.add(ground(R_top, "earth", seed))
    for i, (x, y, h, a) in enumerate(((-8.6, 3.4, 10.5, 0.9), (-5.4, 7.6, 12.0, 0.5), (0.2, 8.9, 11.0, 0.5), (5.6, 7.2, 9.5, 1.3), (8.7, 2.2, 7.0, 2.0), (-10.0, -1.8, 6.0, 1.2))):
        _pampas(g, x, y, h, a, seed + i)
    _murder(g)
    _skirt(f)
    _body(f)
    _robe(f)
    _sleeve(f, SH_R, EL_R, WR_R, A(-6.8, -0.6, 7.6), 1)
    _sleeve(f, SH_L, EL_L, WR_L, A(8.2, 2.4, 11.0), 4)
    arm(f, SH_R, EL_R, WR_R)
    arm(f, SH_L, EL_L, WR_L)
    _head(f)
    _eye_hand(f, WR_R, (-0.05, -0.12, 1.0), (0.12, -1.0, 0), 1, (25, 12, 16, 30), 1.5)
    _eye_hand(f, WR_L, (0.12, 0.0, 1.0), (-0.12, -1.0, -0.12), -1, (20, 10, 14, 30), 1.4)
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 0.3, 2.3))[2])
    return m


def measure_height(m):
    """Crown of the head above the base top (raised hand excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tenome.py",
#  "items": [
#   {"id": "detail:tenome", "name": "Tenome", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.4, "preview": "dnd-minis/previews/detail/tenome.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland"],
#     "features": ["eyeless face", "eyes in the palms", "gaunt", "tattered robe"],
#     "gear": ["broken staff", "purse"],
#     "origin": ["japanese"],
#     "pose": ["lunging out of the pampas grass, one palm thrust forward and one raised to see"],
#     "race": ["tenome"],
#     "role": ["avenger"]}}
#  ]}
# ///
