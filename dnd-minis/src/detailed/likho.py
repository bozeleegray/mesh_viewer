"""Likho, Medium, 25 mm base: the one-eyed bringer of misfortune of Slavic folklore ("Likho Odnoglazoye",
One-eyed Likho), evil fate in the shape of a tall, gaunt old woman in black with a single great eye, who lives
in the depths of the forest. In the East Slavic tale a man who has never known sorrow goes looking for it and
finds her hut; he gets away by a trick, but on the forest path he sees an axe with a golden haft standing in a
tree. He grasps it, his hand sticks fast, and he has to cut it off to escape her. Here she comes stooping up
behind that lure, one long arm stretched out over it to seize the next traveller, the other crooked back with
its fingers spread.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details) with
lengthened arms, the back bowed and the head thrust forward.
- Face: one great staring eye in the middle, with a ringed iris, heavy lids and a furrowed brow; no trace of a
  second eye. A long drooping nose, hollow cheeks, a wide lipless mouth with a few crooked teeth, a bony chin.
- Hair: long, lank strands parted over the crown, hanging past the shoulders and down the bowed back.
- Dress: a heavy black gown falling in folds to the ground, its hem in rags; a torn shawl over the shoulders;
  wide sleeves slit into tatters, bare bony forearms and long clawed hands (`ghoul._hand`).

Base (earth): the tree stump with roots and growth rings, the axe sunk in it with the traveller's severed hand
still gripping the haft; a dead, thorny briar behind her; a snapped horseshoe, for the luck that ran out.

FDM: thicker fingers, hair, teeth, rags, thorns and horseshoe; growth rings and the horseshoe's nail holes left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Likho", "diam": 25.0, "size": "M", "height": 29.0, "color": (92, 88, 96)}
TAGS = {"category": "monster", "race": "likho", "creature_type": "fey", "role": "bringer of misfortune",
        "weapons": ["claws"], "gear": ["gown", "shawl"], "armor": "none",
        "features": ["one eye", "gaunt", "long arms", "lank hair", "crooked teeth", "tattered gown", "tree stump",
                     "axe", "severed hand", "briar", "broken horseshoe"],
        "pose": "stooping forward, one long arm reaching out over a baited axe, the other crooked back"}
INFO = {}


def build():
    return rustmodel.build("likho", INFO)  # dnd-models/src/models/likho.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/likho.py",
#  "items": [
#   {"id": "detail:likho", "name": "Likho", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "shadowfell"],
#     "features": ["axe", "briar", "broken horseshoe", "crooked teeth", "gaunt", "lank hair", "long arms", "one eye", "severed hand", "tattered gown", "tree stump"],
#     "gear": ["gown", "shawl"],
#     "origin": ["slavic"],
#     "pose": ["stooping forward, one long arm reaching out over a baited axe, the other crooked back"],
#     "race": ["likho"],
#     "role": ["bringer of misfortune"],
#     "weapons": ["claws"]}}
#  ]}
# ///
