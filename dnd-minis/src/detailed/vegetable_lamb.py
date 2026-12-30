"""Vegetable Lamb (#2610), Medium, 25 mm base: the barometz of medieval travel books (Mandeville), a living lamb of Central Asia
that grows on a stalk and lives as long as it can reach grass. This one has eaten everything round it but the last daisy.

- Lamb: curly fleece, held by the belly in five sepals on a bent stalk. It strains forward and down on a long bare neck, tongue
  out, eyes popping, four legs paddling in the air.
- A rabbit on its hind legs, just out of the lamb's reach, with the daisy in its mouth.
- Plant: a stalk with a tendril round it, roots, four broad leaves, and a runner to a second pod.
- The pod has split and peeled back; a small lamb sleeps in it, its chin on the edge.
- Base: bare soil with bitten-off stubble as far as the lamb reaches, tall grass beyond, stones.

FDM: larger curls, thicker leaves, petals and grooves, fewer petals and stubble.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Vegetable Lamb", "diam": 25.0, "size": "M", "height": 16.4, "color": (214, 206, 180)}
TAGS = {"category": "monster", "race": "vegetable lamb", "creature_type": "plant", "role": "hungry fruit", "armor": "none",
        "weapons": [], "gear": ["daisy"],
        "features": ["grows on a stalk", "fleece", "sepals", "tendril", "leaves", "seed pod", "sleeping lamb", "rabbit",
                     "tongue out"],
        "pose": "straining from its stalk toward the last daisy, which a rabbit eats just out of reach"}
INFO = {}


def build():
    return rustmodel.build("vegetable_lamb", INFO)  # dnd-models/src/models/vegetable_lamb.rs


def measure_height(m):
    """Top of the tail above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vegetable_lamb.py",
#  "items": [
#   {"id": "detail:vegetable_lamb", "name": "Vegetable Lamb", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.4, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["grassland", "hills"],
#     "features": ["fleece", "grows on a stalk", "leaves", "rabbit", "seed pod", "sepals", "sleeping lamb", "tendril", "tongue out"],
#     "gear": ["daisy"],
#     "pose": ["straining from its stalk toward the last daisy, which a rabbit eats just out of reach"],
#     "race": ["vegetable lamb"],
#     "role": ["hungry fruit"]}}
#  ]}
# ///
