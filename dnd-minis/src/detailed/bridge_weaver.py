"""Bridge Weaver (#1828), tabaxi, Medium NPC, 25 mm base: astride the first cable of a new bridge he pulls the knot tight that is to
carry it, with both paws and his teeth. What is tied into it is his own tail. A monkey on the anchor stone has borrowed his
awl and has seen it.

- Pose: sitting on the cable, legs hanging, bent forward; an end of vine in each paw, the third in the teeth. The tail goes from
  the rump round the cable, under him and into the knot; the tip looks out in front of his chest.
- Clothes: short breeches; harness of crossed straps with a ring, belt with a mallet, a coil of thin vine and the empty loop of the awl.
- Base: stepped anchor stone with carved signs, a crack, moss and orchids; the cable through it, over the only plank so far, to a
  forked post at the front; a second cable waits in a coil; a stream with stones, plants with broad leaves.

He belongs to the Liana Bridge (`village:jungle_rope_bridge`). Engraved HP 4 (Commoner), the stand-in named in the issue: SRD 5.1
has no bridge weaver.

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Bridge Weaver", "diam": 25.0, "size": "M", "height": 23.2, "color": (178, 126, 66)}
TAGS = {"category": "npc", "race": "tabaxi", "creature_type": "humanoid", "role": "bridge weaver", "armor": "none",
        "weapons": ["none"], "gear": ["vines", "bone awl", "mallet", "coil of vine", "tool harness"],
        "features": ["cable", "tail tied into the knot", "monkey", "anchor stone", "carved signs", "orchids", "plank"],
        "pose": "astride a cable, tying a knot with paws and teeth"}
INFO = {}


def build():
    return rustmodel.build("bridge_weaver", INFO)  # dnd-models/src/models/bridge_weaver.rs


def measure_height(m):
    """Top of the ears above the base top; he sits on the cable."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bridge_weaver.py",
#  "items": [
#   {"id": "detail:bridge_weaver", "name": "Bridge Weaver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.2, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["anchor stone", "cable", "carved signs", "monkey", "orchids", "plank", "tail tied into the knot"],
#     "gear": ["bone awl", "coil of vine", "mallet", "tool harness", "vines"],
#     "pose": ["astride a cable, tying a knot with paws and teeth"],
#     "race": ["tabaxi"],
#     "role": ["bridge weaver"]}}
#  ]}
# ///
