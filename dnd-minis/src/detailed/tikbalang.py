"""Tikbalang, Medium, 25 mm base: the tall, horse-headed trickster spirit of Philippine folklore that makes travellers
walk in circles. It sits in a balete tree with a cigar, its knees level with its shoulders, crooking a finger at
whoever is on the path. The last one left a salakot behind.

Detail pass (modelled from scratch; it was a small kit body with a stub of a head on three fat sausages of root):
- Head: a real horse's skull under the skin (cheek disc, facial crest, hollow above the eye, flared nostrils), turned
  over its right shoulder with the lips pulled back off two rows of big flat teeth.
- Body: gaunt, with ribs, collar bones, shoulder blades and a knobbed spine; arms and legs far too long. The legs are a
  horse's: high knee, hock, cannon, feathered fetlock and a hoof.
- Mane: shaggy locks down the neck, and in it the three thick spines of the legend (pluck one and it must serve you).
- Hands: long, knuckled fingers. The right hangs over the knee and beckons, the left holds the cigar.
- Clothes: a woven bahag with its long front flap over the root, and an amulet on a cord.
- Balete: a strangler fig, its roots plaited round a core and broken off above, one buttress arching out as the seat.

Base (earth): fig roots, fallen leaves and the traveller's salakot.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tikbalang", "diam": 25.0, "size": "M", "height": 25.0, "color": (92, 70, 54)}
TAGS = {"category": "monster", "race": "tikbalang", "creature_type": "fey", "role": "trickster",
        "weapons": ["hooves", "claws"], "gear": ["cigar", "amulet"], "armor": "none",
        "features": ["horse head", "long limbs", "mane spines", "hooves", "balete tree", "salakot"],
        "pose": "perched on a root with its knees at its shoulders, beckoning"}
INFO = {}


def build():
    return rustmodel.build("tikbalang", INFO)  # dnd-models/src/models/tikbalang.rs


def measure_height(m):
    """Tips of the ears above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tikbalang.py",
#  "items": [
#   {"id": "detail:tikbalang", "name": "Tikbalang", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/tikbalang.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "jungle"],
#     "features": ["balete tree", "hooves", "horse head", "long limbs", "mane spines", "salakot"],
#     "gear": ["amulet", "cigar"],
#     "origin": ["philippine"],
#     "pose": ["perched on a root with its knees at its shoulders, beckoning"],
#     "race": ["tikbalang"],
#     "role": ["trickster"],
#     "weapons": ["claws", "hooves"]}}
#  ]}
# ///
