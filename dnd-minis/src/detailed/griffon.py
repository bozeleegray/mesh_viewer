"""Griffon, Large, 50 mm base: the eagle-headed, eagle-winged lion of Greek and Persian story, screaming from its crag
over a nest it guards. Griffins were said to line their nests with gold and to fight the one-eyed Arimaspians who came
to steal it (Herodotus, Pliny); this thief has left a helmet with a single eye-hole, a pickaxe and a sack behind.

Detail pass: sculpted from scratch (it was the Lion kit with a small head, thin wings and a clawed tail).
- Head: a full-sized eagle's: deep hooked beak wide open on a curled tongue, cere and nostrils, heavy brows, pointed
  griffin ears, crown feathers.
- Fore half: neck hackles and breast feathers laid down the form, feathered thighs, bare scaled shanks, big talons;
  the right foot grips the crag, the left strikes.
- Hind half: lion haunches, hocks and paws under short fur, and a tufted tail.
- Wings: raised, on a muscled arm; slotted primaries, secondaries, three rows of coverts on both faces and small
  feathers rolled over the leading edge.
- Base: ledged crag, a twig nest with two eggs, a hatching chick and gold, and the thief's gear.

`eagle_head_ops`, `talon_ops` and `feather_wing_ops` are the first version's small parts. This figure no longer uses
them; the Vrock, Couatl, Solar, Nalfeshnee, Nidhogg, Mushhushshu and `myth_kit` do.

Engraved HP 59 (SRD 5.1 Griffon).

Conventions: millimetres, Z up, the griffon faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
import trimesh
from manifold3d import Manifold, Mesh
from scipy.ndimage import gaussian_filter
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, rot_matrix, smax
from detailkit.validate import to_trimesh
from detailed.canine import FlatCone, _n
from detailed.kelpie import Loft
from detailed.mummy import Band
from detailed.thunderbird import _feather, _grad, _limb, _shard
from detailed.undead import Tube, spline
from detailed.wolf import paw_ops

META = {"name": "Griffon", "diam": 50.0, "size": "L", "height": 34.0, "color": (186, 146, 98)}
TAGS = {"category": "monster", "race": "griffon", "creature_type": "monstrosity", "role": "flying predator",
        "weapons": ["beak", "talons"], "gear": ["nest", "egg", "gold", "pickaxe", "helmet"], "armor": "none",
        "features": ["feathered wings", "eagle head", "hooked beak", "talons", "tufted tail", "hatchling", "crag"],
        "pose": "screaming on a crag, one talon raised, wings raised"}
HEAD_TOP = None
LEDGE = 2.4   # rock under the hind paws
PERCH = 6.4   # rock under the right talon


# ---------------------------------------------------------------- first-version parts, used by other figures
def rs(r):
    """Radius for a feature built at the 25 mm scale and printed at x1.9: at least the minimum feature after scaling."""
    return max(r, config.fdm_pick(0.16, 0.27))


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
           ("add", Cone(P((0, -1.55, -0.62)), P((0, -2.45, -1.25)), 0.48, rs(0.22)), 0.2),  # lower mandible, dropped wide
           ("sub", Cone(P((0, -1.45, -0.42)), P((0, -2.75, -0.72)), 0.28, 0.16), 0.08),  # the gape
           ("add", Cone(P((0, -1.5, -0.72)), P((0, -2.15, -0.95)), rs(0.17), rs(0.12)), 0.05),  # tongue
           ("add", Cone(P((0, -2.15, -0.95)), P((0, -2.4, -0.82)), rs(0.12), rs(0.1)), 0.03)]  # its curled tip
    ops += [
           ("add", E((0, -1.6, 0.42), (0.62, 0.32, 0.3)), 0.15)]  # cere
    for sx in (-1, 1):
        ops += [("sub", Sphere(P((sx * 0.4, -2.05, 0.28)), rf(0.11)), 0.02),  # nostril
                ("add", Sphere(P((sx * 0.78, -1.05, 0.42)), 0.3), 0.05),  # eye
                ("add", E((sx * 0.72, -1.1, 0.8), (0.48, 0.6, 0.2)), 0.12)]  # heavy brow
        for j in range(3):  # swept-back crest feathers
            b = P((sx * (0.35 + 0.35 * j), 1.1, 1.0 - 0.25 * j))
            ops.append(("add", Cone(b, P((sx * (0.6 + 0.5 * j), 3.0 - 0.3 * j, 1.5 - 0.4 * j)), rf(0.42), rf(0.2)), 0.15))
    return ops


def talon_ops(c, fwd, raised):
    """Eagle foot at c: a scaly pad, three forward toes and a hind toe, each with a hooked talon."""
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
            tp = k2 + _n(-up + d * 0.4) * 1.15
        else:
            k1 = c + d * 0.9 * ln + up * -0.2
            k2 = k1 + d * 0.8 * ln + up * -0.1
            tp = k2 + _n(d * 0.6 - up) * 1.0
        ops += [("add", Cone(c, k1, 0.34, 0.3), 0.15), ("add", Sphere(k1, 0.31), 0.08),
                ("add", Cone(k1, k2, 0.3, 0.28), 0.1), ("add", Cone(k2, tp, 0.3, rs(0.1)), 0.05)]  # big hooked talon
    return ops


def feather_wing_ops(sx, sh):
    """Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops."""
    z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731
    el, wr, hd = z(2.5, 1.5, 2.2), z(4.7, 0.9, 4.6), z(6.1, 0.1, 7.0)  # raised high in a dramatic spread
    span = _n(hd - wr)
    nrm = _n(np.cross(span, np.array([0, 1.0, -0.6]))) * sx
    back = _n(np.cross(nrm, span)) * sx
    if back[1] < 0:
        back = -back
    ops = [("add", Cone(sh, el, 0.62, 0.48), 0.3), ("add", Cone(el, wr, 0.48, 0.38), 0.2), ("add", Cone(wr, hd, 0.38, 0.28), 0.15)]
    hh = config.fdm_pick(0.17, 0.27)
    sh_r = rs(0.11)

    def feather(root, d, L, w, off):
        c_ = root + d * L * 0.5 + nrm * off
        ops.append(("add", Band(c_, nrm, L * 0.5, w, hh, side=d), 0.03))
        for sg in (-1, 1):  # the shaft, standing on both faces
            ops.append(("add", Cone(root + d * 0.15 + nrm * (off + sg * hh * 0.8), root + d * L * 0.9 + nrm * (off + sg * hh * 0.6), sh_r, rs(0.08)), 0.02))
    for i in range(9):  # primaries, staggered so each vane steps over the next
        t = i / 8
        root = hd + (wr - hd) * t * 0.9
        ph = math.radians(6 + 74 * t)
        d = _n(span * math.cos(ph) + back * math.sin(ph))
        L = (4.3 - 1.1 * t) * (1.0 if i % 2 else 0.94)
        feather(root, d, L, 0.48, 0.09 * i)
        if i < 5:  # emarginated outer primaries: the tip narrows to a separate finger (ported from #1567)
            ops.append(("add", Band(root + d * (L + 0.5) + nrm * 0.09 * i, nrm, 0.65, 0.3, hh, side=d), 0.03))
    for i in range(7):  # secondaries along the forearm
        t = i / 6
        root = wr + (el - wr) * t
        d = _n(back - span * 0.15)
        L = 3.2 - 0.4 * t
        feather(root, d, L, 0.55, -0.09 * i)
    for row, (ln, n_, w_) in enumerate(((1.7, 9, 0.5), (1.0, 8, 0.42))):  # greater and lesser covert rows, both faces
        for i in range(n_):
            t = i / (n_ - 1)
            root = hd + (el - hd) * t + back * (0.15 + 0.35 * row)
            d = _n(back - span * 0.1)
            for sg in (-1, 1):
                ops.append(("add", Band(root + d * ln * 0.5 + nrm * sg * (hh * (2.0 + 1.6 * row)), nrm, ln * 0.5, w_, hh, side=d), 0.04))
    for i in range(3):  # tertials by the body
        root = el + (sh - el) * (i / 3)
        d = _n(back + np.array([0, 0, -0.3]))
        ops.append(("add", Band(root + d * 1.2, nrm, 1.3, 0.55, hh, side=d), 0.05))
    for a, b in ((sh, el), (el, wr), (wr, hd)):  # marginal coverts over the arm
        m = (a + b) / 2 + back * 0.45
        ops.append(("add", Band(m, nrm, float(np.linalg.norm(b - a)) * 0.6, 0.75, hh + 0.12, side=_n(b - a)), 0.3))
    return ops


# ---------------------------------------------------------------- wings
# stations along the left arm: shoulder, elbow, wrist, end of the hand, above the base top
W_P = np.array([(2.8, -2.4, 21.8), (7.8, 1.8, 25.4), (12.4, -0.8, 32.8), (14.8, 1.0, 38.6)])
W_S = np.array([0.0, 0.30, 0.64, 1.0])
D_S = np.array([0.0, 0.16, 0.30, 0.48, 0.64, 0.80, 0.92, 1.0])
D_V = np.array([(0.30, 0.80, -0.52), (0.42, 0.80, -0.42), (0.52, 0.78, -0.30), (0.60, 0.74, -0.08), (0.62, 0.68, 0.24),
                (0.52, 0.55, 0.62), (0.38, 0.40, 0.82), (0.22, 0.24, 0.94)])
D_L = np.array([7.0, 9.0, 10.4, 10.8, 11.0, 11.8, 12.2, 11.6])
R_SX = np.array([0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0])
R_V = np.array([2.5, 2.0, 1.4, 1.55, 1.25, 0.95, 0.6])


def _wing(f, sx, H, rng, arm_only=False):
    """One raised wing. The feathers of both faces are laid on a blade that runs back and out from the arm.
    arm_only: return the op of the bare arm instead."""
    turn = rot_matrix(0, 0, 0) if sx > 0 else rot_matrix(0, 3, 3)  # the wings are not a mirrored pair
    M = np.array([sx, 1.0, 1.0])
    root = W_P[0]
    line = np.array(spline(list(W_P), 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], W_S)
    at = lambda T, s, S: np.array([np.interp(s, S, T[:, i]) for i in range(3)])  # noqa: E731
    rad = lambda s: float(np.interp(s, R_SX, R_V))  # noqa: E731

    def frame_at(s):
        p = root + turn @ (at(line, s, ls) - root)
        N = _n((1 - s) * np.array([0.72, -0.62, -0.30]) + s * np.array([0.52, -0.84, 0.02]))  # outer (ventral) face
        d = at(D_V, s, D_S)
        d = _n(d - N * float(d @ N))
        return (p + (0, 0, H)) * M, (turn @ d) * M, (turn @ N) * M, float(np.interp(s, D_S, D_L))
    fine = np.linspace(0, 1, 60)
    ops = [("add", Tube([frame_at(s)[0] for s in fine], [rad(s) for s in fine], exact=True), 0.7)]
    if arm_only:
        return ops[0]
    t = config.fdm_pick(0.45, 0.76)
    for i, s in enumerate(list(np.linspace(0.05, 0.62, 14)) + list(np.linspace(0.67, 1.0, 8))):
        p, d, N, L = frame_at(s)
        prim = i >= 14  # broad fingered primaries, an eagle's
        side = np.cross(d, N) * sx
        ops.append(("add", _feather(p, d, N + side * 0.16, L * (1 + rng.uniform(-0.03, 0.03)), 1.12 if prim else 1.24, t, lift=1.2 if prim else 0.5,
                                    sweep=(-0.8 if prim else 0.25) * sx, barbs=0.13, point=3.0 if prim else 6.0), 0.03))
    for face in (1, -1):
        for frac, off, n, w in ((0.54, 0.42, 20, 1.08), (0.36, 0.74, 22, 0.95), (0.21, 1.0, 24, 0.84)):
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.5 * (n == 22)) / n
                p, d, N, L = frame_at(s)
                k = float(np.interp(s, [0, 0.8, 1.0], [1.0, 1.0, 0.72]))
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(p + N * face * off * k - d * 0.15, d - N * face * 0.05, N * face + side * 0.14 * face,
                                            L * frac * k * rng.uniform(0.94, 1.06), w * (0.8 + 0.2 * k), config.fdm_pick(0.39, 0.52),
                                            lift=0.12, barbs=0.09, point=4.0), 0.04))
        for j in range(26):  # marginal coverts rolling over the leading edge
            s = 0.02 + 0.96 * j / 26
            p, d, N, L = frame_at(s)
            for u, l_ in ((0.93, 1.7), (0.62, 1.8), (0.2, 1.9), (-0.25, 1.9)):
                o = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + o * (rad(s) + 0.02) - d * 0.3, d + o * 0.12, o, l_, 0.86, config.fdm_pick(0.32, 0.55),
                                            lift=config.fdm_pick(0.1, 0.0), barbs=0.06, point=3.0), 0.03))
    f.apply_ops(ops)


# ---------------------------------------------------------------- body
def _body(H):
    """Ops of the bare body, and the limb joints. Everything here is later feathered or furred."""
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    up = (0, 0, 1.0)
    trunk = Loft([(P(0, 12.4, 13.4), 1.7, 2.0, up), (P(0, 10.4, 13.8), 3.1, 3.5, up), (P(0, 6.8, 14.5), 3.6, 3.9, up), (P(0, 2.8, 15.8), 3.25, 3.5, up),
                  (P(0, -0.8, 17.4), 3.95, 4.7, up), (P(0, -4.0, 18.8), 4.0, 5.0, up), (P(0, -6.4, 19.6), 3.0, 3.8, up), (P(0, -7.8, 20.0), 1.6, 2.0, up)])
    neck = Loft([(P(0, -2.8, 20.6), 3.2, 4.3, (0, 0.8, 1)), (P(0, -4.6, 24.2), 2.85, 3.6, (0, 1, 0.7)), (P(0.2, -6.0, 27.6), 2.5, 2.9, (0, 1, 0.5)),
                 (P(0.4, -7.2, 30.4), 2.3, 2.5, (0, 1, 0.4))])
    ops = [("add", trunk, 0.0), ("add", neck, 1.8)]
    J = {"trunk": trunk, "neck": neck}
    E = lambda c, r, *rot: Ellipsoid(P(*c), r, rot_matrix(*rot))  # noqa: E731
    for sx in (-1, 1):
        ops += [("add", E((sx * 2.4, -2.6, 20.6), (1.6, 3.0, 2.2), 20, 0, 0), 1.2),       # shoulder blade under the wing
                ("add", E((sx * 1.7, -6.6, 18.4), (1.9, 1.9, 3.0), -14, 0, 0), 0.9)]      # breast
        dy = -1.1 if sx > 0 else 0.9
        hip, kn = P(sx * 2.5, 8.4, 13.4), P(sx * 4.3, 3.7 + dy, 9.6)
        hk, so = P(sx * 4.0, 11.0 + dy, 6.6), P(sx * 4.1, 8.4 + dy, LEDGE)
        ops += [("add", _limb([hip, (hip + kn) / 2 + (sx * 0.5, 0.5, 0.2), kn], [3.3, 2.9, 1.75]), 1.0),
                ("add", _limb([hip + (sx * 0.4, 2.0, -0.8), P(sx * 3.8, 9.8 + dy * 0.5, 10.4), P(sx * 4.1, 9.6 + dy, 8.4)], [2.3, 1.7, 0.9]), 0.7),  # hamstrings
                ("add", _limb([kn + (0, 0.4, 0.8), P(sx * 3.4, 2.6, 12.4), P(sx * 2.4, 1.6, 14.4)], [1.4, 1.2, 1.0]), 1.1),  # fold of the flank
                ("add", Ellipsoid(kn + (sx * 0.1, -0.5, 0.1), (1.15, 1.0, 1.3)), 0.5),
                ("add", _limb([kn, kn * 0.55 + hk * 0.45 + (0, 0.2, 0), hk], [1.75, 1.5, 0.95]), 0.6),
                ("add", _limb([kn * 0.4 + hk * 0.6 + (0, 1.0, 1.1), hk + (0, 0.7, 0.4)], [0.7, 0.62], 3), 0.35),  # Achilles tendon
                ("add", Ellipsoid(hk + (0, 0.35, 0.1), (1.0, 1.15, 1.1)), 0.3),
                ("add", _limb([hk, so + (0, 1.1, 1.7)], [0.95, 1.05], 3), 0.35)]
        ops.append(("add", Ellipsoid(so + (0, 0.9, 1.0), (1.2, 1.35, 1.0)), 0.5))
        J["paw", sx] = so
    # forelegs: right planted on the perch, left struck out
    for sx, el, ank in ((-1, P(-4.0, -2.8, 14.2), P(-3.9, -6.6, 12.0)), (1, P(4.3, -5.0, 15.2), P(4.5, -9.6, 17.0))):
        sh = P(sx * 2.9, -3.8, 18.2)
        ops += [("add", _limb([sh, (sh + el) / 2 + (sx * 0.4, 0, 0), el], [2.7, 2.5, 1.9]), 0.9), ("add", _limb([el, (el + ank) / 2, ank], [1.9, 1.65, 1.0]), 0.5)]
        J["arm", sx] = (sh, el, ank)
    return ops, J


def _foot(f, ank, c, n, U, s=1.0, spread=48, grip=0.0):
    """Eagle's foot: shank from ank to the pad c, three toes and a hind toe round the palm normal n, U the way the middle toe points."""
    fp = config.fdm_pick
    n = _n(n)
    U = _n(np.asarray(U, float) - n * float(np.dot(U, n)))
    S = np.cross(n, U)
    ops, cuts = [("add", _limb([ank, (ank + c) / 2, c - n * 0.5 * s], [1.0 * s, 0.86 * s, 1.0 * s]), 0.2), ("add", Sphere(c - n * 0.1 * s, 1.1 * s), 0.3)], []
    for a, ln in ((-spread, 0.94), (0, 1.08), (spread, 0.94), (180, 0.74)):
        d = U * math.cos(math.radians(a)) + S * math.sin(math.radians(a))
        q = lambda u, v: c + (d * u * ln + n * v) * s  # noqa: E731
        T = [q(0.3, 0), q(1.4, -0.5 + 0.1 * grip), q(2.5, -0.05 + 0.5 * grip), q(3.4, 0.2 + 1.0 * grip)]
        r = [0.85, 0.72, 0.66, 0.62]
        ops += [("add", _limb(T, [x * s for x in r], 5), 0.18), ("add", Sphere(T[1], 0.82 * s), 0.18), ("add", Sphere(T[2], 0.76 * s), 0.18), ("add", Sphere(T[3], 0.7 * s), 0.12)]
        e = _n(d + n * grip * 0.7)
        t = T[3]
        ops.append(("add", _limb([t - n * 0.12 * s, t + (e * 0.9 - n * 0.28) * s, t + (e * 1.75 + n * 0.2) * s, t + (e * 2.15 + n * 1.25) * s],
                                 [0.56 * s, 0.5 * s, fp(0.4, 0.52), fp(0.27, 0.5)], 5), 0.04))
        if not config.FDM:  # scutes over the toe
            Q = np.array(spline(T, 4))
            for i in range(2, len(Q) - 1, 2):
                dd = _n(Q[i + 1] - Q[i - 1])
                g = _n(-n + dd * float(n @ dd))
                lt = np.cross(dd, g)
                rr = float(np.interp(i / (len(Q) - 1), np.linspace(0, 1, 4), r)) * s + 0.08
                cuts.append(("sub", _limb([Q[i] + (g * math.cos(b) + lt * math.sin(b)) * rr for b in np.linspace(-1.1, 1.1, 5)], [0.13] * 5, 2), 0.08))
    if not config.FDM:  # scutes round the front of the shank
        ax = _n(c - ank)
        fr = _n(U - ax * float(U @ ax)) if abs(float(U @ ax)) < 0.8 else _n(-n + ax * float(n @ ax))
        lt = np.cross(ax, fr)
        L = float(np.linalg.norm(c - ank))
        for v in np.arange(0.7, L - 0.9, 0.62):
            rr = float(np.interp(v / L, [0, 0.5, 1], [1.0, 0.86, 1.0])) * s + 0.04
            cuts.append(("sub", _limb([ank + ax * (v - 0.15 * math.cos(b)) + (fr * math.cos(b) + lt * math.sin(b)) * rr for b in np.linspace(-1.5, 1.5, 7)], [0.12] * 7, 2), 0.06))
    f.apply_ops(ops)
    f.apply_ops(cuts)


