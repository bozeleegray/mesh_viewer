"""Gate Sentry (#1757), dragonborn, Medium NPC, 25 mm base: he shades his eyes against the sun and studies a cloud of
dust on the horizon; the gecko on the gatepost does exactly the same.

- Pose: one hand over the brow, the planted spear in the other.
- Clothes: spired helmet, coat of scales, sun cape, sash, a round shield with a sun on the back, signal horn; a
  pennant on the spear.
- Base: corner of a mud-brick parapet with the gecko on its post, a water jar, wind-blown sand.

NPC of the Desert City Gate (`village:desert_city_gate`). The SRD has no gate sentry; the base carries the Guard
stand-in named in the issue (HP 11).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Gate Sentry", "diam": 25.0, "size": "M", "height": 22.5, "color": (176, 124, 62)}
TAGS = {"category": "npc", "race": "dragonborn", "creature_type": "humanoid", "role": "guard", "armor": "scale",
        "weapons": ["spear"],
        "gear": ["sun shield", "horn", "water jar", "pennant"],
        "features": ["gecko", "mud-brick parapet", "spired helmet", "sun cape"],
        "pose": "shading the eyes with one hand, spear planted"}
INFO = {}


def build():
    return rustmodel.build("gate_sentry", INFO)  # dnd-models/src/models/gate_sentry.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gate_sentry.py",
#  "items": [
#   {"id": "detail:gate_sentry", "name": "Gate Sentry", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.5, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["desert", "urban"],
#     "features": ["gecko", "mud-brick parapet", "spired helmet", "sun cape"],
#     "gear": ["horn", "pennant", "sun shield", "water jar"],
#     "pose": ["shading the eyes with one hand, spear planted"],
#     "race": ["dragonborn"],
#     "role": ["guard"],
#     "weapons": ["spear"]}}
#  ]}
# ///
