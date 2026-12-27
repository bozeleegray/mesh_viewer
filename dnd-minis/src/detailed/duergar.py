"""Duergar, Medium, 25 mm base: a grim, gaunt gray dwarf of the deep tunnels advancing out of a
mine shaft, a heavy war pick raised over its right shoulder and a spiked iron shield on its left arm,
clad in scale mail and a spiked iron skullcap, its long beard bound in iron rings and its sunken eyes
glaring from under a heavy brow.

Body on the human kit with the Dwarf proportions (`dwarf.DWARF`) and the dwarven face
(`dwarf.dwarf_face_ops`), leaner than the Azer's. Armour: a scale-mail coat of shingled scale rows from
the chest to the knees, under a wide belt (`dwarf.wide_belt`), and heavy boots. Head: the riveted dwarf
skull cap (`dwarf.skull_cap`) with three iron spikes, and a long beard (`dwarf.beard_mass`) gathered into a
braid with iron rings (`dwarf.braid`). War pick: a long haft with a curved, downswept spike and a hammer
back. Shield: the Human Fighter's round shield with an iron spike on its boss.

Base (rocky): a mine floor with rail sleepers and a rail, a pick-marked rock face, and ore chunks.

Engraved HP 26 (SRD 5.1 Duergar).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Duergar", "diam": 25.0, "size": "M", "height": 22.0, "color": (120, 120, 124)}
TAGS = {"category": "monster", "race": "duergar", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["war pick"], "gear": ["spiked shield", "skullcap", "belt"], "armor": "scale",
        "features": ["gray dwarf", "long braided beard", "spiked skullcap", "sunken eyes"], "pose": "advancing, pick raised"}
INFO = {}


def build():
    return rustmodel.build("duergar", INFO)  # dnd-models/src/models/duergar.rs


def measure_height(m):
    """Top of the head above the base top (cap spikes excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/duergar.py",
#  "items": [
#   {"id": "detail:duergar", "name": "Duergar", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/duergar.jpg", "hp": 26, "armor_class": 16, "challenge": 1.0, "stat_block": "Duergar (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark"],
#     "features": ["gray dwarf", "long braided beard", "spiked skullcap", "sunken eyes"],
#     "gear": ["belt", "skullcap", "spiked shield"],
#     "origin": ["germanic", "norse"],
#     "pose": ["advancing, pick raised"],
#     "race": ["duergar"],
#     "resistance": ["poison"],
#     "role": ["warrior"],
#     "weapons": ["war pick"]}}
#  ]}
# ///
