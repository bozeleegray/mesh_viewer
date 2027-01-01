"""Shrieker, Medium, 25 mm base: a giant cave fungus, a squat, swollen stalk crowned by a broad,
lumpy cap. Its pale stem is split by a ragged vertical mouth-slit that gapes as it shrieks, sound
rings rippling out across the cave floor. It is ringed by a cluster of lesser toadstools and puffballs.

Detail pass:
- Cap: thrown back off the mouth so the gills show, with an irregular, wavy rim and an inrolled lip that is
  part of the flesh (it was a dome sitting on a plain torus). True hollow underneath with radial gills, every
  other one short. Torn, flattened scabs in rings over the crown: the old warts were probed downward from
  above the cap, and `Field.surface_point` returns the last exit along a ray, so they ended up underneath.
- Stalk: a bowed stem with sinuous fibres, a swollen foot and root cords gripping the rock; a torn veil skirt.
- Mouth: a ragged gash with rolled lips of varying thickness, a ribbed throat and strands of flesh across it.
- Base: the shriek's ripples are three tapering arcs thrown forward of the mouth; bent-stemmed toadstools and
  pored puffballs stand wholly inside the plate (the old ones were sliced flat at its edge); a victim's skull.

Engraved HP 13 (SRD 5.1 Shrieker).

Conventions: millimetres, Z up, its mouth faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shrieker", "diam": 25.0, "size": "M", "height": 17.0, "color": (196, 170, 150)}
TAGS = {"category": "monster", "race": "shrieker", "creature_type": "plant", "role": "alarm",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "mouth slit", "toadstools", "skull"], "pose": "shrieking"}
INFO = {}


def build():
    return rustmodel.build("shrieker", INFO)  # dnd-models/src/models/shrieker.rs


def measure_height(m):
    """Top of the cap above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shrieker.py",
#  "items": [
#   {"id": "detail:shrieker", "name": "Shrieker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "hp": 13, "armor_class": 5, "challenge": 0.0, "stat_block": "Shrieker (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "forest", "swamp", "underdark"],
#     "features": ["fungus", "gills", "mouth slit", "mushroom cap", "skull", "toadstools"],
#     "pose": ["shrieking"],
#     "race": ["shrieker"],
#     "role": ["alarm"],
#     "theme": ["mushroom"]}}
#  ]}
# ///
