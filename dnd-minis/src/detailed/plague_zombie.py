"""Plague Zombie, Medium, 25 mm base: a victim of the pestilence thrown on the dead-cart too late or too early, bloated
with it, walking the street and ringing the corpse-collector's own bell.

Second detail pass, sculpted from scratch:
- Pose: a lurching step with one foot dragged behind, bell swung up beside the head, the other hand clawing at the viewer.
- Body: taut, sagging belly with a rent and a loop of gut, ribs bared in the right flank, blotched skin.
- Buboes: clusters of different sizes at the neck, armpits, groin and belly, some burst into craters that weep.
- Head: lolling to one side; one socket empty, one eye bulging, no nose, the cheek rotted off the teeth, the jaw hanging;
  the band that tied the jaw shut for burial has slipped and trails from the crown.
- Winding sheet: torn panels of unequal length off a rope at the hips, a band over the shoulder, a train on the ground.
- Base: a cobbled street with a wheel off the dead-cart, a house door with the plague cross, a trodden beak mask, two rats.
In FDM the fingers, teeth, spokes and rags are thicker and fewer, and the weeping runs and veins are left out.

Generic undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Local, Noise3, Sphere, rot_matrix
from detailed.abura_sumashi import _grip
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _hand, _limb
from detailed.tengu import Sheet
from detailed.yokai_kit import A, arm, axes, cloth, finish, ground, lay, leg, merge, new_field, on, robe, rod

META = {"name": "Plague Zombie", "diam": 25.0, "size": "M", "height": 23.2, "color": (132, 136, 104)}
TAGS = {"category": "monster", "race": "zombie", "creature_type": "undead", "role": "brute",
        "weapons": ["slam"], "gear": ["burial wrap", "plague bell"], "armor": "none",
        "features": ["bloated", "buboes", "sores", "slack jaw", "exposed ribs"],
        "pose": "lurching forward, ringing a plague bell and reaching"}
HEAD_TOP = None

HEAD = Local((1.0, -4.0, 20.5), rot_matrix(-8, 24, -8), 1.28)
CHEST = Local((0.0, -1.3, 15.6), rot_matrix(20, 4, 6), 1.0)
BELLY = A(0.1, -1.9, 12.0)
SH_R, EL_R, WR_R = A(-3.2, -1.4, 17.4), A(-6.5, -0.4, 15.4), A(-7.3, -2.6, 18.9)
SH_L, EL_L, WR_L = A(3.2, -2.2, 17.2), A(5.9, -2.0, 14.2), A(5.5, -4.7, 16.3)
D_TOP = A(5.7, 6.0, 9.6)  # on the torn top of the door
BELL_AX = _n(A(-0.42, -0.3, -1.0))
BELL_C = WR_R + A(-0.55, -1.35, 0.35)  # centre of the grip


def _strip(P, N, w, half, wr=0.1, seed=0.0, crease=5):
    """Bandage of half width w laid flat along the points P with surface normals N; it is lightly creased along its length."""
    k = np.linspace(0, 1, len(P))
    C, M = PchipInterpolator(k, A(P)), PchipInterpolator(k, A([_n(q) for q in N]))

    def fn(u, v):
        t, n = C.derivative()(u), M(u)
        s = np.cross(n, t)
        s /= np.linalg.norm(s, axis=-1, keepdims=True) + 1e-9
        e = (2 * v - 1) * (1 + 0.12 * np.sin(23 * u + seed) + 0.1 * np.sin(41 * u))
        p = C(u) + s * (w * e)[..., None] + n * (wr * np.sin(crease * e + 1.5 * np.sin(5 * u + seed)) - 0.22 * w * e * e)[..., None]
        return p[..., 0], p[..., 1], p[..., 2]
    return Sheet(fn, half, 12.0)


def _body(f):
    pick = config.fdm_pick
    leg(f, A(1.5, 0.2, 9.6), A(2.7, -3.4, 6.2), A(2.7, -3.9, 1.5), (0.12, -1.0), 0.3, 1.1, 1.12)
    leg(f, A(-1.6, 0.6, 9.4), A(-2.9, 0.6, 5.3), A(-4.1, 4.4, 1.7), (-0.8, -0.75), 0.3, 1.1, 1.12)  # dragged, turned out
    C = CHEST
    f.add(Ellipsoid(A(0, 0.5, 9.8), (2.9, 2.2, 1.9)), k=0.5)  # hips
    f.add(Ellipsoid(BELLY, (3.45, 3.1, 2.75), rot_matrix(-10, 0, 0)), k=0.6)
    f.add(Ellipsoid(BELLY + A(0, -0.75, -0.95), (3.0, 2.6, 1.75)), k=0.6)  # it sags over the rope
    f.add(C.ell((0, 0, 0), (2.7, 1.9, 2.5)), k=0.8)
    f.add(_limb([SH_R, C.p((0, 0.6, 1.9)), SH_L], [1.25, 1.35, 1.25], 6), k=0.5)
    for s in (-1, 1):
        f.add(C.ell((s * 1.25, -1.45, 0.5), (1.25, 0.65, 0.95), rot_matrix(0, s * 18, 0)), k=0.35)  # slack breast
        f.add(_limb([C.p((s * 0.4, -1.45, 1.95)), C.p((s * 1.6, -1.2, 2.3)), C.p((s * 2.8, -0.2, 1.9))], [0.36] * 3, 5), k=0.15)  # collarbones
        f.add(C.ell((s * 1.5, 1.45, 0.6), (1.1, 0.5, 1.4), rot_matrix(0, s * -14, 0)), k=0.3)  # shoulder blades
    f.add(_limb([C.p((0, 0.5, 1.7)), HEAD.p((-0.1, 0.8, -0.7))], [1.25, 1.05], 4), k=0.4)
    for s in (-1, 1):
        f.add(_limb([C.p((s * 0.45, -1.2, 2.0)), HEAD.p((s * 1.0, 0.2, -0.8))], [0.34, 0.34], 3), k=0.15)  # neck cords
    for i in range(8):  # spine
        c = C.p((0, 0, 1.7 - 0.85 * i))
        f.add(Sphere(on(f, c, C.R @ A(0, 1, 0.1), -0.05), pick(0.42, 0.5)), k=0.18)
    arm(f, SH_R, EL_R, WR_R, 1.2)
    arm(f, SH_L, EL_L, WR_L, 1.2)


def _flank(f):
    """The skin of the right flank has rotted through to the ribs."""
    pick = config.fdm_pick
    C = CHEST
    d = C.R @ _n(A(-0.86, -0.5, 0.0))
    P = [on(f, C.p((0, 0.1, z)), d) for z in (0.55, -0.45, -1.35)]
    for p, r in zip(P, (0.85, 1.05, 0.8)):
        f.sub(Sphere(p + d * 0.22, r), k=0.12)
    for i in range(pick(4, 3)):
        z = 0.95 - pick(0.72, 1.0) * i
        Q = []
        for a in (-8, 12, 32, 52, 72):
            t = math.radians(a)
            Q.append(C.p((-2.62 * math.cos(t), 0.05 - 1.85 * math.sin(t), z - 0.35 * math.sin(t))))
        f.add(_limb(Q, [pick(0.32, 0.56)] * 5, 4), k=0.06)


def _rent(f):
    """A split in the belly, its lips curled back, with a loop of gut slipping out."""
    pick = config.fdm_pick
    c = BELLY + A(-0.5, 0, 0)
    P = [on(f, c + A(x, 0, z), (0.06, -1, -0.02)) for x, z in ((-0.75, 1.25), (-0.35, 0.5), (0.1, -0.3), (0.55, -1.1))]
    f.sub(_limb(P, [0.18, 0.42, 0.52, 0.2], 5), k=0.12)
    for s in (-1, 1):
        f.add(_limb([p + A(s * w, 0.02, s * w * 0.4) for p, w in zip(P, (0.18, 0.6, 0.7, 0.2))], [0.24, 0.3, 0.32, 0.24], 5), k=0.12)
    g = P[2] + A(0, 0.1, 0.1)
    f.add(_limb([g + A(-0.15, 0.25, 0.4), g + A(-0.3, -0.5, -0.1), g + A(-0.75, -0.75, -1.3), g + A(-0.05, -0.75, -2.0), g + A(0.45, -0.55, -1.2), g + A(0.2, 0.2, -0.2)],
                [pick(0.42, 0.56)] * 6, 6), k=0.05)


def _bubo(f, c, d, r, kind, rng):
    """Swelling of radius r where the ray from c along d leaves the body. kind: 0 whole with a head, 1 burst and weeping."""
    d = _n(d)
    p = on(f, c, d, 0.0, 4.2)  # short reach: the ray must not land on an arm in front of the trunk
    u, v = axes(d)[:, 0], axes(d)[:, 1]
    f.add(Sphere(p - d * 0.25 * r, r), k=0.22)
    for _ in range(3):  # small ones round it
        t = rng.uniform(0, 2 * math.pi)
        q = on(f, p - d * 1.2 * r + (u * math.cos(t) + v * math.sin(t)) * r * 1.2, d, -0.1 * r, 3.0)
        f.add(Sphere(q, r * rng.uniform(0.34, 0.5)), k=0.14)
    if kind:
        f.sub(Sphere(p + d * r * 0.8, r * 0.52), k=0.1)
        if not config.FDM:
            for i in range(2):  # weeping runs, down the skin
                b = p + d * r * 0.2 + u * (i - 0.5) * r * 0.7
                L = rng.uniform(1.0, 1.9)
                Q = [on(f, c + A(0, 0, -L * t) + (b - p) * 0.8, d, -0.08, 4.2) for t in (0.3, 0.6, 1.0)]
                f.add(_limb([b] + Q, [0.2, 0.2, 0.22, 0.32], 4), k=0.2)
    else:
        f.add(Sphere(p + d * r * 0.68, r * 0.34), k=0.06)


def _buboes(f, seed):
    rng = np.random.default_rng(seed)
    C = CHEST
    N = (C.p((0, 0.5, 1.7)) + HEAD.p((0, 0.8, -0.7))) / 2
    _bubo(f, N, (-1.0, -0.55, 0.1), 0.85, 1, rng)
    _bubo(f, N + A(0, 0, -0.2), (-0.5, 1.0, 0.2), 0.7, 0, rng)
    _bubo(f, C.p((0.6, 0, 1.0)), C.R @ A(1.0, -0.65, -0.1), 0.9, 0, rng)  # left armpit
    _bubo(f, C.p((0.2, 0, 0.6)), C.R @ A(0.35, -1.0, 0.05), 0.6, 1, rng)
    _bubo(f, BELLY, (0.95, -0.6, 0.15), 0.8, 1, rng)
    _bubo(f, BELLY, (0.4, -1.0, 0.45), 0.5, 0, rng)
    _bubo(f, BELLY, (-1.0, -0.25, -0.05), 0.62, 0, rng)
    _bubo(f, C.p((0, 0, -0.4)), C.R @ A(-0.75, 1.0, 0.1), 0.85, 1, rng)  # back
    _bubo(f, C.p((0, 0, 0.6)), C.R @ A(0.65, 1.0, 0.3), 0.6, 0, rng)
    _bubo(f, C.p((0, 0, -1.6)), C.R @ A(0.5, 1.0, -0.1), 0.7, 0, rng)
    _bubo(f, SH_L * 0.55 + EL_L * 0.45, (0.8, 0.35, 0.5), 0.55, 0, rng)
    _bubo(f, SH_R * 0.5 + EL_R * 0.5, (-0.2, -0.8, 0.7), 0.6, 1, rng)
    _bubo(f, A(2.1, -1.7, 7.9), (0.9, -0.6, 0.1), 0.6, 0, rng)  # thigh
    _bubo(f, A(2.7, -3.7, 3.9), (1.0, 0.3, 0.1), 0.5, 1, rng)


def _skin(f, seed):
    """Blotches and sagging over everything added so far."""
    X, Y, Z = f.grid()
    b = np.abs(f.d) < 0.5
    P = [np.broadcast_to(q, f.d.shape)[b] for q in (X, Y, Z)]
    n1, n2 = Noise3(1.3, seed), Noise3(0.55, seed + 1)
    w = np.abs(n1(*P))
    f.d[b] += (0.07 * np.clip(1 - w / 0.16, 0, 1) + config.fdm_pick(0.05, 0.02) * n2(*P)).astype(np.float32)  # veined, blotched


def _head(f):
    L, pick = HEAD, config.fdm_pick
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(L.ell((0, 0.35, 0.75), (1.6, 1.85, 1.6)), 0.25)
    ad(L.ell((0, -0.55, -0.3), (1.25, 1.2, 1.2)), 0.4)
    # jaw off its hinge on the right, hanging askew
    J = Local(L.p((-0.12, -0.35, -1.55)), L.R @ rot_matrix(16, 13, 6), L.s)
    ad(_limb([J.p((-1.15, 0.5, 0.75)), J.p((-0.95, -0.45, -0.4)), J.p((0, -1.15, -0.75)), J.p((0.95, -0.45, -0.4)), J.p((1.15, 0.5, 0.75))], [0.36, 0.44, 0.56, 0.44, 0.36], 6), 0.3)
    ad(J.ell((0, 0.05, -0.5), (1.0, 1.0, 0.45)), 0.3)  # floor of the mouth
    ad(_limb([J.p((0, 0.2, -0.6)), J.p((0, 1.2, -0.9)), L.p((0, 0.9, -2.0))], [0.8, 0.9, 1.0], 4), 0.4)  # slack throat
    ad(_limb([L.p((1.2, -0.45, -0.5)), J.p((1.05, -0.1, 0.2)), J.p((0.9, -0.5, -0.35))], [0.4, 0.38, 0.42], 4), 0.3)  # cheek still whole on the left
    cut(L.ell((-0.05, -1.35, -1.3), (0.78, pick(0.95, 0.65), pick(0.62, 0.52)), rot_matrix(0, 8, 0)), 0.1)
    ad(_limb([J.p((0.1, -0.2, 0.1)), J.p((0.25, -1.05, 0.12)), J.p((0.45, -1.6, -0.35))], [0.4, 0.38, pick(0.3, 0.46)], 5), 0.08)  # swollen tongue
    for s in (-1, 1):
        ad(_limb([L.p((s * 0.12, -1.7, 0.72)), L.p((s * 0.75, -1.58, 0.92 + 0.12 * s)), L.p((s * 1.35, -0.8, 0.6))], [pick(0.26, 0.36), pick(0.3, 0.42), pick(0.22, 0.36)], 6), pick(0.22, 0.3))  # brow
        ad(_limb([L.p((s * 0.75, -1.42, -0.28)), L.p((s * 1.25, -0.75, -0.18)), L.p((s * 1.45, 0.1, 0.05))], [0.32, 0.34, 0.24], 5), 0.15)  # cheekbone
        cut(L.ell((s * 0.64, -1.65, 0.22), (0.46, pick(0.55, 0.42), pick(0.4, 0.34))), pick(0.1, 0.2))
        ad(L.ell((s * 1.62, 0.35, 0.1), (0.3, 0.46, 0.66), rot_matrix(12, 0, s * 25)), 0.12)  # ear
        if not config.FDM:
            cut(L.ell((s * 1.88, 0.2, 0.15), (0.16, 0.2, 0.34)), 0.06)
    cut(L.ell((-0.64, -1.35, 0.22), (0.36, 0.55, 0.32)), 0.08)  # empty socket
    ad(L.sphere((0.64, -1.3, 0.2), pick(0.42, 0.48)), pick(0.0, 0.1))  # bulging eye
    if not config.FDM:
        cut(L.sphere((0.6, -1.78, 0.14), 0.13), 0.02)
        ad(_limb([L.p((0.2, -1.55, 0.12)), L.p((0.64, -1.72, -0.2)), L.p((1.08, -1.35, 0.1))], [0.17, 0.2, 0.17], 5), 0.06)  # bag under it
    ad(_limb([L.p((0, -1.62, 0.55)), L.p((0, -1.86, 0.12))], [pick(0.27, 0.4), pick(0.3, 0.46)], 3), pick(0.12, 0.25))  # stump of the nose
    for s in pick((-1, 1), ()):
        cut(L.ell((s * 0.17, -1.85, -0.28), (0.13, 0.4, 0.27), rot_matrix(0, s * -14, 0)), 0.04)
    # upper teeth, bared past the corner on the right where the cheek has gone
    cut(L.ell((-1.15, -1.0, -0.85), (0.42, 0.62, 0.42)), 0.1)
    ad(_limb([L.p((-1.05, -0.55, -0.72)), L.p((-0.72, -1.2, -0.68)), L.p((0, -1.52, -0.66)), L.p((0.72, -1.2, -0.68))], [0.3, 0.32, 0.32, 0.28], 5), 0.08)
    for a in pick((-78, -57, -36, -15, 8, 50), (-50, -10, 30)):
        t = math.radians(a)
        q = A(1.0 * math.sin(t), -0.42 - 1.08 * math.cos(t), -0.85)
        ln = 0.42 if a != -15 else 0.3
        ad(L.cone(q, q + A(0, 0.03, -ln), pick(0.21, 0.4), pick(0.17, 0.4)), 0.03)
    for a in pick((-55, -28, 22, 48), ()):
        t = math.radians(a)
        q = J.p((0.88 * math.sin(t), -0.1 - 1.0 * math.cos(t), -0.35))
        ad(Cone(q, q + J.R @ A(0, 0, 0.5), 0.26, 0.21), 0.03)
    f.apply_ops(ops)
    # lank hair, in patches; the scalp shows between
    for i, (a, z, ln) in enumerate(((150, 1.5, 2.6), (168, 0.9, 3.0), (205, 1.2, 3.2), (232, 0.8, 3.4), (268, 1.2, 3.1), (292, 0.7, 3.3), (318, 1.3, 2.9), (344, 1.0, 2.4), (20, 1.7, 2.3))[::pick(1, 2)]):
        t = math.radians(a - 180)  # 0: its left; 90: back
        o = A(math.cos(t), math.sin(t) if t > 0 else math.sin(t) * 0.5, 0)
        o = A(-o[0], abs(o[1]) if a not in (150, 20) else -0.25, 0)
        r0 = on(f, L.p((0, 0.35, 0.8)), L.R @ _n(o + A(0, 0, z * 0.55)), -0.1)
        r1 = on(f, L.p((0, 0.35, 0.1)), L.R @ _n(o + A(0, 0, 0.05)), 0.12)
        tip = r1 + L.R @ o * 0.25 + A(0.1 * math.sin(i * 2.1), 0.1, -0.55 * ln)
        f.add(rod([r0, (r0 + r1) / 2 + L.R @ o * 0.25, r1, tip], [0.36, 0.44, 0.4, 0.3], 6), k=0.1)


def _jaw_band(f):
    """The strip that tied the jaw shut: still round the crown, one end hanging loose by the left cheek."""
    L, pick = HEAD, config.fdm_pick
    P = []
    for a in np.linspace(-100, 96, 11):
        t = math.radians(a)
        P.append(on(f, L.p((0, 0.1, 0.4)), L.R @ A(math.sin(t), 0.16 + 0.08 * math.sin(3 * t), math.cos(t)), 0.0))
    f.add(_strip(P, [p - L.p((0, 0.1, 0.2)) for p in P], 0.5, pick(0.34, 0.5), 0.05, 1.0), k=0.06)
    e = P[-1]
    f.add(cloth([e + A(0.1, -0.5, 0.3), e + A(0.15, 0.5, 0.3)], [e + A(1.5, -0.2, -4.0), e + A(1.6, 0.8, -4.4)], 0.25, 0.6, pick(0.33, 0.56), 1.5, 1.0, 0.45, (1, 0.3, 0.1), 6), k=0.12)
    k = L.p((1.6, 0.0, 0.6))
    f.add(Sphere(on(f, L.p((0, 0.1, 0.4)), k - L.p((0, 0.1, 0.4))), 0.55), k=0.12)


def _sheet(f):
    """Winding sheet: torn panels from the rope at the hips, a band over the left shoulder."""
    pick = config.fdm_pick
    half = pick(0.36, 0.57)
    f.add(robe([(7.6, 0.0, 0.4, 2.9, 2.35), (8.8, 0.0, 0.35, 3.0, 2.5), (9.9, 0.0, 0.25, 2.95, 2.45)], 9, ((7, 0.15), (10, 0.08)), 0.6, 2), k=0.25)

    def ring(a, r=1.0, z=9.0):
        t = math.radians(a)
        return A(3.15 * r * math.cos(t), 0.35 + 2.65 * r * math.sin(t), z)
    #      from, to (degrees; -90 is the front), length, flare, rag, seed
    for a0, a1, ln, fl, rag, sd in ((-140, -72, 5.4, 1.12, 1.5, 0.4), (-76, -30, 3.4, 1.12, 1.7, 2.2), (-12, 40, 5.6, 1.2, 1.7, 3.0), (44, 92, 6.6, 1.35, 1.3, 5.1),
                                    (96, 140, 4.4, 1.35, 1.9, 1.2), (146, 190, 6.0, 1.25, 1.5, 4.0), (194, 228, 3.2, 1.15, 1.8, 6.0)):
        T = [ring(a) for a in np.linspace(a0, a1, 4)]
        B = [ring(a, fl, 9.0 - ln) for a in np.linspace(a0 + 4, a1 - 2, 4)]
        m = math.radians((a0 + a1) / 2)
        f.add(cloth(T, B, 0.3, 1.6, half, rag, sd, 0.35, (math.cos(m), math.sin(m), 0), 7), k=0.15)
    # rope under the belly, twisted, knotted in front
    for dz in (0.0, 0.72):
        P = []
        for t in np.linspace(0, 2 * math.pi, 97):
            c = A(0, 0.3, 9.0 + dz + 0.45 * math.sin(t))
            P.append(c + A(3.22 * math.cos(t), 2.75 * math.sin(t), 0))
        f.add(rod(P, [0.4, 0.4], 1), k=0.05)
        if not config.FDM:
            for i in range(0, 96, 2):  # strands
                d = _n(P[i + 1] - P[i])
                o = _n(P[i] - A(0, 0.3, P[i][2]))
                f.sub(Cone(P[i] + o * 0.42 + A(0, 0, 0.3) - d * 0.16, P[i] + o * 0.42 - A(0, 0, 0.3) + d * 0.16, 0.08), k=0.04)
    kn = A(1.4, -2.6, 8.9)
    f.add(Sphere(kn, 0.78), k=0.1)
    for P in ((A(0.3, -0.5, -1.2), A(0.0, -0.4, -2.8)), (A(0.9, -0.3, -0.9), A(1.2, -0.2, -2.1))):
        f.add(rod([kn, kn + P[0], kn + P[1]], [0.4, 0.4, 0.4], 6), k=0.06)
        f.add(Sphere(kn + P[1], pick(0.52, 0.62)), k=0.06)


def _shoulder_band(f):
    """Two turns of the sheet from the left shoulder across the chest to the right hip, and up the back."""
    pick = config.fdm_pick
    C = CHEST
    way = ((A(1.9, 0.2, 17.2), (0.35, -0.5, 1.0)), (C.p((1.1, 0, 1.3)), (0.2, -1, 0.35)), (C.p((0.2, 0, 0.0)), (0.0, -1, 0)), (C.p((-0.7, 0, -1.6)), (-0.2, -1, 0)), (A(-1.4, 0, 11.4), (-0.75, -1, 0)), (A(-1.4, 0.4, 10.0), (-1, -0.35, 0)))
    back = ((A(1.9, 0.2, 17.2), (0.35, -0.2, 1.0)), (C.p((1.4, 0, 1.2)), (0.3, 1, 0.5)), (C.p((0.3, 0, -0.4)), (0, 1, 0)), (A(-0.8, 0, 12.0), (-0.3, 1, 0)), (A(-1.4, 0.4, 10.0), (-0.8, 0.8, 0)))
    for W, y in ((way, -1), (back, 1)):
        P = [on(f, c, d, 0.05) for c, d in W]
        f.add(_strip(P, [d for _c, d in W], 0.95, pick(0.36, 0.55), pick(0.12, 0.05), y), k=0.06)
    e = on(f, C.p((1.6, 0, 1.2)), (0.3, 1, 0.5), 0.1)
    f.add(cloth([e + A(-0.7, 0, 0), e + A(0.8, -0.2, 0.1)], [e + A(-0.2, 1.7, -4.0), e + A(1.5, 1.4, -3.4)], 0.3, 0.8, pick(0.36, 0.57), 1.6, 2.0, 0.6, (0, 1, 0.2), 6), k=0.15)  # loose end


def _bell(f):
    """The corpse-collector's hand-bell, swung out: turned grip, waist and lip, clapper, a crack up from the lip."""
    pick = config.fdm_pick
    c, d = BELL_C, BELL_AX
    B = Local(c, axes(d), 1.0)  # local z runs from the grip to the mouth
    _grip(f, WR_R, -d, c, 0.42, 1)
    f.add(B.cone((0, 0, -1.7), (0, 0, 2.2), pick(0.42, 0.55)), k=0.05)
    f.add(B.sphere((0, 0, -2.2), 0.62), k=0.08)
    f.add(Torus(B.p((0, 0, 2.05)), d, 0.42, pick(0.3, 0.4)), k=0.05)
    f.add(_limb([B.p((0, 0, z)) for z in (2.6, 3.1, 4.2, 5.2)], [0.75, 1.08, 1.25, 1.72], 5), k=0.05)
    f.sub(B.box((0, 0, 7.05), (2.4, 2.4, 1.5)), k=0.03)
    f.add(Torus(B.p((0, 0, 5.4)), d, 1.62, pick(0.34, 0.5)), k=0.08)
    f.add(Torus(B.p((0, 0, 3.5)), d, 1.08, pick(0.24, 0.36)), k=0.05)
    f.sub(B.cone((0, 0, 4.7), (0, 0, 6.6), pick(0.8, 0.6), pick(1.55, 1.2)), k=0.05)
    f.add(B.cone((0, 0, 4.0), (0.35, 0.2, 5.6), pick(0.34, 0.5)), k=0.05)
    f.add(B.sphere((0.4, 0.25, 5.8), 0.62), k=0.05)
    if not config.FDM:
        t = math.radians(215)
        q = [B.p((r * math.cos(t + o), r * math.sin(t + o), z)) for r, o, z in ((2.0, 0, 5.6), (1.75, 0.14, 4.9), (1.45, -0.08, 4.4), (1.3, 0.1, 3.9))]
        f.sub(_limb(q, [0.17, 0.15, 0.12, 0.07], 3), k=0.03)


