"""Animated Armor, Medium, 25 mm base: an empty suit of plate that has stepped down off its stand and is
advancing on the party, longsword raised for a blow.

Pose: a long, heavy stride with the left foot forward, the torso leaning into the step and turned a
little to its right, so the raised sword arm is drawn back. The right gauntlet holds a longsword high
beside the helm, the blade angled up and back over the shoulder (a high guard, ready to cut). The left
arm reaches out at the viewer, gauntlet open and fingers hooked like claws. The helm is bowed toward
its target.

Armour (no body inside): a closed armet whose skull carries a low keel ridge and a riveted brow band; a
pointed visor with a deep eye slit and a row of breaths on the right cheek, pivot rivets at the sides;
the helm is hollow behind the slit, so it reads dark and empty. A three-lame gorget. A breastplate with
a medial ridge and a plackart line, a rolled neck edge, and a breach punched through its left side: a
jagged, bent-in hole that opens onto the hollow inside. Pauldrons (a dome and three lames, a rolled
edge), rerebraces, couters with a fan wing, vambraces, flared gauntlet cuffs with knuckle plates.
Three fauld lames and two tassets, cuisses with lame lines, poleyns with side wings, greaves with a
shin ridge, and sabatons of overlapping lames with a pointed toe. Rivets on the lames. A thin wisp of
the binding spirit curls out of the breach.

Base (flagstone, a dungeon armoury floor): the toppled wooden armour stand it stepped off (a post with
a shoulder yoke and a cross-foot, the post snapped with a splintered end), and a few loose rivets.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere
from detailed.arms import Plate, longsword, rivet_grid
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.human import (Inter, Plane, Union, add_strap, arm_ops, fist_ops, leg_ops, open_hand_ops, solve_pose,
                            surface_ring, torso_ops)

META = {"name": "Animated Armor", "diam": 25.0, "size": "M", "height": 33.0, "color": (150, 150, 156)}
TAGS = {"category": "monster", "race": "animated armor", "creature_type": "construct", "role": "guardian",
        "weapons": ["longsword"], "gear": ["armor stand"], "armor": "plate", "features": ["helm", "magic effect"],
        "pose": "advancing"}
INFO = {}
CROWN = 30.0
SWORD_UP = (0.22, 0.5, 0.84)   # guard -> point
BLADE = 11.6
GRIP = 2.6


def pose(H):
    s = 1.06
    g = H - 0.15
    za = g + 1.45 * s
    p = {"scale": s, "pelvis": (0.0, 0.4, 0.0), "pelvis_rot": (4, 0, -10), "chest_rot": (9, 0, -10),
         "head_rot": (12, 0, 8),
         "ankle": {1: (2.3, -3.6, za), -1: (-2.1, 3.9, za)},
         "toe": {1: (0.3, -1.0, 0), -1: (-0.35, -1.0, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
         "hand": {-1: (-5.4, 0.4, H + 27.6), 1: (3.6, -7.4, H + 20.2)},
         "elbow_pole": {-1: (-1.0, 0.2, -0.9), 1: (1.0, 0.4, -0.6)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.4, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def sword_frame(J):
    """(tip, ax from the point toward the hilt, grip centre)."""
    u = _n(SWORD_UP)
    gc = J[("hand", -1)]
    g = gc + u * (0.9 + GRIP / 2)
    return g + u * BLADE, -u, gc


# ------------------------------------------------------------------ helm
def helm_ops(J):
    """Closed armet: skull, keel, brow band, pointed visor with an eye slit, breaths and pivots, a
    bevor down to the gorget. Returns (add ops, cut ops, P)."""
    s, R, C = J["hs"], J["Rh"], J["head"]
    P = lambda q: C + R @ (np.asarray(q, float) * s)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)  # noqa: E731
    rf = config.r_feature
    ops, cut = [], []
    ops.append(("add", Union([E((0, 0.15, 0.25), (2.2, 2.45, 2.35)),        # skull
                              E((0, 1.25, -1.1), (2.05, 1.5, 1.3))], k=0.6 * s), 0.0))   # neck lame
    # visor: a pointed snout over the face, upper and lower halves split by the slit
    ops.append(("add", Union([E((0, -1.05, -0.35), (1.95, 1.6, 1.55)),
                              E((0, -2.0, -0.55), (0.95, 0.9, 1.05)),
                              Cone(P((0, -2.3, -0.45)), P((0, -2.95, -0.75)), 0.55 * s, 0.22 * s)], k=0.55 * s), 0.25))
    # bevor: chin and throat down to the gorget
    ops.append(("add", Union([E((0, -0.85, -1.75), (1.85, 1.35, 1.0)),
                              E((0, -0.3, -2.55), (1.75, 1.5, 0.8))], k=0.5 * s), 0.3))
    # keel ridge over the skull, front to back
    keel = [P((0, 2.55 * math.sin(a) * 0.98 + 0.15, 0.25 + 2.35 * math.cos(a) * 0.98)) for a in np.linspace(-1.2, 1.9, 13)]
    ops += [("add", Cone(a, b, rf(0.32 * s)), 0.18) for a, b in zip(keel[:-1], keel[1:])]
    # brow band round the skull just above the slit
    band = [P((math.sin(a) * 2.24, 0.15 - math.cos(a) * 2.47, 0.55)) for a in np.linspace(-2.2, 2.2, 17)]
    ops += [("add", Cone(a, b, rf(0.27 * s)), 0.1) for a, b in zip(band[:-1], band[1:])]
    for i in range(1, 17, 3):
        nrm = band[i] - P((0, 0.15, 0.55))
        ops.append(("add", Sphere(band[i] + _n(nrm) * 0.12 * s, rf(0.22 * s)), 0.04))
    # visor pivots at the temples
    for sx in (-1, 1):
        pc = P((sx * 2.1, -0.15, 0.2))
        ops.append(("add", Cone(pc - R @ np.array([sx * 0.25, 0, 0]), pc + R @ np.array([sx * 0.3, 0, 0]), 0.55 * s), 0.12))
        ops.append(("add", Sphere(pc + R @ np.array([sx * 0.32, 0, 0]) * s, rf(0.3 * s)), 0.06))
    # visor/bevor seam
    seam = [P((math.sin(a) * 1.95, -1.0 - math.cos(a) * 1.55, -1.3 - 0.25 * math.cos(a))) for a in np.linspace(-1.5, 1.5, 11)]
    cut += [("sub", Cone(a, b, 0.07 * s), 0.03) for a, b in zip(seam[:-1], seam[1:])]
    # eye slit: a deep horizontal cut across the visor, opening into the hollow helm
    slit_h = config.fdm_pick(0.26, 0.4)
    for sx in (-1, 1):
        a = P((sx * 0.25, -2.6, 0.12))
        b = P((sx * 1.55, -1.75, 0.18))
        cut.append(("sub", Box(lerp(a, b, 0.5) + R @ np.array([0, 0.7, 0]) * s, (0.5 * np.linalg.norm(b - a) + 0.1, 1.1 * s, slit_h),
                               0.08, _basis_side(b - a, R)), 0.05))
    cut.append(("sub", Box(P((0, -2.2, 0.12)), (0.5 * s, 1.2 * s, slit_h), 0.08, R), 0.05))
    # the empty inside of the helm
    cut.append(("sub", Ellipsoid(P((0, 0.05, -0.05)), np.array([1.35, 1.55, 1.45]) * s, R), 0.3))
    if not config.FDM:  # breaths: a column of small round holes on the right cheek of the visor
        for i, (y, z) in enumerate(((-1.95, -0.55), (-1.85, -0.95), (-1.65, -1.3), (-2.15, -0.9))):
            o = P((-1.05, y + 0.25, z))
            d = R @ _n(np.array([-1.0, -0.8, 0.0]))
            cut.append(("sub", Cone(o - d * 0.8, o + d * 0.9, 0.13 * s), 0.03))
    return ops, cut, P


def _basis_side(along, R):
    """Box frame with x along `along` and z the helm's up."""
    up = R @ np.array([0, 0, 1.0])
    x = _n(along)
    z = _n(up - x * (up @ x))
    return np.stack([x, np.cross(z, x), z], 1)