def _plumage(f, b, J, H, rng):
    """Feathers over neck, breast, shoulders and thighs, longest where they give way to the lion's coat."""
    t_ = config.fdm_pick(0.36, 0.45)

    def flow(p):  # down the neck and breast, turning back along the ribs
        w = float(np.clip((p[1] + 5.6) / 4.5, 0, 1)) * float(np.clip((H + 25 - p[2]) / 4, 0.25, 1))
        return np.array([0, 0.28 + 0.72 * w, -1 + 0.72 * w])

    def shingle(axis, rad, pitch, L, w, lift, fl, skip=None, t_max=7.0, k=0.05):
        A = np.array(spline(axis, 12))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(A, axis=0), axis=1))])
        n = max(2, int(s[-1] / pitch))
        for i in range(n + 1):
            q = s[-1] * i / n
            o = np.array([np.interp(q, s, A[:, c]) for c in range(3)])
            T = _n(np.array([np.interp(min(q + 0.2, s[-1]), s, A[:, c]) - np.interp(max(q - 0.2, 0), s, A[:, c]) for c in range(3)]))
            u = _n(np.cross(T, (1.0, 0.05, 0)))
            v = np.cross(T, u)
            m = max(6, int(2 * math.pi * rad / (w * 1.5)))
            for j in range(m):
                a = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.1, 0.1)) / m
                tp = b.surface_point(o, u * math.cos(a) + v * math.sin(a), t_max=t_max)
                if tp is None or (skip is not None and skip(tp)):
                    continue
                g = _grad(b, tp)
                d = np.asarray(fl(tp) if callable(fl) else fl, float)
                d = d - g * float(d @ g)
                if np.linalg.norm(d) < 0.2:
                    continue
                f.add(_feather(tp - g * 0.16, _n(d) + g * 0.08, g, L * rng.uniform(0.88, 1.12), w, t_, lift=lift, barbs=config.fdm_pick(0.07, 0.0), point=2.4), k=k)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    edge = lambda q: q[1] > 1.3 + 0.8 * math.sin(2.2 * q[2]) or abs(q[0]) > 5.6  # noqa: E731  the ragged seam with the lion
    shingle([P(0, 1.6, 16.6), P(0, -1.0, 17.6), P(0, -4.0, 18.8), P(0, -6.0, 19.6)], 4.4, 1.25, 2.7, 0.92, 0.2, flow, skip=edge)
    shingle([P(0, -4.4, 19.6), P(0, -4.8, 23.0), P(0.2, -6.0, 27.2), P(0.4, -7.0, 30.0)], 3.4, 1.05, 3.1, 0.84, 0.35, flow, skip=lambda q: abs(q[0]) > 5.6, t_max=5.8)
    for sx in (-1, 1):  # scapulars, over the root of the wing
        shingle([P(sx * 2.4, -2.6, 21.2), P(sx * 5.4, -0.2, 23.6)], 2.4, 1.1, 2.6, 0.86, 0.15, (sx * 0.35, 1.0, -0.55), t_max=4.0)
    for sx in (-1, 1):
        sh, el, ank = J["arm", sx]
        shingle([sh, el], 2.4, 1.2, 2.6, 0.86, 0.2, _n(el - sh) + _n(ank - el) * 0.6, skip=lambda q, sx=sx: q[0] * sx < 2.0, t_max=4.0)
        shingle([el, (el + ank) / 2, ank + (el - ank) * 0.12], 1.6, 0.95, 2.4, 0.7, 0.25, _n(ank - el), t_max=3.4)


