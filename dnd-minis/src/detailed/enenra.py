"""Enenra, Medium, 25 mm base: the smoke yokai of Japanese folklore, a monster made of smoke that rises from bonfires
in human form; only the pure of heart can see it. It billows up out of a crackling bonfire of logs as a twisting
column of smoke that swells into a gaunt human torso with long, wispy arms reaching out, its face formed from the
smoke, hollow-eyed, its hair streaming away in curls.

Built directly as one signed-distance field in the 25 mm frame: a ring of hearth stones, a stack of split logs
with bark texture and licking flame tongues; a twisting, lumpy smoke column of puffs rising into a ribbed torso,
shoulders, two long arms ending in curling smoky fingers, a gaunt face (brow, hollow eye sockets, cheekbones, open
mouth) and smoke hair streaming back into curling wisps.

Base (earth): a clearing with a bonfire.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Enenra", "diam": 25.0, "size": "M", "height": 20.0, "color": (140, 140, 150)}
TAGS = {"category": "monster", "race": "enenra", "creature_type": "elemental", "role": "smoke spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["made of smoke", "bonfire", "human form"],
        "pose": "rising from a bonfire, arms reaching out"}
INFO = {}


def build():
    return rustmodel.build("enenra", INFO)  # dnd-models/src/models/enenra.rs


def measure_height(m):
    """Top of its smoke head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/enenra.py",
#  "items": [
#   {"id": "detail:enenra", "name": "Enenra", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/enenra.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["forest"],
#     "features": ["bonfire", "human form", "made of smoke"],
#     "origin": ["japanese"],
#     "pose": ["rising from a bonfire, arms reaching out"],
#     "race": ["enenra"],
#     "role": ["smoke spirit"]}}
#  ]}
# ///
