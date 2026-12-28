"""Solar, Large, 50 mm base: the greatest of the angels, treading a fiend back into the crack it climbed out of.

Detail pass, sculpted from scratch:
- Pose: one sandalled foot on the fiend's back, the other braced on the temple floor; the greatsword is swung back over the
  head for the stroke, and the left fist hauls the fiend's chain tight.
- Solar: calm face, wind-blown hair, a sun-disc of straight and waved rays behind the head; a muscled cuirass with a sun on
  the breast, layered pauldrons, a skirt of leather straps over a wind-caught tunic, vambraces, greaves with knee-cops.
- Wings: every primary, secondary and covert is a feather of its own, front and back, on a bent arm.
- Fiend: ram's horns, a tusked roar, a spiked spine, an iron collar, claws raking the paving, one torn wing.
- Base: a flagged floor split by cracks that run out from the pit, slabs heaved up round it, tongues of hellfire.
In FDM the feathers, fingers, chain and rays are thicker, the chain has fewer links, and there are fewer straps, feathers and spikes.

Engraved HP 243 (SRD 5.1 Solar).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Solar", "diam": 50.0, "size": "L", "height": 38.9, "color": (226, 206, 150)}
TAGS = {"category": "monster", "race": "solar", "creature_type": "celestial", "role": "champion",
        "weapons": ["greatsword"], "gear": ["greatsword", "halo", "chain"], "armor": "plate",
        "features": ["feathered wings", "halo", "long hair", "breastplate", "greatsword", "chained fiend"],
        "pose": "treading down a chained fiend, greatsword swung back over its head"}
INFO = {}


def build():
    return rustmodel.build("solar", INFO)  # dnd-models/src/models/solar.rs


def measure_height(m):
    """Top of the head above the base top (halo, sword and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/solar.py",
#  "items": [
#   {"id": "detail:solar", "name": "Solar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.9, "hp": 243, "armor_class": 21, "challenge": 21.0, "stat_block": "Solar (SRD 5.1)", "engraved": "HP 243",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["celestial"],
#     "damage": ["fire", "piercing", "radiant", "slashing"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["breastplate", "chained fiend", "feathered wings", "greatsword", "halo", "long hair"],
#     "gear": ["chain", "greatsword", "halo"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["treading down a chained fiend, greatsword swung back over its head"],
#     "race": ["solar"],
#     "resistance": ["bludgeoning", "piercing", "radiant", "slashing"],
#     "role": ["champion"],
#     "weapons": ["greatsword"]}}
#  ]}
# ///