def _fur(f, b, H, rng):
    """Short strokes of lion's coat behind the feathers: back along the trunk, down the legs."""
    if config.FDM:
        return
    tm = to_trimesh(b.to_manifold())
    pts, fi = trimesh.sample.sample_surface_even(tm, 1500, seed=5)
    cuts = []
    for p, g in zip(pts, tm.face_normals[fi]):
        if p[1] < 1.6 or p[2] < H + 5.4:
            continue
        low = float(np.clip((H + 13.0 - p[2]) / 4, 0, 1))
        d = np.array([0, 1.0 - 0.7 * low, -0.45 - 0.6 * low]) + rng.uniform(-0.18, 0.18, 3)
        d = d - g * float(d @ g)
        if np.linalg.norm(d) < 0.3:
            continue
        d = _n(d) * rng.uniform(0.6, 0.95)
        cuts.append(("sub", _limb([p - d + g * 0.12, p + g * 0.03, p + d + g * 0.12], [0.1, 0.17, 0.1], 2), 0.12))
    f.apply_ops(cuts)


def _lock(pts, r, tip):
    Q = np.array(spline([np.asarray(p, float) for p in pts], 6))
    t = np.linspace(0, 1, len(Q))
    return Tube(Q, r * (0.8 + 0.35 * np.sin(math.pi * t)) * (1 - t ** 3) + tip * t ** 3, exact=True)