def _claw(f):
    """Reaching hand, palm to the viewer."""
    d = _n(A(0.05, -0.62, 0.78))
    palm = _n(A(-0.1, -0.78, -0.62))
    ops = _hand(WR_L, d, palm, (52, 26, 38, 64), 0.34, 1.6, -1)
    f.apply_ops(ops)


def _rat(g, p, yaw, s=1.0, pitch=0.0, tail=((0, 2.2, -0.1), (0.7, 3.4, -0.1), (0.2, 4.6, 0.0)), up=0.0):
    """Rat of body length about 3.6 s, nose along -y before the turn."""
    pick = config.fdm_pick
    L = Local(p, rot_matrix(pitch, 0, yaw), s)
    g.add(L.ell((0, 0.6, 0.85), (0.95, 1.35, 0.95)), k=0.2)
    g.add(L.ell((0, -0.6, 0.85), (0.72, 1.0, 0.72)), k=0.35)
    g.add(L.cone((0, -1.4, 1.1 + up), (0, -2.45, 0.8 + up), 0.62, pick(0.35, 0.52)), k=0.25)
    for q in (-1, 1):
        g.add(L.ell((q * 0.52, -1.05, 1.5 + up), (pick(0.42, 0.5), pick(0.36, 0.55), pick(0.4, 0.45))), k=pick(0.15, 0.25))
        g.add(L.cone((q * 0.65, 0.9, 0.5), (q * 0.85, 0.1, 0.15), pick(0.54, 0.62), pick(0.38, 0.58)), k=0.12)
        g.add(L.cone((q * 0.5, -0.9, 0.5), (q * 0.6, -1.5, 0.12), pick(0.38, 0.58), pick(0.36, 0.58)), k=0.1)
        if not config.FDM:
            g.sub(L.sphere((q * 0.42, -1.85, 1.25 + up), 0.11), k=0.02)
    g.add(rod([L.p((0, 1.6, 0.6))] + [L.p(t) + A(0, 0, 0.25) for t in tail], [0.42, 0.38, 0.33, 0.31], 6), k=0.08)


