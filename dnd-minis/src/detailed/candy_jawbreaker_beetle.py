"""Jawbreaker Beetle, Large, 50 mm base: a horned beetle under a wing case of boiled sugar, laid down coat upon coat
for a hundred years. A lucky hammer blow has knocked a crater in the shell, and the layers show in it like the rings
of a tree; it did not get through.

Built from the confectionery kit (`candy.py`, #481): a speckled domed shell with stepped layers cut into it, jointed
legs with hooked feet, crushing jaws and a rhinoceros horn.

Base: piped frosting with shards of broken shell and sprinkles. Original design. Stand-in stat block: Ankheg.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jawbreaker Beetle", "diam": 50.0, "size": "L", "height": 22.0, "color": (112, 156, 188)}
TAGS = {"category": "monster", "race": "jawbreaker beetle", "creature_type": "beast", "role": "armored brute",
        "weapons": ["mandibles", "horn"], "gear": ["shell shards"], "armor": "none",
        "features": ["layered sugar shell", "crater", "horn", "six legs"], "pose": "advancing, jaws open"}


def build():
    return rustmodel.build("candy_jawbreaker_beetle")  # dnd-models/src/models/candy_jawbreaker_beetle.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_jawbreaker_beetle.py",
#  "items": [
#   {"id": "detail:candy_jawbreaker_beetle", "name": "Jawbreaker Beetle", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/candy_jawbreaker_beetle.jpg", "hp": 39, "armor_class": 14, "challenge": 2.0, "stat_block": "Ankheg (SRD 5.1)", "engraved": "HP 39 (Ankheg)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["acid", "slashing"],
#     "environment": ["caves", "feywild", "hills"],
#     "features": ["crater", "horn", "layered sugar shell", "six legs"],
#     "gear": ["shell shards"],
#     "pose": ["advancing, jaws open"],
#     "race": ["jawbreaker beetle"],
#     "role": ["armored brute"],
#     "theme": ["candy"],
#     "weapons": ["horn", "mandibles"]}}
#  ]}
# ///
