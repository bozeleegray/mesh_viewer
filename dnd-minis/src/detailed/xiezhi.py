"""Xiezhi, Large, 50 mm base: the righteous one-horned beast of Chinese legend, which can tell right from
wrong, rams the guilty party with its horn and devours corrupt officials. Its image became the badge of the
censors and the name of the judicial hat. Here it stamps an official's strongbox of bribes to pieces and lowers
its horn at whoever ran.

Detail pass: a guardian beast of its own, no longer the Giant Goat (`giant_goat.py`) with ridges for a coat.
- Body: deep-chested and heavy, scaled along the back and flanks, with plated underside, a crest of flame-shaped
  tufts down the spine, and jointed legs on cloven hooves with flame tufts at the elbows and hocks.
- Head: broad and square-muzzled, lowered and turned to its left, with bulging eyes under flaming brows, flared
  nostrils, bared teeth, a beard, and one long horn, stout at the root, ringed and curving forward.
- Mane: rows of tight spiral curls, as on a temple guardian, ending in trailing locks. A tail like a flame.

Base (flagstone): the court floor. The iron-bound strongbox is stove in under the right forehoof and spills
square-holed cash and boat-shaped silver ingots; the official's winged cap and a tied scroll lie where they fell.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Xiezhi", "diam": 50.0, "size": "L", "height": 27.0, "color": (104, 96, 90)}
TAGS = {"category": "monster", "race": "xiezhi", "creature_type": "celestial", "role": "judge",
        "weapons": ["horn", "ram"], "gear": [], "armor": "none",
        "features": ["single horn", "curled mane", "scales", "beard", "cloven hooves", "official's cap", "coins"],
        "pose": "stamping, horn lowered"}
INFO = {}


def build():
    return rustmodel.build("xiezhi", INFO)  # dnd-models/src/models/xiezhi.rs


def measure_height(m):
    """Top of the back above the base top (the horn excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/xiezhi.py",
#  "items": [
#   {"id": "detail:xiezhi", "name": "Xiezhi", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/xiezhi.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain"],
#     "features": ["beard", "cloven hooves", "coins", "curled mane", "official's cap", "scales", "single horn"],
#     "origin": ["chinese"],
#     "pose": ["stamping, horn lowered"],
#     "race": ["xiezhi"],
#     "role": ["judge"],
#     "weapons": ["horn", "ram"]}}
#  ]}
# ///
