"""Treant, Huge (on a 50 mm base), an ancient oak striding out of the forest: a massive gnarled trunk
leaning forward on two root-legs, the left stepping, its splayed roots gripping the forest floor; two
great branch arms, the right raised to strike with fingers of twigs, the left reaching down; a
weathered face sunk in the bark, deep knot-hole eyes under heavy brows of burl, a long split mouth
and a beard of hanging moss; a crown of boughs with clumps of leaves, and a bird's nest in a fork.

Bark: deep vertical furrows that twist round the trunk and run down into the roots and out along
the branches (a groove noise lined up with each limb's axis), with burls, knot holes and a scar.
Branches and roots: tapered limbs along Bezier curves, forking twice into smaller twigs and roots.
Foliage: clumps of overlapping leaf discs on the branch tips, kept thick enough to print.

Detail pass (#748): the arms are jointed boughs (upper arm, knotted elbow, crooked forearm, gnarled
wrist) with side twigs, ending in a forked hand of three knuckled twig fingers and a thumb; the leaves
are lobed oak leaves (a blade with round lobes down each side) in clumps of varied size and height, so
the crown's silhouette is ragged; the face is scaled up 1.4x across with eye-corner wrinkles and a heavy
lower lip, the beard rooted on the bark surface; the burls are broad, low swellings ringed round a
sunken knot; sealed voids under the bark are filled (`_fill_voids`). FDM: thicker leaves, twigs,
fingers, fern leaflets and fallen leaves, single unforked side twigs, and burls without growth rings.

Base (earth): the forest floor, roots of the left foot gripping a mossy stone, ferns, a toadstool
ring and fallen leaves.

Engraved HP 138 (SRD 5.1 Treant).

Conventions: millimetres, Z up, the treant faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy import ndimage

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.mummy import Band
from detailed.folk import Torus
from detailed.otyugh import bezier
from detailed.parts import bezier_tube_ops

META = {"name": "Treant", "diam": 50.0, "size": "L", "height": 52.0, "color": (118, 98, 72)}
TAGS = {"category": "monster", "race": "treant", "creature_type": "plant", "role": "guardian",
        "weapons": ["slam"], "gear": ["bird's nest"], "armor": "none",
        "features": ["bark face", "branch arms", "root feet", "leafy crown", "moss beard"],
        "pose": "striding forward, right branch raised"}
HEAD_TOP = None


def limb(ops, ctrl, r0, r1, n=18, k=0.3):
    """A tapered limb along a Bezier curve; returns its sample points."""
    C = [bezier(ctrl, t) for t in np.linspace(0, 1, n)]
    rs = [r0 + (r1 - r0) * t for t in np.linspace(0, 1, n)]
    for i in range(n - 1):
        ops.append(("add", Cone(C[i], C[i + 1], rs[i], rs[i + 1]), k if i == 0 else 0.12))
    return C, rs


def branch(ops, base, d, length, r0, rng, depth=2, up=(0, 0, 1), tips=None):
    """A branch that forks `depth` times into smaller twigs; collects its tip points."""
    d = _n(d)
    side = _n(np.cross(d, up)) if np.linalg.norm(np.cross(d, up)) > 1e-3 else np.array([1.0, 0, 0])
    bend = _n(d + np.asarray(up, float) * 0.3 + side * rng.uniform(-0.3, 0.3))
    end = base + bend * length
    C, rs = limb(ops, [base, base + d * length * 0.5, end], r0, r0 * 0.6, n=10)
    if depth == 0:
        if tips is not None:
            tips.append(end)
        return
    for sgn in (-1, 1):
        nd = _n(bend + side * sgn * rng.uniform(0.5, 0.9) + np.asarray(up, float) * rng.uniform(-0.1, 0.4))
        branch(ops, end, nd, length * rng.uniform(0.55, 0.7), r0 * 0.6, rng, depth - 1, up, tips)


def _fill_voids(f):
    """Fill sealed pin-hole voids: any outside region of the field that does not reach the grid edge
    (the deep bark-furrow displacement lifts a few interior samples above zero at primitive seams)."""
    lab, _ = ndimage.label(f.d > 0)
    edge = np.unique(np.concatenate([lab[0].ravel(), lab[-1].ravel(), lab[:, 0].ravel(), lab[:, -1].ravel(),
                                     lab[:, :, 0].ravel(), lab[:, :, -1].ravel()]))
    f.d[(lab > 0) & ~np.isin(lab, edge)] = -0.01
    return f


def build(seed=138):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.18, 0.19))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    ops, axes = [], []
    # ---- trunk, leaning forward
    trunk = [np.array([0.0, 2.0, Z(14.0)]), np.array([0.0, 0.6, Z(24.0)]), np.array([0.3, -1.4, Z(34.0)]),
             np.array([0.5, -2.8, Z(41.0)])]
    C, rs = limb(ops, trunk, 5.8, 4.2, n=20, k=0.0)
    axes.append((C, rs))
    ops.append(("add", Ellipsoid((0, 1.6, Z(14.5)), (6.6, 5.6, 3.6)), 1.6))  # the hip burl where the legs part
    # ---- root-legs: thigh boles down to splayed root feet
    feet = {1: np.array([5.6, -5.2, Z(0.6)]), -1: np.array([-5.4, 6.4, Z(0.6)])}
    for sx, foot in feet.items():
        hip = np.array([sx * 3.4, 1.8, Z(13.0)])
        knee = (hip + foot) / 2 + np.array([sx * 1.0, -0.6 if sx > 0 else 0.6, 0.6])
        Cl, rl = limb(ops, [hip, knee, foot + np.array([0, 0, 2.5])], 3.6, 2.8, n=14, k=1.2)
        axes.append((Cl, rl))
        for j in range(5):  # splayed roots gripping the floor
            a = math.radians(-70 + 35 * j) + (0 if sx > 0 else math.pi)
            d = np.array([math.sin(a) * sx, -math.cos(a), 0.0])
            r0 = foot + np.array([0, 0, 2.0])
            r2 = foot + d * rng.uniform(5.0, 7.0) + np.array([0, 0, -0.4])
            Cr, rr = limb(ops, [r0, r0 + d * 2.4 + np.array([0, 0, 0.2]), r2], 1.6, 0.55, n=10, k=0.5)
            axes.append((Cr, rr))
    # ---- arms: great boughs from the shoulders
    shR, shL = np.array([-5.0, -1.0, Z(34.0)]), np.array([5.0, -1.2, Z(33.0)])
    # each arm is a jointed bough: upper arm to a knotted elbow, a crooked forearm to the wrist
    armR = [shR, np.array([-10.5, -1.6, Z(36.0)]), np.array([-12.6, -4.0, Z(41.0)]), np.array([-11.0, -8.5, Z(48.0)])]
    armL = [shL, np.array([10.5, -0.8, Z(30.5)]), np.array([12.6, -3.8, Z(23.5)]), np.array([11.5, -8.5, Z(16.5)])]
    elbows = []
    for arm in (armR, armL):
        Ca, ra = limb(ops, [arm[0], (arm[0] + arm[1]) / 2 + np.array([0, 0, 0.6]), arm[1]], 2.9, 2.2, n=9, k=1.0)
        axes.append((Ca, ra))
        Cb, rb = limb(ops, [arm[1], (arm[1] + arm[2]) / 2 + np.array([0.4 * np.sign(arm[1][0]), -0.8, 0]), arm[2]], 2.1, 1.7, n=8)
        axes.append((Cb, rb))
        Cc, rc = limb(ops, [arm[2], (arm[2] + arm[3]) / 2 + np.array([-0.5 * np.sign(arm[1][0]), 0.3, 0]), arm[3]], 1.7, 1.4, n=8)
        axes.append((Cc, rc))
        elbows += [(arm[1], 2.6), (arm[2], 2.0)]
        ops.append(("add", Ellipsoid(arm[1] + np.array([np.sign(arm[1][0]) * 0.6, 0.6, 0]), (2.6, 2.4, 2.5)), 0.6))  # knotted elbow
        ops.append(("add", Ellipsoid(arm[2] + np.array([0, 0.4, 0]), (2.0, 1.9, 2.0)), 0.5))  # gnarled wrist joint
        for t_, Cs, sgn in ((0.55, Ca, 1), (0.5, Cb, -1), (0.4, Cc, 1)):  # side twigs sprouting from the bough
            q = Cs[int(t_ * (len(Cs) - 1))]
            dd = _n(Cs[-1] - Cs[0])
            u, v, _w = frame(dd)
            td = _n(dd * 0.6 + (u * sgn + v * 0.5) * 0.9)
            branch(ops, q, td, config.fdm_pick(3.6, 3.0), config.fdm_pick(0.72, 1.1), rng, depth=config.fdm_pick(1, 0), up=(0, 0, 1), tips=None)
    tips = []
    for arm, up in ((armR, (0, -0.3, 1)), (armL, (0, -0.6, -0.6))):  # a forked hand: three long twig fingers and a thumb
        hand = arm[-1]
        d = _n(arm[-1] - arm[-2])
        u, v, _w = frame(d)
        ops.append(("add", Ellipsoid(hand, (1.7, 1.7, 1.7)), 0.4))  # the knuckle knot
        for j, (a, ln, r0) in enumerate(((-0.55, 3.8, 0.85), (0.0, 4.4, 0.9), (0.55, 3.8, 0.85), (2.4, 2.6, 0.8))):
            r0 = config.fdm_pick(r0, r0 * 1.3)
            fd = _n(d + (math.cos(a) * u + math.sin(a) * v) * (0.55 if j < 3 else 1.1))
            k0 = hand + fd * ln * 0.55  # a knuckle part-way along each finger
            Cf, rf_ = limb(ops, [hand, hand + fd * ln * 0.3 + v * 0.3, k0], r0, r0 * 0.8, n=6, k=0.3)
            ops.append(("add", Sphere(k0, r0 * 0.95), 0.2))
            branch(ops, k0, _n(fd + v * 0.25), ln * 0.55, r0 * 0.75, rng, depth=1, up=up, tips=None)
    # ---- crown: boughs from the top of the trunk, forking, with leaf clumps at their tips
    top = trunk[-1]
    for j in range(7):
        a = 2 * math.pi * j / 7 + 0.3
        d = _n(np.array([math.cos(a), math.sin(a) * 0.8 + 0.2, 0.9]))
        branch(ops, top - np.array([0, 0, 1.5]), d, 7.5, 1.6, rng, depth=2, tips=tips)
    f = field_from_ops(ops, h, pad=5.5)  # room above the crown for the lifted leaf clumps
    # ---- bark: deep furrows along each limb's axis, twisting round the trunk
    nB = Noise3(1.2, seed + 3)
    X, Y, Zz = f.grid()
    band = np.abs(f.d) < 1.0
    idx = np.nonzero(band)
    Pb = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    best = np.full(len(Pb), 1e9)
    ang = np.zeros(len(Pb))
    along = np.zeros(len(Pb))
    for C_, r_ in axes:  # nearest limb axis: arc round it and length along it
        C_ = np.asarray(C_)
        for i in range(len(C_) - 1):
            a0, b0 = C_[i], C_[i + 1]
            e = b0 - a0
            L = float(np.linalg.norm(e))
            e = e / L
            w = Pb - a0
            t = np.clip(w @ e, 0, L)
            q = w - np.outer(t, e)
            dist = np.linalg.norm(q, axis=1)
            sel = dist < best
            if not sel.any():
                continue
            u_, v_, _w = frame(e)
            best[sel] = dist[sel]
            ang[sel] = np.arctan2(q[sel] @ v_, q[sel] @ u_)
            along[sel] = (t[sel] + i * L)
    furrow = np.abs(np.sin(ang * 9.0 + along * 0.12 + 1.6 * nB(Pb[:, 0], Pb[:, 1], Pb[:, 2])))
    disp = config.fdm_pick(0.24, 0.2) * np.clip(1.0 - furrow / 0.42, 0, 1) - 0.05 * nB(Pb[:, 0] * 2, Pb[:, 1] * 2, Pb[:, 2] * 2)
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)
    # ---- the face in the bark: knot-hole eyes under burl brows, a long split mouth, a moss beard
    fc = f.surface_point(np.array([0.4, -1.4, Z(35.0)]), (0, -1, 0), t_max=12.0) + np.array([0, 0.5, 0])  # on the bark
    S = np.array([1.4, 1.0, 1.4])  # the face is scaled up (across and down) so it holds its own against the trunk
    for sx in (-1, 1):
        e = fc + np.array([sx * 1.9, 0.2, 1.6]) * S
        f.add(Ellipsoid(e + np.array([0, -0.6, 1.0]) * S, np.array((1.9, 1.2, 0.9)) * 1.4, rot_matrix(0, sx * 12, 0)), k=0.7)  # burl brow
        f.sub(Ellipsoid(e + np.array([0, -0.9, 0]) * S, np.array((0.95, 1.0, 0.7)) * 1.4), k=0.3)  # deep knot-hole eye
        f.add(Sphere(e + np.array([0, 0.3, -0.05]), rf(0.5)), k=0.15)  # a glint deep inside, set in the back of the socket
        for j in range(3):  # wrinkle furrows fanning from the eye corner
            a0 = e + np.array([sx * 1.2, -0.5, 0.2 - 0.45 * j]) * S
            f.sub(Cone(a0, a0 + np.array([sx * 1.3, 0.5, 0.25 - 0.4 * j]), 0.22, 0.12), k=0.08)
    f.add(Ellipsoid(fc + np.array([0, -1.4, 0.5]) * S, np.array((0.9, 1.2, 1.7)) * 1.3), k=0.7)  # nose: a knob of bark
    f.sub(Ellipsoid(fc + np.array([0, -1.6, -1.8]) * S, np.array((2.4 * 1.2, 1.0, 0.45 * 1.4)), rot_matrix(0, 6, 0)), k=0.3)  # the split mouth
    lip = f.surface_point(fc + np.array([0, 3.0, -3.6]), (0, -1, 0), t_max=8.0)
    if lip is not None:
        f.add(Ellipsoid(lip + np.array([0, 0.1, 0]), (2.6, 0.75, 0.6)), k=0.4)  # heavy lower lip of bark
    for j in range(7):  # moss beard: separate strands hanging from the chin
        x = (-2.0 + 0.8 * j * 6 / 7) * 1.4
        p0 = f.surface_point(fc + np.array([x, 3.0, -4.4]), (0, -1, 0), t_max=8.0)  # rooted in the bark under the mouth
        p0 = (fc + np.array([x, -0.6, -4.4])) if p0 is None else p0 + np.array([0, 0.35, 0])
        p2 = p0 + np.array([x * 0.15, -0.4 - 0.2 * rng.uniform(), -rng.uniform(3.0, 5.5)])
        f.apply_ops(bezier_tube_ops(p0, (p0 + p2) / 2 + np.array([0.2 * (j % 2 - 0.5), -0.5, 0]), p2, rf(0.5), _tip(0.2), n=6, k=0.08))
    # burls and a knot hole on the trunk, a scar
    # burls: broad, low swellings of the bark, ringed round a sunken knot, not round bumps
    for q, r in (((3.2, -4.2, Z(24.0)), 1.6), ((-4.6, 0.2, Z(28.0)), 1.3), ((2.0, 5.0, Z(20.0)), 1.4)):
        q = np.asarray(q, float)
        ax = _n(np.array([q[0], q[1] - 0.8, 0.0]))  # outward from the trunk
        sp = f.surface_point(q - ax * 4.0, ax, t_max=8.0)
        sp = q if sp is None else sp
        M = np.stack([_n(np.cross(ax, (0, 0, 1))), np.array([0, 0, 1.0]), ax], 1)
        f.add(Ellipsoid(sp - ax * 0.3, (r * 1.6, r * 2.0, r * 0.6), M), k=0.9)
        for rg in config.fdm_pick((0.55, 0.95, 1.35), ()):  # growth rings swirling round it (resin only)
            f.sub(Torus(sp + ax * (0.22 - 0.12 * rg) * r, ax, rg * r, config.fdm_pick(0.12, 0.16)), k=0.06)
        f.sub(Ellipsoid(sp + ax * 0.2, (r * 0.35, r * 0.45, r * 0.4), M), k=0.15)  # the sunken knot
    f.sub(Ellipsoid((-3.4, -4.4, Z(22.0)), (0.9, 0.9, 1.3)), k=0.2)
    # ---- leaf clumps on the crown and the raised hand's twigs
    lt = config.fdm_pick(0.42, 0.7)
    for ti, tp in enumerate(tips):
        big = 1.0 + 0.45 * rng.uniform()  # clumps of varied size, for a ragged silhouette
        spread = 1.5 * big
        lift = rng.uniform(-1.8, 2.6)  # clumps at varied heights, so the crown is not a flat cap
        for _ in range(5):
            c = tp + rng.normal(0, spread, 3) * np.array([1, 1, 0.7]) + np.array([0, 0, 0.4 * big + lift])
            f.add(Cone(tp, c, rf(0.4), rf(0.35)), k=0.1)  # its twig, so no leaf floats free
            nrm = _n(rng.normal(0, 1, 3) + np.array([0, 0, 0.9]))
            u, v, _w = frame(nrm)
            sc = rng.uniform(0.9, 1.25)
            f.add(Band(c, nrm, 0.75 * sc, 1.9 * sc, lt, side=u, rr=0.2), k=0.15)  # oak leaf blade along its midrib
            for e in (-1, 1):  # round lobes down each side, wider toward the tip
                for lo, w in ((-0.75, 0.6), (0.7, 0.66)):
                    f.add(Band(c + (v * lo + u * e * 0.72) * sc, nrm, 0.5 * w / 0.55 * sc, 0.45 * sc, lt, side=u, rr=0.2), k=0.12)
    # a bird's nest in a fork of the crown
    nc = top + np.array([1.6, 1.2, 2.6])
    f.add(Ellipsoid(nc, (1.5, 1.5, 0.8)), k=0.3)
    f.sub(Ellipsoid(nc + np.array([0, 0, 0.6]), (1.0, 1.0, 0.5)), k=0.1)
    for k_ in range(3):
        f.add(Ellipsoid(nc + np.array([0.4 * math.cos(2 * k_), 0.4 * math.sin(2 * k_), 0.45]), (0.32, 0.3, 0.4)), k=0.05)  # eggs
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    m_fig = _fill_voids(f).to_manifold()  # the deep furrow displacement seals pin-hole voids under the bark
    global HEAD_TOP
    HEAD_TOP = float(m_fig.bounding_box()[5] - H)  # top of the crown
    # ---- forest floor: a mossy stone under the left foot's roots, ferns, a toadstool ring, fallen leaves
    gops = [("add", Displace(Ellipsoid((8.0, -10.0, Z(0.4)), (3.6, 2.8, 1.8)), lambda X, Y, Z_: 0.3 * nB(X, Y, Z_), 0.4), 0.0)]
    for cx, cy in ((-14.0, -10.0), (14.0, 10.0), (-6.0, 17.0)):  # ferns: arching fronds with leaflet bumps
        for j in range(6):
            a = 2 * math.pi * j / 6 + rng.uniform(-0.2, 0.2)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            p0 = np.array([cx, cy, Z(0.0)])
            p2 = p0 + d * 5.0 + np.array([0, 0, 0.6])
            gops += bezier_tube_ops(p0, p0 + d * 2.0 + np.array([0, 0, 3.0]), p2, rf(0.4), rf(0.3), n=8, k=0.05)
            for t in np.linspace(0.3, 0.9, 5):
                q = bezier([p0, p0 + d * 2.0 + np.array([0, 0, 3.0]), p2], t)
                for e in (-1, 1):
                    gops.append(("add", Ellipsoid(q + np.array([-d[1], d[0], 0]) * e * 0.6, config.fdm_pick((0.7, 0.35, 0.3), (0.8, 0.55, 0.55)),
                                                  rot_matrix(0, 0, math.degrees(a) + 90)), 0.1))
    for j in range(6):  # toadstool ring
        a = 2 * math.pi * j / 6
        c = np.array([-12.0 + 3.0 * math.cos(a), 4.0 + 3.0 * math.sin(a), Z(0.0)])
        hgt = rng.uniform(1.2, 2.0)
        gops.append(("add", Cone(c, c + np.array([0, 0, hgt]), rf(0.45), rf(0.4)), 0.1))
        gops.append(("add", Ellipsoid(c + np.array([0, 0, hgt + 0.2]), (1.1, 1.1, 0.6)), 0.15))
    for _ in range(14):  # fallen leaves
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6, 22)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.1)])
        if np.hypot(c[0], c[1]) < R_top - 1.5:
            gops.append(("add", Ellipsoid(c, (1.1, 0.7, config.fdm_pick(0.32, 0.55)), rot_matrix(rng.uniform(-15, 15), 0, rng.uniform(0, 180))), 0.05))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + _fill_voids(ground).to_manifold() + m_fig


def measure_height(m):
    """Top of the crown above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/treant.py",
#  "items": [
#   {"id": "detail:treant", "name": "Treant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 52.0, "preview": "dnd-minis/previews/detail/treant.jpg", "hp": 138, "armor_class": 16, "challenge": 9.0, "stat_block": "Treant (SRD 5.1)", "engraved": "HP 138",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle", "swamp"],
#     "features": ["bark face", "branch arms", "leafy crown", "moss beard", "root feet"],
#     "gear": ["bird's nest"],
#     "pose": ["striding forward, right branch raised"],
#     "race": ["treant"],
#     "resistance": ["bludgeoning", "piercing"],
#     "role": ["guardian"],
#     "vulnerability": ["fire"],
#     "weapons": ["slam"]}}
#  ]}
# ///
