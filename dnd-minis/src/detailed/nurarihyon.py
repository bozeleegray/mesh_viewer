"""Nurarihyon, Medium, 25 mm base: the slippery old gentleman of Japanese folklore, sometimes called the supreme
commander of the yokai, a dignified old man with an enormous, elongated, gourd-shaped bald head, in the fine
kimono and haori of a wealthy merchant, who slips into homes in the busy evening hours and sits drinking the
owner's tea and smoking his pipe as if he owned the place. He sits cross-legged on a cushion on the tatami, a
long kiseru pipe in one hand and a teacup in the other, a tea tray at his side.

Built directly as one signed-distance field in the 25 mm frame: a seated old man in a kimono with a crossed
collar, a haori jacket with wide sleeves and a tie cord, an obi, crossed legs under the kimono skirt and tabi
feet; a long, smooth, gourd-shaped bald skull with a wrinkled brow, heavy-lidded eyes, a long nose, a thin
smile, droopy jowls, long earlobes and a wispy beard; a long kiseru pipe with a smoke puff, a teacup; a zabuton
cushion, a tray with a teapot, and an andon lamp.

Base (flagstone): a tatami room floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Nurarihyon", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 90, 120)}
TAGS = {"category": "monster", "race": "nurarihyon", "creature_type": "fey", "role": "yokai lord",
        "weapons": [], "gear": ["kiseru pipe", "teacup", "teapot"], "armor": "none",
        "features": ["gourd-shaped head", "haori jacket", "old gentleman"],
        "pose": "seated cross-legged on a cushion, pipe and teacup in hand"}
INFO = {}


def build():
    return rustmodel.build("nurarihyon", INFO)  # dnd-models/src/models/nurarihyon.rs


def measure_height(m):
    """Top of his gourd head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nurarihyon.py",
#  "items": [
#   {"id": "detail:nurarihyon", "name": "Nurarihyon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/nurarihyon.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["gourd-shaped head", "haori jacket", "old gentleman"],
#     "gear": ["kiseru pipe", "teacup", "teapot"],
#     "origin": ["japanese"],
#     "pose": ["seated cross-legged on a cushion, pipe and teacup in hand"],
#     "race": ["nurarihyon"],
#     "role": ["yokai lord"]}}
#  ]}
# ///
