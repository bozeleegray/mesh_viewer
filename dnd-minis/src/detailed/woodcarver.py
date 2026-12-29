"""Woodcarver (#1698), Medium NPC, 25 mm base: an elf kneels before a living stump and brings an owl out of it with mallet and
chisel. The model does not hold its pose: the little owl has flown onto her head to see how the portrait is coming on.

- Pose: right knee on the ground, left foot forward, chisel set at the edge of the owl's rough wing, the mallet drawn back.
- Clothes: short tunic with a leaf hem, belt, boots; tool roll with gouges across the chest; long ears, braid down to the belt.
- Base: earth; a stump with roots, a shoot in leaf, bracket fungus and toadstools; the carved owl has one finished wing and one
  that is still a slab with gouge marks; chips all round.

Townsfolk NPC of the Woodcarver's Workshop (`village:forest_woodcarver`); the SRD has no woodcarver, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Woodcarver", "diam": 25.0, "size": "M", "height": 17.5, "color": (126, 138, 92)}
TAGS = {"category": "npc", "race": "elf", "creature_type": "humanoid", "role": "woodcarver", "armor": "none",
        "weapons": [],
        "gear": ["carver's mallet", "chisel", "tool roll", "gouges", "half-carved owl", "tree stump"],
        "features": ["long braid", "pointed ears", "owl on the head", "toadstools"],
        "pose": "kneeling on one knee, mallet drawn back, the chisel set at the wing of a half-carved owl"}
INFO = {}


def build():
    return rustmodel.build("woodcarver", INFO)  # dnd-models/src/models/woodcarver.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/woodcarver.py",
#  "items": [
#   {"id": "detail:woodcarver", "name": "Woodcarver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 17.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["long braid", "owl on the head", "pointed ears", "toadstools"],
#     "gear": ["carver's mallet", "chisel", "gouges", "half-carved owl", "tool roll", "tree stump"],
#     "pose": ["kneeling on one knee, mallet drawn back, the chisel set at the wing of a half-carved owl"],
#     "race": ["elf"],
#     "role": ["woodcarver"]}}
#  ]}
# ///
