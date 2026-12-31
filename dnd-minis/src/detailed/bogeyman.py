"""Bogeyman (#2758), Large, 50 mm base: the bogeyman of English folklore, who hides under the bed and grabs children by the foot.
Tonight the child was under the bed first.

- Bogeyman on the bed: knees drawn up, quilt round its shoulders, the child's teddy bear squeezed in its paws. Eyes like saucers turned to
  the claw, trembling lip, tusks, hanging ears, ringed horns with a lost sock on the left one, shaggy fur, big clawed feet.
- Child on its belly under the bed: striped pajamas, nightcap with a bobble, a finger to its lips. The right fist holds a stick with a
  stuffed glove that has claws, just next to the monster's toes.
- Bed: sags under the weight. Headboard with a moon, footboard, turned posts, pillow, the end of the quilt with a patch.
- Base: floorboards, a braided rug, toy blocks, a ball, a candle, a dust bunny.

FDM: thicker claws, straw, locks and tips, fewer fingers and locks, larger pupils and grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the headboard is at +X, the glove at -X.
"""
from detailkit import rustmodel

META = {"name": "Bogeyman", "diam": 50.0, "size": "L", "height": 47.2, "color": (92, 84, 124)}
TAGS = {"category": "monster", "race": "bogeyman", "creature_type": "fey", "role": "terror of the nursery", "armor": "none",
        "weapons": ["claws"], "gear": ["bed", "quilt", "teddy bear", "glove on a stick", "nightcap", "candle"],
        "features": ["shaggy fur", "ringed horns", "hanging ears", "tusks", "sock on a horn", "child under the bed", "dust bunny", "toy blocks"],
        "pose": "sitting on a child's bed, knees drawn up, squeezing a teddy bear, staring at a claw that rises beside the bed"}
INFO = {}


def build():
    return rustmodel.build("bogeyman", INFO)  # dnd-models/src/models/bogeyman.rs


def measure_height(m):
    """The sock on the horn above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bogeyman.py",
#  "items": [
#   {"id": "detail:bogeyman", "name": "Bogeyman", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 47.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["shadowfell", "urban"],
#     "features": ["child under the bed", "dust bunny", "hanging ears", "ringed horns", "shaggy fur", "sock on a horn", "toy blocks", "tusks"],
#     "gear": ["bed", "candle", "glove on a stick", "nightcap", "quilt", "teddy bear"],
#     "origin": ["britannic"],
#     "pose": ["sitting on a child's bed, knees drawn up, squeezing a teddy bear, staring at a claw that rises beside the bed"],
#     "race": ["bogeyman"],
#     "role": ["terror of the nursery"],
#     "weapons": ["claws"]}}
#  ]}
# ///