def _wheel(g):
    """Wheel off the dead-cart, propped on its stub of axle, a spoke snapped and the rim broken."""
    pick = config.fdm_pick
    W = Local((-5.0, 7.2, 4.3), rot_matrix(74, 0, 24), 1.0)  # local z is the axle
    R = 4.3
    g.add(Torus(W.p((0, 0, 0)), W.R[:, 2], R, 0.55), k=0.05)
    g.add(Torus(W.p((0, 0, 0)), W.R[:, 2], R + 0.25, 0.5), k=0.05)
    g.sub(W.box((R * math.cos(1.25), R * math.sin(1.25), 0), (0.75, 1.2, 1.4), 0.1, rot_matrix(0, 0, 80)), k=0.05)
    n = pick(10, 8)
    for i in range(n):
        t = 2 * math.pi * i / n + 0.1
        u = A(math.cos(t), math.sin(t), 0)
        if i in (2,):
            g.add(W.cone(u * 0.8, u * 2.3 + A(0.1, 0, 0), pick(0.36, 0.55)), k=0.06)  # snapped
        else:
            g.add(W.cone(u * 0.8, u * R, pick(0.36, 0.55), pick(0.32, 0.55)), k=0.06)
    g.add(W.cone((0, 0, -0.5), (0, 0, 0.5), 1.0), k=0.08)
    g.add(W.cone((0, 0, 0), (0, 0, 1.4), 0.55), k=0.08)
    g.add(Torus(W.p((0, 0, 0.75)), W.R[:, 2], 0.72, 0.34), k=0.05)
    g.add(W.cone((0, 0, 0), (0, 0, -2.2), 0.6), k=0.08)
    g.add(Cone(W.p((0, 0, -2.1)), A(-6.6, 9.3, 0.2), 0.62, 0.7), k=0.1)  # broken shaft under the axle