def _tail(f, H, rng):
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    C = [P(0, 11.4, 14.2), P(0.4, 14.6, 13.6), P(1.6, 17.6, 11.4), P(4.2, 19.6, 10.8), P(6.8, 19.4, 13.2), P(7.4, 18.4, 16.4)]
    f.add(_limb(C, [1.5, 1.05, 0.9, 0.82, 0.78, 0.8], 10), k=0.6)
    e, d = C[-1], _n(np.array([-0.15, -0.45, 1.0]))
    u = _n(np.cross(d, (1.0, 0, 0)))
    v = np.cross(d, u)
    f.add(Ellipsoid(e + d * 1.4, (1.0, 1.0, 2.0), np.stack([u, v, d], 1)), k=0.3)
    for i in range(18):  # the tuft: a flame of locks, the outer ones shorter
        a = 2.4 * i
        o = u * math.cos(a) + v * math.sin(a)
        r = 0.25 + 0.75 * (i / 17)
        L = (5.4 - 2.0 * r) * rng.uniform(0.92, 1.08)
        a0 = e - d * (0.9 * r) + o * 0.45 * r
        f.add(_lock([a0, a0 + d * L * 0.35 + o * 1.15 * r, a0 + d * L * 0.7 + o * 1.3 * r, a0 + d * L + o * 1.35 * r + (-0.6, -0.5, 0)], 0.58, config.fdm_pick(0.31, 0.5)), k=0.1)


