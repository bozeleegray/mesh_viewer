"""Smoke Mephit, Small, 25 mm base: the idler among the mephits, on a chimney. It leans back on the chimney pot with
its legs crossed, one hand behind its head and a stolen long-stemmed pipe in the other, lids half shut, and blows a smoke
ring. A wisp from the bowl of the pipe carries the ring.

Body: hooked nose, blown-up cheeks and pursed lips, cupped ears, ringed horns, hair of smoke that ends in curls, pot
belly under the ribs, bat wings (the left one raised, the right one let down), a barbed tail over the edge of the stack.

Base: a tiled roof with its ridge, a brick stack with a stepped cap, and the clay pot with smoke billowing up behind the
head. The chimney sweep has fled: his brush leans on the stack, his top hat lies on the tiles, and his cat arches its back
on the ridge.

Engraved HP 22 (Monster Manual 2014).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Smoke Mephit", "diam": 25.0, "size": "S", "height": 19.0, "color": (128, 126, 132)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["claws", "cinder breath"], "gear": ["pipe"], "armor": "none",
        "features": ["wings", "horns", "smoke plumes", "smoke ring", "claws", "tail", "chimney", "roof base", "cat"],
        "pose": "lounging"}
INFO = {}


def build():
    return rustmodel.build("smoke_mephit", INFO)  # dnd-models/src/models/smoke_mephit.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/smoke_mephit.py",
#  "items": [
#   {"id": "detail:smoke_mephit", "name": "Smoke Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/smoke_mephit.jpg", "hp": 22, "armor_class": 12, "challenge": 0.25, "stat_block": "Smoke Mephit (Monster Manual 2014)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["slashing"],
#     "environment": ["plane-of-fire"],
#     "features": ["cat", "chimney", "claws", "horns", "roof base", "smoke plumes", "smoke ring", "tail", "wings"],
#     "gear": ["pipe"],
#     "immunity": ["fire", "poison"],
#     "pose": ["lounging"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "weapons": ["cinder breath", "claws"]}}
#  ]}
# ///
