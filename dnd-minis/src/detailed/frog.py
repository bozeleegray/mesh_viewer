"""Frog (#1092), Tiny beast on a 25 mm base: the frog prince on a princess's cushion. She has kissed him between the eyes, seen that
nothing happened and run, out of one of her slippers. He has not noticed: he still sits there with his eyes shut and his lips
pursed, ready for the next try.

- Frog: upright on straight forelegs, thighs folded against the flanks, webbed hind feet, folds and warts on the back, a full
  throat. The print of her lips is in relief between his eyes; a crown a size too large slips back on his head.
- Cushion: piping along the seam, a tassel at each corner, creases that run towards his weight.
- Ground: flagstones with the slipper, the golden ball he fetched from the well (a fly sits on it) and, behind, a rose.

The frog is shown well over life size next to the slipper.

Statistics: name, size and hit points (HP 1) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The scene follows the folk tale
of the Frog King; the sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Frog", "diam": 25.0, "size": "S", "height": 14.2, "color": (104, 152, 72)}
TAGS = {"category": "monster", "race": "frog", "creature_type": "beast", "role": "enchanted prince", "armor": "none",
        "weapons": ["none"], "gear": ["crown", "cushion", "golden ball", "slipper", "rose"],
        "features": ["pursed lips", "closed eyes", "kiss mark", "webbed feet", "warts", "fly"],
        "pose": "sitting on a tasseled cushion, eyes shut and lips pursed, waiting for another kiss"}
INFO = {}


def build():
    return rustmodel.build("frog", INFO)  # dnd-models/src/models/frog.rs


def measure_height(m):
    """Top of the crown above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/frog.py",
#  "items": [
#   {"id": "detail:frog", "name": "Frog", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.2, "hp": 1, "armor_class": 11, "challenge": 0.0, "stat_block": "Frog (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["forest", "jungle", "swamp", "water"],
#     "features": ["closed eyes", "fly", "kiss mark", "pursed lips", "warts", "webbed feet"],
#     "gear": ["crown", "cushion", "golden ball", "rose", "slipper"],
#     "pose": ["sitting on a tasseled cushion, eyes shut and lips pursed, waiting for another kiss"],
#     "race": ["frog"],
#     "role": ["enchanted prince"]}}
#  ]}
# ///