# ---------------------------------------------------------------- head
def _head(f, hc, HM, s, rng):
    """The screaming eagle's head; local -Y is forward."""
    fp = config.fdm_pick
    L = lambda x, y, z: hc + s * (HM @ np.array([x, y, z], float))  # noqa: E731
    V = lambda x, y, z: HM @ np.array([x, y, z], float)  # noqa: E731
    E = lambda q, r, *rot: Ellipsoid(L(*q), np.asarray(r, float) * s, HM @ rot_matrix(*rot) if rot else HM)  # noqa: E731
    T = lambda pts, rr, n=5: _limb([L(*q) for q in pts], [r * s for r in rr], n)  # noqa: E731
    B = lambda rows: Loft([(L(*c), a * s, d * s, V(*h)) for c, a, d, h in rows])  # noqa: E731
    ops = [("add", E((0, 0.35, 0.25), (2.1, 2.7, 2.05)), 0.6), ("add", E((0, -1.2, 0.55), (1.65, 1.7, 1.45)), 0.6)]
    for x in (-1, 1):
        ops += [("add", E((x * 1.15, -0.5, -0.75), (0.95, 1.6, 1.0)), 0.5)]  # cheek
    f.apply_ops(ops)
    # feathers of crown, cheek and nape, all swept back
    b = Field(hc - 6 * s, hc + 6 * s, config.vox(0.25))
    b.apply_ops(ops)
    for i, (pol, m) in enumerate(((34, 7), (52, 11), (70, 14), (88, 16), (106, 17), (124, 16), (142, 12))):
        for j in range(m):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / m
            d0 = np.array([math.sin(math.radians(pol)) * math.sin(a), -math.cos(math.radians(pol)), math.sin(math.radians(pol)) * math.cos(a)])
            if pol < 60 and d0[2] < 0.35:
                continue  # leave the face and gape bare
            if pol < 80 and d0[2] < 0.1:
                continue
            p = b.surface_point(L(0, -0.2, 0.2), V(*d0), t_max=5 * s)
            if p is None:
                continue
            q = HM.T @ (p - hc) / s
            if q[1] < 0.15 and -0.75 < q[2] < 1.55 and abs(q[0]) > 0.7:
                continue  # the eye
            g = _grad(b, p)
            fl = V(0, 1.0, -0.12)
            fl = fl - g * float(fl @ g)
            f.add(_feather(p - g * 0.15, _n(fl) + g * 0.1, g, (1.7 + 0.45 * i) * rng.uniform(0.9, 1.15), 0.68 + 0.03 * i, fp(0.36, 0.45), lift=0.25, barbs=fp(0.06, 0), point=2.2), k=0.05)
    det = [("add", B([((0, -1.5, 0.45), 1.35, 1.2, (0, 0, 1)), ((0, -2.7, 0.55), 1.2, 1.12, (0, 0, 1)), ((0, -3.9, 0.35), 0.92, 1.0, (0, -0.3, 1)),
                      ((0, -4.85, -0.3), 0.66, 0.8, (0, -0.8, 0.7)), ((0, -5.2, -1.25), 0.46, 0.52, (0, -1, 0.1)), ((0, -5.12, -2.1), fp(0.27, 0.42), fp(0.27, 0.42), (0, -1, 0))]), 0.2),
           ("add", E((0, -2.35, 0.65), (1.28, 0.55, 1.18), -12, 0, 0), 0.12),  # cere
           # lower mandible, dropped wide, a scoop with a tongue in it
           ("add", B([((0, -0.9, -1.35), 1.15, 0.75, (0, 0, 1)), ((0, -2.1, -2.15), 0.95, 0.6, (0, -0.4, 1)), ((0, -3.2, -2.85), 0.72, 0.5, (0, -0.4, 1)),
                      ((0, -4.05, -3.2), fp(0.4, 0.5), fp(0.34, 0.46), (0, -0.3, 1))]), 0.3),
           ("sub", T([(0, -1.5, -0.95), (0, -2.6, -1.55), (0, -4.6, -2.0)], [0.62, 0.72, 0.8]), 0.1),
           ("add", T([(0, -1.2, -1.35), (0, -2.2, -1.85), (0, -3.0, -2.1), (0, -3.5, -1.75)], [0.42, 0.42, 0.36, fp(0.26, 0.4)]), 0.08)]
    for x in (-1, 1):
        det += [("sub", E((x * 1.12, -2.45, 0.85), (0.24, 0.32, 0.2), 25, 0, 0), 0.05),  # nostril
                ("add", T([(x * 1.02, -3.0, -0.42), (x * 1.18, -1.9, -0.5), (x * 1.28, -0.95, -0.95), (x * 1.12, -1.35, -1.55), (x * 0.92, -2.4, -2.1)], [0.2, 0.26, 0.3, 0.26, 0.2]), 0.1),  # fleshy gape
                ("sub", E((x * 1.85, -1.4, 0.68), (0.42, 0.95, 0.7)), 0.3),  # socket
                ("add", Sphere(L(x * 1.38, -1.4, 0.62), 0.68 * s), 0.03),
                ("sub", Sphere(L(x * 2.06, -1.55, 0.6), 0.22 * s), 0.04),  # pupil
                ("add", T([(x * 0.72, -2.55, 1.18), (x * 1.45, -1.95, 1.4), (x * 2.0, -0.9, 1.7), (x * 2.05, 0.2, 1.85)], [0.32, 0.42, 0.4, 0.3]), 0.15)]  # brow shelf
        b0, tip = L(x * 1.35, 0.8, 1.75), L(x * 2.5, 2.2, 5.0)  # pointed ears, cupped to the front
        op = _n(V(x * 0.45, -0.85, 0.25))
        th = fp(0.85, 1.15)
        det += [("add", FlatCone(b0, tip, 1.45 * s, fp(0.33, 0.52), th, side=np.cross(op, tip - b0), rr=0.28), 0.25),
                ("sub", _limb([b0 + (tip - b0) * 0.15 + op * 0.62, b0 + (tip - b0) * 0.45 + op * 0.6, b0 + (tip - b0) * 0.82 + op * 0.52], [0.85, 0.62, 0.2], 3), 0.1)]
    f.apply_ops(det)


