"""Giant Axe Beak, Huge, on the 50 mm Large base like the other Huge figures: the axe beak grown to the height of a
house, one foot up on the tree trunk it has just chopped through, head high and turned over the next target.

Kept distinct from the Axe Beak (a lean bird pitched forward, striking down at an egg thief): this one stands tall and heavy on two
thick legs, neck in an S, wings half raised, with a beak that is a whole broad axe head.

Beak: the outline of an axe head as a 2-D polygon (`_Axe`), thickest along the top and at the root and thinning to a
cutting edge down the front, with a bevel line behind the edge and old nicks in it. The lower mandible hangs open.
Plumage: overlapping shingles (`roc.Feather`, `roc._plumage`) down the neck and body, longer hackles at the throat,
breeches on the thighs, a crest, a fan tail and short wings of one row of quills under two of coverts.
Legs: bare shanks with scutes down the front, and the Roc's four-toed gripping feet (`roc._foot`).

Base: packed earth, a felled trunk with bark and growth rings, a wedge chopped out of it under the beak, chips, a
sapling stump cut through at a slant, and a round shield split in two.

No SRD stat block, so the base carries the name only. The size (Huge) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Giant Axe Beak", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 116, 80)}
TAGS = {"category": "monster", "race": "axe beak", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["beak", "talons"], "gear": [], "armor": "none",
        "features": ["axe beak", "flightless bird", "vestigial wings", "feather crest", "talons", "chopped tree trunk",
                     "split shield"],
        "pose": "standing tall, one foot on a chopped trunk, beak open"}
INFO = {}


def build():
    return rustmodel.build("giant_axe_beak", INFO)  # dnd-models/src/models/giant_axe_beak.rs


def measure_height(m):
    """Top of the skull, without the crest, above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_axe_beak.py",
#  "items": [
#   {"id": "detail:giant_axe_beak", "name": "Giant Axe Beak", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills", "jungle", "swamp"],
#     "features": ["axe beak", "chopped tree trunk", "feather crest", "flightless bird", "split shield", "talons", "vestigial wings"],
#     "pose": ["standing tall, one foot on a chopped trunk, beak open"],
#     "race": ["axe beak"],
#     "role": ["brute"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
