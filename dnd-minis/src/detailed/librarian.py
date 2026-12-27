"""Librarian (#1691), Medium NPC, 25 mm base: a thin old man with one foot on the library step and an armful of books up
to his chin, hushing the loudest thing in the room: a chained grimoire that strains at its chain and growls back.

Spectacles low on the nose, quill behind the ear, long gown with a cord and a ring of keys. Base: tiled floor, library
step, leaning pile of folios with a candle, the grimoire on a fallen folio, a loose page.

Townsfolk NPC of the Royal Library (`village:capital_library`); the SRD has no librarian, so the base carries the
Commoner stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Librarian", "diam": 25.0, "size": "M", "height": 22.4, "color": (112, 106, 138)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "librarian", "armor": "none",
        "weapons": ["none"], "gear": ["books", "spectacles", "quill", "keys", "library step", "candle"],
        "features": ["scholar's gown", "bald crown", "chained grimoire with teeth"],
        "pose": "one foot on a step, finger at his lips, books stacked on one arm"}


def build():
    return rustmodel.build("librarian")  # dnd-models/src/models/librarian.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/librarian.py",
#  "items": [
#   {"id": "detail:librarian", "name": "Librarian", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.4, "preview": "dnd-minis/previews/detail/librarian.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "urban"],
#     "features": ["bald crown", "chained grimoire with teeth", "scholar's gown"],
#     "gear": ["books", "candle", "keys", "library step", "quill", "spectacles"],
#     "pose": ["one foot on a step, finger at his lips, books stacked on one arm"],
#     "race": ["human"],
#     "role": ["librarian"]}}
#  ]}
# ///
