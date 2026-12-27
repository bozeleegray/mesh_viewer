"""Kijimuna, Medium, 25 mm base: the banyan-tree sprite of Okinawan folklore, a mischievous child-sized spirit
with a wild mane of red hair, living in old gajumaru (banyan) trees. It loves fishing and eats only the left eye of
each fish, befriends people and brings them luck, but hates octopus and chickens. It stands on a knot of banyan
roots below its tree's curtain of hanging aerial roots, holding up a fish it has just caught in one hand and a
little fishing rod in the other, grinning.

Built directly as one signed-distance field in the 25 mm frame: a banyan with a squat, braided trunk of fused
stems, a canopy limb and a curtain of aerial roots that reach the ground and take root; the Kijimuna is a skinny
child with long arms, a round belly, knobbly knees, bare feet, a huge shaggy mane of hair, a big-eyed grinning
face and a short grass skirt; it holds a fish by the tail and a bent rod with its line.

Base (rocky): a coral-stone shore with banyan roots.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kijimuna", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 70, 40)}
TAGS = {"category": "monster", "race": "kijimuna", "creature_type": "fey", "role": "tree sprite",
        "weapons": [], "gear": ["fishing rod", "fish"], "armor": "none",
        "features": ["wild red hair", "child-sized", "banyan tree", "aerial roots"],
        "pose": "standing on banyan roots holding up a fish and a rod"}
INFO = {}


def build():
    return rustmodel.build("kijimuna", INFO)  # dnd-models/src/models/kijimuna.rs


def measure_height(m):
    """Top of the banyan canopy above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kijimuna.py",
#  "items": [
#   {"id": "detail:kijimuna", "name": "Kijimuna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/kijimuna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "forest"],
#     "features": ["aerial roots", "banyan tree", "child-sized", "wild red hair"],
#     "gear": ["fish", "fishing rod"],
#     "origin": ["japanese"],
#     "pose": ["standing on banyan roots holding up a fish and a rod"],
#     "race": ["kijimuna"],
#     "region": ["okinawan"],
#     "role": ["tree sprite"]}}
#  ]}
# ///
