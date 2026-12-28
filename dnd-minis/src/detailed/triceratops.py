"""Triceratops (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: a mother standing over
her nest, head lowered so that horns and frill face the predator whose tracks lead away through the mud in front of her.

- Body: a deep barrel, highest over the hips, on columnar hind legs and bent, wide-set forelegs; the right forefoot
  stands on a fallen log. The heavy tail swings round to her left and stays inside the base.
- Head: a long wedge skull with a hooked, toothless beak held a little open, a short nose horn, two long brow horns
  curving forward, cheek spikes, and a broad solid frill, saddle-shaped, grooved like bone under horn and edged with
  blunt triangular studs.
- Skin: a mosaic of small scales with scattered larger, raised ones, folds at the neck, shoulder and flank, and a
  line of low knobs down the back.
- Ground: a mud-rimmed nest with eggs and one hatchling, ferns, the log, and the three-toed tracks.

Statistics: name, size and hit points (HP 114) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Triceratops", "diam": 50.0, "size": "L", "height": 25.0, "color": (138, 126, 92)}
TAGS = {"category": "monster", "race": "triceratops", "creature_type": "beast", "role": "nest guardian",
        "weapons": ["gore", "horns"], "gear": [], "armor": "none",
        "features": ["three horns", "bony frill", "hooked beak", "scaly hide", "tail", "nest with eggs", "hatchling",
                     "ferns", "fallen log", "predator tracks"],
        "pose": "braced over its nest, head lowered to present horns and frill, one forefoot on a log"}
INFO = {}


def build():
    return rustmodel.build("triceratops", INFO)  # dnd-models/src/models/triceratops.rs


def measure_height(m):
    """Top of the frill above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/triceratops.py",
#  "items": [
#   {"id": "detail:triceratops", "name": "Triceratops", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.0, "hp": 114, "armor_class": 14, "challenge": 5.0, "stat_block": "Triceratops (SRD 5.2)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["bony frill", "fallen log", "ferns", "hatchling", "hooked beak", "nest with eggs", "predator tracks", "scaly hide", "tail", "three horns"],
#     "pose": ["braced over its nest, head lowered to present horns and frill, one forefoot on a log"],
#     "race": ["triceratops"],
#     "role": ["nest guardian"],
#     "weapons": ["gore", "horns"]}}
#  ]}
# ///
