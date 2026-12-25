"""Androsphinx, Large, 50 mm base: a lion-bodied sphinx with the bearded head of a man and great
feathered wings, crouched watchful on a desert ruin with one forepaw raised, its stern face framed by a
lion's mane under a striped nemes headdress.

Body, legs, paws, tail and feathered wings on the Griffon / Manticore / Lion kit (scaled x1.9 onto the
50 mm base): the lion's forepaws (the left raised), hind paws and a tail with a furred teardrop tuft; the
Griffon's feathered wings with extra covert rows, raised half open (feathers thickened on FDM). Head (enlarged):
a man's serene, regal face (soft brow, almond eyes under half-lowered lids, cheekbones, a long straight nose,
full lips) with a plaited, banded false beard curling forward at the tip; a nemes headdress with short pleated
lappets resting on the chest and a rearing, hooded cobra (uraeus) on its brow; three rings of flame-shaped locks
round the headdress over a lock-fur mane and chest fringe (`bodyfur.LockFur`).

Base (rocky): a desert ruin with a broken obelisk carved with two framed glyph columns, sand drifts and a
rippled sand sheet, a boulder, a bone, grass tufts and pebbles.

Engraved HP 199 (SRD 5.1 Androsphinx).

Conventions: millimetres, Z up, the sphinx faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bodyfur import LockFur
from detailed.canine import FurRegion, fur_pass
from detailed.folk import Torus
from detailed.bugbear import _seg_ell
from detailed.canine import _n
from detailed.parts import bezier_tube_ops
from detailed.lion import skeleton
from detailed.mummy import Band
from detailed.vrock import _scaled
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

SCALE = 1.9
META = {"name": "Androsphinx", "diam": 50.0, "size": "L", "height": 34.0, "color": (190, 160, 110)}
TAGS = {"category": "monster", "race": "sphinx", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["claws", "roar", "spells"], "gear": ["nemes headdress", "uraeus", "obelisk"], "armor": "none",
        "features": ["feathered wings", "human head", "beard", "mane", "lion body"], "pose": "crouched watchful, forepaw raised"}
TAIL = [(0.0, 7.2, 9.0), (0.3, 9.4, 9.4), (0.8, 11.0, 8.6), (1.4, 11.6, 7.0), (2.0, 11.0, 5.8)]  # swept out behind in a curl


def eagle_head_ops(c, R):
    """Eagle head in its frame (local -Y forward). Returns ops."""
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, R)  # noqa: E731
    rf = config.r_feature
    ops = [("add", E((0, 0.2, 0.35), (1.35, 1.75, 1.35)), 0.0),  # domed crown
           ("add", E((0, -0.85, 0.0), (1.1, 1.15, 1.0)), 0.5),  # face
           ("add", E((0, -1.95, 0.0), (0.62, 1.05, 0.62)), 0.35),  # beak base
           ("add", Cone(P((0, -2.4, 0.0)), P((0, -3.0, -0.15)), 0.5, 0.42), 0.25),
           ("add", Cone(P((0, -3.0, -0.15)), P((0, -3.3, -0.8)), 0.42, rf(0.16)), 0.15),  # the hook
           ("add", Cone(P((0, -1.55, -0.6)), P((0, -2.55, -0.95)), 0.48, 0.24), 0.2),  # lower mandible, dropped
           ("sub", Cone(P((0, -1.6, -0.42)), P((0, -2.8, -0.55)), 0.2, 0.12), 0.08),  # the gape
           ("add", E((0, -1.6, 0.42), (0.62, 0.32, 0.3)), 0.15)]  # cere
    for sx in (-1, 1):
        ops += [("sub", Sphere(P((sx * 0.4, -2.05, 0.28)), rf(0.11)), 0.02),  # nostril
                ("add", Sphere(P((sx * 0.78, -1.05, 0.42)), 0.3), 0.05),  # eye
                ("add", E((sx * 0.72, -1.1, 0.8), (0.48, 0.6, 0.2)), 0.12)]  # heavy brow
        for j in range(3):  # swept-back crest feathers
            b = P((sx * (0.35 + 0.35 * j), 1.1, 1.0 - 0.25 * j))
            ops.append(("add", Cone(b, P((sx * (0.6 + 0.5 * j), 3.0 - 0.3 * j, 1.5 - 0.4 * j)), rf(0.42), rf(0.2)), 0.15))
    return ops


def man_head_ops(c, R):
    """A man's serene, regal head under a striped nemes headdress, with a banded false beard and a rearing
    cobra on the brow (local -Y forward). Returns ops."""
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r, rr=None: Ellipsoid(P(q), r, R if rr is None else R @ rr)  # noqa: E731
    ops = [("add", E((0, 0.1, 0.3), (1.25, 1.45, 1.45)), 0.0),  # cranium
           ("add", E((0, -0.8, -0.5), (0.95, 0.95, 1.05)), 0.5),  # face and jaw
           ("add", E((0, -1.56, 0.42), (0.85, 0.22, 0.15)), 0.3),  # a soft, level brow
           ("add", Cone(P((0, -1.72, 0.3)), P((0, -2.0, -0.36)), 0.16, 0.23), 0.15),  # long straight nose
           ("add", E((0, -1.8, -0.66), (0.34, 0.13, 0.1)), 0.08),  # upper lip
           ("add", E((0, -1.76, -0.84), (0.3, 0.13, 0.11)), 0.08),  # fuller lower lip
           ("add", E((0, -1.58, -1.18), (0.42, 0.33, 0.28)), 0.25)]  # rounded chin
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.62, -1.32, -0.22), (0.36, 0.3, 0.26)), 0.3),  # cheekbones
                ("add", E((sx * 0.16, -1.93, -0.36), (0.11, 0.1, 0.09)), 0.06),  # nostril wings
                ("sub", Cone(P((0, -1.92, -0.76)), P((sx * 0.32, -1.88, -0.72)), 0.035), 0.02),  # mouth, the corners lifting
                ("sub", E((sx * 0.42, -1.62, 0.12), (0.26, 0.14, 0.12), rot_matrix(0, -sx * 6, 0)), 0.06),  # almond socket
                ("add", Sphere(P((sx * 0.42, -1.5, 0.1)), 0.16), 0.02),  # eyeball
                ("add", E((sx * 0.42, -1.62, 0.2), (0.27, 0.12, 0.07), rot_matrix(0, -sx * 6, 0)), 0.04),  # calm, half-lowered lid
                ("add", E((sx * 0.42, -1.6, 0.0), (0.23, 0.08, 0.05)), 0.03)]  # lower lid
        if not config.FDM:
            ops.append(("sub", Cone(P((sx * 0.66, -1.52, 0.13)), P((sx * 0.86, -1.36, 0.1)), 0.03), 0.02))  # kohl line
    # the false beard: a long plaited shaft from the chin, banded, its tip curling forward; a strap along the jaw
    bp = [P((0, -1.62, -1.3)), P((0, -1.7, -1.75)), P((0, -1.76, -2.2)), P((0, -1.86, -2.55)), P((0, -2.05, -2.72))]
    br = [0.27, 0.26, 0.24, 0.22, 0.2]
    for i in range(4):
        ops.append(("add", Cone(bp[i], bp[i + 1], br[i], br[i + 1]), 0.06))
    for i in range(4):
        for t in (0.25, 0.75):
            q = bp[i] + (bp[i + 1] - bp[i]) * t
            ops.append(("sub", Torus(q, bp[i + 1] - bp[i], br[i] + 0.02, 0.035), 0.02))  # bands of the plait
    for sx in (-1, 1):
        ops += bezier_tube_ops(P((sx * 0.22, -1.55, -1.32)), P((sx * 0.75, -1.25, -1.1)), P((sx * 1.0, -0.65, -0.65)), 0.08, 0.08, n=5, k=0.04)
    # the nemes: a headcloth over the crown, flaring wings at the sides, lappets resting on the chest, stripes
    ops.append(("add", E((0, 0.2, 0.75), (1.5, 1.6, 1.15)), 0.3))
    for sx in (-1, 1):
        ops.append(("add", Box(P((sx * 1.45, -0.2, -0.3)), np.array([0.25, 0.75, 1.1]), 0.15, R @ rot_matrix(0, sx * 12, 0)), 0.3))  # side wings
        lc = P((sx * 1.12, -0.72, -1.25))
        Rl = R @ rot_matrix(-8, 0, 0)
        ops.append(("add", Box(lc, np.array([0.2, 0.42, 0.62]), 0.16, Rl), 0.2))  # lappets, short, resting on the chest
        for j in range(4):
            ops.append(("sub", Box(lc + Rl @ np.array([0, -0.43, 0.42 - 0.28 * j]), np.array([0.3, 0.05, 0.05]), 0.0, Rl), 0.02))
    for j in range(6):
        ops.append(("sub", Box(P((0, -1.25 + 0.2 * j, 1.55 - 0.12 * j)), np.array([1.4, 0.05, 0.05]), 0.0, R), 0.02))  # headcloth stripes
    ops.append(("add", E((0, -1.45, 1.05), (1.35, 0.16, 0.2)), 0.1))  # brow band
    # the uraeus: a cobra rearing from the brow band, hood spread, its body coiling back over the crown
    fdm = config.FDM  # on FDM the cobra is stockier and lower, braced against the headcloth
    ops += bezier_tube_ops(P((0, -1.5, 1.05)), P((0, -1.86 if not fdm else -1.7, 1.35)), P((0, -1.7 if not fdm else -1.55, 1.8 if not fdm else 1.6)),
                           0.14 if not fdm else 0.2, 0.12 if not fdm else 0.19, n=6, k=0.04 if not fdm else 0.1)
    ops.append(("add", E((0, -1.74, 1.92) if not fdm else (0, -1.58, 1.72), (0.3, 0.11, 0.34) if not fdm else (0.32, 0.2, 0.32)), 0.05 if not fdm else 0.15))  # the hood
    if not fdm:
        ops.append(("sub", E((0, -1.86, 1.9), (0.16, 0.04, 0.2)), 0.03))  # the hood's throat panel
    ops.append(("add", E((0, -1.84, 2.25) if not fdm else (0, -1.66, 2.0), (0.12, 0.17, 0.1) if not fdm else (0.17, 0.2, 0.15)), 0.04 if not fdm else 0.12))  # its head
    ops += bezier_tube_ops(P((0, -1.42, 1.15)), P((0.32, -0.95, 1.5)), P((0.05, -0.45, 1.72)), 0.1, 0.09, n=6, k=0.04)
    return ops


def talon_ops(c, fwd, raised):
    """Eagle foot at c: a scaly pad, three forward toes and a hind toe, each with a hooked talon."""
    rf = config.r_feature
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    up = np.array([0, 0, 1.0])
    ops = [("add", Sphere(c, 0.62), 0.3)]
    toes = [(f + sd * a * 0.6, 1.0) for a in (-1, 0, 1)] + [(-f, 0.7)]
    for d, ln in toes:
        d = _n(d)
        if raised:
            k1 = c + d * 0.9 * ln + up * 0.15
            k2 = k1 + _n(d - up * 0.3) * 0.8 * ln
            tp = k2 + _n(-up + d * 0.4) * 0.85
        else:
            k1 = c + d * 0.9 * ln + up * -0.2
            k2 = k1 + d * 0.8 * ln + up * -0.1
            tp = k2 + _n(d * 0.6 - up) * 0.75
        ops += [("add", Cone(c, k1, 0.34, 0.3), 0.15), ("add", Sphere(k1, 0.31), 0.08),
                ("add", Cone(k1, k2, 0.3, 0.26), 0.1), ("add", Cone(k2, tp, 0.26, rf(0.14)), 0.05)]
    return ops


def feather_wing_ops(sx, sh):
    """Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops."""
    z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731
    el, wr, hd = z(2.6, 1.4, 1.5), z(5.0, 0.8, 3.1), z(6.9, 0.2, 4.6)
    span = _n(hd - wr)
    nrm = _n(np.cross(span, np.array([0, 1.0, -0.6]))) * sx
    back = _n(np.cross(nrm, span)) * sx
    if back[1] < 0:
        back = -back
    ops = [("add", Cone(sh, el, 0.62, 0.48), 0.3), ("add", Cone(el, wr, 0.48, 0.38), 0.2), ("add", Cone(wr, hd, 0.38, 0.28), 0.15)]
    hh = config.fdm_pick(0.17, 0.28)  # feather half-thickness: on FDM each feather reaches the 1 mm floor
    for i in range(9):  # primaries
        t = i / 8
        root = hd + (wr - hd) * t * 0.9
        ph = math.radians(8 + 70 * t)
        d = _n(span * math.cos(ph) + back * math.sin(ph))
        L = 3.8 - 1.0 * t
        ops.append(("add", Band(root + d * L * 0.5 + nrm * 0.04 * i, nrm, L * 0.5, 0.5, hh, side=d), 0.05))
    for i in range(7):  # secondaries along the forearm
        t = i / 6
        root = wr + (el - wr) * t
        d = _n(back - span * 0.15)
        L = 3.1 - 0.4 * t
        ops.append(("add", Band(root + d * L * 0.5 - nrm * 0.04 * i, nrm, L * 0.5, 0.55, hh, side=d), 0.05))
    for i in range(3):  # tertials by the body
        root = el + (sh - el) * (i / 3)
        d = _n(back + np.array([0, 0, -0.3]))
        ops.append(("add", Band(root + d * 1.2, nrm, 1.3, 0.55, hh, side=d), 0.05))
    for a, b in ((sh, el), (el, wr), (wr, hd)):  # coverts over the arm
        m = (a + b) / 2 + back * 0.8
        ops.append(("add", Band(m, nrm, float(np.linalg.norm(b - a)) * 0.6, 1.1, hh + 0.12, side=_n(b - a)), 0.3))
    for i in range(8):  # greater coverts: separate feathers over the secondaries
        root = wr + (el - wr) * (i / 7)
        d = _n(back - span * 0.1)
        ops.append(("add", Band(root + d * 0.95 + nrm * 0.18, nrm, 0.95, 0.42, hh, side=d), 0.05))
    for i in range(6):  # primary coverts over the hand
        root = hd + (wr - hd) * (i / 5)
        d = _n(span * 0.5 + back)
        ops.append(("add", Band(root + d * 0.8 + nrm * 0.18, nrm, 0.8, 0.38, hh, side=d), 0.05))
    return ops
TOP = None


def _frame_z(ax):
    """Rotation whose local Z axis is ax."""
    z = _n(ax)
    x = _n(np.cross((0, 0, 1) if abs(z[2]) < 0.9 else (1, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def catmull(ctrl, n=200):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def build(seed=1468):
    global TOP
    D = 25.0
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh, rf = config.r_haft, config.r_feature
    g = H + 0.15
    S = skeleton(g)
    ops, det = [], []
    # ---- torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    ops += [("add", Ellipsoid((0, -1.0, g + 8.5), (2.25, 3.6, 2.4), rot_matrix(-3, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -3.6, g + 7.8), (1.9, 1.7, 2.2)), 0.9),  # deep chest
            ("add", Ellipsoid((0, -4.5, g + 8.4), (1.4, 1.1, 1.5)), 0.6),  # point of the chest
            ("add", Ellipsoid((0, 2.6, g + 8.9), (1.75, 2.6, 1.75)), 0.9),  # slim loin
            ("add", Ellipsoid((0, 5.6, g + 9.0), (2.0, 2.0, 1.9), rot_matrix(-8, 0, 0)), 0.9)]  # rump
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.4, -3.0, g + 9.4), (0.8, 1.5, 1.8), rot_matrix(-30, sx * 10, 0)), 1.0))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.15, -2.9, g + 10.3), (0.55, 1.1, 0.4), rot_matrix(-20, 0, 0)), 0.9))  # blade tip, standing up in the stalk
        ops.append(("add", Ellipsoid((sx * 1.75, -3.3, g + 7.2), (0.9, 1.3, 1.7), rot_matrix(20, 0, 0)), 0.6))  # deltoid / triceps mass
        ops.append(("add", Ellipsoid((sx * 1.45, 5.2, g + 7.2), (1.15, 2.4, 2.4), rot_matrix(22, 0, 0)), 0.8))  # haunch
    # ---- neck, carried low and forward
    ops.append(("add", Cone((0, -3.8, g + 9.2), (0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8))
    ops.append(("add", Ellipsoid((0.1, -5.0, g + 8.7), (1.6, 1.6, 1.5)), 0.7))
    # ---- legs
    for key in ("rf", "lf"):
        J = S[key]
        ops += foreleg_ops(J)
        sh, el, wr = (np.asarray(p, float) for p in J[:3])
        fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", _seg_ell(el, wr, 0.3, (1.0, 1.05, 1.5), off=fwd * 0.15, up=fwd), 0.4))  # big cat forearm
        ops.append(("add", Cone(el, wr, 0.95, 0.72), 0.35))  # heavy wrist and lower forearm
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", _seg_ell(hp, st, 0.55, (1.15, 1.3, 1.8)), 0.6))  # thick thigh
    paws = [("rf", (0, -1, 0), (0, 0, 1), True, -1, False, 1.2), ("lh", (0, -1, 0), (0, 0, 1), False, 1, False, 1.1),
            ("rh", (0, -1, 0), (0, 0, 1), False, -1, False, 1.1),
            ("lf", (0, 0.34, -0.94), (0, -0.94, -0.34), True, 1, True, 1.15)]
    for key, f_, u_, front, side, pads, sc in paws:
        foot = np.array(S[key][-1], float)
        c = foot + np.array([0, 0.45, -0.35]) if key == "lf" else np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, f_, u_, s=sc, front=front, side=side, pads=pads)
        ops += b
        det += d
    # ---- tail: long and thick, nearly even to a rounded tip
    tpts, tu = catmull([(x, y, g + z) for x, y, z in TAIL])
    tr = lambda q: 0.8 - 0.42 * q  # tapering to the tuft
    for i in range(len(tpts) - 1):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    ops.append(("add", Sphere(tpts[-1], rh(tr(1.0))), 0.1))
    tip = tpts[-1]
    td = _n(tpts[-1] - tpts[-6])
    ops += [("add", Ellipsoid(tip + td * 0.75, (0.8, 0.8, 1.25), _frame_z(td)), 0.3),  # a teardrop tuft
            ("add", Cone(tip + td * 1.5, tip + td * 2.35, 0.5, rf(0.22)), 0.25)]
    # ---- head
    hc, hR = S["head_c"], S["head_R"]
    ops += _scaled(man_head_ops(np.zeros(3), hR), hc + hR @ np.array([0, -0.95, -0.05]), 1.72)
    hd, he = [], []
    # ---- ruff of hackles round the neck and over the chest
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 1.6, 0.0)), (2.3, 1.8, 2.4), hR), 0.8),  # the mane round the head
            ("add", Ellipsoid((0, -4.4, g + 8.2), (2.3, 2.3, 2.4)), 0.8),
            ("add", Ellipsoid((0, -3.4, g + 6.2), (1.5, 2.4, 1.2)), 0.7)]  # chest fringe
    for ring, (rr0, yb, ln, n_) in enumerate(((2.2, 0.3, 2.1, 19), (2.5, 0.9, 2.0, 17), (2.3, 1.6, 1.8, 15))):  # flame-shaped locks ringing the headdress
        for j in range(n_):
            a = math.radians(-155 + 310 * j / (n_ - 1)) + 0.09 * ring
            rd = np.array([math.sin(a), 0.0, math.cos(a)])
            b0 = P(rd * rr0 + np.array([0, yb, 0.1]))
            dd = _n(hR @ (rd * 0.75 + np.array([0, 0.85, -0.3])))
            mid = b0 + dd * ln * 0.45 + hR @ np.array([0, 0.0, -0.15])
            ops += [("add", Cone(b0, mid, 0.5, 0.42), 0.3), ("add", Cone(mid, b0 + dd * ln, 0.42, rf(0.18)), 0.15)]
    # ---- feathered wings rooted over the shoulder blades, raised half open
    wing_ops = []
    for sx in (-1, 1):
        wing_ops += feather_wing_ops(sx, np.array([sx * 1.1, -2.6, g + 10.4]))
    ops += [("add", Ellipsoid((sx * 1.2, -2.5, g + 10.2), (0.8, 1.0, 0.7)), 0.5) for sx in (-1, 1)]  # wing roots
    f = field_from_ops(ops + wing_ops, h, pad=1.4)
    # ---- mane: thick lock fur round the headdress and over the chest (replacing the sine ridges)
    regs = [LockFur([(P((0, 0.8, 0.2)), P((0, 2.4, -0.6)), 2.6)], _n(hR @ np.array([0, 1.0, -0.5])), 0.36, 0.6, 0.12, seed + 5),
            LockFur([(np.array([0, -4.4, g + 8.6]), np.array([0, -3.6, g + 6.2]), 2.3)], np.array([0, 0.25, -1.0]), 0.34, 0.6, 0.11, seed + 6),
            LockFur([(tip + td * 0.3, tip + td * 1.9, 1.0)], td, 0.26, 0.4, 0.07, seed + 7)]
    fur_pass(f, regs, FurRegion([], (0, 0, -1), 0.3, 2.0, 0.0, seed + 8))
    # ---- coat: short and sleek, fine streaks (resin) over a faint ripple
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    n1, n2 = Noise3(1.6, seed), Noise3(0.45, seed + 1)
    disp = config.fdm_pick(0.035, 0.05) * n1(Xb, Yb, Zb)
    if not config.FDM:
        disp = disp + 0.008 * np.sin(26.0 * (Xb * 0.55 + Zb * 0.85) + 2.5 * n2(Xb, Yb * 0.3, Zb))
    f.d[band] = (f.d[band] + disp).astype(np.float32)
    for op, p, k in det + hd + he:
        f.apply(p, op, k)
    for op, p, k in wing_ops:  # wings over the coat, so the membranes stay smooth
        f.apply(p, op, k)
    # keep everything above the ground plane
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((-1.25, -2.85, g + 9.0), (0, 0, 1), t_max=4.0)
    TOP = float((top[2] - H) * SCALE) if top is not None else None
    m_body = f.to_manifold()
    # ---- rocky ledge: a slab, a gnawed bone, grass tufts, pebbles
    T = H + 0.1
    gops = [("add", Ellipsoid((-6.6, 6.2, H + 0.4), (3.0, 2.2, 1.6), rot_matrix(0, 8, 30)), 0.2),  # weathered boulder
            ("add", Ellipsoid((-8.2, 3.6, H + 0.2), (1.6, 1.3, 1.1), rot_matrix(0, -10, 60)), 0.4),
            ("add", Ellipsoid((-5.0, 8.8, H + 0.1), (1.3, 1.1, 0.8), rot_matrix(0, 0, 10)), 0.35),
            ("sub", Ellipsoid((-4.6, 4.8, H + 2.4), (2.0, 2.0, 0.9), rot_matrix(0, 30, 30)), 0.2),  # fractured face
            ("sub", Cone((-9.4, 5.0, H + 2.2), (-5.0, 8.6, H + 1.6), 0.16), 0.05)]  # crack
    bc = np.array([-6.2, -6.6, T + 0.45])  # gnawed bone
    ba = _n(np.array([1.0, -0.5, 0.0]))
    gops.append(("add", Cone(bc - ba * 1.8, bc + ba * 1.8, rh(0.36), rh(0.32)), 0.1))
    for e in (-1, 1):
        for o in (-1, 1):
            gops.append(("add", Sphere(bc + ba * e * 1.9 + np.array([-ba[1], ba[0], 0]) * o * 0.3, rh(0.42)), 0.15))
    rng = np.random.default_rng(seed)
    for cx, cy in ((7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)):
        for _ in range(9):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(20, 45)
            ln = rng.uniform(1.1, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15, p0 + d * ln,
                                    rf(0.3), rf(0.2), n=4, k=0.05)
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    oc = np.array([5.8, 7.0, H + 0.0])  # a broken obelisk with glyph bands
    gops.append(("add", Box(oc + np.array([0, 0, 2.4]), np.array([1.1, 1.1, 2.4]), 0.1, rot_matrix(0, 4, 20)), 0.0))
    gops.append(("sub", Ellipsoid(oc + np.array([1.0, 0.4, 5.2]), (1.6, 1.6, 1.2), rot_matrix(30, 0, 0)), 0.15))  # broken top
    Ro = rot_matrix(0, 4, 20)
    O = lambda x, z: oc + Ro @ np.array([x, -1.1, z])  # noqa: E731  a point on the obelisk's front face
    nO = Ro @ np.array([0, -1.0, 0])
    for x0 in (-0.5, 0.5):  # two columns of glyphs, each framed, the right one as a cartouche
        gops += [("sub", Box(O(x0, 2.3), np.array([0.42, 0.06, 1.95]), 0.0, Ro), 0.0),
                 ("add", Box(O(x0, 2.3) - nO * 0.02, np.array([0.36, 0.08, 1.89]), 0.05, Ro), 0.0)]  # sunk panel with a raised field
        for r_, z in enumerate(np.arange(0.75, 4.0, 0.62)):
            kind = (r_ + (0 if x0 < 0 else 3)) % 6
            q = O(x0, z) - nO * 0.06
            ux, uz = Ro @ np.array([1.0, 0, 0]), Ro @ np.array([0, 0, 1.0])
            if kind == 0:  # sun disc
                gops.append(("sub", Sphere(q, 0.17), 0.02))
            elif kind == 1:  # ankh
                gops += [("sub", Cone(q - uz * 0.22, q + uz * 0.02, 0.045), 0.01), ("sub", Torus(q + uz * 0.12, nO, 0.09, 0.04), 0.01),
                         ("sub", Cone(q - ux * 0.13, q + ux * 0.13, 0.04), 0.01)]
            elif kind == 2:  # water
                for zz in (-0.08, 0.08):
                    gops.append(("sub", Cone(q - ux * 0.22 + uz * zz, q + ux * 0.22 + uz * (zz + 0.04), 0.04), 0.01))
            elif kind == 3:  # eye
                gops += [("sub", Ellipsoid(q, (0.2, 0.06, 0.08), Ro), 0.02), ("sub", Cone(q - uz * 0.08, q - uz * 0.22 + ux * 0.1, 0.035), 0.01)]
            elif kind == 4:  # bird
                gops += [("sub", Ellipsoid(q, (0.18, 0.06, 0.09), Ro @ rot_matrix(0, -25, 0)), 0.02), ("sub", Sphere(q + ux * 0.16 + uz * 0.1, 0.06), 0.01),
                         ("sub", Cone(q - uz * 0.05, q - uz * 0.22, 0.03), 0.01)]
            else:  # reed
                gops += [("sub", Cone(q - uz * 0.22, q + uz * 0.2, 0.04), 0.01), ("sub", Ellipsoid(q + uz * 0.12 + ux * 0.07, (0.07, 0.05, 0.12), Ro), 0.01)]
    # sand drifts: banked against the obelisk and the boulder, and a rippled sheet out in front
    gops += [("add", Ellipsoid(oc + np.array([-1.0, -1.6, 0.0]), (2.6, 1.4, 0.75), rot_matrix(0, 0, 25)), 0.6),
             ("add", Ellipsoid((-4.2, 3.8, H), (2.2, 1.3, 0.65), rot_matrix(0, 0, -30)), 0.6),
             ("add", Displace(Ellipsoid((-8.0, -2.6, H - 0.05), (3.4, 2.6, 0.45), rot_matrix(0, 0, 20)),
                              lambda X, Y, Z_: 0.05 * np.sin(6.0 * (0.8 * X + 0.6 * Y)), 0.06), 0.6)]
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    R50, H50, _ = base_dims(META["diam"])
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the shoulder blades above the base top (wings, head and tail excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/androsphinx.py",
#  "items": [
#   {"id": "detail:androsphinx", "name": "Androsphinx", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/androsphinx.jpg", "hp": 199, "armor_class": 17, "challenge": 17.0, "stat_block": "Androsphinx (SRD 5.1)", "engraved": "HP 199",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["slashing", "thunder"],
#     "environment": ["desert", "ruins"],
#     "features": ["beard", "feathered wings", "human head", "lion body", "mane"],
#     "gear": ["nemes headdress", "obelisk", "uraeus"],
#     "immunity": ["bludgeoning", "piercing", "psychic", "slashing"],
#     "origin": ["egyptian", "greek"],
#     "pose": ["crouched watchful, forepaw raised"],
#     "race": ["sphinx"],
#     "role": ["guardian"],
#     "weapons": ["claws", "roar", "spells"]}}
#  ]}
# ///