# ---------------------------------------------------------------- the crag, the nest, the thief's gear
def _rock(f, H, seed):
    rng = np.random.default_rng(seed)
    for i, (x, y, r, h, lx, ly, sl) in enumerate((
            (0.0, 9.0, 7.8, LEDGE + 0.1, 0, 0, 0.02), (-3.9, -8.2, 4.3, PERCH, 0, 0, 0.02), (-3.0, -2.6, 4.2, 4.2, 4, -4, 0.2), (2.6, -4.0, 3.8, 3.0, -4, 6, 0.2),
            (-8.6, -4.2, 3.4, 3.4, 0, -9, 0.25), (-9.6, 7.0, 4.0, 3.6, -4, -7, 0.25), (9.4, 7.4, 3.8, 3.0, -4, 9, 0.25), (1.6, 16.6, 4.6, 3.6, -8, 0, 0.25),
            (-14.6, 1.4, 2.8, 2.2, 2, -10, 0.25), (15.4, 3.2, 2.8, 2.0, 0, 10, 0.25), (-8.6, 14.6, 3.0, 2.0, -8, -6, 0.25), (9.6, 14.8, 2.8, 1.8, -8, 6, 0.25))):
        f.add(_shard((x, y), H, r, h, (lx, ly), seed + 7 * i, sides=5 + i % 3, slope=sl), k=0.2)
    for _ in range(26):
        a, rr = rng.uniform(-0.5, math.pi + 0.5), rng.uniform(14.5, 21.8)
        s = rng.uniform(0.5, 1.2)
        f.add(_shard((rr * math.cos(a), rr * math.sin(a)), H - 0.1, s, s * rng.uniform(0.7, 1.2), rng.uniform(-14, 14, 2), int(rng.integers(1e6)), sides=5), k=0.15)


def _coin(f, c, rng, r=1.05):
    n = _n(np.array([rng.uniform(-0.35, 0.35), rng.uniform(-0.35, 0.35), 1.0]))
    M = np.stack([_n(np.cross(n, (0, 1.0, 0))), _n(np.cross(np.cross(n, (0, 1.0, 0)), n)), n], 1)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.hypot(x, y)
        return smax(q - r, np.abs(z) - 0.5 + 0.12 * np.clip((r - 0.26 - q) / 0.12, 0, 1), 0.08) * 0.9
    f.add(Func(fn, np.asarray(c) - r - 0.2, np.asarray(c) + r + 0.2), k=0.03)


