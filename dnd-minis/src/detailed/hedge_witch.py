"""Hedge Witch (#1797), Medium NPC, 25 mm base: a hedge witch about to add one ingredient too many.

She leans over her pot and dangles a newt by the tail while the brew already climbs out to meet it. The other hand keeps the ladle
going, and that elbow clamps the spell book to her side. Grinning face, hooked nose with a wart, a crooked patched hat, and a tangle
of hair with twigs caught in it.

Clothes: `Swept` (see ferryman.py) three times: a patched dress and two shawls, the lower one running to a point at the back, both
fringed. Base: marsh ground with the pot on its fire, a one-eyed toad looking on from a stone, jars of eyes and roots, mushrooms.

Townsfolk NPC; the SRD has no hedge witch, so the base carries the Druid stand-in (HP 27).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Hedge Witch", "diam": 25.0, "size": "M", "height": 29.0, "color": (118, 104, 134)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hedge witch", "armor": "none",
        "weapons": ["none"], "gear": ["newt", "spell book", "ladle", "cauldron", "jars"],
        "features": ["crooked hat", "shawls", "tangled hair", "twigs", "hooked nose", "one-eyed toad", "bubbles", "mushrooms"],
        "pose": "leaning over a boiling cauldron, dangling a newt over it by the tail, ladle in the other hand, book under the elbow"}
INFO = {}


def build():
    return rustmodel.build("hedge_witch", INFO)  # dnd-models/src/models/hedge_witch.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hedge_witch.py",
#  "items": [
#   {"id": "detail:hedge_witch", "name": "Hedge Witch", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/hedge_witch.jpg", "hp": 27, "armor_class": 11, "challenge": 2.0, "stat_block": "Druid (SRD 5.1)", "engraved": "HP 27 (Druid)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["bubbles", "crooked hat", "hooked nose", "mushrooms", "one-eyed toad", "shawls", "tangled hair", "twigs"],
#     "gear": ["cauldron", "jars", "ladle", "newt", "spell book"],
#     "pose": ["leaning over a boiling cauldron, dangling a newt over it by the tail, ladle in the other hand, book under the elbow"],
#     "race": ["human"],
#     "role": ["hedge witch"]}}
#  ]}
# ///
