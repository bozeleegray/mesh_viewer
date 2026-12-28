"""Satyr, Medium, 25 mm base: a goat-legged fey reveller caught mid-dance on a forest floor, its left
hoof up on a mossy tree stump, playing a set of panpipes held to its lips in both hands.

Body: a lean, bare human torso (pectorals, collarbones, a shallow abdomen with a navel, deltoids,
shoulder blades) leaning back a little and turned to its left, on goat legs: heavy furred haunches, a
forward knee, a slim shank back to a high hock, a long cannon bone, a fetlock with two dewclaws behind
it, a short pastern and a cloven hoof (two toes with a cleft between them, a coronet band). The fur is
shaggy goat hair in overlapping locks lying downward (`bugbear.StrandFur`), longest over the haunches,
shorter down the shank, with a ragged fringe of hanging tufts round the waist where the hair meets the
skin and feathering over each fetlock. A short goat tail flicks up behind.

Head: tilted back a little into the tune, cheeks full; a human face (brow, straight nose, eyes, lips on
the pipes) under a mop of curls, a pointed goatee, goat ears standing out sideways with hollowed
fronts, and two goat horns rising from the forehead and sweeping up and back, ridged with growth rings
and curving a little outward at the tips. An ivy wreath sits in the curls between the horns.

Gear: panpipes (seven reed tubes stepping down in length, a growth node on each, bound by two cord bands)
held at the lower lip, the hands cupping either end of the row; a leather baldric from the right
shoulder to the left hip carrying a shortsword in its scabbard behind the left hip; a cord belt over the
waist fringe with a wineskin (stoppered neck, a tie) at the right hip.

Base: forest earth; a sawn tree stump (bark ridges, growth rings on the top, two roots running into the
ground, a moss cushion) under the raised hoof, a cluster of three toadstools, a fallen oak leaf, an
acorn and pebbles. Engraved HP 31 (SRD 5.1 Satyr).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid
from detailed.biped import lerp
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.kobold import catmull

META = {"name": "Satyr", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "satyr", "creature_type": "fey", "role": "reveller",
        "weapons": ["shortsword"], "gear": ["panpipes", "baldric", "scabbard", "wineskin", "ivy wreath",
                                             "tree stump", "toadstools", "acorn"],
        "armor": "none", "features": ["horns", "goat legs", "hooves", "fur", "tail", "goatee", "curly hair",
                                      "pointed ears", "musical instrument"],
        "pose": "dancing, playing panpipes"}
INFO = {}


def _hoof_ops(top, bottom, fwd):
    """Cloven hoof from the pastern end `top` to the sole centre `bottom`: a coronet band, two toes
    (half-ellipsoids tilted forward) and a cleft between them. Returns (add ops, cut ops)."""
    top, bottom = np.asarray(top, float), np.asarray(bottom, float)
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1))
    up = np.array([0, 0, 1.0])
    ops = [("add", Cone(top + up * 0.2, bottom + up * 0.55 + fw * 0.15, 0.72, 0.8), 0.25),
           ("add", Cone(top - up * 0.05, top + up * 0.3, 0.86), 0.12)]  # coronet band
    for s in (-1, 1):
        c = bottom + sd * s * 0.43 + fw * 0.35 + up * 0.55
        M = _basis(up * 0.55 + fw * 0.85, sd * s)
        ops.append(("add", Ellipsoid(c, (0.5, 0.46, 0.95), M), 0.18))  # toe, sloping to the front
    cut = [("sub", Box(bottom + fw * 0.95 + up * 0.55, (config.fdm_pick(0.08, 0.17), 0.8, 0.75), 0.04,
                       _basis(up, fw)), 0.04)]  # cleft between the toes
    return ops, cut


def _horn(f, P, sx, s=1.0):
    """Goat horn from the forehead, sweeping up and back and turning outward at the tip; growth rings."""
    pts = catmull([P((sx * 0.72, -1.25, 1.55)), P((sx * 0.95, -0.85, 2.75)), P((sx * 1.25, 0.35, 3.55)),
                   P((sx * 1.6, 1.85, 3.55)), P((sx * 2.0, 2.95, 2.85)), P((sx * 2.4, 3.45, 2.1))], 5)
    u = np.linspace(0, 1, len(pts))
    rs = [max(0.68 * s * (1 - t) ** 0.6, config.fdm_pick(0.33, 0.5)) for t in u]
    rs[-1] = config.fdm_pick(0.26, 0.5)
    for i in range(len(pts) - 1):
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k=0.25 if i == 0 else 0.05)
    rings = config.fdm_pick((0.1, 0.17, 0.24, 0.31, 0.39, 0.47, 0.56, 0.66), (0.15, 0.35, 0.55))
    for t in rings:
        i = int(t * (len(pts) - 1))
        tg = _n(pts[i + 1] - pts[i])
        w = config.fdm_pick(0.06, 0.13)
        f.add(Cone(pts[i] - tg * w, pts[i] + tg * w, rs[i] + config.fdm_pick(0.07, 0.08)), k=0.03)
    return pts


def _leaf(f, base, tip, face, r=0.55, t=None, veins=True):
    """Small pointed leaf from base to tip, its flat face toward `face`."""
    base, tip = np.asarray(base, float), np.asarray(tip, float)
    t = config.fdm_pick(0.78, 1.0) if t is None else t
    ax = _n(tip - base)
    side = np.cross(_n(face), ax)
    f.add(FlatCone(base, tip, r, _tip(0.08), t, side, rr=0.12), k=0.06)
    f.add(FlatCone(base, lerp(base, tip, 0.55), r * 0.4, r * 0.85, t, side, rr=0.12), k=0.15)  # broad lobe
    if veins and not config.FDM:
        f.sub(Cone(base + _n(face) * t * 0.5, lerp(base, tip, 0.85) + _n(face) * t * 0.5, 0.05), k=0.02)


def build():
    return rustmodel.build("satyr", INFO)  # dnd-models/src/models/satyr.rs


def measure_height(m):
    """Top of the horns or head above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satyr.py",
#  "items": [
#   {"id": "detail:satyr", "name": "Satyr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "hp": 31, "armor_class": 14, "challenge": 0.5, "stat_block": "Satyr (SRD 5.1)", "engraved": "HP 31",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "hills", "jungle"],
#     "features": ["curly hair", "fur", "goat legs", "goatee", "hooves", "horns", "musical instrument", "pointed ears", "tail"],
#     "gear": ["acorn", "baldric", "ivy wreath", "panpipes", "scabbard", "toadstools", "tree stump", "wineskin"],
#     "origin": ["greek", "roman"],
#     "pose": ["dancing, playing panpipes"],
#     "race": ["satyr"],
#     "role": ["reveller"],
#     "weapons": ["shortsword"]}}
#  ]}
# ///
