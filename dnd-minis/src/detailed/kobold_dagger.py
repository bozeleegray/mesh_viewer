"""Kobold (dagger) (#55), Small, 25 mm base: a kobold in a crouched lunge, left foot driven forward and the
right leg pushing off behind, body low and leaning in, a crude notched dagger thrust forward and up in the
right hand and a second held reversed, tip down, in the left. Ragged loincloth on a rope belt and a
cross-body strap with a sheath at the hip. Digitigrade legs with clawed toes and dewclaws, and a long tail
stretched back for balance with its tip on the base. Head, scales, claws and tail from the shared kobold
kit (`kobold.py`). Earth base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailed.canine import _n
from detailed import kobold as K

META = {"name": "Kobold (dagger)", "diam": 25.0, "size": "S", "height": 18.0, "color": (128, 104, 78)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["dagger"], "gear": ["rope belt", "sheath"], "armor": "none", "features": ["loincloth", "scales",
        "claws", "tail", "digitigrade", "horns", "spines"], "pose": "lunging"}
HEAD_TOP = None

RH = config.r_haft(0.4)
HANDS = {-1: (np.array([-2.1, -4.3, 11.6]), _n((0.15, -1.0, 0.55)), _n((-1.0, 0.0, 0.3)), np.array([-2.9, -1.7, 9.7])),
         1: (np.array([2.45, -2.9, 7.7]), _n((0.15, 0.25, -1.0)), _n((1.0, -0.3, 0.1)), np.array([2.85, -0.7, 8.7]))}


def pose():
    arms = {}
    for sx, (c, ax, out, el) in HANDS.items():
        o = _n(out - ax * (out @ ax))
        arms[sx] = (el, c + o * (RH + 0.5) + _n(el - c) * 0.75)
    return {
        "pelvis": (0, 0.45, 7.1), "lean": 35.0, "scale": 1.12, "torso_len": 1.17,
        "head": (0, -4.65, 14.25), "head_rot": (0.0, 0.0, -10.0),
        "legs": {1: [(1.1, 0.45, 6.8), (1.65, -2.6, 4.6), (1.6, -1.15, 2.05), (1.7, -2.55, 0.45)],
                 -1: [(-1.1, 0.5, 6.8), (-1.55, 0.95, 4.2), (-1.65, 3.6, 2.25), (-1.75, 2.95, 0.45)]},
        "feet_fwd": {1: (0.1, -1.0, 0), -1: (-0.3, -1.0, 0)},
        "arms": arms,
        "tail": [(0, 2.7, 5.7), (0.1, 4.7, 3.7), (-0.7, 6.4, 1.5), (-1.8, 7.5, 0.5), (-3.3, 7.7, 0.45)],
        "z_top": 22.0, "base": "earth",
    }


def build(seed=55):
    global HEAD_TOP
    P = pose()

    def gear(f, ctx):
        Z = ctx["Z"]
        K.loincloth(f, ctx["tor"]((0, 0, 0.3))[2], seed, cy=ctx["pc"][1] + 0.1, drop=0.7)
        tor = ctx["tor"]
        # cross-body strap from the right shoulder to the left hip, with a sheath
        a0, a1 = tor((-1.4, -0.4, 3.9)), tor((1.2, -0.6, 0.9))
        b0, b1 = tor((-1.3, 0.8, 3.9)), tor((1.1, 1.1, 0.9))
        rays = [(a0 + (a1 - a0) * t + np.array([0, 1.2, 0]), (0, -1.0, 0.2)) for t in np.linspace(0, 1, 8)]
        rays += [(b0 + (b1 - b0) * t + np.array([0, -1.2, 0]), (0, 1.0, 0.2)) for t in np.linspace(0, 1, 8)][::-1]
        K.strap(f, K.rays_points(f, rays, t_max=4.0), 0.6, 0.25)
        sc = f.surface_point(tor((0.6, 0.2, 0.4)), (1.0, -0.2, -0.1), t_max=4.0)
        if sc is not None:  # empty sheath at the left hip
            d = _n((0.2, 0.6, -1.0))
            K.tube(f, [sc + np.array([0.35, 0, 0.2]), sc + np.array([0.35, 0, 0.2]) + d * 2.4], config.fdm_pick([0.42, 0.3], [0.62, 0.52]), k=0.08)
            f.add(K.Sphere(sc + np.array([0.35, 0, 0.2]) + d * 2.4, config.fdm_pick(0.33, 0.55)), k=0.05)
        for sx, (c, ax, out, el) in HANDS.items():
            cw = Z(c)
            flat = np.cross(ax, (0, 0, 1.0)) if abs(ax[2]) < 0.9 else np.array([1.0, 0, 0])
            K.crude_dagger(f, cw, ax, flat, blade=3.0 if sx < 0 else 2.6, seed=seed + sx)
            K.wrap_grip(f, cw, ax, out, RH, s=0.9, hand=sx)
        for sx in (-1, 1):  # hide wrist wraps
            e0, e1 = ctx["arms"][sx][1], ctx["arms"][sx][2]
            axv = _n(e1 - e0)
            u = _n(np.cross(axv, (0.2, 0.3, 1.0)))
            v = np.cross(axv, u)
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
# {"path": "dnd-minis/src/detailed/kobold_dagger.py",
#  "items": [
#   {"id": "detail:kobold_dagger", "name": "Kobold (dagger)", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kobold_dagger.jpg", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Kobold (SRD 5.1)", "engraved": "HP 5 (Kobold)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail"],
#     "gear": ["rope belt", "sheath"],
#     "origin": ["germanic"],
#     "pose": ["lunging"],
#     "race": ["kobold"],
#     "role": ["warrior"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
