"""Fungus Farmer (#1707), Small deep gnome on a 25 mm base, a new NPC: the mushroom is taller than she is, and it has
begun to fall before she was through with the sickle. The beetle on the cap goes on eating.

- Farmer: bald, goggles on, mouth open; quilted smock, waxed apron, the cloth mask pulled down round the neck; the left
  hand props up the cap, the right one has the sickle hooked round the stalk.
- Harvest: basket with two straps on her back, toadstools in it, a spore sieve on its side.
- Base: compost bed in two steps with boards and pegs, the mushroom half cut through with two shelf fungi on the stalk,
  a blind cave beetle with long feelers, seven small toadstools.

She belongs to the Fungus Farm (`village:ud_fungus_farm`). Engraved HP 4 (Commoner), the stand-in named in the issue:
SRD 5.1 says that commoners "include peasants, serfs, slaves, servants, pilgrims, merchants, artisans, and hermits".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Fungus Farmer", "diam": 25.0, "size": "S", "height": 14.9, "color": (128, 118, 96)}
TAGS = {"category": "npc", "race": "deep gnome", "creature_type": "humanoid", "role": "farmer", "armor": "none",
        "weapons": ["sickle"], "gear": ["goggles", "waxed apron", "cloth mask", "back basket", "spore sieve"],
        "features": ["giant mushroom", "shelf fungi", "cave beetle", "stepped compost bed", "pointed ears"], "pose":
        "cutting a mushroom taller than herself, one hand propping the cap"}
INFO = {}


def build():
    return rustmodel.build("fungus_farmer", INFO)  # dnd-models/src/models/fungus_farmer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fungus_farmer.py",
#  "items": [
#   {"id": "detail:fungus_farmer", "name": "Fungus Farmer", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 14.9, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave beetle", "giant mushroom", "pointed ears", "shelf fungi", "stepped compost bed"],
#     "gear": ["back basket", "cloth mask", "goggles", "spore sieve", "waxed apron"],
#     "pose": ["cutting a mushroom taller than herself, one hand propping the cap"],
#     "race": ["deep gnome"],
#     "role": ["farmer"],
#     "theme": ["mushroom"],
#     "weapons": ["sickle"]}}
#  ]}
# ///
