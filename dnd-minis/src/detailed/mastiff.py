"""Mastiff, Medium, 25 mm base: a heavy mastiff standing guard on a flagged yard, head low and thrust
forward, hackles up, jaws parted in a growl, all four paws planted.

Built on the Jackal/Hyena wolf-kit body (`wolf.py`), made massive: a deep barrel chest, a broad level
back, thick short legs on large round paws (`wolf.paw_ops`), a thick short neck with a loose dewlap and
a broad, deep head (`wolf.head_ops`) with a short square muzzle, heavy jowls, brow wrinkles and folded
drop ears hanging beside the cheeks. A thick tail carried low. Short close lock fur (`bugbear.LockFur`,
`canine.fur_pass`) with raised hackles along the neck and shoulders.

Base (earth): a chewed leather strap, a gnawed bone and pebbles.

Realism pass (#695): mastiff proportions instead of the wolf kit's: the trunk sits 1.3 mm lower and
broader, the brisket reaching down to the elbows, the legs shorter and heavy (straight-boned forearms and
broad wrists, muscled gaskins and hocks) on bigger round paws with their claws and pads at a readable
size. The drop ears were built for an unscaled head; they are now sized to it, each a thick rounded flap
rooted high on the skull with a rolled fold where it breaks forward, hanging flat beside the cheek. Head:
pendulous flews hanging below the lower jaw line, a broad square front to the muzzle, and three deep
wrinkles across the brow and stop (resin). The hackles rake back along the crest instead of standing
straight up. The tail tapers from a thick root to the hock with no club of fur at the end. A studded
leather collar follows the neck fur (two bands, studs, a D-ring under the throat); the round "strap" on
the ground is now a flat, torn leather leash with a buckle and a frayed, bitten end.

Engraved HP 5 (SRD 5.1 Mastiff).

Conventions: millimetres, Z up, the mastiff faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mastiff", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 112, 74)}
TAGS = {"category": "monster", "race": "mastiff", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": ["bones", "pebbles", "collar", "leash"], "armor": "none",
        "features": ["drop ears", "heavy jowls", "dewlap", "hackles", "short muzzle", "claws"],
        "pose": "standing guard, head low, growling"}
INFO = {}


def build():
    return rustmodel.build("mastiff", INFO)  # dnd-models/src/models/mastiff.rs


def measure_height(m):
    """Top of the withers above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mastiff.py",
#  "items": [
#   {"id": "detail:mastiff", "name": "Mastiff", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/mastiff.jpg", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Mastiff (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "hills", "urban"],
#     "features": ["claws", "dewlap", "drop ears", "hackles", "heavy jowls", "short muzzle"],
#     "gear": ["bones", "collar", "leash", "pebbles"],
#     "pose": ["standing guard, head low, growling"],
#     "race": ["mastiff"],
#     "role": ["animal"]}}
#  ]}
# ///