# ------------------------------------------------------------------ plate helpers
def lames(f, a, b, r0, r1, n, gap=0.07):
    """Cone shell from a to b split into n lames by grooves (the lower edge of each overlaps the next)."""
    ax = _n(b - a)
    L = float(np.linalg.norm(b - a))
    for i in range(n):
        p0 = a + ax * L * i / n
        p1 = a + ax * L * (i + 1) / n
        ra = r0 + (r1 - r0) * i / n
        rb = r0 + (r1 - r0) * (i + 1) / n
        f.add(Cone(p0, p1 + ax * 0.08, ra, rb * 0.97), k=0.05)
        if not config.FDM and i < n - 1:
            f.sub(Torus(p1, ax, rb * 0.97 + 0.02, gap), k=0.03)


def wisp(f, pts, r0, r1):
    """Tapered smoke curl along pts."""
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        f.add(Cone(pts[i], pts[i + 1], ra, rb), k=0.12)


def curl(p0, d0, up, side, L, turns=0.9, rise=1.0, n=14, phase=0.0):
    """Points of a rising, spiralling curl from p0 heading along d0."""
    pts = []
    for t in np.linspace(0, 1, n):
        a = phase + 2 * math.pi * turns * t
        rr = 0.9 * t * (1.2 - t)
        pts.append(p0 + d0 * L * t * (1 - 0.35 * t) + up * rise * L * t * t
                   + side * rr * math.sin(a) * L * 0.5 + up * rr * (1 - math.cos(a)) * L * 0.25)
    return pts


