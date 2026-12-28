"""Scarecrow, Medium, 25 mm base: a field guardian that has woken up and is tearing itself off its cross.

Detail pass, sculpted from scratch:
- Pose: lunging down off a leaning post. Its left arm is still roped to the crossbar; the right has ripped free, claws
  raised, and the snapped lashing dangles from the bar.
- Head: a burlap sack gathered into the neck with rope, slanted eye holes under scowling folds and a jagged gash of a mouth
  sewn shut with coarse stitches, under a slouched hat with a torn, drooping brim.
- Body: a ragged, open frock coat over a burlap shirt, sewn-on patches, a rope belt, baggy trousers tied with twine, one
  gaping boot and one leg that ends in a bound sheaf. Straw bursts from the collar, cuffs, chest, knee and hat.
- Hands: sickle blades set in the straw of the cuffs.
- Base: ploughed furrows with dead, broken corn, a pumpkin on its vine, and a crow cawing on the crossbar.
In FDM the blades, straw, ropes and leaves are thicker and fewer, and the weave, the stitches round the patches and the kernels are left out.

Engraved HP 36 (Scarecrow).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Scarecrow", "diam": 25.0, "size": "M", "height": 23.2, "color": (170, 140, 90)}
TAGS = {"category": "monster", "race": "scarecrow", "creature_type": "construct", "role": "horror",
        "weapons": ["sickle claws"], "gear": ["hat", "pole", "rope"], "armor": "none",
        "features": ["sack head", "stitched mouth", "straw", "sickle claws", "crow", "patched coat", "corn", "pumpkin"],
        "pose": "tearing itself off its cross, claw raised"}
INFO = {}


def build():
    return rustmodel.build("scarecrow", INFO)  # dnd-models/src/models/scarecrow.rs


def measure_height(m):
    """Top of the sack head above the base top (hat excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/scarecrow.py",
#  "items": [
#   {"id": "detail:scarecrow", "name": "Scarecrow", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.2, "preview": "dnd-minis/previews/detail/scarecrow.jpg", "hp": 36, "armor_class": 11, "challenge": 1.0, "stat_block": "Scarecrow (Monster Manual 2014)", "engraved": "HP 36",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["slashing"],
#     "environment": ["grassland", "ruins"],
#     "features": ["corn", "crow", "patched coat", "pumpkin", "sack head", "sickle claws", "stitched mouth", "straw"],
#     "gear": ["hat", "pole", "rope"],
#     "immunity": ["poison"],
#     "pose": ["tearing itself off its cross, claw raised"],
#     "race": ["scarecrow"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["horror"],
#     "vulnerability": ["fire"],
#     "weapons": ["sickle claws"]}}
#  ]}
# ///
