"""Magmin, Small, 25 mm base: a fire imp of living magma that has found the powder store.

Detail pass, sculpted from scratch. SRD 5.1: a Small elemental that sets fire to whatever it touches (Touch), can burst
into flame (Ignited Illumination) and explodes when it dies (Death Burst), so it has nothing to fear from a bang:
- Magmin: rides a keg of black powder like a pony, one leg kicked out, a fistful of fire flung up in its left hand and one
  burning fingertip of the right on the fuse. Plates of cooled crust with molten seams between them, a pot belly, a
  furnace of a mouth, ember eyes, a mane of flames.
- Keg: staves, riveted hoops, a skull and crossbones on the head, chocks under it, a leak of powder from a sprung stave.
- Goblin sapper: down on its knees and elbows in front, goggles pushed up, eyes screwed shut, both hands clamped on its ears.

Base: flagstones, a pile of round bombs, a crate of more in straw, and the footprints that the magmin melted into the stone
on its way in.

Engraved HP 9 (SRD 5.1 Magmin).

Conventions: millimetres, z = 0 at the base top, the magmin faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Magmin", "diam": 25.0, "size": "S", "height": 19.7, "color": (186, 104, 72)}
TAGS = {"category": "monster", "race": "magmin", "creature_type": "elemental", "role": "arsonist",
        "weapons": ["ignited touch"], "gear": ["powder keg", "bombs"], "armor": "none",
        "features": ["magma body", "flame mane", "cracked crust", "grin", "lit fuse", "goblin sapper", "melted footprints"],
        "pose": "riding a powder keg, lighting its fuse"}
INFO = {}


def build():
    return rustmodel.build("magmin", INFO)  # dnd-models/src/models/magmin.rs


def measure_height(m):
    """Crown of the head above the base top (flames excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/magmin.py",
#  "items": [
#   {"id": "detail:magmin", "name": "Magmin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.7, "hp": 9, "armor_class": 14, "challenge": 0.5, "stat_block": "Magmin (SRD 5.1)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire"],
#     "environment": ["caves", "desert", "laboratory", "mountain", "plane-of-fire"],
#     "features": ["cracked crust", "flame mane", "goblin sapper", "grin", "lit fuse", "magma body", "melted footprints"],
#     "gear": ["bombs", "powder keg"],
#     "immunity": ["fire"],
#     "pose": ["riding a powder keg, lighting its fuse"],
#     "race": ["magmin"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["arsonist"],
#     "weapons": ["ignited touch"]}}
#  ]}
# ///
