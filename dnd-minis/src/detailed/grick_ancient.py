"""Grick Ancient, Large, 50 mm base: a huge old cave worm wound round a broken pillar, rearing over its top with
four long thorned tentacles thrown wide and its hooked beak agape.

Body: one seamless tube (`grick.Worm`). The tail lies on the floor at the front left, runs round the back, then
climbs the pillar in a rising coil and arches forward over the broken top. Age shows on it: jagged crags of stone
grown out of the back, wide wrinkles, and the weapons of those who tried before, still stuck in the hide (a
sword, a spear stump and two arrows).

Head: a rolled neck fold, an eyeless crown of lapped stony plates with a crest of horns, thick creased lips and a
two-part hooked beak. Tentacles: four in an X, wrinkled on the back, with hooked thorns down the grasping face and a
barbed tip; the lower right one is coiled round a spear it has torn from its last victim.

Base (flagstone): a fluted pillar on a square plinth, a fallen drum, broken stones, and the victim's skull, ribs,
helm and sword.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Grick Ancient", "diam": 50.0, "size": "L", "height": 43.3, "color": (146, 148, 128)}
TAGS = {"category": "monster", "race": "grick", "creature_type": "aberration", "role": "hunter",
        "weapons": ["tentacles", "beak"], "gear": ["spear", "sword", "helm"], "armor": "none",
        "features": ["worm body", "tentacles", "beak", "stony crags", "horn crest", "embedded weapons", "broken pillar", "skeleton"],
        "pose": "wound round a broken pillar, rearing over its top with tentacles spread"}
INFO = {}


def build():
    return rustmodel.build("grick_ancient", INFO)  # dnd-models/src/models/grick_ancient.rs


def measure_height(m):
    """Top of the crown plates above the base top (horns and tentacles excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grick_ancient.py",
#  "items": [
#   {"id": "detail:grick_ancient", "name": "Grick Ancient", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.3, "preview": "dnd-minis/previews/detail/grick_ancient.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "forest", "ruins", "underdark"],
#     "features": ["beak", "broken pillar", "embedded weapons", "horn crest", "skeleton", "stony crags", "tentacles", "worm body"],
#     "gear": ["helm", "spear", "sword"],
#     "pose": ["wound round a broken pillar, rearing over its top with tentacles spread"],
#     "race": ["grick"],
#     "role": ["hunter"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
