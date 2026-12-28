"""Bulette, Large, 50 mm base: the "land shark" breaching through a halfling's kitchen garden.

Detail pass, sculpted from scratch:
- Pose: the forequarters burst up out of the ground at a slant, one forefoot planted in the vegetable bed, the other
  reared with its digging claws spread, the jaws thrown wide. The farmer stands inside them, one foot against the
  front teeth, his pitchfork jammed upright between tongue and palate.
- Shell: rows of overlapping shingled scutes with keeled crowns, chipped edges and staggered seams; larger plates on the
  skull and lower jaw, plated forelegs with elbow spurs, folded hide on throat and belly.
- Crest: a raised fan of overlapping plates behind the head.
- Head: hooked beak, brow plates over small slit-pupilled eyes, nostrils, ribbed palate, tongue, uneven triangular teeth.
- Base: tilled furrows broken by a rim of heaved earth and upturned slabs of turf, cabbages, pumpkins (one of them beside
  the forefoot), pulled carrots, a trampled picket fence, the farmer's straw hat, and a hen making off.
In FDM the teeth, fork, pickets and fingers are thicker and the fine relief is left out.

Engraved HP 94 (SRD 5.1 Bulette).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Bulette", "diam": 50.0, "size": "L", "height": 27.1, "color": (156, 142, 118)}
TAGS = {"category": "monster", "race": "bulette", "creature_type": "monstrosity", "role": "burrowing predator",
        "weapons": ["bite", "claws"], "gear": ["pitchfork", "vegetable garden"], "armor": "none",
        "features": ["armour plates", "dorsal crest", "gaping jaws", "digging claws", "erupting from the ground", "halfling in its jaws"],
        "pose": "breaching through a garden, a halfling propping its jaws open with a pitchfork"}
INFO = {}


def build():
    return rustmodel.build("bulette", INFO)  # dnd-models/src/models/bulette.rs


def measure_height(m):
    """Top of the skull above the base top (crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bulette.py",
#  "items": [
#   {"id": "detail:bulette", "name": "Bulette", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.1, "preview": "dnd-minis/previews/detail/bulette.jpg", "hp": 94, "armor_class": 17, "challenge": 5.0, "stat_block": "Bulette (SRD 5.1)", "engraved": "HP 94",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain", "plane-of-earth", "ruins", "urban"],
#     "features": ["armour plates", "digging claws", "dorsal crest", "erupting from the ground", "gaping jaws", "halfling in its jaws"],
#     "gear": ["pitchfork", "vegetable garden"],
#     "pose": ["breaching through a garden, a halfling propping its jaws open with a pitchfork"],
#     "race": ["bulette"],
#     "role": ["burrowing predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
