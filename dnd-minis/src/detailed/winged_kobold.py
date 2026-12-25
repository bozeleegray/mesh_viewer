"""Winged Kobold, Small, 25 mm base (#1172): a kobold with a pair of bat-like wings, about to leap off a crag with a
rock to drop. It crouches on the lip, wings thrown up for the first beat, looking down at its target, a
stone balanced on its raised right claw and a crude dagger in the left.

Body, head, scales, claws, crest and tail from the shared kobold kit (`kobold.build_figure`, with the feet raised to
the top of the crag by the pose's `ground`). Wings (`wing`): a bat-like arm grown from the shoulder blade, with a
muscled upper arm, a slim forearm, a hooked thumb and four knuckled fingers that end in talons, and a skin
stretched between them with a scalloped hem, tension lines and a couple of old rents (resin). Gear: a sack of
stones slung on a cross-body strap at the left hip, a rope belt and loincloth, a necklace of teeth.

Base (rocky): the crag, stacked from faceted stones (`galeb_duhr.Facet`), and at its foot the last knight's helm,
stove in by the last rock.

No SRD stat block; size, dagger and dropped rock from the published monster listings, see the README entry.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, OpList, Sphere, rot_matrix
from detailed import kobold as K
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.galeb_duhr import Facet
from detailed.helmed_horror import FlatDrum
from detailed.imp import Panel, _bend_out, _bump, _claw, _frame, _Limb, _rtube
from detailed.membrane import polyline
from detailed.undead import Tube

META = {"name": "Winged Kobold", "diam": 25.0, "size": "S", "height": 23.0, "color": (164, 88, 62)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "dragon", "role": "skirmisher",
        "weapons": ["dagger", "rock"], "gear": ["sack of stones", "rope belt", "necklace"], "armor": "none",
        "features": ["wings", "scales", "claws", "tail", "digitigrade", "horns", "spines", "loincloth"],
        "pose": "crouched on a crag, wings raised, rock ready to drop"}
HEAD_TOP = None
UP = np.array([0.0, 0.0, 1.0])

G = 4.5  # height of the crag's top
RH = config.r_haft(0.4)
DAG_C, DAG_AX, DAG_OUT = np.array([3.0, -4.1, 10.1 + G]), _n((0.1, -1.0, -0.35)), _n((1.0, -0.1, 0.25))
WR_R = np.array([-3.55, -2.5, 14.5 + G])  # wrist under the rock


def pose():
    o = _n(DAG_OUT - DAG_AX * (DAG_OUT @ DAG_AX))
    el_l = np.array([3.3, -1.5, 9.2 + G])
    up = lambda rows: [(x, y, z + G) for x, y, z in rows]  # noqa: E731
    return {
        "pelvis": (0, 0.45, 6.9 + G), "lean": 27.0, "scale": 1.12, "torso_len": 1.17, "ground": G, "vox": config.fdm_pick(0.082, 0.085),
        "head": (0.1, -3.95, 14.75 + G), "head_rot": (13.0, 0.0, 12.0),
        "legs": {1: up([(1.1, 0.45, 6.65), (1.75, -2.0, 4.5), (1.7, 0.4, 2.0), (1.75, -0.95, 0.45)]),
                 -1: up([(-1.1, 0.45, 6.65), (-1.8, -1.5, 4.3), (-1.8, 1.4, 2.1), (-1.85, 0.1, 0.45)])},
        "feet_fwd": {1: (0.15, -1.0, 0), -1: (-0.3, -1.0, 0)},
        "arms": {-1: (np.array([-3.5, -1.1, 12.3 + G]), WR_R), 1: (el_l, DAG_C + o * (RH + 0.5) + _n(el_l - DAG_C) * 0.75)},
        "tail": up([(0.1, 3.2, 5.7), (0.6, 5.2, 4.4), (1.5, 7.0, 3.9), (2.9, 8.1, 4.6), (3.7, 8.3, 6.0)]),
        "z_top": 27.0, "base": "rocky",
    }


# ------------------------------------------------------------------ wings
def wing(sx, root, flank, hip, seed):
    """One wing from the shoulder blade at root, its skin running down to flank and hip. Returns (bones, skin, cuts)."""
    z = lambda x, y, zz: root + np.array([sx * x, y, zz])  # noqa: E731
    el, wr = z(2.5, 1.9, 2.1), z(4.1, 1.5, 5.4)
    tips = [z(5.4, -0.2, 9.3), z(8.0, 1.3, 7.9), z(8.6, 2.9, 4.0), z(6.7, 4.0, -0.2)]
    bends = [np.array([sx * 0.15, 0.35, 0.2]), np.array([sx * 0.2, 0.45, 0.3]), np.array([sx * 0.2, 0.45, 0.2]), np.array([sx * 0.25, 0.35, 0.0])]
    t_mem = config.fdm_pick(0.7, 1.08)
    hint = (0, 1.0, 0.1)
    bones = [("add", _Limb(root, el, np.array([0, -0.3, 1.0]), [(0.0, 0.82, 0.78, 0.0), (0.3, 0.64, 0.68, 0.06), (0.75, 0.42, 0.46, 0.02),
                                                               (1.0, 0.46, 0.44, -0.02)], rmin=config.fdm_pick(0.4, 0.6)), 0.35)]
    lead = _n(np.array([0, -1.0, 0.3]))
    fa, _, _ = _rtube([el, (el + wr) / 2 + lead * 0.25, wr], lambda u: config.fdm_pick(0.48, 0.62) * (1 - 0.22 * u) + 0.1 * _bump(u, 0.0, 0.18))
    bones.append(("add", fa, 0.12))
    bo = _bend_out(root, el, wr)
    bones.append(("add", Ellipsoid(el + bo * 0.2, (0.42, 0.42, 0.46), _frame(_n(wr - root), bo)), 0.12))
    bones.append(("add", Sphere(wr, 0.55), 0.1))
    th = wr + np.array([sx * 0.1, -0.6, 0.55])
    rt = config.fdm_pick(0.36, 0.52)
    bones.append(("add", Tube([wr, th], [rt * 1.15, rt]), 0.06))
    cl = OpList()
    _claw(cl, th, _n(th - wr), _n(np.cross(_n(th - wr), (0, -0.4, -1.0))), rt * 0.95, 1.0, curl=75.0)
    digits = []
    r0, r1 = config.fdm_pick(0.47, 0.64), config.fdm_pick(0.36, 0.56)
    for i, (tp, bd) in enumerate(zip(tips, bends)):
        ctrl = [wr, wr + (tp - wr) * 0.42 + bd * 0.95, wr + (tp - wr) * 0.74 + bd * 0.6, tp]
        a0 = r0 - 0.025 * i
        tb, Q, _ = _rtube(ctrl, lambda u, a0=a0: (a0 + (r1 - a0) * u) * (1 + 0.17 * _bump(u, 0.43, 0.045) + 0.14 * _bump(u, 0.75, 0.04)), n_per=5)
        bones.append(("add", tb, 0.05))
        d = _n(Q[-1] - Q[-3])
        hook = _n(np.array([0, 1.0, -0.4]) - d * (np.array([0, 1.0, -0.4]) @ d))
        _claw(cl, Q[-1], d, _n(np.cross(d, hook)), r1 * 0.95, 0.65, curl=55.0)
        digits.append(polyline(Q))
    bones += cl.ops
    skin = Panel(polyline([root, wr]), polyline([root, el + (wr - el) * 0.2, wr]), t_mem, nu=6, nv=2, sag=0.2, hint=hint, closed=True).ops(hem=False)
    cuts = []
    rng = np.random.default_rng(seed + sx)
    for i, (a, b) in enumerate(zip(digits[:-1], digits[1:])):
        p = Panel(a, b, t_mem, nu=11, nv=5, scallop=0.2 + 0.05 * i, sag=0.42, hint=hint)
        skin += p.ops(hem=True)
        if not config.FDM:
            for kk, v in enumerate((0.35, 0.68)):
                skin += p.ridge(lambda x, v=v: (0.1 + 0.62 * x, v + 0.05 * x), side=1 if kk == 0 else -1, prot=0.12, r=0.19)
        if not config.FDM and ((i == 1 and sx > 0) or (i == 2 and sx < 0)):  # an old rent, healed round the edge
            q, nr = p.point(0.62, 0.5), p.normal(0.62, 0.5)
            M = _basis(nr, a(0.6) - a(0.3)) @ rot_matrix(0, 0, rng.uniform(-20, 20))
            skin.append(("add", Ellipsoid(q, (0.72, 1.15, t_mem * 0.72), M), 0.08))
            cuts.append(("sub", Ellipsoid(q, (0.36, 0.78, 3.0), M), 0.06))
    arm = [root, el, wr] + [digits[-1](u) for u in np.linspace(0.1, 1.0, 6)]
    p = Panel(polyline(arm), polyline([root, flank, hip]), t_mem, nu=14, nv=6, scallop=0.2, sag=0.5, hint=hint)
    skin += p.ops(hem=True)
    if not config.FDM:
        for v in (0.3, 0.6):
            skin += p.ridge(lambda x, v=v: (0.25 + 0.5 * x, v), side=1, prot=0.12, r=0.19)
    return bones, skin, cuts


def crag(H, seed):
    """The outcrop it stands on, a flat top at G, and loose stones."""
    n1 = Noise3(0.8, seed + 21)
    nz = lambda X, Y, Z: 0.07 * n1(X, Y, Z)  # noqa: E731
    ops = []
    for i, (x, y, z, a, b, c, yaw) in enumerate(((0.0, -0.4, 2.35, 4.1, 3.6, 2.75, 10), (-2.2, 1.0, 1.4, 3.6, 3.2, 2.3, 50), (2.6, 0.9, 1.2, 3.3, 3.0, 2.0, -30),
                                                 (0.4, -3.1, 1.0, 3.2, 2.2, 1.9, 5), (-0.3, 3.4, 0.7, 3.0, 2.3, 1.5, 20))):
        ops.append(("add", Facet((x, y, H + z), (a, b, c), rot_matrix(4 * (-1) ** i, 5 * (i % 3 - 1), yaw), seed=seed + i, n=18, noise=nz), 0.12))
    ops.append(("add", Displace(Box((0, -0.75, H + G - 1.1), (3.2, 2.75, 1.22), 0.45, rot_matrix(0, 0, 12)), nz, 0.08), 0.15))  # ledge under the feet
    for i, (x, y, r) in enumerate(((-7.2, 3.4, 1.0), (-6.0, 5.2, 0.7), (6.6, 4.4, 0.95), (-4.4, -7.4, 0.75), (7.6, -1.2, 0.6))):
        ops.append(("add", Facet((x, y, H + 0.35 * r + 0.1), (r, r * 0.85, r * 0.7), rot_matrix(10, 5, 50 * i), seed=seed + 40 + i, n=14, k=0.2), 0.05))
    return ops


def crushed_helm(H):
    """A knight's great helm lying at the foot of the crag, its flat crown stove in by the rock still sitting in it."""
    M = rot_matrix(14, -24, 28)
    c = np.array([4.6, -7.1, H + 1.35])
    P = lambda q: c + M @ np.asarray(q, float)  # noqa: E731
    rf = config.r_feature
    ops = [("add", FlatDrum(P((0, 0, -1.7)), P((0, 0, 1.55)), 1.5, 1.72), 0.0),
           ("add", Cone(P((0, -1.5, -1.6)), P((0, -1.78, 1.3)), rf(0.3), rf(0.3)), 0.12),  # keel down the face
           ("add", Cone(P((-1.35, -1.12, 0.3)), P((0, -1.85, 0.3)), rf(0.3), rf(0.3)), 0.08),  # brow band, the other bar of the cross
           ("add", Cone(P((1.35, -1.12, 0.3)), P((0, -1.85, 0.3)), rf(0.3), rf(0.3)), 0.08)]
    for sx in (-1, 1):  # eye slits under the band, and breaths
        d = _n((sx * 0.55, -1.0, 0))
        ops.append(("sub", Box(P(d * 1.7 + (0, 0, -0.18)), (0.52, 0.55, config.fdm_pick(0.15, 0.27)), 0.04,
                               M @ rot_matrix(0, 0, sx * math.degrees(math.atan(0.55)))), 0.03))
        if not config.FDM:
            for x, z in ((0.45, -0.85), (0.85, -0.85), (0.65, -1.2)):
                q = np.array([sx * x, -math.sqrt(1.58 ** 2 - x * x), z])
                ops.append(("sub", Sphere(P(q), 0.13), 0.02))
    if not config.FDM:  # the dent leaves a rim too thin for FDM; there the rock just sits in the crown
        ops.append(("sub", Ellipsoid(P((0.35, -0.15, 1.75)), (1.3, 1.2, 0.8), M), 0.15))
    ops.append(("add", Facet(P((0.4, -0.1, 1.85)), (1.12, 1.0, 0.95), M @ rot_matrix(20, 10, 30), seed=77, n=16, k=0.2), 0.05))
    return ops