def _nest(f, H, c, rng):
    """A bowl of crossed twigs with two eggs, a hatching chick and gold."""
    fp = config.fdm_pick
    O = np.array([c[0], c[1], H])

    def bowl(X, Y, Z):
        q = np.hypot(X - O[0], Y - O[1])
        rim = np.hypot(q - 4.1, (Z - O[2] - 0.8) * 0.8) - 1.15
        return np.minimum(rim, np.maximum(q - 4.4, Z - O[2] - 0.85)) * 0.9
    f.add(Func(bowl, O - (5.8, 5.8, 0.6), O + (5.8, 5.8, 2.6)), k=0.2)
    for i in range(110):  # twigs lie along the ring, every one tilted a little across its neighbours
        a = 2.399 * i
        lay = i / 110
        r = 4.3 + (rng.uniform(0.7, 1.15) if i % 3 else rng.uniform(-0.9, 0.3)) * (1 - 0.35 * lay)
        z = 0.35 + 2.4 * lay
        m = O + (r * math.cos(a), r * math.sin(a), z)
        t = _n(np.array([-math.sin(a), math.cos(a), 0]) + np.array([math.cos(a), math.sin(a), 0]) * rng.uniform(-0.3, 0.4) + (0, 0, rng.uniform(-0.3, 0.3)))
        L = rng.uniform(1.7, 2.7)
        bow = -np.array([math.cos(a), math.sin(a), 0]) * 0.45
        w = fp(rng.uniform(0.31, 0.42), 0.54)
        f.add(_limb([m - t * L + bow, m, m + t * L + bow], [w, w * 1.1, w * 0.9], 3), k=0.04)
    for x, y, tl, tw in ((-1.9, 0.9, 22, 10), (0.6, 2.0, -18, -24)):
        M = rot_matrix(tl, tw, 0)

        def egg(X, Y, Z, M=M, p=O + (x, y, 2.0)):
            d = [X - p[0], Y - p[1], Z - p[2]]
            u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
            k = 1.5 * (1 - 0.13 * np.clip(w / 1.95, -1, 1))
            return (np.sqrt((u / k) ** 2 + (v / k) ** 2 + (w / 1.95) ** 2) - 1) * 1.3
        f.add(Func(egg, O + (x - 2.2, y - 2.2, -0.2), O + (x + 2.2, y + 2.2, 4.2)), k=0.04)
    # the chick: big head, open beak, out of a broken shell
    e = O + (0.7, -1.2, 1.6)

    def shell(X, Y, Z):
        dx, dy, dz = X - e[0], Y - e[1], Z - e[2]
        an = np.arctan2(dy, dx)
        jag = 0.75 + 0.4 * (2 * np.abs((an * 7 / (2 * math.pi)) % 1 - 0.5) - 0.5) * 2
        return smax((np.sqrt((dx / 1.7) ** 2 + (dy / 1.7) ** 2 + (dz / 1.95) ** 2) - 1) * 1.6, dz - jag, 0.06) * 0.85
    f.add(Func(shell, e - 2.1, e + 2.1), k=0.03)
    h = e + (0, -0.2, 2.5)
    d = _n(np.array([-0.3, -0.85, 0.3]))
    sd = _n(np.cross(d, (0, 0, 1.0)))
    up = np.cross(sd, d)
    f.apply_ops([("add", _limb([e, h], [1.2, 1.1], 3), 0.05), ("add", Sphere(h, 1.6), 0.25),
                 ("add", _limb([h + d * 1.1 + up * 0.25, h + d * 2.2 + up * 0.45, h + d * 2.9 - up * 0.15], [0.8, 0.56, fp(0.32, 0.48)], 3), 0.1),
                 ("add", _limb([h + d * 0.9 - up * 0.6, h + d * 2.0 - up * 1.35], [0.62, fp(0.36, 0.48)], 3), 0.1)])
    for x in (-1, 1):
        f.add(Sphere(h + d * 0.95 + up * 0.45 + sd * x * 0.98, 0.52), k=0.02)
        f.sub(Sphere(h + d * 1.3 + up * 0.5 + sd * x * 1.38, 0.2), k=0.03)
        f.add(_limb([h + up * 1.2 + sd * x * 0.8 - d * 0.4, h + up * 1.9 + sd * x * 1.15 - d * 1.0], [0.5, fp(0.32, 0.48)], 3), k=0.15)
    for x, y, z in ((2.4, 0.4, 1.5), (-0.8, -2.0, 1.4), (2.6, -1.2, 1.7), (-2.4, -1.0, 1.6)):
        _coin(f, O + (x, y, z), rng)


