"""Piranha (#1093), Tiny beast on a 25 mm base: a visit to the dentist. The fish lies back on a mossy river stone, its breast fins
clutching the edges, its mouth as wide open as it goes. On its tongue stands a shrimp and scrubs a tooth.

- Piranha: deep, flat body with scales, gill cover and rayed fins; blunt head, gums, triangular teeth in both jaws, worried brows.
- Shrimp: a lamp on its forehead, a mirror in one hand and a toothbrush in the other, its tail hanging over the lip.
- The next patient: a small fish with a swollen cheek and a cloth tied round its jaw, waiting on a stone of its own.
- Ground: rippled river sand, pebbles, tape grass; the tail of the last dentist with its toothbrush, and two pulled teeth.

The shrimp is shown well over life size next to the piranha so that its limbs print.

Statistics: name, size and hit points (HP 1) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0); the SRD 5.1 has the same fish as
"Quipper". The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Piranha", "diam": 25.0, "size": "S", "height": 15.4, "color": (150, 160, 158)}
TAGS = {"category": "monster", "race": "piranha", "creature_type": "beast", "role": "predator", "armor": "none",
        "weapons": ["bite"], "gear": ["toothbrush", "dental mirror", "headlamp", "bandage"],
        "features": ["teeth", "fins", "scales", "shrimp", "small fish", "mossy stone", "water plants"],
        "pose": "lying back on a stone with its mouth wide open while a shrimp brushes its teeth"}
INFO = {}


def build():
    return rustmodel.build("piranha", INFO)  # dnd-models/src/models/piranha.rs


def measure_height(m):
    """Top of the forehead above the base top (back fin and tail excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/piranha.py",
#  "items": [
#   {"id": "detail:piranha", "name": "Piranha", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.4, "hp": 1, "armor_class": 13, "challenge": 0.0, "stat_block": "Piranha (SRD 5.2)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["jungle", "swamp", "water"],
#     "features": ["fins", "mossy stone", "scales", "shrimp", "small fish", "teeth", "water plants"],
#     "gear": ["bandage", "dental mirror", "headlamp", "toothbrush"],
#     "pose": ["lying back on a stone with its mouth wide open while a shrimp brushes its teeth"],
#     "race": ["piranha"],
#     "role": ["predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///
