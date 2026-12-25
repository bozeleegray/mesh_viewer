"""Bearded Devil, Medium, 25 mm base: a lean fiend of the Hells' shock troops striding forward with a
saw-toothed glaive levelled at chest height in both clawed hands, its beard of writhing, barbed tentacles
squirming from its chin, its tail lashing behind.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), sinewy, with pectorals,
abdominal blocks, lats, quads and calves, a scaly hide of cellular scales (resin) and three-clawed feet. Head:
a narrow devil's face with deep-set eyes under a scowl, a hooked nose, a grin of long needle teeth, swept-back
horns, pointed ears; the beard is a dense mass of fifteen writhing tentacles curling at the tips, barbed along
the outside and suckered inside (resin). A row of short spines down the back. Tail: long and whipping, ringed
with barbs, ending in an arrow-headed barb. Glaive: a short haft with a binding and a flat, crisp-edged blade
with a mid-rib and big saw teeth on its back.

Base (rocky): hellstone with branching molten fissures, brimstone lumps and a jet of flame from a crack.

Engraved HP 52 (SRD 5.1 Bearded Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from scipy.spatial import cKDTree
from detailed.membrane import Slab
from detailed.canine import _n, _tip
from detailed.flameskull import lick
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops

META = {"name": "Bearded Devil", "diam": 25.0, "size": "M", "height": 25.0, "color": (140, 70, 54)}
TAGS = {"category": "monster", "race": "bearded devil", "creature_type": "fiend", "role": "soldier",
        "weapons": ["glaive", "beard", "claws"], "gear": ["glaive"], "armor": "none",
        "features": ["tentacle beard", "horns", "barbed tail", "needle teeth", "spines"], "pose": "striding, glaive levelled"}
HEAD_TOP = None


def _fz(ax):
    """Rotation whose local Z axis is ax."""
    z = _n(ax)
    x = _n(np.cross((0, 0, 1) if abs(z[2]) < 0.9 else (1, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def build(seed=5252):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 1.4, Z(11.8)), "pelvis_rot": (10, 0, 6), "chest_rot": (14, 0, 12),
            "head_rot": (-10, 0, -8), "span_mul": 0.95, "head_scale": 1.02,
            "ankle": {-1: (-2.6, 4.6, Z(2.0)), 1: (2.6, -2.6, Z(2.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-2.2, 1.0, Z(12.6)), 1: (0.9, -3.4, Z(14.6))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (0.9, 0.3, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.92)
    det = []
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):  # sinewy musculature: pectorals, abdominal blocks, lats, quads and calves
        ops += [("add", Ellipsoid(Pc((sx * 1.4, -1.35, 0.7)), np.array([1.35, 0.7, 0.95]) * s, Rc), 0.4),
                ("add", Ellipsoid(Pc((sx * 2.3, 0.7, 0.2)), np.array([0.9, 1.0, 1.9]) * s, Rc @ rot_matrix(0, -sx * 12, 0)), 0.5)]
        for r_ in range(3):
            ops.append(("add", Ellipsoid(Pc((sx * 0.55, -1.55, -1.0 - 0.8 * r_)), np.array([0.5, 0.32, 0.38]) * s, Rc), 0.2))
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        ops += [("add", Ellipsoid(hp + (kn - hp) * 0.55 + _n(np.cross(kn - hp, (1, 0, 0))) * 0.0, np.array([1.0, 1.0, 2.0]) * s, _fz(kn - hp)), 0.4),
                ("add", Ellipsoid(kn + (an - kn) * 0.3 + np.array([0, 0.4, 0]) * s, np.array([0.8, 0.85, 1.5]) * s, _fz(an - kn)), 0.35)]
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.88, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.88)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        g = Z(0.0)
        heel = an + np.array([0, 0, -0.6])
        ball = np.array([an[0], an[1], g + 0.55]) + tf * 2.2
        ops += [("add", Cone(heel, ball, 0.7, 0.6), 0.3), ("add", Sphere(heel - tf * 0.3, 0.6), 0.2)]
        for a in (-1, 0, 1):
            d = _n(tf + np.cross(tf, (0, 0, 1)) * a * 0.35)
            ops += [("add", Cone(ball, ball + d * 1.0, 0.36, 0.3), 0.12),
                    ("add", Cone(ball + d * 1.0, ball + d * 1.7 + np.array([0, 0, -0.45]), 0.28, rf(0.27)), 0.05)]  # toe claws
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.88)
    ops += hb
    det += hd
    hops = OpList()
    hR, hL = J[("hand", -1)], J[("hand", 1)]
    gax = _n(hL - hR)
    gbutt, gtop = hR - gax * 3.6, hL + gax * 2.1  # a shorter haft, levelled forward at chest height inside the footprint
    grh = config.r_haft(0.42)
    ops.append(("add", Cone(gbutt, gtop, grh, grh * 0.95), 0.0))
    for sx, c in ((-1, hR), (1, hL)):
        fb, fd = fist_ops(c, gax, _n(c - J[("elbow", sx)] + np.array([0, 0, 0.4])), s=1.0, rh=grh)
        ops += fb
        det += fd
    # ---- the tail: whipping out behind, ending in an arrow-headed hooked barb
    tc = [J["pelvis"] + J["Rp"] @ np.array([0, 2.0, -0.8]), np.array([-1.0, 9.0, Z(5.0)]), np.array([6.0, 10.5, Z(2.0)]),
          np.array([8.6, 4.0, Z(5.5)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 30)]
    for i in range(29):
        r0, r1 = 0.75 - 0.42 * i / 29, 0.75 - 0.42 * (i + 1) / 29
        ops.append(("add", Cone(tpts[i], tpts[i + 1], max(r0, rf(0.34)), max(r1, rf(0.34))), 0.15 if i else 0.5))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(27.0)), h)
    f.apply_ops(ops)
    if not config.FDM:  # a scaly hide: small cellular scales (Worley seams) over the body
        idx = np.nonzero(np.abs(f.d) < 0.3)
        Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
        near = np.abs(f.d[idx]) < 0.05
        seeds = Pq[near][rng.choice(int(near.sum()), size=min(6000, int(near.sum())), replace=False)]
        dd, _ = cKDTree(seeds).query(Pq, k=2)
        gap = dd[:, 1] - dd[:, 0]
        f.d[idx] = (f.d[idx] + 0.032 * np.clip(1.0 - gap / 0.07, 0.0, 1.0) - 0.01).astype(np.float32)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    # ---- the devil's face: long chin, heavy brow, hooked nose, needle-tooth grin, horns, spine crest
    f.add(E((0, -1.75, -2.25), (0.55, 0.55, 0.6)), k=0.3)  # long pointed chin
    f.add(E((0, -1.95, 0.5), (1.35, 0.42, 0.35)), k=0.3)  # heavy brow
    f.add(Cone(P((0, -2.3, 0.2)), P((0, -2.75, -0.85)), rf(0.3), rf(0.2)), k=0.15)  # hooked nose
    f.sub(E((0, -2.15, -1.45), (0.95, 0.35, 0.25)), k=0.08)  # wide grin
    for j in range(10):  # needle teeth, upper and lower, long and sharp
        x = -0.8 + 0.178 * j
        f.add(Cone(P((x, -2.12, -1.22)), P((x * 0.97, -2.22, -1.66)), rf(0.16), _tip(0.07)), k=0.02)
        if 0 < j < 9:
            f.add(Cone(P((x * 0.95, -2.08, -1.7)), P((x * 0.93, -2.18, -1.3)), rf(0.15), _tip(0.07)), k=0.02)
    for sx in (-1, 1):  # deep-set eyes glinting under the brow
        ec = P((sx * 0.5, -2.05, 0.1))
        f.sub(Sphere(ec, 0.36 * hs), k=0.08)
        f.add(Sphere(ec + J["Rh"] @ np.array([0, -0.05, 0]) * hs, 0.27 * hs), k=0.03)
        f.add(Ellipsoid(P((sx * 0.55, -2.15, 0.42)), np.array([0.5, 0.2, 0.12]) * hs, J["Rh"] @ rot_matrix(0, -sx * 25, 0)), k=0.1)  # scowl
    for sx in (-1, 1):
        f.apply_ops(bezier_tube_ops(P((sx * 0.9, -0.8, 1.6)), P((sx * 1.9, 0.5, 2.6)), P((sx * 2.0, 2.6, 2.5)),
                                    rf(0.5), rf(0.28), n=9, k=0.15))  # swept-back horns
        f.add(Cone(P((sx * 1.85, 0.1, -0.2)), P((sx * 2.9, 0.9, 0.5)), rf(0.36), rf(0.27)), k=0.15)  # pointed ears
    for j in range(5):
        q = P((0, -0.4 + 0.75 * j, 2.15 - 0.2 * j * j * 0.2))
        f.add(Cone(q, q + J["Rh"] @ np.array([0, 0.6, 0.9]) * (1.0 - 0.1 * j), rf(0.36), rf(0.27)), k=0.1)  # crest spines
    Rc = J["Rc"]
    for j in range(7):  # a row of short spines down the back
        q = J["chest"] + Rc @ (np.array([0, 0.5, 2.6 - 0.9 * j]) * s)
        tp = f.surface_point(q, _n(Rc @ np.array([0, 1.0, 0.2])), t_max=5.0)
        if tp is not None:
            d = _n(Rc @ np.array([0, 1.0, 0.7]))
            f.add(Cone(tp - d * 0.15, tp + d * (0.9 - 0.06 * j), rf(0.4), rf(0.27)), k=0.08)
    # ---- the beard: a dense mass of writhing tentacles from chin and jaw, curling at the ends, barbed, suckered (resin)
    f.add(E((0, -1.55, -2.3), (1.1, 0.75, 0.75)), k=0.4)  # the root mass under the chin
    Rh = J["Rh"]
    for j in range(15):
        a = math.radians(-78 + 156 * j / 14) + rng.uniform(-0.06, 0.06)
        q0 = P((0.95 * math.sin(a), -1.55 - 0.55 * math.cos(a), -1.95 + 0.3 * abs(math.sin(a))))
        ln = rng.uniform(2.6, 4.4)
        sdw = Rh @ np.array([math.cos(a), 0.0, 0.0]) * (1 if j % 2 else -1)
        c1 = q0 + Rh @ np.array([0.35 * math.sin(a), -0.7, -ln * 0.35]) + sdw * rng.uniform(0.4, 0.9)
        c2 = q0 + Rh @ np.array([0.7 * math.sin(a), -1.1, -ln * 0.8]) - sdw * rng.uniform(0.4, 1.0)
        c3 = q0 + Rh @ np.array([0.9 * math.sin(a), -1.6 + rng.uniform(-0.3, 0.3), -ln * 0.75]) + sdw * 0.6  # the tip curling back up
        pts = [_cubic([q0, c1, c2, c3], t) for t in np.linspace(0, 1, 11)]
        for i in range(10):
            f.add(Cone(pts[i], pts[i + 1], rf(0.44 - 0.012 * i), rf(0.44 - 0.012 * (i + 1))), k=0.1 if i else 0.2)
        for i in (3, 6, 8):  # hooked barbs along the outer side
            tg = _n(pts[i + 1] - pts[i - 1])
            o = _n(np.cross(tg, Rh @ np.array([0, 1.0, 0])))
            f.add(Cone(pts[i] + o * 0.3, pts[i] + o * 0.75 - tg * 0.3, rf(0.3), _tip(0.1)), k=0.04)
        if not config.FDM:
            for i in (2, 4, 5, 7):  # suckers on the inner side
                tg = _n(pts[i + 1] - pts[i - 1])
                o = _n(np.cross(tg, Rh @ np.array([0, 1.0, 0])))
                f.sub(Sphere(pts[i] - o * 0.42, 0.13), k=0.03)
    for i in range(3, 27, 3):  # barbs ringing the tail
        tg = _n(tpts[i + 1] - tpts[i - 1])
        sd = _n(np.cross(tg, (0, 0, 1)))
        for d in (np.array([0, 0, 1.0]), sd, -sd):
            q = tpts[i] + d * (0.72 - 0.4 * i / 29)
            f.add(Cone(q, q + _n(d - tg * 0.7) * 0.7, rf(0.3), rf(0.27)), k=0.05)
    end = tpts[-1]
    td = _n(tpts[-1] - tpts[-3])
    sd = _n(np.cross(td, (0, 0, 1)))
    f.add(Cone(end, end + td * 2.0, rf(0.55), rf(0.28)), k=0.1)  # arrowhead barb
    for sg in (-1, 1):
        f.add(Cone(end + td * 0.8, end + td * 0.1 + sd * sg * 1.1, rf(0.42), rf(0.28)), k=0.06)
    # ---- the glaive: binding, a broad blade with a saw-toothed back, a butt cap
    for j in range(4):
        f.add(Torus(gtop - gax * (0.3 + 0.3 * j), gax, grh + 0.06, rf(0.17)), k=0.03)
    gsd = _n(np.cross(gax, (0, 0, 1)))
    gup = _n(np.cross(gsd, gax))
    if gup[2] < 0:
        gup = -gup
    Tb = config.fdm_pick(0.6, 1.0)
    B = lambda a_, b_: gtop + gax * a_ + gup * b_  # noqa: E731  the blade's plane
    outline = [(0.0, 0.35), (1.0, 0.85), (2.6, 1.05), (4.0, 0.85), (5.2, 0.42), (6.1, 0.0), (5.1, -0.3)]
    for i in range(4):  # the saw-toothed back edge: big hooked teeth raking back
        a0 = 4.6 - 0.95 * i
        outline += [(a0, -0.36), (a0 - 0.5, -1.2), (a0 - 0.72, -0.36)]
    outline += [(0.6, -0.38), (0.0, -0.38)]
    cen = B(2.4, 0.3)
    for (a0, b0), (a1, b1) in zip(outline, outline[1:] + outline[:1]):
        f.add(Slab(cen, B(a0, b0), B(a1, b1), Tb), k=0.02)
    f.add(Cone(B(0.2, 0.2), B(4.6, 0.25), rf(0.32), rf(0.3)), k=0.08)  # the mid-rib
    f.add(Cone(gtop - gax * 0.2, gtop + gax * 0.6, grh * 1.5, grh * 1.4), k=0.08)  # socket collar
    f.add(Sphere(gbutt, grh * 1.6), k=0.08)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- hellstone: brimstone lumps, a jet of flame from a crack
    gops = []
    for c, r in (((-7.6, -5.0), 0.9), ((8.4, -4.4), 0.7), ((-8.6, 3.4), 0.8), ((-3.6, -9.2), 0.6), ((3.0, -10.0), 0.55)):
        gops.append(("add", Ellipsoid((c[0], c[1], Z(0.1)), (r * 1.3, r, r * 0.8)), 0.2))
    for j in range(5):  # hellstone fissures: branching cracks with molten beads welling in them
        a = 2 * math.pi * j / 5 + 0.4
        pts = [np.array([2.5 * math.cos(a), 2.5 * math.sin(a), Z(0.05)])]
        for _ in range(5):
            a += rng.uniform(-0.45, 0.45)
            pts.append(pts[-1] + np.array([math.cos(a), math.sin(a), 0.0]) * rng.uniform(1.2, 1.8))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(q1[:2]) < R_top - 1.0:
                gops.append(("add", Cone(q0 - np.array([0, 0, 0.1]), q1 - np.array([0, 0, 0.1]), 0.42, 0.36), 0.2))  # raised lips
                gops.append(("sub", Cone(q0 + np.array([0, 0, 0.3]), q1 + np.array([0, 0, 0.3]), 0.25, 0.2), 0.05))  # the crack
                gops.append(("add", Cone(q0, q1, rf(0.3) * 0.6, rf(0.3) * 0.55), 0.03))  # molten bead in it
    jet = np.array([-6.0, 7.4, Z(0.0)])
    gops.append(("sub", Cone(jet - np.array([2.5, 0.8, 0]), jet + np.array([2.5, 0.8, 0]), 0.35), 0.05))
    fl = []
    for j in range(4):
        a = 2 * math.pi * j / 4
        lick(fl, jet + np.array([0.4 * math.cos(a), 0.4 * math.sin(a), -0.2]), (0.15 * math.cos(a), 0.15 * math.sin(a), 1.0),
             rng.uniform(2.2, 3.4), rf(0.65), rng, curl=(0.3, 0.3, 1.0), fork=False, n=7)
    gops += fl
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns and glaive excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bearded_devil.py",
#  "items": [
#   {"id": "detail:bearded_devil", "name": "Bearded Devil", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/bearded_devil.jpg", "hp": 52, "armor_class": 13, "challenge": 3.0, "stat_block": "Bearded Devil (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed tail", "horns", "needle teeth", "spines", "tentacle beard"],
#     "gear": ["glaive"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, glaive levelled"],
#     "race": ["bearded devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["soldier"],
#     "weapons": ["beard", "claws", "glaive"]}}
#  ]}
# ///