def _thief(f, H, rng):
    """What the gold thief left: a helmet with one eye-hole, a pickaxe, a burst sack of coins."""
    fp = config.fdm_pick
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    # helmet, on the ground, facing the viewer
    c, M = P(-9.4, -15.6, 1.6), rot_matrix(8, -10, -14)
    Q = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    ring = lambda z, r, w: ("add", _limb([Q(r * math.sin(a), -r * math.cos(a), z) for a in np.linspace(0, 2 * math.pi, 17)], [w] * 17, 2), 0.05)  # noqa: E731
    f.apply_ops([("add", Ellipsoid(Q(0, 0, 0), (2.35, 2.5, 2.7), M), 0.0), ("sub", Box(Q(0, 0, -3.3), (4, 4, 2), 0, M), 0.05),
                 ("add", _limb([Q(0, 0, 2.3), Q(0, 0, 3.7)], [0.75, fp(0.36, 0.5)], 3), 0.35), ring(-0.95, 2.36, 0.34),
                 ("add", _limb([Q(0, -2.1, 1.35), Q(0, -1.4, 2.15), Q(0, 0, 2.75), Q(0, 2.3, 1.3)], [0.36] * 5, 5), 0.06),
                 ("add", Ellipsoid(Q(0, -2.3, 0.45), (1.35, 0.6, 1.0), M), 0.1), ("sub", Ellipsoid(Q(0, -2.85, 0.45), (0.95, 1.5, 0.6), M), 0.05)])
    # pickaxe, leaning on the perch
    a, b = P(-15.2, -9.2, 0.5), P(-8.6, -7.0, 7.4)
    d = _n(b - a)
    side = _n(np.cross(d, (0.35, -1.0, 0)))
    f.add(_limb([a, b + d * 0.8], [config.r_haft(0.5)] * 2, 3), k=0.05)
    f.add(Ellipsoid(b, (0.85, 0.85, 0.85)), k=0.05)
    f.add(_limb([b - side * 3.6 - d * 1.3, b - side * 1.8 - d * 0.35, b, b + side * 1.8 - d * 0.35, b + side * 3.6 - d * 1.3], [fp(0.32, 0.52), 0.62, 0.78, 0.62, fp(0.32, 0.52)], 5), k=0.08)
    # sack, burst at the mouth
    s = P(-15.2, -4.6, 1.3)
    f.apply_ops([("add", Ellipsoid(s, (2.6, 2.4, 1.8)), 0.0), ("add", Ellipsoid(s + (0.8, 0.9, 0.7), (1.7, 1.6, 1.6)), 0.7),
                 ("add", _limb([s + (-0.4, -1.6, 0.3), s + (-0.7, -2.3, 0.0)], [1.15, 0.95], 3), 0.4), ("add", Ellipsoid(s + (-1.0, -3.3, -0.3), (2.0, 1.3, 1.05), rot_matrix(0, 8, 14)), 0.25),
                 ("sub", Ellipsoid(s + (-1.2, -4.35, 0.0), (1.25, 0.75, 0.4), rot_matrix(0, 8, 14)), 0.08)])
    for i in range(6):  # creases running to the neck
        t = math.radians(-65 + 26 * i)
        f.sub(_limb([s + (2.55 * math.sin(t), -0.2, 1.95 * math.cos(t)), s + (1.35 * math.sin(t) - 0.4, -1.7, 1.35 * math.cos(t) + 0.3)], [0.18, 0.26], 3), k=0.2)
    for x, y, z in ((-16.2, -8.0, 0.55), (-14.6, -7.8, 0.6), (-13.6, -11.4, 0.5), (-15.8, -11.6, 0.5), (-12.0, -12.6, 0.5), (-4.8, -17.6, 0.5), (-2.6, -15.6, 0.5), (0.2, -18.4, 0.5), (3.0, -15.2, 0.5)):
        _coin(f, P(x, y, z), rng)
    f.add(_feather(P(-3.6, -20.2, 0.62), (1.0, 0.18, 0.02), (0, -0.1, 1.0), 6.6, 0.95, fp(0.46, 0.55), lift=0.4, sweep=0.7, barbs=0.12, point=3.0), k=0.04)


def _solid(m):
    """m without the pockets sealed inside it (between the rock and the base plate): they would trap resin."""
    tm = to_trimesh(m)
    n, lab = connected_components(coo_matrix((np.ones(len(tm.edges)), tm.edges.T), shape=(len(tm.vertices),) * 2), directed=False)
    fl = lab[tm.faces[:, 0]]
    a, b, c = (tm.vertices[tm.faces[:, i]] for i in range(3))
    vol = np.bincount(fl, np.einsum("ij,ij->i", a, np.cross(b, c)) / 6, minlength=n)
    keep = tm.faces[vol[fl] > 0]
    return Manifold(Mesh(vert_properties=np.ascontiguousarray(tm.vertices, np.float32), tri_verts=np.ascontiguousarray(keep, np.uint32)))


def build(seed=1468):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-24.6, -24.6, H - 0.6), (24.6, 24.6, H + 54.0), config.vox(0.155))
    _rock(f, H, seed)
    f.d = gaussian_filter(np.clip(f.d, -1.5, 1.5), 0.8)  # weathered: no knife edges on the ledges
    f.d[f.d > 1.4] = 1e3
    ops, J = _body(H)
    b = Field((-9, -14, H + 3), (9, 16, H + 34), config.vox(0.25))  # the bare body, where feather roots are found
    ops += [_wing(None, sx, H, rng, arm_only=True) for sx in (-1, 1)]
    b.apply_ops(ops)
    f.apply_ops(ops)
    _fur(f, b, H, rng)
    _tail(f, H, rng)
    late = []
    for sx in (-1, 1):
        body, det = paw_ops(J["paw", sx] + (0, 0, 0.05), (sx * 0.12, -1.0, 0), (0, 0, 1.0), s=1.95, front=False, side=sx)
        f.apply_ops([(o, q, 0.35 if i == 0 else k) for i, (o, q, k) in enumerate(body)])
        late += det
    f.apply_ops(late)
    _plumage(f, b, J, H, rng)
    _foot(f, J["arm", -1][2], P(-3.9, -8.0, PERCH + 0.75), (0, 0, -1.0), (-0.1, -1.0, 0), 1.12)
    _foot(f, J["arm", 1][2], P(4.8, -14.2, 16.4), (0.1, -0.86, -0.5), (0.1, -0.5, 0.86), 1.12, spread=52, grip=0.55)
    for sx in (1, -1):
        _wing(f, sx, H, rng)
    hc = P(0.5, -8.0, 31.6)
    _head(f, hc, rot_matrix(5, 0, 16), 1.12, rng)
    _nest(f, H, (12.4, -11.2), rng)
    _thief(f, H, rng)
    if config.FDM:  # round the knife edges a 0.4 mm nozzle cannot draw, and thicken everything
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.8) - 0.1
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.55) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 5, R_top - 0.3, R - 0.35)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(hc[2] + 2.3 * 1.12 - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base
    for q in f.to_manifold().decompose():  # scree stands on the plate by itself; anything else loose is a sliver
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.05:
            print("loose piece", round(q.volume(), 2), [round(float(t), 1) for t in q.bounding_box()])
    return _solid(out)


def measure_height(m):
    """Top of the crown above the base top (ears and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/griffon.py",
#  "items": [
#   {"id": "detail:griffon", "name": "Griffon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/griffon.jpg", "hp": 59, "armor_class": 12, "challenge": 2.0, "stat_block": "Griffon (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "coast", "desert", "grassland", "hills", "mountain", "plane-of-air"],
#     "features": ["crag", "eagle head", "feathered wings", "hatchling", "hooked beak", "talons", "tufted tail"],
#     "gear": ["egg", "gold", "helmet", "nest", "pickaxe"],
#     "origin": ["greek", "roman"],
#     "pose": ["screaming on a crag, one talon raised, wings raised"],
#     "race": ["griffon"],
#     "role": ["flying predator"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
