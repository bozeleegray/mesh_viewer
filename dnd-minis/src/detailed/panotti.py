"""Panotti (#2635), Medium, 25 mm base: the all-ears people of Pliny and the medieval travel books, who sleep wrapped in their
own ears. This one cannot sleep, because it hears a cricket.

- Panotti: nightshirt with folds, collar and buttons, nightcap with a pompom, one slipper on, the other foot bare. Wide eyes with
  bags under them look to its right, brows down, teeth clenched.
- Two ears from head to ground, cupped, with a rolled rim and veins; the end of the left one lies on the ground in front.
- The right hand raises the other slipper to strike, the left one holds a candle in a dish. A cork, far too small, is in the
  right ear.
- The cricket stands on the rim of the left ear, where the panotti does not look, and plays the fiddle.
- A mouse sleeps on the end of the left ear.
- Base: short grass, the pillow with the dent of the head, stones and tufts.

FDM: thicker ears, feelers, fiddle, bow and tips, larger pupils and grooves.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Panotti", "diam": 25.0, "size": "M", "height": 29.3, "color": (206, 158, 132)}
TAGS = {"category": "monster", "race": "panotti", "creature_type": "humanoid", "role": "light sleeper", "armor": "none",
        "weapons": ["slipper"], "gear": ["nightshirt", "nightcap", "candle", "pillow", "cork"],
        "features": ["giant ears", "cricket", "fiddle", "mouse", "bags under the eyes"],
        "pose": "hunting a cricket with a raised slipper while it fiddles on the rim of its ear"}
INFO = {}


def build():
    return rustmodel.build("panotti", INFO)  # dnd-models/src/models/panotti.rs


def measure_height(m):
    """Top of the cricket's feelers above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/panotti.py",
#  "items": [
#   {"id": "detail:panotti", "name": "Panotti", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.3, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["coast", "grassland", "urban"],
#     "features": ["bags under the eyes", "cricket", "fiddle", "giant ears", "mouse"],
#     "gear": ["candle", "cork", "nightcap", "nightshirt", "pillow"],
#     "origin": ["roman"],
#     "pose": ["hunting a cricket with a raised slipper while it fiddles on the rim of its ear"],
#     "race": ["panotti"],
#     "role": ["light sleeper"],
#     "weapons": ["slipper"]}}
#  ]}
# ///
