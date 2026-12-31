"""Giant Snail (#2703), Large, 50 mm base: the snail that beats armed knights in the margins of English and French manuscripts of the
13th and 14th centuries. Nobody knows for certain why they fight. This knight has lost too.

- Snail: neck reared, a coiled shell with growth lines, warts in rows, folds round the foot, a smug smile. One eye bends down to the
  knight, the other looks back at the rabbit.
- The knight kneels in mail, coif and surcoat, hands pressed together, and looks up at it with clenched teeth.
- A rabbit on top of the shell trumpets the victory; a pennon hangs from the trumpet.
- A small snail has moved into the knight's great helm.
- Base: grass, the lance in three pieces, the sword, the shield (its arms: a snail) against a stone, stones, tufts, toadstools, and a
  tendril with leaves that has grown out of the border of the page.

FDM: thicker feelers, trumpet, pennon, leaves and splinters, fewer warts and folds, larger pupils and grooves, no growth lines.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; the snail crawls toward -X, the front is -Y.
"""
from detailkit import rustmodel

META = {"name": "Giant Snail", "diam": 50.0, "size": "L", "height": 27.6, "color": (168, 128, 86)}
TAGS = {"category": "monster", "race": "snail", "creature_type": "beast", "role": "knight's bane", "armor": "none",
        "weapons": [], "gear": ["trumpet", "great helm", "shield", "sword", "broken lance"],
        "features": ["coiled shell", "eyestalks", "kneeling knight", "rabbit", "small snail", "tendril"],
        "pose": "neck reared over a knight who begs for mercy"}
INFO = {}


def build():
    return rustmodel.build("giant_snail", INFO)  # dnd-models/src/models/giant_snail.rs


def measure_height(m):
    """Tips of the rabbit's ears above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_snail.py",
#  "items": [
#   {"id": "detail:giant_snail", "name": "Giant Snail", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.6, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["forest", "grassland", "swamp"],
#     "features": ["coiled shell", "eyestalks", "kneeling knight", "rabbit", "small snail", "tendril"],
#     "gear": ["broken lance", "great helm", "shield", "sword", "trumpet"],
#     "origin": ["britannic"],
#     "pose": ["neck reared over a knight who begs for mercy"],
#     "race": ["snail"],
#     "role": ["knight's bane"]}}
#  ]}
# ///
