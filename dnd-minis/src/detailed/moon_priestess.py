"""Moon Priestess (#1767), Medium NPC, 25 mm base: she has lifted the moonwell's water out of its pool, and it stays in the
shape of a crescent between her raised hands. The fish that lived in it had other plans for the night.

Elf with long leaf ears, her hair falling to the hips, a circlet and a pendant with small crescents, bare arms with
bracelets; a robe drawn to the left hip, with a girdle, a moon disc and an embroidered band, its hem lying in folds round her
feet. The stream leaves the pool at her left, winds round her hips and rises past her right shoulder. The fish leaps across
the opening of the crescent, its tail still in the water. Base: half of the moonwell's rim with a rune on every stone,
rings on the water, lily pads, night flowers, and her silver bowl with a frog that watches the fish.

Townsfolk NPC of the Moonwell Shrine (`village:forest_moonwell`); the SRD has no moon priestess, so the base carries the
Priest stand-in (HP 27).
"""
from detailkit import rustmodel

META = {"name": "Moon Priestess", "diam": 25.0, "size": "M", "height": 45.0, "color": (150, 156, 168)}
TAGS = {"category": "npc", "race": "elf", "creature_type": "humanoid", "role": "priest", "armor": "none", "weapons": [],
        "gear": ["crescent pendant", "silver circlet", "silver bowl", "girdle"],
        "features": ["crescent of water", "leaping fish", "frog in a bowl", "long hair", "bare arms", "robe", "rune stones",
                     "night flowers"],
        "pose": "lifting the water of the moonwell in the shape of a crescent"}


def build():
    return rustmodel.build("moon_priestess")  # dnd-models/src/models/moon_priestess.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/moon_priestess.py",
#  "items": [
#   {"id": "detail:moon_priestess", "name": "Moon Priestess", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 45.0, "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "temple"],
#     "features": ["bare arms", "crescent of water", "frog in a bowl", "leaping fish", "long hair", "night flowers", "robe", "rune stones"],
#     "gear": ["crescent pendant", "girdle", "silver bowl", "silver circlet"],
#     "pose": ["lifting the water of the moonwell in the shape of a crescent"],
#     "race": ["elf"],
#     "role": ["priest"]}}
#  ]}
# ///
