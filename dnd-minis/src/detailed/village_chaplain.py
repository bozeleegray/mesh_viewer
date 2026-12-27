"""Village Chaplain (#1716), Medium NPC, 25 mm base: a round, tonsured chaplain sings out over his raised handbell for the
evening service, the prayer book clasped to his chest. Poor as church mice, the church mice give all the same: one lets a
coin into the poor box, the next waits its turn with another.

Plain habit with a cowl, a knotted rope belt, a wooden sun on a cord as holy symbol, sandals. Base: worn chapel step on
flagstones, iron-bound poor box with a padlock, wrought candle stand.

Townsfolk NPC of the Wayside Chapel (`village:rustic_chapel`); the SRD has no chaplain, so the base carries the Acolyte
stand-in (HP 9).
"""
from detailkit import rustmodel

META = {"name": "Village Chaplain", "diam": 25.0, "size": "M", "height": 21.9, "color": (128, 104, 80)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "chaplain", "armor": "none",
        "weapons": [], "gear": ["handbell", "prayer book", "holy symbol", "poor box", "candle stand"],
        "features": ["tonsure", "habit with a cowl", "knotted rope belt", "sandals", "mice giving coins",
                     "chapel step"],
        "pose": "singing out with the handbell raised, prayer book held to the chest"}


def build():
    return rustmodel.build("village_chaplain")  # dnd-models/src/models/village_chaplain.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/village_chaplain.py",
#  "items": [
#   {"id": "detail:village_chaplain", "name": "Village Chaplain", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.9, "preview": "dnd-minis/previews/detail/village_chaplain.jpg", "hp": 9, "armor_class": 10, "challenge": 0.25, "stat_block": "Acolyte (SRD 5.1)", "engraved": "HP 9 (Acolyte)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "urban"],
#     "features": ["chapel step", "habit with a cowl", "knotted rope belt", "mice giving coins", "sandals", "tonsure"],
#     "gear": ["candle stand", "handbell", "holy symbol", "poor box", "prayer book"],
#     "pose": ["singing out with the handbell raised, prayer book held to the chest"],
#     "race": ["human"],
#     "role": ["chaplain"]}}
#  ]}
# ///
