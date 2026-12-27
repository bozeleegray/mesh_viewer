"""Ittan-momen, Medium, 25 mm base: the flying strip of cotton of Japanese folklore (Kagoshima), a bolt of
white cloth about ten metres long that flutters through the night sky and wraps itself round the faces and
necks of people walking home late. It has coiled once round a wooden
field post and rears over the path, the wide cloth billowing, its face hanging down to look at the traveller
whose bucket and hat lie dropped below.

Detail pass:
- Cloth (`_Drape`): one smooth, wide, rippling length of cotton with lengthwise folds and rolled hems (it was a narrow
  strap, stepped along its length by a ripple put on point by point).
- Face: pushed through the cloth from behind, with a heavy brow, long narrow eyes with pupils, bags and the crease
  of a grin; it was a few millimetres of slits.
- The free end is torn into four curling strips; the end on the ground is frayed.

A capped field post holds the coil; a toppled stave bucket (oke) spills its water across the path into a rippling
puddle; a conical kasa lies with its chin cord trailing.

Base (earth): a country path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ittan-momen", "diam": 25.0, "size": "M", "height": 18.0, "color": (236, 232, 222)}
TAGS = {"category": "monster", "race": "ittan-momen", "creature_type": "fey", "role": "strangler",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["living cloth", "flying", "coils", "narrow eyes", "tsukumogami"],
        "pose": "coiled round a field post, rearing up with its free end curled over"}
INFO = {}


def build():
    return rustmodel.build("ittan_momen", INFO)  # dnd-models/src/models/ittan_momen.rs


def measure_height(m):
    """Top of the rearing cloth above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ittan_momen.py",
#  "items": [
#   {"id": "detail:ittan_momen", "name": "Ittan-momen", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland"],
#     "features": ["coils", "flying", "living cloth", "narrow eyes", "tsukumogami"],
#     "origin": ["japanese"],
#     "pose": ["coiled round a field post, rearing up with its free end curled over"],
#     "race": ["ittan-momen"],
#     "role": ["strangler"]}}
#  ]}
# ///
