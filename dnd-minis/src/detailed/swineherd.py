"""Swineherd (#1717), Medium NPC, 25 mm base: a barefoot boy running through the mud with a runaway piglet clamped under
one arm. The piglet squeals and paddles with all four legs, the straw hat has slid off his head and hangs by its cord,
and a bigger pig sits and watches the two go by.

Rolled-up sleeves, braces, a shirt tail hanging out, breeches with sewn-on patches and frayed hems. Hazel switch in the
raised right hand. Base: churned mud with hoofprints and a puddle, a full trough, the slop bucket kicked over.

NPC of the Coop and Pigsty (`village:rustic_farmyard`); the SRD has no swineherd, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Swineherd", "diam": 25.0, "size": "M", "height": 26.6, "color": (150, 116, 84)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "swineherd", "armor": "none",
        "weapons": [], "gear": ["switch", "slop bucket", "straw hat"],
        "features": ["piglet under the arm", "straw hat slipping off", "bare feet", "patched breeches", "braces",
                     "sitting pig", "feeding trough", "churned mud"],
        "pose": "running with a squealing piglet clamped under one arm"}


def build():
    return rustmodel.build("swineherd")  # dnd-models/src/models/swineherd.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swineherd.py",
#  "items": [
#   {"id": "detail:swineherd", "name": "Swineherd", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.6, "preview": "dnd-minis/previews/detail/swineherd.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bare feet", "braces", "churned mud", "feeding trough", "patched breeches", "piglet under the arm", "sitting pig", "straw hat slipping off"],
#     "gear": ["slop bucket", "straw hat", "switch"],
#     "pose": ["running with a squealing piglet clamped under one arm"],
#     "race": ["human"],
#     "role": ["swineherd"]}}
#  ]}
# ///
