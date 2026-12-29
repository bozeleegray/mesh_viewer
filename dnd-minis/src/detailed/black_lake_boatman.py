"""Black Lake Boatman (#1837), Small deep gnome on a 25 mm base, a new NPC: the reel is empty, and the line has still
not found the bottom. The lead is right beside him, in the mouth of a blind fish.

- Boatman: on one knee at the edge of the jetty, oilskin coat with a cape and hood, pale eyes without pupils, fringe of
  beard, coil of rope at the belt; the line runs through the right fist, the left hand is open and empty.
- Line: three marks for the fathoms, back over the jetty to a reel with one turn left on it.
- Base: jetty of cut stone, smooth water with rings, the bow of the moored skiff, mooring post, oar, hooded lamp, the
  fish.

He belongs to the Underground Lake Dock (`village:ud_lake_dock`). Engraved HP 4 (Commoner), the stand-in named in the
issue: SRD 5.1 says that commoners "include peasants, serfs, slaves, servants, pilgrims, merchants, artisans, and
hermits".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Black Lake Boatman", "diam": 25.0, "size": "S", "height": 14.4, "color": (74, 92, 104)}
TAGS = {"category": "npc", "race": "deep gnome", "creature_type": "humanoid", "role": "boatman", "armor": "none",
        "weapons": ["none"], "gear": ["sounding line", "reel", "oar", "hooded lamp", "oilskin coat", "rope"],
        "features": ["skiff bow", "mooring post", "blind fish", "stone jetty", "hood", "beard", "pointed ears"],
        "pose": "kneeling at the water's edge, letting out a sounding line"}
INFO = {}


def build():
    return rustmodel.build("black_lake_boatman", INFO)  # dnd-models/src/models/black_lake_boatman.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_lake_boatman.py",
#  "items": [
#   {"id": "detail:black_lake_boatman", "name": "Black Lake Boatman", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 14.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["underdark", "urban"],
#     "features": ["beard", "blind fish", "hood", "mooring post", "pointed ears", "skiff bow", "stone jetty"],
#     "gear": ["hooded lamp", "oar", "oilskin coat", "reel", "rope", "sounding line"],
#     "pose": ["kneeling at the water's edge, letting out a sounding line"],
#     "race": ["deep gnome"],
#     "role": ["boatman"]}}
#  ]}
# ///
