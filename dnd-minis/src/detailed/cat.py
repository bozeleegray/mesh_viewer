"""Cat (#1089), Tiny beast on a 25 mm base: a wizard's cat on the table in the study. It looks you in the eye and pushes a full
potion off the edge. The ink has gone over already, and one flask lies broken on the floor. A mouse with a thimble for a helmet
waits below for the next one.

- Cat: sitting, one paw on the shoulder of the flask, the head turned back to whoever is watching. Heavy lids, slit pupils, a smirk,
  whiskers, a bite out of the right ear, a collar with a bell. Short coat with tabby stripes; the ringed tail hangs down the cloth.
- Potion: a round flask tilted over the edge, its content still level, a star on the glass, a cork.
- Table: round, the cloth hangs to the floor in folds, with stars and moons sewn on. Tipped ink bottle, the ink running down the
  cloth, two inky paw prints.
- Floor: boards, a broken flask with its corked neck and shards in a puddle, the wizard's hat, a ball of yarn nobody plays with.

The mouse is shown well over life size next to the cat so that it prints.

Statistics: name, size and hit points (HP 2) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cat", "diam": 25.0, "size": "S", "height": 20.3, "color": (196, 132, 74)}
TAGS = {"category": "monster", "race": "cat", "creature_type": "beast", "role": "familiar", "armor": "none",
        "weapons": ["claws"], "gear": ["collar with bell", "potion", "ink bottle", "wizard's hat", "ball of yarn"],
        "features": ["tabby stripes", "table with a star cloth", "broken flask", "mouse"],
        "pose": "sitting on a table, pushing a potion off the edge while it looks at the viewer"}
INFO = {}


def build():
    return rustmodel.build("cat", INFO)  # dnd-models/src/models/cat.rs


def measure_height(m):
    """Crown of the cat above the base top (the ears are higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cat.py",
#  "items": [
#   {"id": "detail:cat", "name": "Cat", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.3, "hp": 2, "armor_class": 12, "challenge": 0.0, "stat_block": "Cat (SRD 5.1)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["feywild", "grassland", "ruins", "urban"],
#     "features": ["broken flask", "mouse", "tabby stripes", "table with a star cloth"],
#     "gear": ["ball of yarn", "collar with bell", "ink bottle", "potion", "wizard's hat"],
#     "pose": ["sitting on a table, pushing a potion off the edge while it looks at the viewer"],
#     "race": ["cat"],
#     "role": ["familiar"],
#     "weapons": ["claws"]}}
#  ]}
# ///