# ------------------------------------------------------------------ armour stand
def stand(f, T, seed):
    """Toppled armour stand behind the figure: post, shoulder yoke, cross-foot, snapped end."""
    rng = np.random.default_rng(seed)
    n1 = Noise3(0.35, seed + 11)
    rp = config.fdm_pick(0.72, 0.8)
    a = np.array([-8.6, 5.2, T + rp - 0.05])
    b = np.array([4.6, 7.9, T + rp - 0.05])
    ax = _n(b - a)
    side = _n(np.cross((0, 0, 1.0), ax))
    # post with grain (long noise), resting on the floor
    from detailkit.sdf import Displace
    f.add(Displace(Cone(a, b, rp, rp * 0.95), lambda X, Y, Z: 0.04 * n1(X * 0.3, Y * 0.3, Z * 3.0), 0.05), k=0.15)
    # shoulder yoke at the a end: a bar across, its far end on the floor
    yc = a + ax * 1.2
    y0 = yc - side * 3.4 + np.array([0, 0, 0.1])
    y1 = yc + side * 3.4 + np.array([0, 0, 0.1])
    for q in (y0, y1):
        q[:2] *= min(1.0, 10.6 / math.hypot(*q[:2]))
    f.add(Box(lerp(y0, y1, 0.5), (0.5 * np.linalg.norm(y1 - y0), 0.55, 0.6), 0.2, _basis_side(y1 - y0, np.eye(3))), k=0.15)
    f.add(Cone(yc + np.array([0, 0, 0.2]), yc + np.array([0, 0, 1.4]) - ax * 0.3, 0.5, 0.42), k=0.12)  # neck peg
    # snapped end: jagged splinters pointing on along the post
    for i in range(6):
        ang = 2 * math.pi * i / 6 + rng.uniform(-0.3, 0.3)
        off = (side * math.cos(ang) + np.array([0, 0, 1.0]) * math.sin(ang)) * rp * 0.55
        L = rng.uniform(0.7, 1.6)
        f.add(Cone(b + off, b + off * 0.6 + ax * L, config.r_feature(0.32), config.r_feature(0.3)), k=0.08)
    # cross-foot: two short boards near the snapped end, one flat, one standing on edge
    fc = lerp(a, b, 0.72)
    f.add(Box(np.array([fc[0], fc[1], T + 0.32]) + side * 0.0, (1.0, 2.6, 0.38), 0.12, _basis_side(side, np.eye(3))[:, [1, 0, 2]]), k=0.1)
    # loose rivets on the flagstones
    for (x, y) in ((5.6, -5.8), (6.4, -4.9), (-6.2, -5.2), (7.8, 2.2)):
        f.add(Sphere((x, y, T + 0.12), config.r_feature(0.3)), k=0.06)
        f.add(Cone((x, y, T + 0.1), (x + 0.4, y + 0.2, T + 0.2), config.r_feature(0.3)), k=0.04)


