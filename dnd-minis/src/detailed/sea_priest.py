"""Sea Priest (#1743), triton, Medium NPC, 25 mm base: she pours the offering into the sea, and the tide rises at her side to
answer. The octopus at the foot of the rock has been to this service before: it holds up a cup of its own.

- Pose: standing on a rock, head bent, both hands tipping a scallop bowl; the stream falls into the octopus's cup.
- Clothes: robe that ends in curls of surf, scaled bodice, girdle of rope with shells, collar of pearls, circlet of shells, a
  conch at the hip, a staff of coral in a sling on the back; fins for ears, gills on the neck.
- Base: water with ripples, a wave in separate tongues at her left, rocks with barnacles, candles in shells.

NPC of the Sea Shrine (`village:coast_sea_shrine`); the SRD has no sea priest, so the base carries the Priest stand-in
(HP 27).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Sea Priest", "diam": 25.0, "size": "M", "height": 22.8, "color": (72, 134, 146)}
TAGS = {"category": "npc", "race": "triton", "creature_type": "humanoid", "role": "priest", "armor": "none",
        "weapons": [], "gear": ["scallop bowl", "coral staff", "conch", "shell circlet", "pearls", "candles"],
        "features": ["ear fins", "gills", "scales", "robe of surf", "wave", "octopus", "barnacles", "rocks"],
        "pose": "pouring an offering from a bowl into the sea"}
INFO = {}


def build():
    return rustmodel.build("sea_priest", INFO)  # dnd-models/src/models/sea_priest.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sea_priest.py",
#  "items": [
#   {"id": "detail:sea_priest", "name": "Sea Priest", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.8, "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "temple", "urban"],
#     "features": ["barnacles", "ear fins", "gills", "octopus", "robe of surf", "rocks", "scales", "wave"],
#     "gear": ["candles", "conch", "coral staff", "pearls", "scallop bowl", "shell circlet"],
#     "pose": ["pouring an offering from a bowl into the sea"],
#     "race": ["triton"],
#     "role": ["priest"]}}
#  ]}
# ///
