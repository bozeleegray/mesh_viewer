"""Wanyudo, Medium, 25 mm base: the burning wheel of Japanese folklore, the flaming wheel of an ox-cart with
the tormented head of a man at its hub, said to be a cruel lord damned to roll the roads at night and steal
the souls of those who see it. It rolls across a rutted road toward its left, flames streaming back from
its rim and from the scalp of the head, the head scowling and roaring through bared teeth, the road
scorched in its track.

One signed-distance field in the 25 mm frame: an ox-cart wheel standing in the x-z plane
(a felloe of six jointed segments with an iron tyre band and nail heads, twelve spokes, a hub ring) with
a man's head as the hub (shaven crown, heavy brow, deep eyes, broad nose, roaring mouth with teeth,
stubbled jaw and ears), a crown of swept flames, swept flame tongues all round the rim trailing to the
right, and a scorched track behind it.

Base (earth): a rutted road.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wanyudo", "diam": 25.0, "size": "M", "height": 21.0, "color": (150, 110, 80)}
TAGS = {"category": "monster", "race": "wanyudo", "creature_type": "undead", "role": "soul thief",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["burning wheel", "head at the hub", "flames", "roaring face"],
        "pose": "rolling across the road, flames streaming back"}
INFO = {}


def build():
    return rustmodel.build("wanyudo", INFO)  # dnd-models/src/models/wanyudo.rs


def measure_height(m):
    """Top of the highest flame above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wanyudo.py",
#  "items": [
#   {"id": "detail:wanyudo", "name": "Wanyudo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/wanyudo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland"],
#     "features": ["burning wheel", "flames", "head at the hub", "roaring face"],
#     "origin": ["japanese"],
#     "pose": ["rolling across the road, flames streaming back"],
#     "race": ["wanyudo"],
#     "role": ["soul thief"]}}
#  ]}
# ///
