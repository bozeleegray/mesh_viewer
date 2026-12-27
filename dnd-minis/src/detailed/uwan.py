"""Uwan, Medium, 25 mm base: the shouting yokai of Japanese folklore (Toriyama Sekien), which lurks in old temples and
abandoned houses and bursts out with a deafening shout of "Uwan!" at anyone who passes. Here it bursts half out of a
crumbling earthen temple wall under a tiled coping, a hulking, wild-haired figure with blackened ohaguro teeth and
a mouth stretched in a roar, its clawed hands spread wide, plaster cracking and tumbling round it, a startled crow
flapping off the coping.

Built directly as one signed-distance field in the 25 mm frame: a thick earthen tsuijibei wall with horizontal
lines, a tiled roof coping with ridge and eaves, a broken hole bursting outward with plaster chunks; the uwan:
a hulking torso, huge shoulders, arms flung wide with clawed hands, a head thrown forward with wild hair, bulging
eyes, a broad nose, a huge roaring mouth lined with blackened teeth; fallen plaster and a crow on the coping.

Base (rocky): a temple lane.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Uwan", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 130, 110)}
TAGS = {"category": "monster", "race": "uwan", "creature_type": "fey", "role": "shouting yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["bursting from a wall", "blackened teeth", "roaring mouth", "clawed hands"],
        "pose": "bursting half out of a temple wall, roaring"}
INFO = {}


def build():
    return rustmodel.build("uwan", INFO)  # dnd-models/src/models/uwan.rs


def measure_height(m):
    """Top of the wall's ridge above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/uwan.py",
#  "items": [
#   {"id": "detail:uwan", "name": "Uwan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/uwan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple", "urban"],
#     "features": ["blackened teeth", "bursting from a wall", "clawed hands", "roaring mouth"],
#     "origin": ["japanese"],
#     "pose": ["bursting half out of a temple wall, roaring"],
#     "race": ["uwan"],
#     "role": ["shouting yokai"]}}
#  ]}
# ///
