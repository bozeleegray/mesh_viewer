"""Stonemason (#1772), Medium NPC, 25 mm base: a goliath, bald as a boulder, frees a face from a block of granite. It is
his own, down to the braided beard, except that it gets the head of hair he never had. He is at work on the front locks: chisel
set, mallet drawn back, one eye shut, tongue between his teeth. A wagtail on the uncut stone looks on.

Bare chest with the markings and stone pebbles of his people, short leather apron with chisels in the pocket, boots.
Base: quarry floor with chips, the half-carved block with its drill holes, a square, a plumb line, a bucket of tools.

Townsfolk NPC of the Stonemason's Yard (`village:mtn_masons_yard`); the SRD has no stonemason, so the base carries the
Commoner stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Stonemason", "diam": 25.0, "size": "M", "height": 35.6, "color": (150, 152, 158)}
TAGS = {"category": "npc", "race": "goliath", "creature_type": "humanoid", "role": "stonemason", "armor": "none",
        "weapons": ["none"], "gear": ["mallet", "chisel", "square", "plumb line", "bucket", "granite block"],
        "features": ["bald", "braided beard", "skin markings", "leather apron", "carved self-portrait", "wagtail"],
        "pose": "drawing back the mallet over a half-carved face"}


def build():
    return rustmodel.build("stonemason")  # dnd-models/src/models/stonemason.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stonemason.py",
#  "items": [
#   {"id": "detail:stonemason", "name": "Stonemason", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 35.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain"],
#     "features": ["bald", "braided beard", "carved self-portrait", "leather apron", "skin markings", "wagtail"],
#     "gear": ["bucket", "chisel", "granite block", "mallet", "plumb line", "square"],
#     "pose": ["drawing back the mallet over a half-carved face"],
#     "race": ["goliath"],
#     "role": ["stonemason"]}}
#  ]}
# ///
