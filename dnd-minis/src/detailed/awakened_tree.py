"""Awakened Tree (#1101), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old, leafless oak that
has torn itself out of the ground to go after the woodcutter whose axe still stands in its trunk.

- It stays a tree, unlike the walking, man-shaped Treant: no legs, no head. Seven roots arch out of the trunk and crawl
  over the ground, and the same seven strands wind up round the core as the twisted, fluted trunk.
- Face: a rotten hollow with a rolled callus rim and splinters for teeth, under two slanting knotholes with a dull
  ember of an eye in each.
- Boughs: two long ones serve as arms, one flung up to strike, one reaching low, both ending in crooked twigs. A
  bare crown forks above, with a bird's nest and its eggs left in it.
- Bark: ridges and fissures that follow the grain of every strand and bough, twisting with it; bracket fungus.
- Ground: broken turf, the stump of a felled neighbour with its growth rings, cut logs and stones.

Statistics: name, size and hit points (HP 59) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Awakened Tree", "diam": 50.0, "size": "L", "height": 44.0, "color": (122, 100, 76)}
TAGS = {"category": "monster", "race": "awakened tree", "creature_type": "plant", "role": "vengeful old oak",
        "weapons": ["slam", "boughs"], "gear": [], "armor": "none",
        "features": ["twisted trunk", "crawling roots", "hollow mouth with splinter teeth", "knothole eyes",
                     "bare crown", "axe stuck in the trunk", "bird's nest", "bracket fungus", "stump", "cut logs"],
        "pose": "crawling forward on its roots, one bough raised to strike, the other reaching low"}


def build():
    return rustmodel.build("awakened_tree")  # dnd-models/src/models/awakened_tree.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/awakened_tree.py",
#  "items": [
#   {"id": "detail:awakened_tree", "name": "Awakened Tree", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/awakened_tree.jpg", "hp": 59, "armor_class": 13, "challenge": 2.0, "stat_block": "Awakened Tree (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["axe stuck in the trunk", "bare crown", "bird's nest", "bracket fungus", "crawling roots", "cut logs", "hollow mouth with splinter teeth", "knothole eyes", "stump", "twisted trunk"],
#     "pose": ["crawling forward on its roots, one bough raised to strike, the other reaching low"],
#     "race": ["awakened tree"],
#     "resistance": ["bludgeoning", "piercing"],
#     "role": ["vengeful old oak"],
#     "vulnerability": ["fire"],
#     "weapons": ["boughs", "slam"]}}
#  ]}
# ///
