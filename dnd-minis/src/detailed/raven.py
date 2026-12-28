"""Raven (#1090), Tiny, 25 mm base (Small base like the other Tiny animals): a black bird perched on a dead log, its head
turned to one side with a stolen ring held across its beak.

Glossy black plumage: folded wings with a row of shingled primaries along each flank, a short fan tail, shaggy throat
ruff, a stout hooked beak, feet gripping the bark. Base: earth, the dead log with two broken stubs, pebbles and a dead
leaf.

SRD stat block: Raven, HP 2 (5.2). Modeled in Rust (`dnd-models/src/models/raven.rs`).
"""
from detailkit import rustmodel

META = {"name": "Raven", "diam": 25.0, "size": "S", "height": 16.0, "color": (36, 36, 42)}
TAGS = {"category": "monster", "race": "raven", "creature_type": "beast", "role": "scavenger",
        "weapons": [], "gear": ["ring"], "armor": "none",
        "features": ["glossy black plumage", "stout hooked beak", "ring in beak", "folded wings", "fan tail",
                     "feet gripping the log", "throat ruff"],
        "pose": "perched on a dead log, head turned to one side, a stolen ring across its beak"}


def build():
    return rustmodel.build("raven")  # dnd-models/src/models/raven.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/raven.py",
#  "items": [
#   {"id": "detail:raven", "name": "Raven", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/raven.jpg", "hp": 2, "armor_class": 12, "challenge": 0.0, "stat_block": "Raven (SRD 5.2)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["forest", "hills", "mountain"],
#     "features": ["fan tail", "feet gripping the log", "folded wings", "glossy black plumage", "ring in beak", "stout hooked beak", "throat ruff"],
#     "gear": ["ring"],
#     "pose": ["perched on a dead log, head turned to one side, a stolen ring across its beak"],
#     "race": ["raven"],
#     "role": ["scavenger"]}}
#  ]}
# ///
