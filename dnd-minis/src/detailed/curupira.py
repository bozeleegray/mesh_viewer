"""Curupira, Small, 25 mm base: the forest spirit of Tupi-Guarani (Brazilian, Latin American) folklore, a
guardian of the forests who punishes humans for overcutting by making them lose their way. It is a
short-statured man with his feet turned backwards, so that his tracks lead the other way; he is shaggy,
with long body hair, enormous ears and teeth said to be blue or green, and the red-haired image has
become fixed. He is fond of tobacco and cachaça, which hunters leave as offerings. Here he strides out
of the forest past a woodcutter's stump, his feet pointing behind him.

Body on the human kit through `myth_kit.figure_build`, short and stocky, a little hunched, with a big head.
- Feet: bare (`folk.bare_foot_ops`) and turned backwards, heels to the front, under forward-bending knees.
- Hair: a long, shaggy mane (`folk.hair_clumps`) over the head and shoulders, and long body hair:
  directional locks (`bugbear.LockFur` through `canine.fur_pass`) hanging down the torso, arms and legs,
  the face, hands and feet left smooth.
- Head: enormous ears standing out from the mane, cupped; a broad nose, and a wide grin open on a row
  of teeth (to paint blue or green).
- Hands: open (`human.open_hand_ops`); the right raised and beckoning, the left held out low.

Base (earth): the forest floor, with a felled tree's stump and the woodcutter's axe left in it, the
offerings on the stump (a coil of rope tobacco and a bottle of cachaça), and his backward footprints
behind him, toes pointing the way he came.

FDM: the whole figure grows 0.12 mm, with thicker hair locks, ears and axe haft and shallower body fur.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import _n, fur_pass
from detailed.folk import Torus, bare_foot_ops, hair_clumps
from detailed.human import head_ops, open_hand_ops
from detailed.myth_kit import figure_build
from detailed.undead import Tube

META = {"name": "Curupira", "diam": 25.0, "size": "S", "height": 17.0, "color": (150, 92, 62)}
TAGS = {"category": "monster", "race": "curupira", "creature_type": "fey", "role": "forest guardian",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["backward feet", "shaggy hair", "red hair", "enormous ears", "teeth", "stump", "axe", "tobacco",
                     "footprints"],
        "pose": "striding, hand raised, beckoning"}
HEAD_TOP = None


def pose(Z):
    return {"scale": 0.74, "pelvis": (0.0, 0.8, Z(10.8)), "pelvis_rot": (6, 0, 4), "chest_rot": (10, 0, -6),
            "head_rot": (-8, 0, 8), "span_mul": 1.05, "head_scale": 1.28, "arm_mul": 1.05, "leg_mul": 0.92,
            "ankle": {-1: (-1.7, -1.4, Z(1.8)), 1: (1.7, 2.4, Z(1.8))},
            "toe": {-1: (-0.15, 1.0, 0.0), 1: (0.15, 1.0, 0.0)},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-4.0, -2.6, Z(15.6)), 1: (4.2, -1.8, Z(8.6))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.6, -0.2)}}


def head(J):
    """Cranium and face from the human kit with a wide, open grin; the ears and mane come later."""
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.05)
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    hb.append(("add", Ellipsoid(P((0, -2.3, -0.65)), np.array([0.55, 0.4, 0.42]) * hs, Rh), 0.2))  # broad nose
    hd.append(("sub", Ellipsoid(P((0, -2.1, -1.55)), np.array([0.85, 0.5, 0.3]) * hs, Rh), 0.08))  # the grin
    for i in range(7):  # a row of teeth in the upper jaw
        x = -0.6 + 0.2 * i
        hd.append(("add", Sphere(P((x, -2.25 + 0.25 * x * x, -1.42)), rf(0.16 * hs)), 0.03))
    return hb, hd, P, P((0, 0.2, 2.35))


def bare_feet_backward(J, ground):
    body, det = [], []
    for sx in (-1, 1):
        fb, fd = bare_foot_ops(J[("ankle", sx)], J[("toe", sx)], ground, s=1.05)
        body += fb
        det += fd
    return body, det


def shaggy(seed):
    def apply(f, J, P):
        s, hs = J["s"], J["hs"]
        caps_t = [(J["pelvis"], J["neck"], 3.4 * s)]
        caps_a = [(J[("sh", sx)], J[("wrist", sx)], 1.4 * s) for sx in (-1, 1)]
        caps_l = [(J[("hip", sx)], J[("ankle", sx)], 1.8 * s) for sx in (-1, 1)]
        regions = [LockFur(caps_t, (0, 0.15, -1.0), 0.5, 1.4, config.fdm_pick(0.2, 0.17), seed),
                   LockFur(caps_a, (0, 0.1, -1.0), 0.42, 1.1, config.fdm_pick(0.16, 0.14), seed + 1),
                   LockFur(caps_l, (0, 0.05, -1.0), 0.45, 1.2, config.fdm_pick(0.18, 0.15), seed + 2)]
        default = LockFur([], (0, 0.1, -1.0), 0.45, 1.2, config.fdm_pick(0.14, 0.12), seed + 3)
        quiet = [(J["head"], P((0, -2.4, -1.0)), 2.3 * hs)]
        quiet += [(J[("wrist", sx)], J[("hand", sx)] + (J[("hand", sx)] - J[("wrist", sx)]) * 1.5, 1.1) for sx in (-1, 1)]
        quiet += [(J[("ankle", sx)] - np.array([0, 0, 1.0]), J[("ankle", sx)] + J[("toe", sx)] * 2.6 - np.array([0, 0, 1.2]), 1.3)
                  for sx in (-1, 1)]
        fur_pass(f, regions, default, quiet=quiet, band=0.6)
    return apply


def mane_ears_hands(seed):
    def apply(f, J, P):
        hs, Rh, s = J["hs"], J["Rh"], J["s"]
        rng = np.random.default_rng(seed)
        for op, q, k in hair_clumps(P, hs, rng, n=72, whorl=(0.0, 0.9, 2.2), fringe=False, length=(2.2, 3.4), r0=config.fdm_pick(0.52, 0.62), lift=0.55):
            f.apply(q, op, k)
        for j in range(9):  # the mane falls over the shoulders and down the back
            a = math.radians(-50 + 100 * j / 8)
            root = P((1.9 * math.sin(a), 0.6 + 1.4 * math.cos(a), -0.6))
            end = root + Rh @ np.array([0.7 * math.sin(a), 0.9 + 0.4 * math.cos(a), -3.6 - rng.uniform(0, 1.0)]) * hs
            f.add(Tube([root, (root + end) / 2 + Rh @ np.array([0, 0.4, 0]) * hs, end],
                       [config.fdm_pick(0.48, 0.62), config.fdm_pick(0.42, 0.58), config.fdm_pick(0.34, 0.54)]), k=0.2)
        for sx in (-1, 1):  # enormous ears, standing out of the mane, cupped forward
            ec = P((sx * 3.05, 0.1, -0.05))
            Re = Rh @ rot_matrix(0, 0, -sx * 32)
            f.add(Ellipsoid(ec, np.array([config.fdm_pick(0.55, 0.68), 1.35, 1.85]) * hs, Re), k=0.25)
            f.add(Cone(P((sx * 1.2, 0.2, -0.3)), ec, 0.6 * hs, 0.5 * hs), k=0.25)
            f.sub(Ellipsoid(ec + Re @ np.array([0, -0.62, 0.1]) * hs, np.array([0.28, 0.85, 1.25]) * hs, Re), k=0.15)  # cup
            f.add(Torus(ec + Re @ np.array([0, -0.1, 0.0]) * hs, Re @ np.array([1.0, 0, 0]), 1.3 * hs,
                        config.fdm_pick(0.3, 0.55)), k=0.1)  # rolled rim
        hc = {sx: J[("wrist", sx)] + _n(J[("hand", sx)] - J[("wrist", sx)]) * 0.5 * s for sx in (-1, 1)}
        for op, q, k in open_hand_ops(hc[-1] + np.array([0, 0, 0.35]), (0.1, -0.3, 1.0), (0.2, -1.0, 0.1), s=s * 1.05, spread=1.2):
            f.apply(q, op, k)  # beckoning
        for op, q, k in open_hand_ops(hc[1], (0.25, -0.6, -0.8), (-0.5, -0.2, -0.8), s=s * 1.05, spread=1.4):
            f.apply(q, op, k)
    return apply


def fdm_grow(f, J, P):
    f.d -= config.fdm_pick(0.0, 0.12)  # FDM: the whole figure grows 0.12 mm (hair, ears, fingers)


def ground(H, rng):
    """The felled stump with the axe in it and the offerings on top."""
    rf = config.r_feature
    ops = []
    sc = np.array([-6.4, 6.0, H])
    ops.append(("add", Cone(sc - np.array([0, 0, 0.4]), sc + np.array([0, 0, 4.6]), 2.8, 2.5), 0.2))  # stump
    for j in range(6):  # roots spreading into the ground
        a = 2 * math.pi * j / 6 + 0.3
        d = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", Cone(sc + d * 2.2 + np.array([0, 0, 1.0]), sc + d * 4.4 + np.array([0, 0, -0.1]), 0.9, 0.5), 0.4))
    for j in range(14):  # bark ridges
        a = 2 * math.pi * j / 14
        d = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", Cone(sc + d * 2.75 + np.array([0, 0, 0.0]), sc + d * 2.5 + np.array([0, 0, 4.4]), rf(0.32), rf(0.32)), 0.2))
    top = sc + np.array([0, 0, 3.8])
    ops.append(("sub", Box(top + np.array([0, 0, 3.0]), (5.0, 5.0, 3.0), 0.0), 0.12))  # the flat saw cut
    for r_ in (0.9, 1.6, 2.2):  # growth rings on the cut face
        ops.append(("sub", Torus(top + np.array([0, 0, 0.05]), (0, 0, 1.0), r_, 0.1), 0.03))
    # the axe, bitten into the cut face, haft slanting up and out
    ab = top + np.array([0.9, -1.0, 0.1])
    ad = _n((-0.4, 0.45, 0.8))
    ops.append(("add", Box(ab + np.array([0, 0, 0.2]), (1.25, 0.32, 0.9), 0.12, rot_matrix(0, 0, -45)), 0.05))  # head, half buried
    ops.append(("add", Cone(ab + np.array([0, 0, 0.6]), ab + ad * 5.6, config.fdm_pick(0.45, 0.62), config.fdm_pick(0.42, 0.6)), 0.08))  # haft
    # offerings: a coil of rope tobacco and a bottle of cachaça
    tc = top + np.array([-1.1, 0.6, 0.45])
    pts = [tc + np.array([0.9 * math.cos(t) * (1 - 0.06 * t), 0.9 * math.sin(t) * (1 - 0.06 * t), 0.36 * t / (2 * math.pi)])
           for t in np.linspace(0, 4 * math.pi, 26)]
    ops.append(("add", Tube(pts, [rf(0.36)] * len(pts)), 0.08))
    bc = top + np.array([0.6, 1.3, 0.0])
    ops += [("add", Cone(bc, bc + np.array([0, 0, 2.2]), 0.7, 0.7), 0.1),  # bottle
            ("add", Cone(bc + np.array([0, 0, 2.2]), bc + np.array([0, 0, 2.9]), 0.7, 0.32), 0.15),
            ("add", Cone(bc + np.array([0, 0, 2.9]), bc + np.array([0, 0, 3.7]), rf(0.32), rf(0.32)), 0.03),
            ("add", Cone(bc + np.array([0, 0, 3.7]), bc + np.array([0, 0, 4.1]), rf(0.36), rf(0.34)), 0.03)]  # cork
    for (x, y, a) in ((7.0, -6.0, 30), (8.2, 3.4, -20), (-8.6, -4.0, 70), (3.0, -9.4, 10)):  # fallen leaves
        ops.append(("add", Ellipsoid((x, y, H + 0.15), (0.95, 0.45, config.fdm_pick(0.2, 0.3)), rot_matrix(0, 0, a)), 0.05))
    return ops


def footprints(base, H, seed):
    """Backward footprints behind him: heel toward the front, toes pointing back the way he came."""
    from detailkit.sdf import field_from_ops
    cut = []
    for (x, y, a) in ((2.0, 6.8, 6), (-0.6, 9.6, -4), (2.2, 11.4, 8)):
        R = rot_matrix(0, 0, a)
        c = np.array([x, y, H + 0.12])
        cut.append(("add", Ellipsoid(c + np.array([0, 0, 0.05]), (0.7, 1.3, 0.24), R), 0.2))  # sole
        cut.append(("add", Ellipsoid(c + R @ np.array([0, -1.35, 0.05]), (0.6, 0.55, 0.24), R), 0.2))  # heel (front)
        for i in range(5):  # toes (behind)
            q = c + R @ np.array([-0.5 + 0.25 * i, 1.55 - 0.08 * abs(i - 1), 0])
            cut.append(("add", Ellipsoid(q + np.array([0, 0, 0.08]), (0.24, 0.26, 0.2) if i else (0.3, 0.32, 0.22)), 0.06))
    f = field_from_ops(cut, config.vox(0.06), pad=0.4)
    return base - f.to_manifold()


def build(seed=1560):
    global HEAD_TOP
    H = base_dims(25.0)[1]
    import detailed.myth_kit as mk
    old_tb = mk.textured_base

    def tb(D, style, seed=0):
        b, x = old_tb(D, style, seed=seed)
        return footprints(b, H, seed), x

    mk.textured_base = tb
    try:
        m, HEAD_TOP, _ = figure_build(pose(lambda z: H + z), head, seed, feet=bare_feet_backward,
                                      extras=[shaggy(seed), mane_ears_hands(seed), fdm_grow], ground_ops=ground, base_style="earth",
                                      skin=(0.03, 1.6), z_top=26.0, h=0.08, arm_sleeve=0.95, leg_trouser=1.0)
    finally:
        mk.textured_base = old_tb
    return m


def measure_height(m):
    """Top of the skull above the base top (mane and ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/curupira.py",
#  "items": [
#   {"id": "detail:curupira", "name": "Curupira", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/curupira.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "jungle"],
#     "features": ["axe", "backward feet", "enormous ears", "footprints", "red hair", "shaggy hair", "stump", "teeth", "tobacco"],
#     "origin": ["latin american"],
#     "pose": ["striding, hand raised, beckoning"],
#     "race": ["curupira"],
#     "role": ["forest guardian"]}}
#  ]}
# ///
