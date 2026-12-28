"""Candy Corn Gremlin, Small, 25 mm base: a kernel of candy corn whose teeth are not its own. It has levered a molar out
of a giant's jaw and hoists it on its pastry fork, the roots hanging down on both sides of the haft, one foot up on the
next tooth. It always pays: the other hand holds out a chocolate coin with a tooth on it.

The kernel is one body in three bands of sugar, with bites out of its tip. Its grin is a real mouth full of stolen
teeth, no two alike, and the tongue feels for the gap. One eye bulges, the other is screwed up; the nose is a small
kernel of its own; a tooth hangs from the left ear. A cord of teeth goes round the belly, a patched sack of them hangs
on the back. In front lies the piece of jawbone, broken at both ends: three molars in the gum, a snapped stump, and the
empty socket with jam running out of it.

Base: piped frosting with candy corn, sprinkles, coins and a dropped tooth. Original design (#481, detail pass #2164).
Stand-in stat block: Goblin. Print it with supports under the fork hand, the coin, the ears, the roots of the molar and
the teeth on the cord.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Candy Corn Gremlin", "diam": 25.0, "size": "S", "height": 18.2, "color": (226, 148, 62)}
TAGS = {"category": "monster", "race": "candy corn gremlin", "creature_type": "fey", "role": "minion",
        "weapons": ["pastry fork", "claws"], "gear": ["pulled molar", "chocolate coin", "sack of teeth", "cord of teeth"],
        "armor": "none",
        "features": ["candy corn body", "wide grin", "stolen teeth", "long ears", "giant's jawbone"],
        "pose": "one foot on a giant's jaw, hoisting a molar on its fork, holding out a coin"}
TOP = 18.2


def build():
    return rustmodel.build("candy_corn_gremlin")  # dnd-models/src/models/candy_corn_gremlin.rs


def measure_height(m):
    """Tip of the kernel above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_corn_gremlin.py",
#  "items": [
#   {"id": "detail:candy_corn_gremlin", "name": "Candy Corn Gremlin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.2, "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)", "engraved": "HP 7 (Goblin)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "grassland"],
#     "features": ["candy corn body", "giant's jawbone", "long ears", "stolen teeth", "wide grin"],
#     "gear": ["chocolate coin", "cord of teeth", "pulled molar", "sack of teeth"],
#     "pose": ["one foot on a giant's jaw, hoisting a molar on its fork, holding out a coin"],
#     "race": ["candy corn gremlin"],
#     "role": ["minion"],
#     "theme": ["candy"],
#     "weapons": ["claws", "pastry fork"]}}
#  ]}
# ///
