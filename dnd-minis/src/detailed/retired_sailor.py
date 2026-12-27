"""Retired Sailor (#1744), Medium NPC, 25 mm base: an old salt on a keg, arms flung wide to show how big the fish was that
got away. The one that did not is mounted on a plaque beside him, no longer than a finger, and the parrot on his shoulder
has heard the story before: it looks the other way and yawns.

One eye shut, beard round the jaw, pipe, knitted cap, striped jersey under an open waistcoat, wooden leg stretched out.
Base: tavern boards, the keg, a sea chest with the trophy, a table with a ship in a bottle and a mug knocked over.

Townsfolk NPC of the Harbor Tavern (`village:coast_tavern`); the SRD has no sailor out of service, so the base carries
the Commoner stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Retired Sailor", "diam": 25.0, "size": "M", "height": 21.9, "color": (74, 104, 132)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "retired sailor", "armor": "none",
        "weapons": ["none"], "gear": ["pipe", "keg", "mug", "ship in a bottle", "sea chest", "mounted fish"],
        "features": ["wooden leg", "one eye shut", "chin beard", "striped jersey", "yawning parrot"],
        "pose": "seated on a keg, arms spread wide"}


def build():
    return rustmodel.build("retired_sailor")  # dnd-models/src/models/retired_sailor.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/retired_sailor.py",
#  "items": [
#   {"id": "detail:retired_sailor", "name": "Retired Sailor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.9, "preview": "dnd-minis/previews/detail/retired_sailor.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["chin beard", "one eye shut", "striped jersey", "wooden leg", "yawning parrot"],
#     "gear": ["keg", "mounted fish", "mug", "pipe", "sea chest", "ship in a bottle"],
#     "pose": ["seated on a keg, arms spread wide"],
#     "race": ["human"],
#     "role": ["retired sailor"]}}
#  ]}
# ///
