"""Living Gate Warden (#1768), wood elf, Medium NPC, 25 mm base: she bars the path with her glaive held level until
the toll is paid; the fox at her leg has already collected it, a string of sausages.

- Pose: feet apart on the path stone, both hands on the shaft across the way, chin up.
- Clothes: leather with a pattern of bark, a cloak of leaf scales, face paint, horn and knife at the belt, a high
  ponytail.
- Base: path stone with a carved rune, roots that arch at both sides like the start of a gate, mushrooms, the fox.

NPC of the Living Gate (`village:forest_living_gate`). The SRD has no living gate warden; the base carries the Guard
stand-in named in the issue (HP 11).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Living Gate Warden", "diam": 25.0, "size": "M", "height": 22.8, "color": (98, 112, 62)}
TAGS = {"category": "npc", "race": "elf", "creature_type": "humanoid", "role": "gate warden", "armor": "leather",
        "weapons": ["glaive", "knife"],
        "gear": ["horn"],
        "features": ["fox with sausages", "rune stone", "arching roots", "leaf cloak", "face paint", "wood elf"],
        "pose": "barring the path with a level glaive"}
INFO = {}


def build():
    return rustmodel.build("living_gate_warden", INFO)  # dnd-models/src/models/living_gate_warden.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/living_gate_warden.py",
#  "items": [
#   {"id": "detail:living_gate_warden", "name": "Living Gate Warden", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.8, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["forest"],
#     "features": ["arching roots", "face paint", "fox with sausages", "leaf cloak", "rune stone", "wood elf"],
#     "gear": ["horn"],
#     "pose": ["barring the path with a level glaive"],
#     "race": ["elf"],
#     "role": ["gate warden"],
#     "weapons": ["glaive", "knife"]}}
#  ]}
# ///
