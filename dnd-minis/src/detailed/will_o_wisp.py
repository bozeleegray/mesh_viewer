"""Will-o'-Wisp, 25 mm base: a grinning skull of fire over a bog, leering down at the traveller it has lured off the path.

Wisp: slanted sockets with an ember deep in each, a brow that flares up into two points, bared fangs. Two layers of
creased flame tongues and the licks on the brow stream up and away from the traveller. Its tail, two ribbons of fire with
licks peeling off them, winds round a dead snag, which carries the print.

Traveller: sunk to the chest among rings on the water, in coat and scarf, with a pack and a bedroll. One hand claws at
the snapped planks of the boardwalk, the other still reaches for the light; his mouth is open. His feathered hat floats
in front.

Base (bog): the end of a boardwalk with its mooring post and rope, the bone hand of an earlier victim, cattails, sedge,
lily pads and mud banks.

Engraved HP 22 (SRD 5.1 Will-o'-Wisp).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Will-o'-Wisp", "diam": 25.0, "size": "M", "height": 34.0, "color": (176, 190, 196)}
TAGS = {"category": "monster", "race": "will-o'-wisp", "creature_type": "undead", "role": "lurer",
        "weapons": [], "gear": ["hat", "backpack"], "armor": "none",
        "features": ["flaming skull", "flames", "dead tree", "sinking traveller", "boardwalk", "skeletal hand", "cattails"], "pose": "hovering"}
INFO = {}


def build():
    return rustmodel.build("will_o_wisp", INFO)  # dnd-models/src/models/will_o_wisp.rs


def measure_height(m):
    """Top of the tallest flame above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/will_o_wisp.py",
#  "items": [
#   {"id": "detail:will_o_wisp", "name": "Will-o'-Wisp", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/will_o_wisp.jpg", "hp": 22, "armor_class": 19, "challenge": 2.0, "stat_block": "Will-o'-Wisp (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["lightning"],
#     "environment": ["forest", "swamp", "urban"],
#     "features": ["boardwalk", "cattails", "dead tree", "flames", "flaming skull", "sinking traveller", "skeletal hand"],
#     "gear": ["backpack", "hat"],
#     "immunity": ["lightning", "poison"],
#     "origin": ["britannic", "germanic", "irish", "scottish"],
#     "pose": ["hovering"],
#     "race": ["will-o'-wisp"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "necrotic", "piercing", "slashing", "thunder"],
#     "role": ["lurer"]}}
#  ]}
# ///