def _door(g):
    """House door wrenched off its hinges, daubed with the cross that shut the sick in."""
    pick = config.fdm_pick
    D = Local((5.4, 6.9, 4.2), rot_matrix(-14, 4, -26), 1.0)  # face toward -y
    w = 1.15
    for i, h in enumerate((4.6, 5.4, 4.9)):
        x = (i - 1) * 2 * w
        g.add(D.box((x, 0, h - 5.0), (w - 0.06, pick(0.5, 0.65), h), 0.12), k=0.05)
        if not config.FDM:
            for q in (-0.45, 0.2, 0.62):  # grain
                g.sub(_limb([D.p((x + q, -0.55, -3.5)), D.p((x + q + 0.12, -0.55, 0)), D.p((x + q - 0.1, -0.55, h * 0.8))], [0.07, 0.11, 0.05], 4), k=0.05)
    for i, h in enumerate((9.2, 10.8, 9.8)):  # torn tops
        x = (i - 1) * 2 * w
        g.sub(D.box((x + 0.7, 0, h - 4.7), (0.9, 1.2, 0.8), 0.05, rot_matrix(0, 38, 0)), k=0.04)
    # painted cross, running at the ends
    t = pick(0.72, 0.9)
    g.add(_limb([D.p((-0.1, -t, 4.0)), D.p((0.0, -t, 1.0)), D.p((0.15, -t, -2.4))], [0.42, 0.5, 0.42], 5), k=0.05)
    g.add(_limb([D.p((-2.3, -t, 1.2)), D.p((0, -t, 1.5)), D.p((2.3, -t, 1.7))], [0.4, 0.48, 0.4], 5), k=0.05)
    for x, z, ln in pick(((-2.0, 1.1, 1.3), (-1.1, 1.2, 0.8), (1.3, 1.5, 1.6), (2.1, 1.5, 0.9)), ()):
        g.add(D.cone((x, -0.58, z), (x, -0.58, z - ln), 0.24, 0.32), k=0.06)
    for z in (-3.4,):  # strap hinge and its nails, latch ring
        g.add(D.box((-0.6, -0.6, z), (2.6, 0.3, 0.38), 0.1), k=0.03)
        for x in (-2.6, -1.0, 0.8):
            g.add(D.sphere((x, -0.88, z), pick(0.3, 0.36)), k=0.04)
    for z in (-1.8, 2.9):
        g.add(D.box((0, 0.75, z), (3.2, 0.42, 0.55), 0.1), k=0.05)  # ledges on the back


