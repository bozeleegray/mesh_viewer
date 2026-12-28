"""Giant Ape (#1086), Huge, on the 50 mm Large base: an old silverback that rules a drowned jungle temple. It has torn a
column off its stump and swings it overhead, roaring, while the other fist comes down on the stone face of the temple's god.

- Body: a gorilla's build: short bowed legs, a deep barrel chest with bare pectorals, a sloping back, shoulders wider than
  the hips are high, arms longer than the legs.
- Head: high sagittal crest, one heavy brow ridge over deep-set eyes, flat flared nostrils, jaws wide open with long canines,
  a tongue and a ridged palate.
- Coat: overlapping locks that follow the body and the limbs, long fringes on the forearms and elbows; face, chest, hands
  and feet are bare.
- Weapon: a fluted column with its capital, the broken end jagged, held in one fist.
- Ground: temple paving, the stump of the column, the toppled stone face split by the blow, broken blocks and ferns.

SRD 5.2: Huge beast, HP 168, CR 7. The sculpt is an original design: no artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Ape", "diam": 50.0, "size": "L", "height": 36.0, "color": (104, 98, 100)}
TAGS = {"category": "monster", "race": "ape", "creature_type": "beast", "role": "jungle temple silverback",
        "weapons": ["fist", "stone column"], "gear": [], "armor": "none",
        "features": ["gorilla build", "sagittal crest", "roaring jaws", "canines", "shaggy coat", "bare chest",
                     "torn-off column", "column stump", "toppled stone face", "broken blocks", "ferns"],
        "pose": "roaring, swinging a torn-off column overhead, the other fist splitting a stone face"}
INFO = {}


def build():
    return rustmodel.build("giant_ape", INFO)  # dnd-models/src/models/giant_ape.rs


def measure_height(m):
    """Top of the crest above the base top (the raised column is higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_ape.py",
#  "items": [
#   {"id": "detail:giant_ape", "name": "Giant Ape", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "hp": 168, "armor_class": 12, "challenge": 7.0, "stat_block": "Giant Ape (SRD 5.2)", "engraved": "HP 168",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "ruins"],
#     "features": ["bare chest", "broken blocks", "canines", "column stump", "ferns", "gorilla build", "roaring jaws", "sagittal crest", "shaggy coat", "toppled stone face", "torn-off column"],
#     "pose": ["roaring, swinging a torn-off column overhead, the other fist splitting a stone face"],
#     "race": ["ape"],
#     "role": ["jungle temple silverback"],
#     "weapons": ["fist", "stone column"]}}
#  ]}
# ///