def build(seed=1172):
    global HEAD_TOP
    P = pose()

    def gear(f, ctx):
        Z, H, tor = ctx["Z"], ctx["H"], ctx["tor"]
        # ---- wings on the shoulder blades
        cuts = []
        for sx in (-1, 1):
            b, sk, cu = wing(sx, tor((sx * 0.95, 0.85, 3.75)), tor((sx * 0.95, 1.0, 1.9)), tor((sx * 0.85, 1.15, 0.5)), seed)
            f.apply_ops(sk)
            f.apply_ops(b)
            cuts += cu
        f.apply_ops(cuts)
        # ---- belt, loincloth, necklace
        K.loincloth(f, tor((0, 0, 0.3))[2], seed, cy=ctx["pc"][1] + 0.1, drop=0.65)
        n0, n1 = ctx["neck0"], ctx["neck1"]
        K.tooth_necklace(f, n0 + (n1 - n0) * 0.12, n1 - n0, (0, -1.0, -0.3), seed=seed)
        # ---- strap from the right shoulder to a sack of stones at the left hip
        a0, a1 = tor((-1.35, -0.4, 3.9)), tor((1.2, -0.6, 0.9))
        rays = [(a0 + (a1 - a0) * t + np.array([0, 1.2, 0]), (0, -1.0, 0.2)) for t in np.linspace(0, 1, 8)]
        K.strap(f, K.rays_points(f, rays, t_max=4.0), 0.6, 0.25)
        sc = tor((1.75, 0.35, 0.35))
        Ms = _basis(_n((0.15, 0.0, 1.0)), (0, 1.0, 0))
        f.add(Ellipsoid(sc + (0.35, 0, -0.75), (1.05, 1.2, 1.35), Ms), k=0.15)
        f.add(Ellipsoid(sc + (0.3, 0, 0.35), (0.72, 0.85, 0.5), Ms), k=0.25)
        f.add(Torus(sc + (0.3, 0, 0.3), Ms[:, 2], 0.78, config.r_feature(0.3)), k=0.06)  # drawstring neck
        for i, (x, y, z, r) in enumerate(((1.15, 0.3, -0.7, 0.55), (0.95, -0.75, -1.1, 0.55), (0.85, 0.8, -1.3, 0.5))):  # lumps of the stones inside
            f.add(Sphere(sc + (x, y, z), r), k=0.25)
        for i, (x, y, z, r) in enumerate(((0.1, 0.35, 0.85, 0.52), (0.6, -0.25, 0.8, 0.55))):  # stones showing at the mouth
            f.add(Facet(sc + (x, y, z), (r, r, r * 0.85), rot_matrix(20 * i, 10, 40 * i), seed=seed + 60 + i, n=14, k=0.15), k=0.05)
        # ---- the rock, balanced on the right claw
        wr = ctx["arms"][-1][2]
        fwd, palm = _n((-0.35, 0.75, 0.42)), _n((-0.15, -0.3, 1.0))
        K.alert_claw(f, wr, fwd, palm, s=config.fdm_pick(1.15, 1.3), curl=0.42, spread=1.5)
        pn = _n(palm - fwd * (palm @ fwd))
        rk = wr + fwd * 0.75 + pn * 1.75
        n2 = Noise3(0.6, seed + 31)
        f.add(Facet(rk, (1.95, 1.75, 1.6), rot_matrix(15, 10, 35), seed=seed + 5, n=20, k=0.25, noise=lambda X, Y, Z_: 0.06 * n2(X, Y, Z_)), k=0.06)
        # ---- dagger in the left
        cw = Z(DAG_C)
        K.crude_dagger(f, cw, DAG_AX, np.cross(DAG_AX, (0, 0, 1.0)), blade=3.1, seed=seed)
        K.wrap_grip(f, cw, DAG_AX, DAG_OUT, RH, s=0.9, hand=1)
        # ---- the crag and what lies at its foot
        f.apply_ops(crag(H, seed))
        f.apply_ops(crushed_helm(H))
        X, Y, _ = f.grid()
        f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - 12.4 / P["scale"]).astype(np.float32)

    m, top = K.build_figure(P, gear, seed)
    HEAD_TOP = top
    parts = m.decompose()
    if len(parts) > 1:  # drop specks only: a real loose piece must fail the single-body check
        print("winged_kobold: loose pieces", sorted((round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()]) for q in parts)[:-1])
        m = Manifold.batch_boolean([q for q in parts if q.volume() > 0.3], OpType.Add)
    return m


def measure_height(m):
    """Crown of the head (horns and wings excluded) above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/winged_kobold.py",
#  "items": [
#   {"id": "detail:winged_kobold", "name": "Winged Kobold", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/winged_kobold.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail", "wings"],
#     "gear": ["necklace", "rope belt", "sack of stones"],
#     "pose": ["crouched on a crag, wings raised, rock ready to drop"],
#     "race": ["kobold"],
#     "role": ["skirmisher"],
#     "weapons": ["dagger", "rock"]}}
#  ]}
# ///
