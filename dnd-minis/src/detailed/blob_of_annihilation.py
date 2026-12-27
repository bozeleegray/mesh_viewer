"""Blob of Annihilation (#1106), 50 mm base (Gargantuan, at the library's usual reduced scale): a tide of slime that
carries the skull of a dead god, rolling through a town.

- Skull: horned brow, deep sockets, cracked vault, its jaw hanging open; slime closes over it from behind, runs down the
  forehead and pours out of the mouth into the slick.
- Halo: the god's broken sun disc, a notched ring with rays, stands out of the slime behind the skull.
- Hand: a bone hand reaches out of the flank and claws at the paving.
- Pseudopods: one has torn off the top of a watchtower and holds it up, one lashes behind.
- Town: a cottage half swallowed at the front, one townsman running from it, dissolved paving.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Blob of Annihilation", "diam": 50.0, "size": "L", "height": 40.0, "color": (112, 136, 104)}
TAGS = {"category": "monster", "race": "blob of annihilation", "creature_type": "ooze", "role": "world ender",
        "weapons": ["pseudopod", "acid"], "gear": ["broken halo"], "armor": "none",
        "features": ["dead god's skull", "horns", "sun-disc halo", "bone hand", "corrosive slime", "pseudopods", "torn-off tower",
                     "swallowed cottage", "fleeing townsman"],
        "pose": "rolling over a town, jaw hanging open, a torn-off tower held aloft"}
INFO = {}


def build():
    return rustmodel.build("blob_of_annihilation", INFO)  # dnd-models/src/models/blob_of_annihilation.rs


def measure_height(m):
    """Top of the halo above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blob_of_annihilation.py",
#  "items": [
#   {"id": "detail:blob_of_annihilation", "name": "Blob of Annihilation", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/blob_of_annihilation.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "environment": ["ruins", "urban"],
#     "features": ["bone hand", "corrosive slime", "dead god's skull", "fleeing townsman", "horns", "pseudopods", "sun-disc halo", "swallowed cottage", "torn-off tower"],
#     "gear": ["broken halo"],
#     "pose": ["rolling over a town, jaw hanging open, a torn-off tower held aloft"],
#     "race": ["blob of annihilation"],
#     "role": ["world ender"],
#     "weapons": ["acid", "pseudopod"]}}
#  ]}
# ///