# ------------------------------------------------------------------ model
def build(seed=919):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.12)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    pel = J["pelvis"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    side_c = Rc @ np.array([1.0, 0, 0])
    rf = config.r_feature

    ops = torso_ops(J, chest_mul=1.1)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
        ops += leg_ops(J, sx, trouser=1.1)
    hops, hcut, Ph = helm_ops(J)
    tip, sax, gc = sword_frame(J)
    fb_r, fd_r = fist_ops(gc, -sax, (-0.75, 0.3, 0.2), s=s * 1.12, rh=config.r_haft(0.45))
    lh = J[("hand", 1)]
    larm = _n(lh - J[("wrist", 1)])
    hand_l = open_hand_ops(lh + larm * 0.1, _n(larm + np.array([0, 0, -0.35])), (0.1, 0.0, -1.0), s=s * 1.15, spread=1.6)

    allops = ops + hops + fb_r
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo = np.minimum(lo, np.minimum(tip, gc) - 2.0)
    hi = np.maximum(hi, np.maximum(tip, gc) + 2.0)
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)

    # ---- breastplate and backplate: a smooth shell over the chest and belly, medial ridge
    f.add(Ellipsoid(Pc((0, -0.1, -0.3)), np.array([3.7, 2.75, 3.3]) * s, Rc), k=0.5)
    f.add(Ellipsoid(Pp((0, -0.3, 2.4)), np.array([3.25, 2.55, 1.95]) * s, Rp), k=0.6)
    f.add(Ellipsoid(Pc((0, 0.55, 0.2)), np.array([3.5, 2.3, 3.1]) * s, Rc), k=0.5)
    ridge = []
    for z in np.linspace(2.0, -4.8, 11):
        q = f.surface_point(Pc((0, 0.2, z)), fwd_c, t_max=7.0)
        if q is not None:
            ridge.append(q)
    tube(f, ridge, rf(0.3), k=0.3)
    # plackart: a raised plate over the belly with a cusped top edge
    pl = []
    for a in np.linspace(-1.25, 1.25, 13):
        zz = -2.0 + 0.9 * abs(a) ** 1.4 - 0.55 * (1 - abs(a)) ** 3
        q = f.surface_point(Pc((0, 0.2, zz)), _n(fwd_c * math.cos(a) + side_c * math.sin(a)), t_max=7.0)
        if q is not None:
            pl.append(q)
    for a_, b_ in zip(pl[:-1], pl[1:]):
        f.add(Cone(a_, b_, rf(0.26)), k=0.15)
    # neck: rolled edge, then a three-lame gorget rising to the helm
    neck = surface_ring(f, J["neck"] - up_c * 0.85 * s, _n(up_c + fwd_c * 0.15), fwd_c, 0.25, n=30, t_max=5.0)
    for a_, b_ in zip(neck, neck[1:] + neck[:1]):
        if np.linalg.norm(b_ - a_) < 2.0:
            f.add(Cone(a_, b_, rf(0.4)), k=0.15)
    nb = J["neck"] - up_c * 0.6 * s
    for i in range(3):
        c0 = nb + up_c * (0.55 * i) * s
        f.add(Cone(c0, c0 + up_c * 0.6 * s, (1.95 - 0.18 * i) * s, (1.78 - 0.18 * i) * s), k=0.06)
        if not config.FDM:
            f.sub(Torus(c0 + up_c * 0.6 * s, up_c, (1.78 - 0.18 * i) * s + 0.02, 0.07), k=0.03)

    # ---- faulds and tassets
    for k_ in range(3):
        z = pel[2] + (1.2 - 0.62 * k_) * s
        rg = surface_ring(f, np.array([pel[0], pel[1], z]), (0, 0, 1.0), (0, -1.0, 0), 0.3, n=44, out=0.12 + 0.06 * k_)
        add_strap(f, rg, np.array([pel[0], pel[1], z]), config.fdm_min(0.62 * s, 1.2), config.fdm_min(0.4, 1.0), k=0.1)
    for sx in (-1, 1):
        hp, kn = J[("hip", sx)], J[("knee", sx)]
        ax = _n(kn - hp)
        q = f.surface_point(lerp(hp, kn, 0.16) + np.array([0, 0, 0.6]), _n(np.array([sx * 0.4, -1.0, 0])), t_max=7.0)
        if q is not None:
            nq = grad(f, q)
            uu = _n(np.cross(ax, nq))
            for k_ in range(3):
                c = q + nq * (0.28 + 0.05 * k_) + ax * 0.95 * k_ * s
                f.add(Box(c, (1.35 * s - 0.08 * k_, 0.52, config.fdm_min(0.32, 0.9)), 0.15, np.stack([uu, ax, nq], 1)), k=0.08)
                f.add(Sphere(c + nq * 0.2 + ax * 0.2 + uu * 0.8 * s, rf(0.2)), k=0.04)
                f.add(Sphere(c + nq * 0.2 + ax * 0.2 - uu * 0.8 * s, rf(0.2)), k=0.04)

    # ---- legs: cuisses with lame lines, poleyns, greaves, sabatons
    for sx in (-1, 1):
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        axt = _n(kn - hp)
        f.add(Cone(lerp(hp, kn, 0.22), kn - axt * 0.5, 2.15 * s, 1.45 * s), k=0.3)   # cuisse
        if not config.FDM:
            for t in (0.5, 0.7):
                c0 = lerp(hp, kn, t)
                rr = (2.15 + (1.45 - 2.15) * (t - 0.22) / 0.78) * s
                q = f.surface_point(c0, _n(np.cross(axt, (1.0, 0, 0))) if abs(axt[0]) < 0.9 else (0, -1.0, 0), t_max=5.0)
                f.sub(Torus(c0, axt, rr + 0.05, 0.07), k=0.03)
        kfw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        f.add(Ellipsoid(kn + kfw * 0.75 * s, np.array([1.25, 0.7, 1.2]) * s, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)  # poleyn cop
        f.add(Ellipsoid(kn + kfw * 0.25 * s + np.array([sx * 1.0, 0, 0]) * s, np.array([0.42, 1.0, 0.95]) * s), k=0.18)  # side wing
        f.add(Sphere(kn + kfw * 1.3 * s, rf(0.3)), k=0.06)
        axs = _n(an - kn)
        f.add(Cone(kn + axs * 0.9, an + axs * 0.2, 1.42 * s, 1.05 * s), k=0.25)     # greave
        f.add(Cone(an - axs * 0.05, an + axs * 0.5, 1.05 * s, 1.1 * s), k=0.08)  # ankle flare
        # realism: greave calf swell with a rear seam, rolled cuisse top, plate-edge grooves round the leg
        f.add(Ellipsoid(lerp(kn, an, 0.38) + np.array([0, 0.45 * s, 0]), np.array([1.18, 1.2, 1.9]) * s,
                        _basis(axs, (0, 1.0, 0))), k=0.25)
        f.add(Torus(lerp(hp, kn, 0.24), axt, 2.1 * s, rf(0.3)), k=0.1)
        if not config.FDM:
            for t in (0.55, 0.75):
                f.sub(Torus(lerp(kn, an, t), axs, (1.42 + (1.05 - 1.42) * t) * s + 0.1, 0.07), k=0.03)
        shin = [f.surface_point(lerp(kn, an, t), kfw, t_max=4.0) for t in np.linspace(0.25, 0.85, 6)]
        tube(f, [q for q in shin if q is not None], rf(0.25), k=0.18)
        # sabaton: overlapping lames over the foot, a pointed toe cap, a sole
        side = np.cross(kfw, (0, 0, 1.0))
        heel = np.array([an[0], an[1], g]) - kfw * 0.6 * s
        f.add(Ellipsoid(heel + np.array([0, 0, 0.8 * s]), np.array([1.0, 1.0, 0.9]) * s, _basis((0, 0, 1.0), kfw)), k=0.3)
        for i in range(4):
            c = np.array([an[0], an[1], g]) + kfw * (0.35 + 0.72 * i) * s
            hgt = (1.2 - 0.22 * i) * s
            f.add(Ellipsoid(c + np.array([0, 0, hgt * 0.55]), np.array([1.08 - 0.06 * i, 0.55, hgt * 0.62]) * s / s,
                            _basis((0, 0, 1.0), kfw)), k=0.12)
        toe = np.array([an[0], an[1], g]) + kfw * 3.55 * s
        f.add(Cone(toe - kfw * 0.9 + np.array([0, 0, 0.45]), toe + np.array([0, 0, 0.3]), 0.62 * s, rf(0.32)), k=0.2)
        f.add(Ellipsoid(np.array([an[0], an[1], g + 0.25]) + kfw * 1.4 * s, np.array([1.05, 2.6, 0.3]) * s, _basis((0, 0, 1.0), kfw)), k=0.1)
        if not config.FDM:
            for i in range(1, 4):
                c = np.array([an[0], an[1], g]) + kfw * (0.35 + 0.72 * i - 0.36) * s
                hgt = (1.2 - 0.22 * i) * s
                arc = [c + side * math.cos(a) * 1.15 * s + np.array([0, 0, 0.15 + math.sin(a) * hgt * 1.1]) for a in np.linspace(0.1, math.pi - 0.1, 7)]
                for a_, b_ in zip(arc[:-1], arc[1:]):
                    f.sub(Cone(a_, b_, 0.07), k=0.03)

    # ---- arms: pauldrons, rerebraces, couters, vambraces, gauntlet cuffs
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.55]))
        dome = sh + out * 0.35 * s + up_c * 0.3
        f.add(Ellipsoid(dome, np.array([2.1, 2.15, 1.35]) * s, _basis(out, fwd_c)), k=0.3)
        f.add(Torus(dome + out * 1.05 * s, out, 1.35 * s, rf(0.24)), k=0.08)
        lames(f, sh + ax * 0.8 * s + out * 0.2, sh + ax * 3.0 * s + out * 0.2, 1.72 * s, 1.42 * s, 3)
        f.add(Cone(sh + ax * 3.0 * s, el - ax * 0.7, 1.12 * s, 1.0 * s), k=0.15)  # rerebrace
        axf = _n(wr - el)
        f.add(Sphere(el, 1.15 * s), k=0.2)  # couter cop
        bend = np.cross(ax, axf)
        wing_n = _n(bend) if np.linalg.norm(bend) > 0.15 else out
        outer = _n(np.cross(wing_n, ax - axf)) if np.linalg.norm(ax - axf) > 0.1 else out
        if outer @ (el - J["chest"]) < 0:
            outer = -outer
        f.add(Ellipsoid(el + outer * 0.55 * s, np.array([1.15, 1.25, 0.38]) * s, _basis(outer, axf)), k=0.15)  # fan wing
        f.add(Cone(el + axf * 0.8, wr - axf * 0.2, 0.98 * s, 0.86 * s), k=0.2)  # vambrace
        f.add(Cone(wr - axf * 0.2, wr + axf * 0.9 * s, 0.92 * s, 1.22 * s), k=0.06)  # flared gauntlet cuff
        if not config.FDM:
            f.sub(Torus(wr + axf * 0.15, axf, 1.02 * s, 0.07), k=0.03)
    # right gauntlet on the sword grip, left gauntlet open, fingers hooked
    for op, q, k in fb_r + fd_r:
        f.apply(q, op, k)
    for op, q, k in hand_l:
        f.apply(q, op, k)
    lfw = _n(larm + np.array([0, 0, -0.35]))
    lsd = np.cross(_n(np.array([0.1, 0.0, -1.0]) - lfw * (np.array([0.1, 0.0, -1.0]) @ lfw)), lfw)
    lpn = np.cross(lfw, lsd)
    for i in range(4):  # hooked fingertips (claw) and knuckle plates
        x = (-0.6 + 0.4 * i) * s * 1.15
        a = lh + larm * 0.1 + lsd * x + lfw * 0.75 * s * 1.15
        tipf = a + lfw * 1.2 * s * 1.15 + lsd * x * 0.24 + lpn * 0.29 * s * 1.15
        f.add(Cone(tipf, tipf + lpn * 0.55 + lfw * 0.25, rf(0.21 * s * 1.15), rf(0.17)), k=0.08)
        f.add(Sphere(a - lpn * 0.18, rf(0.27 * s)), k=0.06)
    f.add(Ellipsoid(lh + larm * 0.1 - lpn * 0.3 * s, np.array([0.95, 0.3, 0.75]) * s * 1.1, np.stack([lsd, lpn, lfw], 1)), k=0.12)  # back plate

    # ---- the breach: a hole punched through the left breast, its edges bent in
    bo = Pc((1.75, -0.3, -0.5))
    bq = f.surface_point(bo, _n(fwd_c + side_c * 0.35), t_max=6.0)
    if bq is not None:
        bn = grad(f, bq)
        bu = _n(np.cross(up_c, bn))
        bv = np.cross(bn, bu)
        rng = np.random.default_rng(seed + 5)
        rim = []
        for a in np.linspace(0, 2 * math.pi, 11, endpoint=False):
            rr = 0.95 + rng.uniform(-0.2, 0.25)
            rim.append(bq + (bu * math.cos(a) * 1.15 + bv * math.sin(a)) * rr)
        for a_, b_ in zip(rim, rim[1:] + rim[:1]):
            f.add(Cone(a_ + bn * 0.05, b_ + bn * 0.05, rf(0.24)), k=0.12)  # raised, crumpled edge
        f.sub(Ellipsoid(bq - bn * 1.35, np.array([1.05, 0.9, 1.7]), np.stack([bu, bv, bn], 1)), k=0.15)  # the hole into the hollow
        for i, a in enumerate(np.linspace(0.3, 2 * math.pi + 0.3, 5, endpoint=False)):  # bent-in petals
            d = bu * math.cos(a) * 1.05 + bv * math.sin(a)
            f.add(Cone(bq + d * 0.95 - bn * 0.15, bq + d * 0.4 - bn * 0.95, rf(0.26), rf(0.22)), k=0.08)
        INFO["breach"] = (bq, bn, bu, bv)

    # ---- rivets on the pauldron lames, faulds and gorget
    pdirs = []
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.0]))
        ref = _n(out - ax * (out @ ax))
        for k_ in range(3):
            c0 = sh + ax * (1.05 + 0.73 * k_) * s
            for a in (-0.6, 0.0, 0.6):
                d = ref * math.cos(a) + np.cross(ax, ref) * math.sin(a)
                pdirs.append((c0, d))
    rivet_grid(f, pdirs, r=rf(0.2), t_max=4.0)

    # ---- helm
    for op, q, k in hops:
        q.pad = max(q.pad, 0.6)
        f.apply(q, op, k)
    for op, q, k in hcut:
        f.apply(q, op, k)

    # ---- sword
    longsword(f, tip, sax, _n(np.cross(sax, (1.0, 0, 0))), blade=BLADE, grip=GRIP)

    # ---- spirit wisp curling out of the breach
    rw0, rw1 = config.fdm_pick(0.42, 0.6), config.fdm_pick(0.3, 0.5)
    if "breach" in INFO:
        bq, bn, bu, bv = INFO["breach"]
        wisp(f, curl(bq + bn * 0.1, _n(bn + up_c * 0.6 + side_c * 0.5), up_c, bu, 3.6, turns=1.0, rise=0.7, phase=1.0), rw0, rw1)

    # ---- base dressing
    stand(f, H, seed)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Top of the helm above the base top (the raised sword point is higher)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/animated_armor.py",
#  "items": [
#   {"id": "detail:animated_armor", "name": "Animated Armor", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/animated_armor.jpg", "hp": 33, "armor_class": 18, "challenge": 1.0, "stat_block": "Animated Armor (SRD 5.1)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "ruins", "temple"],
#     "features": ["helm", "magic effect"],
#     "gear": ["armor stand"],
#     "immunity": ["poison", "psychic"],
#     "pose": ["advancing"],
#     "race": ["animated armor"],
#     "role": ["guardian"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
