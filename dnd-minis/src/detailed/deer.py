"""Deer (#1088), Medium, 25 mm base: a doe who has robbed a cabbage patch, caught with the scarecrow's straw hat between her teeth.
She has frozen: head round to her left, ears spread, tail up. The scarecrow, bareheaded now, has an arm across her back like an old
friend and looks after his hat; a wren sits on his other arm. Her fawn sleeps through it all, curled up among the cabbages.

- Doe: no antlers, a slimmer trunk and neck than the Elk, a short coat, cloven hooves with dewclaws, a broad raised tail.
- Hat: braided straw with a band, a creased crown, three bites out of the brim and loose straws at its edge.
- Scarecrow: split post, a stuffed shirt with a torn hem and a rope belt, a sack head with button eyes, a stitched mouth and a
  carrot end for a nose, straw where the hat was, an old glove.
- Ground: earth with three cabbages, the stump of a fourth, a spotted fawn, dropped leaves and grass.

Trunk, legs, hooves, head, wren and grass are shared with the Elk (`dnd-models/src/kits/deer.rs`).

Statistics: name, size and hit points (HP 4) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Deer", "diam": 25.0, "size": "M", "height": 16.0, "color": (168, 118, 76)}
TAGS = {"category": "monster", "race": "deer", "creature_type": "beast", "role": "garden thief", "armor": "none",
        "weapons": ["hooves"], "gear": ["straw hat"],
        "features": ["scarecrow", "sleeping fawn", "wren", "cabbages", "raised tail", "cloven hooves"],
        "pose": "standing frozen with a stolen straw hat in its mouth, head turned, a scarecrow's arm across its back"}
INFO = {}


def build():
    return rustmodel.build("deer", INFO)  # dnd-models/src/models/deer.rs


def measure_height(m):
    """Top of the withers above the base top (the head is higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/deer.py",
#  "items": [
#   {"id": "detail:deer", "name": "Deer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "hp": 4, "armor_class": 13, "challenge": 0.0, "stat_block": "Deer (SRD 5.1)", "engraved": "HP 4",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland"],
#     "features": ["cabbages", "cloven hooves", "raised tail", "scarecrow", "sleeping fawn", "wren"],
#     "gear": ["straw hat"],
#     "pose": ["standing frozen with a stolen straw hat in its mouth, head turned, a scarecrow's arm across its back"],
#     "race": ["deer"],
#     "role": ["garden thief"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
