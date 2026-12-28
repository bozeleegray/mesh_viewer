"""Domovoi, Small, 25 mm base: the household spirit of Slavic folklore, a little old man covered head to foot
in shaggy grey hair who lives behind the stove. He guards the house and plays tricks when he is neglected.

Detail pass, sculpted from scratch:
- Pose: storming out from beside the stove after a thieving mouse, birch besom swung back over his shoulder, the other
  hand pointing at the thief.
- Head: big for the body, shouting; a bulbous nose, hollow cheeks, glaring eyes under tufted brows, pointed ears, hair
  streaming back, a moustache, and a beard to the knees, blown to one side and tied near its tip.
- Body: shaggy with stranded locks that hang along each limb, a knotted sash, foot wraps (onuchi) with crossed cords and
  plaited bast shoes (lapti).
- Base: plank floor with a Russian stove (pech): stepped cornice, chimney, arched mouth with an iron pot over the embers,
  a hearth shelf, two warming niches, a sun rosette, plaster fallen from the bricks. A cat watches from the quilt on top.
  The bowl of milk left out for him lies knocked over; the mouse has the bread. By the stove lies the old bast shoe on a
  cord in which a family carries its domovoi to a new house.
In FDM the fingers, twigs, locks and cords are thicker and fewer, and the stove has one niche.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Domovoi", "diam": 25.0, "size": "S", "height": 13.0, "color": (150, 140, 128)}
TAGS = {"category": "monster", "race": "domovoi", "creature_type": "fey", "role": "guardian",
        "weapons": ["broom"], "gear": ["broom", "bast shoes", "sash", "milk bowl", "bread"], "armor": "none",
        "features": ["long beard", "shaggy hair", "pointed ears", "bushy brows", "stove", "cat", "mouse"],
        "pose": "charging, broom raised, pointing"}
INFO = {}


def build():
    return rustmodel.build("domovoi", INFO)  # dnd-models/src/models/domovoi.rs


def measure_height(m):
    """Top of the head above the base top (raised besom excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/domovoi.py",
#  "items": [
#   {"id": "detail:domovoi", "name": "Domovoi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/domovoi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["bushy brows", "cat", "long beard", "mouse", "pointed ears", "shaggy hair", "stove"],
#     "gear": ["bast shoes", "bread", "broom", "milk bowl", "sash"],
#     "origin": ["slavic"],
#     "pose": ["charging, broom raised, pointing"],
#     "race": ["domovoi"],
#     "role": ["guardian"],
#     "weapons": ["broom"]}}
#  ]}
# ///
