"""Bath Attendant (#1750), human, Medium NPC, 25 mm base: towels on one arm, he raises the ladle like a finger: never
longer than a quarter of an hour, he always says so. The guest in the steaming basin did not listen; two feet over the
rim are all that shows.

- Pose: standing beside the basin, the ladle raised in the right hand, a stack of folded towels on the left forearm,
  speaking.
- Clothes: bare chest, wrapped waistcloth with a knot, a string of soap at the hip, towel wound round the head, large
  mustache, wooden clogs.
- Base: wet tiles with puddles, eight-sided basin with an arch carved in each side, water, bubbles, curls of steam,
  the guest's feet.

NPC of the Bathhouse (`village:desert_bathhouse`). The SRD has no bath attendant; the base carries the Commoner
stand-in named in the issue (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Bath Attendant", "diam": 25.0, "size": "M", "height": 24.5, "color": (120, 164, 172)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "bath attendant", "armor": "none",
        "weapons": [],
        "gear": ["ladle", "towels", "soap on a string", "wooden clogs"],
        "features": ["feet over a basin", "steam", "carved basin", "mustache", "wet tiles"],
        "pose": "raising a ladle in warning, towels on the other arm"}
INFO = {}


def build():
    return rustmodel.build("bath_attendant", INFO)  # dnd-models/src/models/bath_attendant.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bath_attendant.py",
#  "items": [
#   {"id": "detail:bath_attendant", "name": "Bath Attendant", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["carved basin", "feet over a basin", "mustache", "steam", "wet tiles"],
#     "gear": ["ladle", "soap on a string", "towels", "wooden clogs"],
#     "pose": ["raising a ladle in warning, towels on the other arm"],
#     "race": ["human"],
#     "role": ["bath attendant"]}}
#  ]}
# ///
