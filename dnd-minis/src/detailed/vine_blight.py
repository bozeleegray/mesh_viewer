"""Vine Blight, Medium, 25 mm base: a strangling vine that has grown itself a body in the ruins and armed it with the sword of
the last explorer who came through.

Detail pass, sculpted from scratch:
- Pose: one root-foot up on a fallen column drum, trunk pitched forward, the left arm thrown out at the viewer with its
  tendril fingers spread, the right arm wound up behind the head with a stolen sword caught in its coils.
- Body: legs and arms are ropes of twisted creepers. The trunk is a basket of woven vines, burst open in front, with the skull
  of the explorer looking out through the bars and one bony arm still groping between them.
- Head: a hollow face of bark-like vine, scowling brow, seed eyes at the bottom of their sockets, a gaping maw set with
  thorns, a beard of tendrils and two curling horns of new growth.
- Leaves: a mantle of overlapping ivy leaves over the shoulders and down the back, a mane of them on the head, a ragged skirt.
- Base: temple paving, a fluted column drum, a block carved with a stepped fret, the explorer's helmet with a creeper
  through it, and roots running out over all of it.
In FDM the vines, thorns and leaves are thicker and fewer, and the trunk behind the bars is less deeply hollowed.

Engraved HP 26 (Vine Blight).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Vine Blight", "diam": 25.0, "size": "M", "height": 26.5, "color": (122, 142, 92)}
TAGS = {"category": "monster", "race": "vine blight", "creature_type": "plant", "role": "ambusher",
        "weapons": ["constricting vines", "sword"], "gear": [], "armor": "none",
        "features": ["vines", "leaves", "whip arms", "thorns", "hollow face", "seed eyes", "skull in the trunk"],
        "pose": "one foot on a column drum, reaching out, a stolen sword coiled up behind its head"}
INFO = {}


def build():
    return rustmodel.build("vine_blight", INFO)  # dnd-models/src/models/vine_blight.rs


def measure_height(m):
    """Top of the crown above the base top (horns, leaves and sword excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vine_blight.py",
#  "items": [
#   {"id": "detail:vine_blight", "name": "Vine Blight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "hp": 26, "armor_class": 12, "challenge": 0.5, "stat_block": "Vine Blight (Monster Manual 2014)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "ruins"],
#     "features": ["hollow face", "leaves", "seed eyes", "skull in the trunk", "thorns", "vines", "whip arms"],
#     "pose": ["one foot on a column drum, reaching out, a stolen sword coiled up behind its head"],
#     "race": ["vine blight"],
#     "role": ["ambusher"],
#     "weapons": ["constricting vines", "sword"]}}
#  ]}
# ///
