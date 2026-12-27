"""Namahage, Medium, 25 mm base: the New Year's Eve ogre-visitors of the Oga Peninsula (Akita), demon-gods who come
down from the mountains in snowy darkness, wearing great red-faced ogre masks and straw capes, stamping into houses
with knives and buckets, roaring "Are there any crybabies here? Any lazy children?" to scare idleness out of the
household. It strides through the snow, a huge deba knife raised in one hand and a wooden bucket in the other,
its shaggy straw cape and leggings bristling.

Built directly as one signed-distance field in the 25 mm frame: a bulky figure in a layered straw kede cape and
skirt of hanging straw bunches, straw leggings and boots, a straw rope belt, arms in straw sleeves, a huge ogre
mask with two horns, bulging eyes, a fanged, gaping mouth, heavy brows and a wild mane of straw hair; a big deba
knife and a wooden bucket with hoops; snow drifts.

Base (rocky): a snowy village path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Namahage", "diam": 25.0, "size": "M", "height": 19.0, "color": (190, 160, 90)}
TAGS = {"category": "monster", "race": "namahage", "creature_type": "fey", "role": "ogre visitor",
        "weapons": ["deba knife"], "gear": ["wooden bucket"], "armor": "none",
        "features": ["ogre mask", "straw cape", "horns", "fangs"],
        "pose": "striding through snow, knife raised, bucket in hand"}
INFO = {}


def build():
    return rustmodel.build("namahage", INFO)  # dnd-models/src/models/namahage.rs


def measure_height(m):
    """Top of the mask's horns above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/namahage.py",
#  "items": [
#   {"id": "detail:namahage", "name": "Namahage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/namahage.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "urban"],
#     "features": ["fangs", "horns", "ogre mask", "straw cape"],
#     "gear": ["wooden bucket"],
#     "origin": ["japanese"],
#     "pose": ["striding through snow, knife raised, bucket in hand"],
#     "race": ["namahage"],
#     "role": ["ogre visitor"],
#     "weapons": ["deba knife"]}}
#  ]}
# ///
