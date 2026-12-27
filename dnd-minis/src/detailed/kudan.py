"""Kudan, Medium, 25 mm base: the human-faced calf of Japanese folklore, born to an ordinary cow, which speaks in a
human voice to deliver a prophecy of disaster, war or plague, always true, and then dies within days. It stands on
wobbly new-born legs in the straw of a cowshed beside the manger, its calf's body still damp and gangly, but with
the solemn, bearded face of an old man, lips parted as it speaks its prophecy; a lantern hangs on the post and a
milk pail has been knocked over.

Built directly as one signed-distance field in the 25 mm frame: a gangly calf with a deep chest, a bony spine and
hips, knobbly knees, long thin legs splayed for balance, cloven hooves, a short tail with a tuft and floppy ears;
an old man's face on the calf's head: a furrowed brow, deep-set eyes, a long nose, a mouth open in speech and a
straggling beard; a wooden manger, a post with a hanging lantern, straw heaps, and a toppled milk pail.

Base (earth): a straw-strewn cowshed floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kudan", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 110, 80)}
TAGS = {"category": "monster", "race": "kudan", "creature_type": "monstrosity", "role": "prophet",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["calf body", "human face", "prophecy"],
        "pose": "standing on wobbly legs in a cowshed, speaking"}
INFO = {}


def build():
    return rustmodel.build("kudan", INFO)  # dnd-models/src/models/kudan.rs


def measure_height(m):
    """Top of the lantern post above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kudan.py",
#  "items": [
#   {"id": "detail:kudan", "name": "Kudan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/kudan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland", "urban"],
#     "features": ["calf body", "human face", "prophecy"],
#     "origin": ["japanese"],
#     "pose": ["standing on wobbly legs in a cowshed, speaking"],
#     "race": ["kudan"],
#     "role": ["prophet"]}}
#  ]}
# ///
