"""Kobold Sorcerer, Small, 25 mm base: a kobold dragon-blooded spellcaster in a crouch, leaning on a
gnarled staff crowned with a dragon-tooth crystal, its other claw raised with a crackling ball of
sorcerous fire. A ragged hide mantle hangs over its shoulders, and it wears a necklace of bones and
a hide loincloth on a rope belt.

Body, head, scales, claws, crest and tail from the shared kobold kit (`kobold.py`) in the Kobold
(spear) guard pose (`kobold_spear.pose`). Gear in place of the spear:
- Staff: a gnarled, knotted shaft gripped in the right claw (`kobold.wrap_grip`), crowned with three
  curled claw-prongs clasping a long six-sided crystal, with charms hung from cords below.
- Spell: a ball of fire licking up from the raised left claw (`kobold.alert_claw`, `imp._flame_ops`).
- Mantle: a ragged hide cape over the shoulders and back with a fang clasp.
- A bone necklace (`kobold.bone_necklace`) and a loincloth (`kobold.loincloth`).

Earth base.

Generic kobold spellcaster (no SRD statistics).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere
from detailed.canine import _n
from detailed import kobold as K
from detailed import kobold_spear as KS
from detailed.imp import _flame_ops
from detailed.undead import Tube

META = {"name": "Kobold Sorcerer", "diam": 25.0, "size": "S", "height": 18.0, "color": (170, 84, 60)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "humanoid", "role": "caster",
        "weapons": ["staff", "fire"], "gear": ["crystal staff", "mantle", "bone necklace", "rope belt"], "armor": "none",
        "features": ["scales", "claws", "tail", "digitigrade", "horns", "spines", "flames"], "pose": "crouched, staff planted, spell raised"}
HEAD_TOP = None


def build(seed=5454):
    global HEAD_TOP
    P = KS.pose()
    B, T = KS.B, np.array([-2.8, -3.1, 16.5])
    rng = np.random.default_rng(seed)

    def gear(f, ctx):
        Z = ctx["Z"]
        rf = config.r_feature
        K.loincloth(f, ctx["tor"]((0, 0, 0.3))[2], seed, cy=ctx["pc"][1] + 0.1, drop=0.8)
        n0, n1 = ctx["neck0"], ctx["neck1"]
        K.tooth_necklace(f, n0 + (n1 - n0) * 0.12, n1 - n0, (0, -1.0, -0.3), n_teeth=7, seed=seed)
        Bw, Tw = Z(B), Z(T)
        ax = _n(Tw - Bw)
        # gnarled staff
        pts = [Bw + (Tw - Bw) * t + np.array([0.25 * math.sin(t * 9.0), 0.2 * math.cos(t * 7.0), 0]) for t in np.linspace(0, 1, 7)]
        f.add(Tube(pts, [KS.RH] * 7), k=0.05)
        for t in (0.3, 0.62, 0.85):
            f.add(Sphere(Bw + (Tw - Bw) * t, KS.RH * 1.35), k=0.05)  # knots
        # claw-prongs clasping a crystal
        cr0 = Tw + ax * 0.6
        for j in range(3):
            a = 2 * math.pi * j / 3
            d = np.array([math.cos(a), math.sin(a), 0])
            f.add(Tube([Tw, Tw + d * 0.9 + ax * 0.6, cr0 + d * 0.55 + ax * 1.4], [KS.RH, rf(0.3), rf(0.24)]), k=0.05)
        f.add(Cone(cr0 - ax * 0.2, cr0 + ax * 1.5, 0.62, 0.62), k=0.02)  # crystal shaft
        f.add(Cone(cr0 + ax * 1.5, cr0 + ax * 2.6, 0.62, rf(0.22)), k=0.02)  # point
        for sg in (-1, 1):  # hanging charms
            c0 = Tw - ax * 0.4 + np.array([sg * 0.5, -0.2, 0])
            f.add(Cone(c0, c0 - np.array([0, 0, 1.6]), rf(0.2), rf(0.2)), k=0.02)
            f.add(Ellipsoid(c0 - np.array([0, 0, 1.9]), (0.3, 0.3, 0.45)), k=0.02)
        K.wrap_grip(f, Z(KS._grip()), _n(Tw - Bw), KS.OUT, KS.RH, s=0.85, hand=-1)
        # raised claw with a ball of fire
        el, wr = ctx["arms"][1][1], ctx["arms"][1][2]
        fwd = _n(wr - el) + np.array([-0.1, 0, 0.15])
        K.alert_claw(f, wr, fwd, (0.0, -0.2, 1.0), s=config.fdm_pick(1.05, 1.25), curl=0.55, spread=1.3)
        fc = wr + _n(fwd) * 1.6 + np.array([0, 0, 1.0])
        f.apply_ops(_flame_ops(fc, 0.85, rng, Noise3(0.4, seed + 3)))
        # ragged hide mantle over the shoulders and back
        nz = Noise3(0.5, seed + 5)
        sh = ctx["sh"]
        lean = ctx["lean"]
        top = (sh[-1] + sh[1]) / 2 + lean @ np.array([0, 0.3, 0.2])
        for j in range(9):
            a = math.pi * (-0.15 + 1.3 * j / 8)
            d = lean @ np.array([math.cos(a), math.sin(a) * 0.9 + 0.2, 0])
            t0 = top + d * 1.0
            t1 = top + d * 1.7 + lean @ np.array([0, 0.4, -2.4 - rng.uniform(0, 1.2)])
            f.add(Displace(Cone(t0, t1, 0.55, 0.4), lambda X, Y, Z: 0.06 * nz(X, Y, Z), 0.08), k=0.35)
        f.add(Cone(top + lean @ np.array([0, -1.2, 0.0]), top + lean @ np.array([0, -1.5, -0.6]), 0.3, rf(0.2)), k=0.04)  # fang clasp

    m, top = K.build_figure(P, gear, seed)
    HEAD_TOP = top
    return m


def measure_height(m):
    """Crown of the head (horns excluded) above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kobold_sorcerer.py",
#  "items": [
#   {"id": "detail:kobold_sorcerer", "name": "Kobold Sorcerer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kobold_sorcerer.jpg", "hp_note": "Kobold caster", "engraved": "Kobold caster",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "flames", "horns", "scales", "spines", "tail"],
#     "gear": ["bone necklace", "crystal staff", "mantle", "rope belt"],
#     "origin": ["germanic"],
#     "pose": ["crouched, staff planted, spell raised"],
#     "race": ["kobold"],
#     "role": ["caster"],
#     "weapons": ["fire", "staff"]}}
#  ]}
# ///