def _mask(g):
    """The plague doctor's beak mask, trodden into the street, one lens out."""
    pick = config.fdm_pick
    M = Local(lay(g, -4.6, -7.6, 0.75), rot_matrix(-18, 24, 58), 1.0)
    g.add(M.ell((0, 0.5, 0.2), (1.5, 1.35, 1.35)), k=0.05)
    g.add(_limb([M.p((0, -0.3, 0.1)), M.p((0, -2.0, 0.1)), M.p((0, -3.4, -0.35)), M.p((0, -4.6, -1.0))], [1.05, 0.82, 0.55, pick(0.32, 0.5)], 7), k=0.3)
    g.sub(M.ell((0, 2.1, 0.2), (1.0, 1.1, 0.95)), k=0.1)  # empty behind
    for s in (-1, 1):
        g.add(Torus(M.p((s * 0.78, -0.55, 0.75)), M.R @ _n(A(s * 0.75, -0.75, 0.5)), 0.5, pick(0.27, 0.38)), k=0.04)
    g.sub(M.sphere((-0.82, -0.6, 0.8), pick(0.36, 0.3)), k=0.03)
    for i in pick(range(5), ()):  # stitched seam down the beak
        y = -1.3 - 0.6 * i
        g.add(M.cone((-0.3, y, 0.95 - 0.2 * i), (0.3, y, 0.95 - 0.2 * i), 0.2), k=0.06)
    g.add(rod([M.p((1.2, 0.9, 0.2)), M.p((2.2, 1.6, -0.4)), lay(g, -4.6, -3.9, 0.2), lay(g, -6.3, -3.2, 0.2)], [0.34, 0.34], 6), k=0.06)  # strap


