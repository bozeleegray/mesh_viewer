"""Nomad Chieftain (#1754), human, Medium NPC, 25 mm base: she pours tea from high above the glass, looks the guest in
the eye instead of at the jet, and spills nothing; a desert mouse on the tray has already accepted her hospitality.

- Pose: cross-legged on a cushion, the teapot raised in the right hand, the left hand open over her knee.
- Clothes: headcloth wound round the head, the veil drawn down, robe and mantle, silver coins, pendant, earrings and
  bracelets.
- Base: woven rug with border and lozenges on rippled sand, a second cushion, the tray with three glasses and sugar,
  the curved sword in its sheath within reach.

NPC of the Nomad Tent (`village:desert_nomad_tent`). The SRD has no nomad chieftain; the base carries the Noble
stand-in named in the issue (HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Nomad Chieftain", "diam": 25.0, "size": "M", "height": 16.4, "color": (62, 78, 142)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "chieftain", "armor": "none",
        "weapons": ["curved sword"],
        "gear": ["teapot", "tea tray", "tea glasses", "cushions"],
        "features": ["desert mouse", "woven rug", "veil", "silver pendant"],
        "pose": "sitting cross-legged, pouring tea from a height"}
INFO = {}


def build():
    return rustmodel.build("nomad_chieftain", INFO)  # dnd-models/src/models/nomad_chieftain.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nomad_chieftain.py",
#  "items": [
#   {"id": "detail:nomad_chieftain", "name": "Nomad Chieftain", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 16.4, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["desert", "urban"],
#     "features": ["desert mouse", "silver pendant", "veil", "woven rug"],
#     "gear": ["cushions", "tea glasses", "tea tray", "teapot"],
#     "pose": ["sitting cross-legged, pouring tea from a height"],
#     "race": ["human"],
#     "role": ["chieftain"],
#     "weapons": ["curved sword"]}}
#  ]}
# ///
