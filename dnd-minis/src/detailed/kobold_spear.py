"""Kobold (spear) (#54), Small, 25 mm base: a kobold on guard in a crouch, knees bent over its digitigrade
feet and torso pitched forward, counterbalanced by its tail lying along the base; head up on a short
S-curved neck and turned a little to its left. The right hand grips a forged spear planted upright beside
it (leaf blade with a midrib, socket, rawhide lashing, a crooked shaft with grain and knots, a bone
fetish); the left claw is raised in front of the chest, fingers splayed and hooked. A necklace of fangs,
a ragged hide loincloth on a rope belt and a hide wrap on the spear arm. Body, head, scales, claws and
tail from the shared kobold kit (`kobold.py`). Earth base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailed.canine import _n
from detailed import kobold as K

META = {"name": "Kobold (spear)", "diam": 25.0, "size": "S", "height": 18.0, "color": (150, 96, 70)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["spear"], "gear": ["necklace", "rope belt", "bone fetish"], "armor": "none",
        "features": ["loincloth", "scales", "claws", "tail", "digitigrade", "horns", "spines"], "pose": "guard stance"}
HEAD_TOP = None

B = np.array([-3.1, -2.3, 0.3])  # spear butt (z above the base top)
T = np.array([-2.8, -3.1, 19.0])  # mouth of the iron socket
GRIP_Z = 8.9
OUT = _n((-1.0, 0.35, 0.0))  # back of the right hand
RH = config.r_haft(0.42)


def _grip():
    t = (GRIP_Z - B[2]) / (T[2] - B[2])
    return B + (T - B) * t


def pose():
    g = _grip()
    el_r = np.array([-2.75, -0.6, 7.9])
    wr_r = g + OUT * (RH + 0.5) + _n(el_r - g) * 0.75
    return {
        "pelvis": (0, 0.3, 6.4), "lean": 34.0, "scale": 1.12, "torso_len": 1.17,
        "head": (0, -4.25, 13.95), "head_rot": (4.0, 0.0, 12.0),
        "legs": {1: [(1.1, 0.45, 6.15), (1.7, -2.0, 4.1), (1.65, 0.5, 1.85), (1.75, -0.85, 0.45)],
                 -1: [(-1.1, 0.45, 6.15), (-1.7, -1.6, 3.95), (-1.75, 1.3, 1.95), (-1.85, 0.0, 0.45)]},
        "feet_fwd": {1: (0.2, -1.0, 0), -1: (-0.25, -1.0, 0)},
        "arms": {-1: (el_r, wr_r), 1: ((2.85, -1.0, 8.1), (2.7, -3.1, 9.5))},
        "tail": [(0.1, 3.0, 4.6), (0.6, 4.6, 2.0), (1.5, 5.9, 0.95), (3.0, 6.8, 0.7), (4.7, 6.6, 0.55), (6.0, 5.5, 0.45)],
        "z_top": 24.5, "base": "earth",
    }


def build(seed=54):
    global HEAD_TOP
    P = pose()

    def gear(f, ctx):
        Z = ctx["Z"]
        K.loincloth(f, ctx["tor"]((0, 0, 0.3))[2], seed, cy=ctx["pc"][1] + 0.1, drop=0.7)
        n0, n1 = ctx["neck0"], ctx["neck1"]
        K.tooth_necklace(f, n0 + (n1 - n0) * 0.12, n1 - n0, (0, -1.0, -0.3), seed=seed)
        Bw, Tw = Z(B), Z(T)
        K.forged_spear(f, Bw, Tw, seed)
        K.wrap_grip(f, Z(_grip()), _n(Tw - Bw), OUT, RH, s=0.85, hand=-1)
        el, wr = ctx["arms"][1][1], ctx["arms"][1][2]
        K.alert_claw(f, wr, _n(wr - el) + np.array([-0.1, 0, 0.15]), (0.3, -0.2, -1.0), s=config.fdm_pick(1.05, 1.25), curl=0.6, spread=1.3)
        for sx in (-1,):  # hide wrap on the spear arm
            e0, e1 = ctx["arms"][sx][1], ctx["arms"][sx][2]
            ax = _n(e1 - e0)
            u = _n(np.cross(ax, (0.2, 0.3, 1.0)))
            v = np.cross(ax, u)
            c0 = e0 + (e1 - e0) * 0.55
            rg = K.rays_points(f, [(c0, np.cos(a) * u + np.sin(a) * v) for a in np.radians(np.arange(0, 360, 30))], t_max=1.2)
            K.strap(f, rg, 0.5, 0.22, closed=True)

    m, top = K.build_figure(P, gear, seed)
    HEAD_TOP = top
    return m


def measure_height(m):
    """Crown of the head (horns excluded) above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kobold_spear.py",
#  "items": [
#   {"id": "detail:kobold_spear", "name": "Kobold (spear)", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kobold_spear.jpg", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Kobold (SRD 5.1)", "engraved": "HP 5 (Kobold)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail"],
#     "gear": ["bone fetish", "necklace", "rope belt"],
#     "origin": ["germanic"],
#     "pose": ["guard stance"],
#     "race": ["kobold"],
#     "role": ["warrior"],
#     "weapons": ["spear"]}}
#  ]}
# ///
