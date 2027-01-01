"""Human Druid (#46), Medium, 25 mm base: a calm, weathered druid standing weight-on-one-leg, a gnarled
staff in his right hand (the head splits into four roots clutching a crystal), a seedling growing from
his open left palm, and a raven perched on his left shoulder.

Head: a weathered face of about forty (cheekbones, straight nose, crow's feet, brow tufts), a short
trimmed beard of strand tubes along the jaw; swept-back hair with two braids hanging from behind the
ears over the collarbones (alternating lobes, wooden and bone beads, tassels) and a third down the back.
Robe: homespun, ending mid-shin with an uneven hem and a split up the left front; bare shins and feet.
Rope belt with a knot and frayed ends, a leather pouch and an herb bundle on the left hip. A short mantle
over the shoulders, hood down and rolled on the back, covered in overlapping leaves in four rows with
feathers along the bottom row, fastened at the throat by a wooden toggle. Earth base.

Realism pass: torso extras (trapezius, neck), muscled arms, legs and a naturalistic head with ears from the
bandit kit (detailed/bandit_kit.py), as on the Human Monk; the old nose, cheekbone and eye edits are dropped.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""

import numpy as np

from detailkit import rustmodel

META = {"name": "Human Druid", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 128, 108)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "druid", "weapons": ["staff"],
        "gear": ["crystal", "seedling", "raven", "pouch", "herb bundle", "rope"], "armor": "none",
        "features": ["beard", "braids", "robe", "barefoot"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("human_druid", INFO)  # dnd-models/src/models/human_druid.rs


# used by other figures
UP = np.array([0.0, 0.0, 1.0])


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/druid.py",
#  "items": [
#   {"id": "detail:human_druid", "name": "Human Druid", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["barefoot", "beard", "braids", "robe"],
#     "gear": ["crystal", "herb bundle", "pouch", "raven", "rope", "seedling"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["druid"],
#     "weapons": ["staff"]}}
#  ]}
# ///
