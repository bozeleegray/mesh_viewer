"""Spice Merchant (#1748), tabaxi, Medium NPC, 25 mm base: she leans over her baskets and blows a pinch of powder off her palm
for the customer to smell. The customer is a mouse on the front heap, and all of it lands on its head.

- Pose: bent forward at the hips, the left palm open under the lips, the right hand propped on the scoop that stands in the
  spice. The powder leaves the palm as a cloud and comes down in a trail.
- Clothes: silk headcloth with beads along the edge, the ears through it with rings; wide sleeves, sash with fringed ends,
  coin necklace, bracelets, long skirt. The fur shows on the tail.
- Gear: brass scoop; brass scales, seeds in one pan and the weight in the other.
- Base: paving; three woven baskets with cone-shaped heaps, a price tag; a mortar; the post of the awning with a scalloped
  strip of cloth, the scales on its arm.

Townsfolk NPC of the Bazaar Stall Row (`village:desert_bazaar_stalls`); the SRD has no spice merchant, so the base carries
the Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Spice Merchant", "diam": 25.0, "size": "M", "height": 21.6, "color": (186, 112, 52)}
TAGS = {"category": "npc", "race": "tabaxi", "creature_type": "humanoid", "role": "spice merchant", "armor": "none",
        "weapons": [], "gear": ["brass scales", "scoop", "spice baskets", "mortar and pestle", "awning post"],
        "features": ["cloud of powder", "silk headcloth", "earrings", "wide sleeves", "coin necklace", "curled tail", "mouse"],
        "pose": "leaning over the baskets, blowing powder off the open palm"}
INFO = {}


def build():
    return rustmodel.build("spice_merchant", INFO)  # dnd-models/src/models/spice_merchant.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spice_merchant.py",
#  "items": [
#   {"id": "detail:spice_merchant", "name": "Spice Merchant", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["cloud of powder", "coin necklace", "curled tail", "earrings", "mouse", "silk headcloth", "wide sleeves"],
#     "gear": ["awning post", "brass scales", "mortar and pestle", "scoop", "spice baskets"],
#     "pose": ["leaning over the baskets, blowing powder off the open palm"],
#     "race": ["tabaxi"],
#     "role": ["spice merchant"]}}
#  ]}
# ///
