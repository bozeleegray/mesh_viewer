"""Rug of Smothering (new monster), Large, 50 mm base: an animated carpet rearing up off a manor
floor like a cobra, its back end still lying flat, the body rising in an S-curve and the front end
curling over at the top into a hood that leans forward to drop over a victim.

The rug: a woven sheet 22 mm wide and 1.25 mm thick (1.6 mm FDM) along an S-shaped path. Its cross-section is flat on
the floor and bends to an arc toward the front, so the hood cups forward and down with a deep fold over the crown, and
the body turns 17 degrees about the vertical as it rises. The lying end follows the smoothed tops of the flagstones and
sinks into them a little. The surface is an exact thick-sheet distance to a dense sampling of the mid-surface, each
voxel read in the tangent plane of its nearest sample, which also gives it smooth coordinates along and across the
cloth for the pile.

Pile (`pattern`, both faces): a main border of diamonds between two guard stripes, a diagonal lattice with a bud in each
cell, a stepped central medallion with two pendants, a smaller medallion on the lying end and on the hood, and corner
spandrels; a warp-and-weft texture (resin). Wear: patches trodden flat, a moth hole, a scorch mark, one corner of the
hood frayed to loose threads. Fringe: knotted two-strand cords (plain on FDM) of uneven length and splay, two pairs
tangled.

Base (flagstone, a manor hall): an overturned goblet, its wine running off along the joints between the stones (paths of
least height over the base's own height field), a victim's dropped lantern and dagger, scattered coins. Engraved HP 33
(SRD 5.1 Rug of Smothering).

Conventions: millimetres, Z up, the rug rears toward -Y, x > 0 is its left side.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Rug of Smothering", "diam": 50.0, "size": "L", "height": 34.0, "color": (150, 112, 98)}
TAGS = {"category": "monster", "race": "rug of smothering", "creature_type": "construct", "role": "ambusher",
        "weapons": [], "gear": ["goblet", "lantern", "dagger", "coins"], "armor": "none",
        "features": ["animated object", "woven pattern", "fringe", "rearing"], "pose": "rearing"}


def build():
    return rustmodel.build("rug_of_smothering")  # dnd-models/src/models/rug_of_smothering.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rug_of_smothering.py",
#  "items": [
#   {"id": "detail:rug_of_smothering", "name": "Rug of Smothering", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/rug_of_smothering.jpg", "hp": 33, "armor_class": 12, "challenge": 2.0, "stat_block": "Rug of Smothering (SRD 5.1)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["laboratory", "ruins"],
#     "features": ["animated object", "fringe", "rearing", "woven pattern"],
#     "gear": ["coins", "dagger", "goblet", "lantern"],
#     "immunity": ["poison", "psychic"],
#     "pose": ["rearing"],
#     "race": ["rug of smothering"],
#     "role": ["ambusher"]}}
#  ]}
# ///