def _train(g):
    """End of the sheet, dragged along the ground behind the trailing foot."""
    pick = config.fdm_pick
    P = [(-0.6, 3.0), (0.2, 5.0), (-0.4, 7.0), (0.6, 9.2)]
    for o, r in ((-0.75, 0.4), (0.0, 0.5), (0.75, 0.4)):
        g.add(rod([lay(g, x + o * (1 + 0.25 * i), y, 0.15) for i, (x, y) in enumerate(P)], [r, r], 6), k=0.35)


def build(seed=1348):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    f = new_field(META["diam"], 25.5)
    g = new_field(META["diam"], 12.5)
    g.add(ground(R_top, "cobblestone", seed))
    _wheel(g)
    _door(g)
    _mask(g)
    _train(g)
    _rat(g, lay(g, 6.6, -6.6, -0.05), 118, 0.95)
    _rat(g, D_TOP, 25, config.fdm_pick(0.88, 1.0), 8, ((0.4, 2.3, -0.6), (0.7, 2.6, -2.2), (0.1, 2.3, -3.8)), 0.25)
    _body(f)
    _flank(f)
    _rent(f)
    _buboes(f, seed)
    _skin(f, seed)
    _head(f)
    _sheet(f)
    _shoulder_band(f)
    _jaw_band(f)
    _bell(f)
    _claw(f)
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 0.3, 2.35))[2])
    return m


def measure_height(m):
    """Crown of the head above the base top (raised bell excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plague_zombie.py",
#  "items": [
#   {"id": "detail:plague_zombie", "name": "Plague Zombie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.2, "preview": "dnd-minis/previews/detail/plague_zombie.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["bloated", "buboes", "exposed ribs", "slack jaw", "sores"],
#     "gear": ["burial wrap", "plague bell"],
#     "pose": ["lurching forward, ringing a plague bell and reaching"],
#     "race": ["zombie"],
#     "role": ["brute"],
#     "weapons": ["slam"]}}
#  ]}
# ///
