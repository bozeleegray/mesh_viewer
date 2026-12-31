"""Alicanto (#2828), Large, 50 mm base: the bird of Chilean miners' folklore that lives among the ore hills of the Atacama and eats gold and
silver. When it has eaten its fill it is too heavy to fly. Here it has, and does not know it: it sits in a mine cart and believes that it is flying.

- Alicanto: feet over the front rim, wings spread in a banking turn, tail fanned, eyes shut, crest and scarf streaming, the lumps of its last
  meal showing through the belly.
- Viscacha behind the cart, on its hind legs: it pushes, cheeks blown up, sweating, in a miner's helmet with a candle.
- Mine cart of planks and riveted iron straps, full of ore, on rails that cross the base.
- Base: trodden soil with fallen ore, an outcrop with a hollow pecked into it, a pickaxe, a prospector's pan with a bitten gold bar.

FDM: thicker feathers, toes, claws and tips, fewer spokes, fringes and tufts, no whiskers, spikes and feather shafts, wider joints.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; the cart rolls to the right front (+X, -Y), both faces are turned toward -Y.
"""
from detailkit import rustmodel

META = {"name": "Alicanto", "diam": 50.0, "size": "L", "height": 32.7, "color": (206, 164, 62)}
TAGS = {"category": "monster", "race": "alicanto", "creature_type": "monstrosity", "role": "ore eater", "armor": "none",
        "weapons": ["beak", "claws"], "gear": ["mine cart", "scarf", "rails", "pickaxe", "gold pan", "miner's helmet with candle"],
        "features": ["bird", "spread wings", "belly full of ore", "eyes shut", "viscacha that pushes the cart"],
        "pose": "sitting in a mine cart, wings spread"}
INFO = {}


def build():
    return rustmodel.build("alicanto", INFO)  # dnd-models/src/models/alicanto.rs


def measure_height(m):
    """Tip of the raised wing above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/alicanto.py",
#  "items": [
#   {"id": "detail:alicanto", "name": "Alicanto", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.7, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "desert", "hills", "mountain"],
#     "features": ["belly full of ore", "bird", "eyes shut", "spread wings", "viscacha that pushes the cart"],
#     "gear": ["gold pan", "mine cart", "miner's helmet with candle", "pickaxe", "rails", "scarf"],
#     "origin": ["latin american"],
#     "pose": ["sitting in a mine cart, wings spread"],
#     "race": ["alicanto"],
#     "role": ["ore eater"],
#     "weapons": ["beak", "claws"]}}
#  ]}
# ///
