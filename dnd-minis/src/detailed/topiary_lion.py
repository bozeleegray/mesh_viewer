"""Topiary Lion, Large, 50 mm base: a lion clipped out of a box hedge tears itself loose from the rest of the hedge and
goes for the gardener who was trimming it. It heaves its forequarters over the top of the hedge, jaws wide, one paw
raised to strike and the other on the gardener's coat tail as he crawls away. Its loins are still bare, twisted
branches rooted in the block, and its haunches bulge out of the clipped sides with the hind paws already in front.

Everything on it is plant: a coat of single leaves lying along the limbs, a mane of four rings of long ribbed leaves,
berries for eyes, thorns for teeth and claws, a leaf for a tongue, and a tail with a clipped ball at the end.

Base: flagstones strewn with clippings, his shears, straw hat and ladder, and a stone urn with a ball of box.
Original design (the points of #794). Construct (animated plant; no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Topiary Lion", "diam": 50.0, "size": "L", "height": 40.0, "color": (78, 112, 60)}
TAGS = {"category": "monster", "race": "topiary lion", "creature_type": "plant", "role": "guardian",
        "weapons": ["bite", "claws"], "gear": ["shears", "urn", "ladder", "hat"], "armor": "none",
        "features": ["leaf coat", "leaf mane", "thorn claws", "box hedge", "garden", "gardener"],
        "pose": "tearing itself out of a hedge, paw raised"}


def build():
    return rustmodel.build("topiary_lion")  # dnd-models/src/models/topiary_lion.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/topiary_lion.py",
#  "items": [
#   {"id": "detail:topiary_lion", "name": "Topiary Lion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/topiary_lion.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["urban"],
#     "features": ["box hedge", "garden", "gardener", "leaf coat", "leaf mane", "thorn claws"],
#     "gear": ["hat", "ladder", "shears", "urn"],
#     "pose": ["tearing itself out of a hedge, paw raised"],
#     "race": ["topiary lion"],
#     "role": ["guardian"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
