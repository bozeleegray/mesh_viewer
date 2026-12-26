"""Skeleton Mage, Medium, 25 mm base: a long-dead sorcerer still working its last ritual, raising the dead under its feet.

Detail pass, sculpted from scratch:
- Pose: striding out of the ritual circle, leaning on its staff, the other hand thrust out palm up. Grave-fire stands on
  the palm and pours down from it into a skeleton that claws its way up through the flagstones.
- Skeleton: skull with a parted jaw in a deep, peaked cowl; spine, ribs and breastbone bare in the open robe; the leading
  leg bare to the hip (femur, kneecap, tibia and fibula, toes); hands of separate finger bones.
- Dress: a rotted robe, open in front and blown back in tatters, wide torn sleeves, a rope belt with a scroll and a flask.
- Staff: a backbone threaded on a rod, topped with a ram-horned skull; finger-bone charms hang from it.
- Base: flagstones with the circle and its runes cut in them, slabs heaved up round the rising skeleton, the grimoire lying
  open, and candles burnt down in pools of wax.
In FDM the bones, fire and cloth are thicker and the ribs, fingers and runes fewer.

Generic undead spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, OpList, Sphere, rot_matrix, smax
from detailed.arcanaloth import _book, _scroll
from detailed.canine import _n
from detailed.folk import Torus
from detailed.hone_onna import _bone, _hand, _ribs
from detailed.rusalka import _limb
from detailed.tengu import _folded
from detailed.yokai_kit import A, axes, cloth, finish, ground, lay, merge, new_field, open_end, rod

META = {"name": "Skeleton Mage", "diam": 25.0, "size": "M", "height": 25.1, "color": (128, 118, 104)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "caster",
        "weapons": ["bone staff", "necrotic fire"], "gear": ["robes", "grimoire", "candles"], "armor": "none",
        "features": ["skull", "bones", "tattered robes", "rising skeleton"],
        "pose": "striding out of a ritual circle, raising a skeleton from the floor"}
HEAD_TOP = None

CHEST = Local((0.1, -0.5, 16.3), rot_matrix(14, 3, 6), 1.0)
HEAD = Local((-0.1, -2.6, 21.7), rot_matrix(6, 4, 8), 1.0)
SH_R, EL_R, WR_R = CHEST.p((-2.7, 0.1, 2.0)), A(-5.9, 0.4, 16.4), A(-6.5, -3.1, 18.6)
SH_L, EL_L, WR_L = CHEST.p((2.7, 0.1, 2.0)), A(5.9, -0.9, 16.3), A(6.6, -4.4, 17.9)
STAFF0, STAFF1 = A(-7.9, -5.6, 0.2), A(-6.5, -4.0, 25.2)
RISER = Local((5.2, -7.0, 4.9), rot_matrix(-22, 6, 24), 0.72)  # skull of the skeleton coming up
PALM = WR_L + A(0.35, -1.5, 1.0)


def _staff_at(z):
    return STAFF0 + (STAFF1 - STAFF0) * (z - STAFF0[2]) / (STAFF1[2] - STAFF0[2])


# ------------------------------------------------------------------ robe
def _skirt_c(z):
    t = np.clip(z / 11.5, 0, 1)
    return 0.35 * (1 - t), 0.7 + 1.5 * (1 - t) ** 1.4


def _skirt_r(a, z):
    zs = (0.0, 1.5, 4.0, 7.0, 10.0, 11.6, 13.0)
    rx = np.interp(z, zs, (5.7, 5.1, 4.2, 3.3, 2.55, 2.2, 2.2))
    ry = np.interp(z, zs, (5.6, 5.0, 4.1, 3.1, 2.2, 1.8, 1.8))
    return 1 / np.sqrt((np.sin(a) / rx) ** 2 + (np.cos(a) / ry) ** 2)


def _skirt_folds(a, z):
    """Folds that fall from the belt and swing back with the stride."""
    g = np.clip((11.8 - z) / 8.5, 0, 1)
    aw = a + 0.15 * np.sin(2 * a + 0.8) + 0.1 * np.sin(5 * a + 1) + 0.1 * np.sin(0.5 * z + 2 * a) + 0.035 * (z - 6) * np.sin(a)
    main = np.sqrt(np.sin(6.0 * aw + 0.4) ** 2 + 0.03) - 0.6
    fine = np.sin(21 * aw + 1.4 * np.sin(0.7 * z))
    return config.fdm_pick(1.0, 0.75) * g ** 0.7 * 1.35 * main + config.fdm_pick(0.09, 0.0) * fine * g ** 0.5


def _hem(a):
    if config.FDM:  # down to the floor
        return -0.5 + 0 * a
    return 1.55 + 0.75 * (0.9 * np.sin(5 * a + 0.6) * np.sin(3 * a + 1.9) + 0.45 * np.sin(17 * a) * np.sin(4 * a))


SLIT = -0.42


def _slit(z):
    return 0.12 + 0.62 * np.clip((11.0 - z) / 8.0, 0, 1) ** 0.9 + 0.05 * np.sin(2.3 * z)


def _skirt(f):
    pick = config.fdm_pick

    def polar(X, Y, Z):
        cx, cy = _skirt_c(Z)
        x, y = X - cx, Y - cy
        return np.sqrt(x * x + y * y), np.arctan2(x, -y)

    def fn(X, Y, Z):
        r, a = polar(X, Y, Z)
        d = (r - _skirt_r(a, Z) - _skirt_folds(a, Z) * np.clip(r / 1.6, 0, 1)) * 0.65
        return smax(smax(d, Z - 12.0, 0.3), (_hem(a) - Z) * 0.6, 0.2)

    def gap(X, Y, Z):  # the robe is open over the leading leg
        r, a = polar(X, Y, Z)
        return smax(smax((np.abs(a - SLIT - 0.02 * Z) - _slit(Z)) * np.maximum(r, 0.6) * 0.8, 0.8 - r, 0.4), Z - 10.6, 0.3)

    def core(X, Y, Z):  # carries the skirt; the ragged hem hangs clear of the floor around it
        r, a = polar(X, Y, Z)
        return smax((r - _skirt_r(a, Z) - _skirt_folds(a, Z) + 1.0) * 0.65, Z - 3.5, 0.3)
    f.add(Func(fn, (-7.4, -6.0, 0.0), (7.4, 9.4, 12.2)), k=0.0)
    f.add(Func(core, (-7.4, -6.0, -0.6), (7.4, 9.4, 3.6)), k=0.1)
    f.sub(Func(gap, (-7.4, -6.0, -0.6), (4.0, 2.4, 10.8)), k=0.3)
    for s in (-1, 1):  # its turned edges
        P = []
        for z in np.linspace(10.0, 0.2, 8):
            a = SLIT + 0.02 * z + s * (_slit(z) + 0.1)
            cx, cy = _skirt_c(z)
            q = _skirt_r(a, z) + 0.6 * float(_skirt_folds(a, z)) - 0.3
            P.append(A(cx + q * math.sin(a), cy - q * math.cos(a), z))
        f.add(rod(P, [0.46] * 8, 5), k=0.35)
    f.add(rod([A(1.2, 1.6, 7.0), A(1.7, 2.6, 3.0), A(1.8, 3.2, -0.3)], [1.5, 1.3, 1.2], 5), k=0.4)  # trailing leg: hidden support
    # tatters streaming behind
    half = pick(0.38, 0.64)
    for (x0, x1), (bx0, bx1), (y, z), sd in (((-2.0, 0.0), (-6.0, -3.0), (8.3, 3.4), 0.4), ((-0.7, 1.4), (-1.5, 1.9), (9.6, 4.6), 2.0), ((0.8, 2.2), (3.3, 6.5), (7.9, 3.0), 3.6)):
        f.add(cloth([A(x0, 2.1, 11.2), A((x0 + x1) / 2, 2.6, 11.2), A(x1, 2.1, 11.2)],
                    [A(bx0, y - 0.9, z), A((bx0 + bx1) / 2, y, z + 0.5), A(bx1, y - 0.7, z - 0.4)], 0.5, 1.7, half, 1.7, sd, 0.6, (0, 0.5, 1)), k=0.2)


def _coat(f):
    """Upper robe: a hide round back and flanks, open in front from the collar to the belt."""
    pick = config.fdm_pick
    C = CHEST
    f.add(_limb([A(0, 0.7, 11.2), C.p((0, 0.5, -2.2)), C.p((0, 0.4, 0.4)), C.p((0, 0.35, 1.9))], [1.95, 2.0, 2.3, 1.7], 7), k=0.4)
    f.add(C.ell((0, 0.35, 0.5), (2.7, 1.95, 2.4)), k=0.5)
    f.add(_limb([SH_R, C.p((0, 0.6, 2.35)), SH_L], [1.15, 1.35, 1.15], 6), k=0.45)
    for i in range(pick(7, 4)):  # folds dragged down from the shoulders to the belt, behind
        b = -1 + 2 * i / (pick(7, 4) - 1)
        P = [C.p((2.6 * b, 1.35 - 0.6 * b * b, 2.4)), C.p((2.35 * b, 2.35 - 1.2 * b * b, 0.3)), C.p((1.5 * b, 2.15 - 0.6 * b * b, -3.2))]
        f.add(_limb(P, [0.3, 0.42, 0.3], 6), k=0.3)
    # front opening
    f.sub(C.ell((0, -2.1, 0.0), (1.95, 1.95, 3.5)), k=0.15)
    f.sub(C.ell((0, -1.3, -2.6), (1.35, 1.35, 1.8)), k=0.2)
    for s in (-1, 1):  # turned-back edges
        P = [C.p((s * 1.0, 0.5, 3.25)), C.p((s * 1.95, -0.75, 2.55)), C.p((s * 2.3, -1.35, 0.8)), C.p((s * 1.95, -1.5, -1.2)), C.p((s * 0.95, -1.5, -3.3)), C.p((s * 0.35, -1.45, -4.3))]
        f.add(rod(P, [0.42, 0.58, 0.55, 0.5, 0.45, 0.42], 8), k=0.15)


def _belt(f):
    pick = config.fdm_pick
    for dz, r in ((0.0, 0.42), (0.7, 0.42)):  # two turns of rope
        f.add(rod([A(2.35 * math.cos(t), 0.7 - 0.15 * dz + 2.1 * math.sin(t), 11.3 + dz + 0.25 * math.sin(t + 0.5)) for t in np.linspace(0, 2 * math.pi, 13)], [r, r], 4), k=0.05)
    if not config.FDM:  # lay of the rope
        for i in range(34):
            t = 2 * math.pi * i / 34
            c = A(2.72 * math.cos(t), 0.65 + 2.48 * math.sin(t), 11.65 + 0.25 * math.sin(t + 0.5))
            f.sub(Cone(c - A(0, 0, 0.75) - A(-math.sin(t), math.cos(t), 0) * 0.12, c + A(0, 0, 0.75) + A(-math.sin(t), math.cos(t), 0) * 0.12, 0.07), k=0.05)
    kn = A(0.7, -1.6, 11.5)
    f.add(Sphere(kn, 0.72), k=0.1)
    f.add(rod([kn, kn + A(0.3, -0.75, -1.5), kn + A(0.2, -1.3, -3.4)], [0.42, 0.4, 0.42], 6), k=0.06)
    f.add(rod([kn, kn + A(0.8, -0.55, -1.2), kn + A(1.2, -0.9, -2.5)], [0.42, 0.4, 0.42], 6), k=0.06)
    for e in (kn + A(0.2, -1.3, -3.5), kn + A(1.2, -0.9, -2.6)):
        f.add(Ellipsoid(e, (pick(0.5, 0.64), pick(0.5, 0.64), 0.66)), k=0.08)
    # scroll and flask at the left hip
    f.ops += _scroll(A(2.5, -0.9, 9.9), A(3.8, 1.9, 9.0), 0.72)
    c = A(3.1, -1.7, 8.4)
    f.add(Sphere(c, 0.95), k=0.05)
    f.add(Cone(c, c + A(-0.35, 0.25, 1.6), 0.45, 0.42), k=0.12)
    f.add(Sphere(c + A(-0.35, 0.25, 1.6), pick(0.55, 0.62)), k=0.03)
    f.add(rod([c + A(-0.35, 0.25, 1.6), A(2.3, -0.7, 11.3)], [0.36, 0.36], 3), k=0.08)


def _sleeve(f, sh, el, wr, tip, seed):
    """Wide sleeve fallen back to the elbow, its torn mouth trailing to tip."""
    pick = config.fdm_pick
    d = _n(wr - el)
    m = el + d * 1.0
    f.add(_folded([sh * 0.85 + el * 0.15, (sh + el) / 2 + A(0, 0, -0.15), el, m], [1.25, 1.35, 1.6, 1.9], [0.05, 0.14, 0.22, 0.22], 6, 0.5, seed, 8, 0.25), k=0.3)
    open_end(f, el + d * 0.85, d, 1.8, 0.8, 0.35, seed, pick(1.15, 1.25))
    f.add(cloth([(sh + el) / 2 + A(0, 0.2, -0.8), el + A(0, 0.2, -1.0), m + A(0, 0.1, -0.8)], [tip + (sh - el) * 0.4, tip, tip + d * 1.7], 0.4, 1.6, pick(0.38, 0.58), 1.6, seed, 0.5, (0.4, 1, 0)), k=0.3)


# ------------------------------------------------------------------ bones
def _spine(f, P, step, r, m=None):
    """Vertebrae along the polyline P (straight pieces)."""
    pick = config.fdm_pick
    f.add(_limb(P, [pick(0.5, 0.62) * r] * len(P), 5), k=0.05)
    L = np.concatenate([[0], np.cumsum([np.linalg.norm(b - a) for a, b in zip(P[:-1], P[1:])])])
    for q in np.arange(0.3, L[-1], step):
        i = min(int(np.searchsorted(L, q, side="right")) - 1, len(P) - 2)
        t = _n(P[i + 1] - P[i])
        c = P[i] + t * (q - L[i])
        f.add(Ellipsoid(c, (0.85 * r, 0.8 * r, 0.36 * r), axes(t, (0, 1, 0.01))), k=0.06)


def _skeleton(f):
    pick = config.fdm_pick
    C = CHEST
    _spine(f, [A(0, 0.2, 10.8), C.p((0, 0.45, -2.6)), C.p((0, 0.6, -1.0))], 0.82, 1.0)
    f.add(C.ell((0, 0.2, 0), (2.0, 1.3, 2.3)), k=0.1)
    _ribs(f, Local(C.p((0, -0.1, 0.0)), C.R, 1.0), A(1.95, 1.65, 2.6), pick(6, 4), core=0.72)
    _spine(f, [C.p((0, 0.3, 2.0)), HEAD.p((0, 0.7, -0.8))], 0.75, 0.95)
    for s in (-1, 1):  # collarbones
        f.add(rod([C.p((s * 0.3, -1.3, 1.95)), C.p((s * 1.2, -1.2, 2.45)), C.p((s * 2.2, -0.4, 2.55))], [0.38, 0.33, 0.4], 5), k=0.05)
    # pelvis and the leading (right) leg
    hip, kn, an = A(-1.2, -0.3, 10.3), A(-2.1, -3.9, 6.9), A(-1.7, -3.7, 1.7)
    f.add(Ellipsoid(A(-0.4, -0.3, 10.4), (1.5, 1.0, 1.0)), k=0.2)
    f.add(Sphere(hip, 0.8), k=0.1)
    f.add(_limb([hip, hip * 0.75 + kn * 0.25, hip * 0.2 + kn * 0.8, kn], [0.62, pick(0.5, 0.6), pick(0.5, 0.6), 0.75], 6), k=0.06)
    for s in (-1, 1):
        f.add(Sphere(kn + A(s * 0.42, 0.15, -0.15), 0.6), k=0.08)
    f.add(Ellipsoid(kn + A(0, -0.65, 0.15), (0.46, 0.34, 0.55)), k=0.05)  # kneecap
    f.add(_limb([kn + A(0.15, 0, -0.5), kn * 0.75 + an * 0.25 + A(0.15, -0.1, 0), an + A(0.2, 0, 0.6), an + A(0.2, 0, 0)], [0.66, pick(0.44, 0.56), pick(0.42, 0.55), 0.58], 6), k=0.05)
    if not config.FDM:
        f.add(_limb([kn + A(-0.75, 0.3, -0.8), an + A(-0.5, 0.25, 0.1)], [0.32, 0.34], 4), k=0.04)  # fibula
    _bone_foot(f, an, _n(A(-0.1, -1, 0)))
    # arms
    for sh, el, wr in ((SH_R, EL_R, WR_R), (SH_L, EL_L, WR_L)):
        d = _n(wr - el)
        o = _n(np.cross(d, (0, 0, 1.0))) * pick(0.4, 0.3)
        f.add(Sphere(el, 0.72), k=0.08)
        f.add(_limb([el, el + d * 0.8], [0.7, 0.62], 3), k=0.1)
        _bone(f, el + o + d * 0.2, wr + o * 0.7, pick(0.35, 0.52))
        _bone(f, el - o + d * 0.2, wr - o * 0.7, pick(0.35, 0.52))


def _skull(f, L):
    """Skull facing -y in L, 3.4 wide and 4.9 tall, the jaw dropped in speech."""
    pick = config.fdm_pick
    fr = lambda q: max(q * L.s, pick(0.33, 0.4 if L.s > 0.9 else 0.32))  # noqa: E731  (all of it lies against solid bone)
    lb = lambda P, q: _limb([L.p(v) for v in P], [fr(v) for v in q], 5)  # noqa: E731
    o = OpList()
    o.add(L.ell((0, 0.4, 0.7), (1.62, 1.9, 1.6)), 0.0)
    o.add(L.ell((0, -0.6, 0.35), (1.3, 1.05, 1.15)), 0.3)
    o.add(L.ell((0, -1.05, -0.75), (0.86, 0.75, 0.78)), 0.25)  # upper jaw
    for s in (-1, 1):
        o.sub(L.ell((s * 1.75, -0.65, 0.35), (0.42, 0.65, 0.75)), 0.2)  # temple
        o.add(L.ell((s * 0.7, -1.22, 0.66), (0.72, 0.42, 0.25), rot_matrix(0, -s * 10, s * 20)), 0.15)  # brow
        o.add(lb([(s * 0.75, -1.4, -0.42), (s * 1.22, -1.05, -0.4), (s * 1.52, -0.3, -0.25), (s * 1.5, 0.5, -0.2)], [0.27, 0.32, 0.26, 0.26]), pick(0.1, 0.35))  # cheekbone
        o.add(lb([(s * 1.28, 0.1, -0.7), (s * 1.22, -0.1, -1.75), (s * 0.8, -1.05, -2.45), (0, -1.55, -2.65)], [0.33, 0.4, 0.4, 0.44]), pick(0.12, 0.35))  # jaw
    o.add(L.ell((0, -0.4, -1.6), (1.05, 0.95, 1.1)), 0.15)  # solid behind the teeth
    if L.s > 0.9 and not config.FDM:
        o.sub(L.ell((0, -1.1, -1.72), (0.8, 0.8, 0.3)), 0.08)
    else:  # gums filling the gap, with a groove for the mouth
        o.add(L.ell((0, -1.0, -1.7), (0.85, pick(0.55, 0.72), 0.9)), 0.2)
    for s in (-1, 1):
        o.sub(L.ell((s * pick(0.69, 0.76), -1.5, 0.12), (pick(0.45, 0.42), pick(0.7, 0.6), 0.5), rot_matrix(0, -s * 14, 0)), 0.08)
        if not config.FDM:
            o.sub(L.cone((s * 0.68, -1.3, 0.12), (s * 0.62, -0.2 if L.s > 0.9 else -1.0, 0.1), 0.38, 0.28), 0.05)
        o.sub(L.cone((s * 0.17, -1.95, -0.68), (s * 0.02, pick(-1.35, -1.6), -0.2), pick(0.17, 0.2), 0.12), 0.04)  # nose
    if config.FDM:  # teeth as grooves in the solid jaw
        g = 0.13 / L.s ** 0.5
        o.sub(_limb([L.p((-0.8, -1.4, -1.72)), L.p((0, -1.8, -1.76)), L.p((0.8, -1.4, -1.72))], [g * L.s] * 3, 5), 0.05)
        for x in (-0.36, 0.0, 0.36):
            o.sub(L.cone((x, -1.76 + 0.4 * x * x, -1.3), (x, -1.76 + 0.4 * x * x, -2.15), g * 0.85), 0.05)
    else:
        n = 6 if L.s > 0.9 else 5
        r = max(0.19, 0.17 / L.s)
        for i in range(n):
            b = (i - (n - 1) / 2) * 0.32
            y = -1.62 + 0.42 * b * b
            o.add(L.cone((b, y, -1.1), (b, y - 0.02, -1.5), r), 0.02)
            o.add(L.cone((b * 0.95, y + 0.12, -2.4), (b * 0.95, y + 0.06, -2.0), r * 1.15), 0.02)
    if L.s > 0.9 and not config.FDM:  # a crack over the brow
        P = [on_skull(L, x, z) for x, z in ((0.35, 1.2), (0.6, 1.45), (0.5, 1.75), (0.85, 2.0))]
        o.sub(_limb(P, [0.05, 0.1, 0.09, 0.05], 3), 0.03)
    f.apply_ops(o.ops)


def on_skull(L, x, z):
    """Point on the front of the cranium."""
    return L.p((x, 0.4 - 1.9 * math.sqrt(max(1 - (x / 1.62) ** 2 - ((z - 0.7) / 1.6) ** 2, 0)), z))


def _bone_foot(f, an, fwd):
    pick = config.fdm_pick
    s = np.cross(fwd, (0, 0, 1.0))
    f.add(_limb([an, an + A(0, 0, -0.6) + fwd * 0.4], [0.62, 0.62], 3), k=0.1)
    f.add(Ellipsoid(A(an[0], an[1], 0.6) - fwd * 0.55, (0.55, 0.8, 0.55)), k=0.15)  # heel
    for x in pick((-0.75, -0.38, 0.0, 0.38, 0.78), (-0.6, 0.05, 0.7)):
        p = A(an[0], an[1], 0.95) + fwd * 0.4 + s * x * 0.6
        q = A(an[0], an[1], 0.6) + fwd * (1.9 - 0.25 * abs(x)) + s * x
        e = A(an[0], an[1], 0.45) + fwd * (2.9 - 0.4 * abs(x)) + s * x * 1.15
        f.add(rod([p, q, e], [0.33, 0.33, 0.33], 4), k=0.05)
        f.add(Sphere(q, pick(0.4, 0.58)), k=0.04)
    f.add(_limb([A(an[0], an[1], 0.2) - fwd * 0.6, A(an[0], an[1], 0.2) + fwd * 1.9], [0.5, 0.6], 3), k=0.1)


def _grip(f, wr, c, ax, s=1.0):
    """Finger bones closed round a shaft through c along ax."""
    pick = config.fdm_pick
    ax = _n(ax)
    u = wr - c
    u = _n(u - ax * float(np.dot(u, ax)))
    v = np.cross(ax, u)
    R = pick(1.05, 1.2)
    f.add(_limb([wr, wr * 0.5 + (c + u * R) * 0.5, c + u * R], [0.62, 0.72, 0.7], 4), k=0.1)
    n = pick(4, 3)
    r = pick(0.34, 0.57)
    for i in range(n):
        o = c + ax * (0.95 - 1.9 * i / (n - 1))
        P = [wr + ax * (0.35 - 0.7 * i / (n - 1))] + [o + (u * math.cos(t) + v * math.sin(t)) * R for t in (0.35, 1.25, 2.2, 3.2, 4.1)]
        f.add(rod(P, [r] * 6, 5), k=0.03)
        if not config.FDM:
            for q in P[1:5:1]:
                f.add(Sphere(q, 0.4), k=0.04)
    f.add(rod([wr + ax * 0.4, c + ax * 1.2 + (u * 0.6 - v * 0.8) * R, c + ax * 1.35 + (-u * 0.3 - v * 0.95) * R, c + ax * 1.0 + (-u * 0.95 - v * 0.3) * R], [r * 1.05] * 4, 5), k=0.04)


# ------------------------------------------------------------------ cowl
def _cowl(f):
    L, pick = HEAD, config.fdm_pick
    C = CHEST
    # hood: a peaked shell, its tip falling behind
    f.add(L.ell((0, 0.6, 0.6), (2.65, 2.75, 2.75)), k=0.0)
    f.add(_limb([L.p((0, 0.3, 2.3)), L.p((0, 1.9, 2.7)), L.p((0.2, 3.5, 1.7)), L.p((0.5, 4.3, 0.1))], [1.3, 1.25, 0.8, pick(0.45, 0.6)], 7), k=0.6)
    f.add(_limb([L.p((0, 1.6, -0.8)), C.p((0, 0.9, 2.6))], [2.2, 2.3], 4), k=0.6)
    # cape round the shoulders
    for s in (-1, 1):
        f.add(_limb([L.p((s * 1.7, 0.6, -1.5)), C.p((s * 1.8, 0.2, 2.9)), C.p((s * 2.9, 0.3, 2.3))], [0.95, 1.05, 0.95], 5), k=0.4)
    for i in range(pick(9, 6)):  # torn points of the cape
        a = math.radians(-118 + 236 * i / (pick(9, 6) - 1))
        o = A(math.sin(a), math.cos(a), 0)
        p = C.p((3.0 * o[0], 0.5 + 1.75 * o[1], 2.2))
        q = C.p((3.55 * o[0], 0.6 + 2.35 * o[1], 0.6 - 0.8 * (i % 2)))
        f.add(_limb([C.p((2.0 * o[0], 0.6 + 1.1 * o[1], 3.0)), p, q], [0.7, 0.72, pick(0.36, 0.58)], 6), k=0.35)
    for y, w in ((0.7, 0.34), (1.75, 0.38), (2.55, 0.34)):  # folds of the hood, concentric with its rim
        q = math.sqrt(1 - ((y - 0.6) / 2.75) ** 2)
        f.add(_limb([L.p((2.55 * q * math.sin(t), y + 0.25 * math.cos(2 * t), 0.6 + 2.65 * q * math.cos(t))) for t in np.radians(np.linspace(-125, 125, 9))], [0.2] + [w] * 7 + [0.2], 4), k=0.3)
    f.sub(L.ell((0, -1.6, -0.1), (2.05, pick(2.7, 1.7), 2.5)), k=0.25)  # opening
    f.sub(L.ell((0, -1.6, -2.4), (1.35, 1.7, 1.6)), k=0.2)
    P = [L.p((2.28 * math.sin(a) * (1.0 if math.cos(a) > 0 else 0.92), -0.85 + 0.75 * (1 - math.cos(a)) * 0.6, 0.2 + 2.72 * math.cos(a))) for a in np.radians(np.linspace(-142, 142, 13))]
    f.add(rod(P, [0.4, 0.46, 0.48, 0.48, 0.5, 0.52, 0.54, 0.52, 0.5, 0.48, 0.48, 0.46, 0.4], 4), k=0.2)  # rolled edge


# ------------------------------------------------------------------ staff and fire
def _staff(f):
    pick = config.fdm_pick
    d = _n(STAFF1 - STAFF0)
    f.add(Cone(STAFF0, STAFF1, config.r_haft(0.45)), k=0.05)
    grip = _staff_at(18.7)
    z = 1.6
    while z < 23.6:
        if abs(z - grip[2]) > 1.75:
            q = 1.0 - 0.012 * z
            M = axes(d, (0.3, 1, 0))
            c = _staff_at(z)
            f.add(Ellipsoid(c, (0.84 * q, 0.84 * q, 0.46), M), k=0.08)
            if not config.FDM:
                for s in (-1, 1):  # transverse processes
                    f.add(Cone(c, c + M[:, 0] * s * 1.05 * q - d * 0.2, 0.38, 0.36), k=0.08)
                f.add(Cone(c, c + _n(np.cross(M[:, 0], d)) * 1.1 * q - d * 0.35, 0.38, 0.36), k=0.08)
        z += pick(1.05, 1.5)
    f.add(Cone(STAFF0, STAFF0 + d * 1.0, 0.8, 0.62), k=0.08)
    for q in (-1.75, 1.75):
        f.add(Torus(grip + d * q, d, 0.62, pick(0.3, 0.4)), k=0.05)
    # ram-horned skull
    S = Local(STAFF1 + d * 0.7, rot_matrix(4, 0, 6), 0.66)
    for s in (-1, 1):
        P = []
        for t in np.linspace(0, 1, 13):  # a ram's curl: back over the crown, down, and forward beside the cheek
            a, q = -0.5 + 5.6 * t, 2.1 - 1.15 * t
            P.append(S.p((s * (1.15 + 1.9 * t), 0.95 + q * math.sin(a), 0.1 + q * math.cos(a))))
        f.add(_limb(P, [0.72 - 0.36 * t for t in np.linspace(0, 1, 13)] if not config.FDM else [0.76 - 0.06 * t for t in np.linspace(0, 1, 13)], 4), k=0.08)
        if not config.FDM:
            for a, b, t in zip(P[1:-2], P[2:-1], np.linspace(0.08, 0.85, 10)):
                f.sub(Torus((a + b) / 2, _n(b - a), 0.8 - 0.36 * t, 0.15), k=0.06)
    _skull(f, S)
    # charms: finger bones on cords
    for o, ln, n in (((-0.8, 0.5, 0), 3.2, 3), ((0.75, 0.55, 0), 2.3, 2)):
        a = _staff_at(23.4)
        p = a + A(o)
        f.add(rod([a, p, p - A(0, 0, ln)], [0.31, 0.31, 0.31], 5), k=0.06)
        for i in range(n):
            f.add(Ellipsoid(p - A(0, 0, ln - 0.95 * i), (pick(0.42, 0.6), pick(0.42, 0.6), 0.42)), k=0.05)


def _fire(f):
    """Grave-fire on the palm, and the stream that pours from it into the rising skull."""
    pick = config.fdm_pick
    c = PALM + A(0, -0.1, 0.55)
    f.add(Ellipsoid(c + A(0, 0.05, 0.55), (1.15, 1.1, 1.05)), k=0.15)
    for a0, h, w, r in pick(((0.6, 5.6, 0.25, 1.0), (2.4, 3.9, 0.75, 0.72), (4.4, 3.4, 0.85, 0.68), (5.8, 4.3, 0.8, 0.66), (3.4, 2.4, 1.15, 0.5), (1.3, 2.7, 1.1, 0.52)),
                            ((0.6, 5.2, 0.25, 1.05), (2.6, 3.4, 0.8, 0.85), (5.2, 3.8, 0.8, 0.85))):
        P = []
        for t in np.linspace(0, 1, 6):  # tongues leaning together, their tips licking back
            a = a0 + 1.0 * t
            q = w * (0.7 + 0.75 * math.sin(math.pi * t) - 0.1 * t)
            P.append(c + A(q * math.cos(a) + 0.25 * math.sin(5 * t + a0), q * math.sin(a) + 0.9 * t * t, h * t + 0.1))
        f.add(_limb(P, [r, r * 1.05, r * 0.92, r * 0.72, max(r * 0.48, pick(0.31, 0.57)), pick(0.26, 0.55)], 5), k=0.3)
    # stream: two strands winding round each other, then parting to wrap the skull and sink between the ribs
    s = PALM + A(0.1, -0.9, -0.1)
    e = RISER.p((0, 0.1, 2.6))
    for i, sd in enumerate(pick((-1, 1), (1,))):
        P = []
        for t in np.linspace(0, 0.92, 10):
            q = s * (1 - t) + e * t + A(1.1, -0.9, 0) * math.sin(math.pi * t) * 0.9
            w = 0.62 * math.sin(math.pi * t) ** 0.6 if t else 0.0
            a = math.pi * i + 7.0 * t
            P.append(q + A(math.cos(a), math.sin(a), 0) * w * pick(1.0, 0.7))
        P += [RISER.p((sd * 1.2, 1.0, 2.2)), RISER.p((sd * 1.95, 1.2, 0.6)), RISER.p((sd * 1.75, 1.2, -1.2)), RISER.p((sd * 1.0, 0.9, -2.6))]
        f.add(rod(P, [0.55, 0.52, 0.48, 0.45, 0.43, 0.42, 0.42, 0.42, 0.42, 0.44, 0.46, 0.46, 0.44, 0.42], 4), k=0.12)


# ------------------------------------------------------------------ base
def _riser(f, g):
    """The skeleton coming up through the floor."""
    pick = config.fdm_pick
    L = RISER
    T = Local((5.7, -5.9, 1.3), rot_matrix(-8, 4, 24), 0.8)
    _spine(f, [T.p((0, 0.4, 1.4)), L.p((0, 0.7, -0.6))], 0.7, 0.85)
    _ribs(f, T, A(2.15, 1.5, 2.6), pick(5, 3), core=0.74)
    for s in (-1, 1):
        f.add(rod([T.p((0, -0.9, 2.1)), T.p((s * 1.5, -0.7, 2.5)), T.p((s * 2.7, 0.1, 2.0))], [0.38, 0.36, 0.5], 5), k=0.08)
        f.add(T.sphere((s * 2.7, 0.1, 1.9), 0.7), k=0.08)
    _skull(f, L)
    # one arm heaves on the floor, the other gropes for the hem
    r = pick(0.35, 0.58)
    a, b, c = T.p((2.7, 0.1, 1.9)), A(9.6, -4.0, 3.1), A(9.4, -6.4, 1.3)
    _bone(f, a, b, pick(0.42, 0.56))
    _bone(f, b, c, pick(0.42, 0.56))
    _hand(f, c, (-0.35, -1.0, -0.2), (0, 0, -1.0), r, 1.2, 0.3, 0.72, -1)
    a, b, c = T.p((-2.7, 0.1, 1.9)), A(1.9, -7.6, 3.4), A(1.0, -5.9, 5.3)
    _bone(f, a, b, pick(0.42, 0.56))
    _bone(f, b, c, pick(0.42, 0.56))
    _hand(f, c, (-0.1, 0.45, 1.0), (0, 1.0, -0.2), r, 1.1, 0.35, 0.72, 1)


def _slabs(g):
    """Flagstones heaved up round the hole."""
    c = A(5.6, -6.2, 0)
    for a, d, w, t, tilt in ((20, 3.3, 1.5, 1.0, 34), (75, 3.2, 1.6, 1.1, 40), (135, 3.3, 1.5, 1.0, 30), (245, 3.4, 1.35, 0.95, 26), (300, 3.3, 1.5, 0.9, 30)):
        q = math.radians(a)
        o = A(math.cos(q), math.sin(q), 0)
        M = np.stack([A(-o[1], o[0], 0), o, A(0, 0, 1.0)], 1) @ rot_matrix(-tilt, 5, 7)
        g.add(Box(c + o * d + A(0, 0, 0.35), A(w, t, config.fdm_pick(0.4, 0.55)), 0.12, M), k=0.08)
    for i, (x, y) in enumerate(((2.2, -9.6), (3.4, -10.4), (9.9, -1.9), (1.7, -4.2), (7.6, -9.0))):
        g.add(Box(A(x, y, 0.35), A(0.55, 0.42, 0.4), 0.1, rot_matrix(20 * i, 13, 47 * i)), k=0.05)


def _circle(g):
    """The ritual circle: two rings and a band of runes."""
    pick = config.fdm_pick
    if config.FDM:
        g.sub(Torus(A(0, 0, 0.5), (0, 0, 1.0), 9.6, 0.42), k=0.05)
        return
    for r in (7.9, 10.5):
        g.sub(Torus(A(0, 0, 0.42), (0, 0, 1.0), r, 0.24), k=0.05)
    glyph = (((-0.4, -0.7, -0.4, 0.7), (-0.4, 0.7, 0.4, 0.1), (0.4, 0.1, -0.4, -0.1)), ((0, -0.7, 0, 0.7), (0, 0.6, 0.45, 0.1), (0, 0.6, -0.45, 0.1)),
             ((-0.4, -0.7, 0.4, 0.7), (-0.4, 0.7, 0.4, -0.7)), ((-0.4, -0.7, -0.4, 0.7), (0.4, -0.7, 0.4, 0.7), (-0.4, 0.4, 0.4, -0.2)),
             ((0.35, 0.7, -0.35, 0.1), (-0.35, 0.1, 0.35, -0.1), (0.35, -0.1, -0.35, -0.7)))
    for i in range(24):
        a = 2 * math.pi * i / 24 + 0.1
        o, s = A(math.cos(a), math.sin(a), 0), A(-math.sin(a), math.cos(a), 0)
        for x0, y0, x1, y1 in glyph[i % 5]:
            p, q = (o * (9.2 + y) + s * x + A(0, 0, 0.42) for x, y in ((x0, y0), (x1, y1)))
            g.sub(Cone(p, q, 0.21), k=0.04)


def _candles(g):
    pick = config.fdm_pick
    for x, y, h, r in ((-9.0, 2.9, 3.4, 0.85), (-7.3, 3.7, 2.1, 0.9), (-8.9, 4.7, 1.3, 0.8), (8.6, 3.3, 2.9, 0.85), (7.7, 5.0, 1.6, 0.9), (-10.4, -2.4, 1.7, 0.8)):
        p = lay(g, x, y, 0)
        g.add(Ellipsoid(p, (r * 1.75, r * 1.6, 0.42)), k=0.25)
        t = p + A(0, 0, h)
        g.add(Cone(p, t, r, r * 0.86), k=0.15)
        for i in range(pick(5, 3)):  # runs of wax
            a = 1.3 * i + x
            o = A(math.cos(a), math.sin(a), 0) * r * 0.86
            ln = h * (0.45 + 0.45 * math.sin(2.7 * i + y) ** 2)
            g.add(_limb([t + o * 0.8 + A(0, 0, 0.35), t + o * 1.06 - A(0, 0, ln * 0.5), t + o * 1.12 - A(0, 0, ln)], [pick(0.28, 0.42), pick(0.27, 0.42), pick(0.36, 0.5)], 4), k=pick(0.08, 0.25))
        g.sub(Ellipsoid(t + A(0, 0, r * 0.95), (r * 0.62, r * 0.62, r * 0.5)), k=0.1)
        f0 = t + A(0, 0, r * 0.3)
        g.add(_limb([f0, f0 + A(0, 0.05, 0.75), f0 + A(0.12, 0.3, 1.75)], [pick(0.32, 0.6), pick(0.47, 0.66), pick(0.3, 0.57)], 5), k=0.05)  # flame


def _grimoire(g):
    B = Local((-3.6, -9.0, 0.85), rot_matrix(6, 0, 16), 0.86)
    g.apply_ops(_book(B, 1.9, 1.65, 0.4))


def build(seed=3033):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    f = new_field(META["diam"], 29.5)
    g = new_field(META["diam"], 8.0)
    g.add(ground(R_top, "flagstone", seed))
    _circle(g)
    g.sub(Ellipsoid(A(5.6, -6.2, 0.4), (2.9, 2.6, 0.9)), k=0.2)
    _slabs(g)
    _candles(g)
    _grimoire(g)
    o = OpList()  # the cloth in one go, so that no blend is cut off at the window of an earlier part
    _skirt(o)
    # sleeves first: the cut of their mouths must not reach the cape
    _sleeve(o, SH_R, EL_R, WR_R, A(-6.6, 2.6, 9.6), 1)
    _sleeve(o, SH_L, EL_L, WR_L, A(7.0, 2.2, 9.4), 4)
    _coat(o)
    _cowl(o)
    _belt(o)
    f.apply_ops(o.ops)
    _skeleton(f)
    _skull(f, HEAD)
    _staff(f)
    _grip(f, WR_R, _staff_at(18.7), STAFF1 - STAFF0)
    _hand(f, WR_L, (0.12, -1.0, 0.35), (0, 0.3, 1.0), config.fdm_pick(0.34, 0.54), 1.35, 0.5, 1.0, -1)
    _fire(f)
    _riser(f, g)
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 0.6, 3.35))[2])
    return m


def measure_height(m):
    """Top of the cowl above the base top (staff and fire excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skeleton_mage.py",
#  "items": [
#   {"id": "detail:skeleton_mage", "name": "Skeleton Mage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.1, "preview": "dnd-minis/previews/detail/skeleton_mage.jpg", "hp_note": "Undead caster", "engraved": "Undead caster",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "rising skeleton", "skull", "tattered robes"],
#     "gear": ["candles", "grimoire", "robes"],
#     "pose": ["striding out of a ritual circle, raising a skeleton from the floor"],
#     "race": ["skeleton"],
#     "role": ["caster"],
#     "weapons": ["bone staff", "necrotic fire"]}}
#  ]}
# ///
