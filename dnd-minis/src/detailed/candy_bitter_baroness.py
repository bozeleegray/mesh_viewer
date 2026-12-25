"""Baroness Bittersweet, Medium, 25 mm base: the villain of the candy realm, who tasted sugar once and swore that no
one else would. She stands in a gown of pleated wrapper with dark chocolate poured over it, splinters of the same
chocolate for a collar and crown, a whisk for a scepter, and on her palm a single truffle that she would like you to
try.

Body on the human kit (`human.py`). Built here with the confectionery kit (`candy.py`, #481): gown and poured
chocolate, shard collar, hair piped up into a peak, balloon whisk caging a cocoa pod.

Base: piped frosting under a creeping pool of chocolate, broken squares and cocoa beans. Original design and character.
Stand-in stat block: Mage.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import _basis, _n, _tip
from detailed.folk import Dress
from detailed.human import Blade, arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose, torso_ops
from detailed.undead import Tube, tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Baroness Bittersweet", "diam": 25.0, "size": "M", "height": 29.0, "color": (112, 70, 58)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "villain",
        "weapons": ["whisk scepter", "poisoned truffle"], "gear": ["gown", "crown", "cocoa pod"], "armor": "none",
        "features": ["chocolate-coated gown", "shard collar", "piped hair"], "pose": "offering a truffle, scepter in hand"}
INFO = {}


def build(seed=4825):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    s = 0.96
    g = H + 0.3
    pz = g + 15.8 * s
    p = {"scale": s, "pelvis": (0, 0.8, pz), "pelvis_rot": (-3, 0, 4), "chest_rot": (-5, 0, 6), "head_rot": (9, 5, 8), "head_scale": 1.0, "span_mul": 0.84,
         "ankle": {-1: (-1.6, 0.4, g + 1.3), 1: (1.6, 1.0, g + 1.3)},
         "hand": {-1: (-7.0, -3.2, H + 17.4), 1: (6.8, -5.6, H + 18.4)}, "elbow_pole": {-1: (-1.0, 0.5, -0.6), 1: (0.8, 0.4, -1.0)}}
    J = solve_pose(p)
    Rc = J["Rc"]
    C = lambda *q: J["chest"] + Rc @ (np.array(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.55, chest_mul=0.84)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
        ops += [("add", Ellipsoid(J[("sh", sx)] + cd.V(sx * 0.3, 0, 0.1), (1.9, 1.8, 1.75)), 0.3)]  # puffed sleeve
        for a in [] if config.FDM else np.linspace(0, 2 * math.pi, 9)[:-1]:  # pleats; the lands are too thin for FDM
            o = cd.V(0, math.cos(a), math.sin(a))
            det.append(("sub", Cone(J[("sh", sx)] + cd.V(sx * 2.1, 0, 0.1) + o * 0.5, J[("sh", sx)] + cd.V(sx * 0.4, 0, 0.1) + o * 1.95, 0.13), 0.1))
    ops.append(("add", Ellipsoid(C(0, -1.3, 0.7), (2.35, 1.35, 1.25), Rc), 0.5))
    # gown: pleated wrapper, then the poured chocolate
    gown = Dress((0, 0.6, 0), 2.75, 2.35, pz + 1.9, H + 0.45, flare=0.4, folds=(0.36, 22), hem_amp=0.18, bead=0.36, seed=seed, back_bulge=0.4)
    over = Dress((0, 0.6, 0), 2.8, 2.4, pz + 2.0, H + 3.0, flare=0.4, folds=(0.12, 10), hem_amp=0.0, bead=0.0, seed=seed, back_bulge=0.4)
    ops += [("add", gown, 0.5), ("add", cd.coat(over, 0.42, H + 9.0, drip=5.4, n=13, seed=seed, c=(0, 0.6)), 0.12)]
    ops.append(("add", cd.Ring(J["pelvis"] + cd.V(0, -0.1, 2.0), J["Rp"] @ cd.UP, 2.55, 0.42), 0.12))
    for z in (0.1, 1.2, -1.0):  # lacing on the bodice
        for sg in (-1, 1):
            q = C(0, -2.35 if z > 0.5 else -2.2, z)
            det.append(("add", Cone(q + cd.V(-0.62 * sg, 0.05, -0.4), q + cd.V(0.62 * sg, 0.05, 0.4), rf(0.3)), 0.06))
    # collar of chocolate splinters
    nk = J["neck"] + Rc @ np.array([0, 0.7, -0.7])
    for i, a in enumerate(np.linspace(-1.75, 1.75, 9)):
        o = Rc @ _n(np.array([math.sin(a), 0.95 * math.cos(a) + 0.18, 0]))
        d = _n(o * 0.62 + Rc @ np.array([0, 0.05, 1.0]))
        L = (6.6 if i % 2 == 0 else 5.0) - 1.4 * abs(a) / 1.75
        b = nk + o * 1.25
        nr = _n(o - d * (o @ d))
        ops.append(("add", Blade([b - d * 0.8, b + d * L * 0.55, b + d * L], [0.95, 1.05, 0.32], 1.1, nr), 0.12))
    ops.append(("add", Tube([nk + Rc @ np.array([1.75 * math.sin(a), 1.2 * math.cos(a), -0.1]) for a in np.linspace(-1.9, 1.9, 13)], [config.fdm_pick(0.62, 0.95)] * 13), 0.25))
    cd.stout(ops[-10:])
    if config.FDM:  # fill the gaps between the roots of the splinters
        ops.append(("add", Tube([nk + Rc @ np.array([1.5 * math.sin(a), 1.05 * math.cos(a), 0.9]) for a in np.linspace(-1.5, 1.5, 9)], [0.8] * 9), 0.3))
    # head: sharp cheeks, thin arched brows, piled hair
    hb, hd, P = head_ops(J, hair=None, jaw=0.86)
    R, hs = J["Rh"], J["hs"]
    ops += hb
    det += hd
    for sx in (-1, 1):
        det += [("add", Tube([P((sx * 0.25, -2.25, 0.32)), P((sx * 0.75, -2.15, 0.72)), P((sx * 1.4, -1.75, 0.85))], [rf(0.3)] * 3), 0.06), ("add", Sphere(P((sx * 1.0, -1.65, -0.6)), 0.42 * hs), 0.3)]
        det += [("add", Tube(catmull([P((sx * 1.9, -0.5, 0.6)), P((sx * 2.15, -0.7, -0.8)), P((sx * 1.95, -0.9, -2.0)), P((sx * 2.3, -1.2, -2.6))], 5), np.linspace(0.45, 0.32, 16)), 0.1)]
    ops.append(("add", Ellipsoid(P((0, 0.55, 0.65)), np.array([2.15, 2.3, 1.95]) * hs, R), 0.12))
    up = _n(R @ np.array([0.1, 0.42, 1.0]))
    B = _basis(up, R @ np.array([0, -1.0, 0]))
    q0 = P((0, 0.6, 1.2))
    t = np.linspace(0, 1, 90)
    sw = np.array([q0 + (B[:, 0] * math.cos(a) + B[:, 1] * math.sin(a)) * r + up * z for a, r, z in zip(2 * math.pi * 3.4 * t, 1.75 * (1 - t) ** 0.8, 0.3 + 6.0 * t)])
    ops += [("add", tb, 0.08) for tb in tube_chunks(sw, np.interp(t, (0, 0.6, 1), (1.0, 0.85, 0.36)), 14, exact=True)]
    ops.append(("add", Cone(q0, q0 + up * 4.6, 1.6, 0.4), 0.2))
    for i, x in enumerate(np.linspace(-1.0, 1.0, 5)):  # crown of splinters
        b = P((1.95 * math.sin(x), 0.35 - 2.0 * math.cos(x), 1.35))
        d = _n(R @ np.array([0.45 * math.sin(x), -0.25, 1.0]))
        nr = R @ _n(np.array([math.sin(x), -math.cos(x), 0.2]))
        ops.append(("add", Blade([b - d * 0.4, b + d * 1.2, b + d * (3.4 if i == 2 else 2.4 + 0.3 * (i % 2))], [0.66, 0.66, 0.3], 0.95, nr - d * (nr @ d)), 0.1))
    ops.append(("add", Tube([P((2.05 * math.sin(a), 0.35 - 2.15 * math.cos(a), 1.2)) for a in np.linspace(-1.5, 1.5, 11)], [0.42] * 11), 0.1))
    cd.stout(ops[-14:])
    # whisk scepter
    n0 = len(det)
    hr = J[("hand", -1)]
    ax = _n((-0.05, -0.05, 1.0))
    fb, fd = fist_ops(hr, ax, (-1.0, 0.3, 0), s=0.86, rh=0.5)
    det += fb + fd
    top = hr + ax * 5.4
    low = hr - ax * ((hr[2] - H - 0.4) / ax[2])
    det += [("add", Cone(low, top, config.r_haft(0.52)), 0.05), ("add", cd.TwistTube([top - ax * 2.6, top - ax * 1.0, top + ax * 0.6], 0.85, n=4, amp=0.16, pitch=3.0), 0.05), ("add", Sphere(low + ax * 0.8, 0.85), 0.05)]
    for k in range(3):
        a = k * math.pi / 3 + 0.2
        o = cd.V(math.cos(a), math.sin(a), 0)
        loop = [top + ax * 0.4 + o * 0.2, top + ax * 2.8 + o * 1.7, top + ax * 5.4 + o * 1.9, top + ax * 7.3, top + ax * 5.4 - o * 1.9, top + ax * 2.8 - o * 1.7, top + ax * 0.4 - o * 0.2]
        lp = catmull(loop, 6)
        det.append(("add", Tube(lp, [rf(0.36)] * len(lp)), 0.06))
    pod = top + ax * 4.0
    det += [("add", Ellipsoid(pod, (1.15, 1.15, 2.2)), 0.05), ("add", Cone(top + ax * 0.3, pod, 0.42), 0.1)]
    det += [("sub", Tube([pod + cd.V(1.1 * math.cos(a) * math.cos(v), 1.1 * math.sin(a) * math.cos(v), 2.15 * math.sin(v)) for v in np.linspace(-1.2, 1.2, 7)], [0.14] * 7), 0.05) for a in np.arange(0 if config.FDM else 8) * math.pi / 4]
    cd.stout(det[n0:])
    # the truffle
    hl = J[("hand", 1)]
    det += open_hand_ops(hl, (0.35, -1.0, 0.1), (0, 0, 1.0), s=0.95)
    tr = hl + cd.V(0.15, -0.5, 1.35)
    det += [("add", cd.sugar(Sphere(tr, 1.3), 3, 0.07), 0.1), ("add", cd.coat(Sphere(tr, 1.32), 0.2, tr[2] + 0.35, drip=0.8, n=6, seed=2, c=(tr[0], tr[1])), 0.03),
            ("add", Tube([tr + cd.V(-0.5, 0, 1.4), tr + cd.V(0.1, 0.1, 1.75), tr + cd.V(0.5, -0.1, 1.5)], [0.34] * 3), 0.05)]
    INFO["crown"] = float(J["crown"][2] - H)
    f = cd.figure_field(ops + det, H, 0.107)
    ground = [cd.frosting(H, R_top, seed)]
    u = config.fdm_pick(1.0, 0.88)  # FDM: the puddles end inside the base top, without a thin lip
    ground += [("add", Ellipsoid((x * u, y * u, H + 0.55), (a * u, b * u, 0.62)), 0.5) for x, y, a, b in ((0, 0.5, 9.4, 9.0), (-6.4, -5.4, 3.6, 2.6), (6.8, 5.4, 3.0, 3.0), (3.0, -8.4, 2.4, 1.8))]
    for x, y, a in ((8.4, -3.8, 15), (-8.8, 3.6, 50)):
        ground += [("add", Box((x, y, H + 1.25), (1.35, 1.35, 0.55), 0.15, rot_matrix(6, 5, a)), 0.05), ("add", Box((x, y, H + 1.85), (0.85, 0.85, 0.3), 0.15, rot_matrix(6, 5, a)), 0.08)]
    for x, y, a in ((-3.4, -9.2, 0.4), (6.0, -7.4, 2.0), (-6.4, 7.6, 1.1)):
        ground += [("add", Ellipsoid((x, y, H + 1.2), (1.25, 0.75, 0.65), rot_matrix(0, 0, math.degrees(a))), 0.08)]
    return cd.assemble(D, seed, [f], ground, 0.113)


def measure_height(m):
    """Crown of the head above the base top (hair excluded)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_bitter_baroness.py",
#  "items": [
#   {"id": "detail:candy_bitter_baroness", "name": "Baroness Bittersweet", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/candy_bitter_baroness.jpg", "hp": 40, "armor_class": 12, "challenge": 6.0, "stat_block": "Mage (SRD 5.1)", "engraved": "HP 40 (Mage)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["chocolate-coated gown", "piped hair", "shard collar"],
#     "gear": ["cocoa pod", "crown", "gown"],
#     "pose": ["offering a truffle, scepter in hand"],
#     "race": ["human"],
#     "role": ["villain"],
#     "theme": ["candy"],
#     "weapons": ["poisoned truffle", "whisk scepter"]}}
#  ]}
# ///
