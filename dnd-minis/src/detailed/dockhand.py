"""Dockhand (#1741), Medium half-orc on a 25 mm base, a new NPC: a cask on her shoulder, halfway up the gangplank.

The cask rides on a folded sack on her right shoulder, the right hand flat against its side and the fingers over the
top. Her head leans out of its way; a cargo hook swings from the left fist. Striped shirt with the sleeves torn off, an
anchor on each upper arm and a band of waves round each forearm, sash, sheath knife, rolled trousers, ankle boots, a
bandanna knotted behind the ear, ear rings, one tusk broken off. Base: dock boards, a cleated gangplank on stacked
timbers, a heap of net with cork floats, two sacks of grain, a bollard and a pile, and a rat going aboard by the mooring
line between them. She belongs to the Wooden Dock of the Coastal Fishing Village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no dockhand.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dockhand", "diam": 25.0, "size": "M", "height": 23.0, "color": (112, 134, 108)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "dockhand", "armor": "none",
        "weapons": ["none"],
        "gear": ["cask", "cargo hook", "sheath knife", "fishing net", "sacks", "mooring line"],
        "features": ["tusks", "broken tusk", "pointed ears", "bandanna", "tattoos", "striped shirt", "ear rings", "rat"],
        "pose": "climbing a gangplank with a cask on her right shoulder"}


def build():
    return rustmodel.build("dockhand")  # dnd-models/src/models/dockhand.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dockhand.py",
#  "items": [
#   {"id": "detail:dockhand", "name": "Dockhand", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["bandanna", "broken tusk", "ear rings", "pointed ears", "rat", "striped shirt", "tattoos", "tusks"],
#     "gear": ["cargo hook", "cask", "fishing net", "mooring line", "sacks", "sheath knife"],
#     "pose": ["climbing a gangplank with a cask on her right shoulder"],
#     "race": ["half-orc"],
#     "role": ["dockhand"]}}
#  ]}
# ///
