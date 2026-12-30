"""Performer Maestro (#1069), Medium, 25 mm base: the star of the season in the great death scene. A tomato came flying
out of the pit; he has it on the point of his rapier and does not miss a syllable.

- Pose: rapier up in the right hand, the left hand on the heart, the chin high, one eyebrow higher.
- Dress: doublet, slashed breeches, stockings, shoes with rosettes, half a cape, a ruff, a flat cap with a plume.
- Base: boards of a stage with three footlights, roses for him, and the tomato that missed.

Statistics: Performer Maestro from the Monster Manual (2024), as listed on aidedd.org (AC 18, HP 110, CR 6); no such
stat block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. The scene is an
original design. Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Performer Maestro", "diam": 25.0, "size": "M", "height": 27.6, "color": (72, 58, 108)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "entertainer",
        "weapons": ["rapier"],
        "gear": ["ruff", "half cape", "doublet", "plumed cap", "roses", "footlights"],
        "armor": "none",
        "features": ["skewered tomato", "pointed beard", "mustache", "raised eyebrow", "hand on the heart"],
        "pose": "rapier raised with a tomato on it, the other hand on the heart"}
INFO = {}


def build():
    return rustmodel.build("performer_maestro", INFO)  # dnd-models/src/models/performer_maestro.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/performer_maestro.py",
#  "items": [
#   {"id": "detail:performer_maestro", "name": "Performer Maestro", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.6, "hp": 110, "armor_class": 18, "challenge": 6.0, "stat_block": "Performer Maestro (Monster Manual 2024)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "psychic"],
#     "environment": ["urban"],
#     "features": ["hand on the heart", "mustache", "pointed beard", "raised eyebrow", "skewered tomato"],
#     "gear": ["doublet", "footlights", "half cape", "plumed cap", "roses", "ruff"],
#     "pose": ["rapier raised with a tomato on it, the other hand on the heart"],
#     "race": ["human"],
#     "role": ["entertainer"],
#     "weapons": ["rapier"]}}
#  ]}
# ///
