"""Night Hag, Medium, 25 mm base: a fiendish crone of the Gray Waste standing tall and hooded over a
sleeper's soul, ridged horns breaking out through her hood, holding up a glowing heartstone on its chain
in her long-taloned left hand, a gnarled staff crowned with a skull in her right, a bulging soul bag at
her feet.

Body on the Green Hag's frame (the human kit, gaunt), less stooped than the Green Hag, in a dark hooded
robe: a deep hood with a rolled rim and a crown seam, falling into a cape that hangs in folds to the
floor, and a robe front falling straight (no knee bulge). Face: a long hooked nose, a jutting chin,
sunken cheeks, a thin wide mouth with a snaggle tooth; lank locks escaping round it. Two ram horns root
in the brow under the hood, break out through it and curl back and down, with annular ridges. The
heartstone: a faceted hexagonal stone (table, crown, girdle, pavilion, culet bail) with six rays from
the girdle points, on a chain looping over the fingers. Staff: the Green Hag's crooked skull staff.

Base (flagstone): the soul bag (a bulging sack bound with cord, seven wailing faces and a hand pressing
out of it), three guttering candles with a cobweb strung from the staff to them, a cracked hand mirror
face up in front of her with a dropped shard, and a sheet web on the flagstones behind her.

Engraved HP 112 (SRD 5.1 Night Hag).

Conventions: millimetres, Z up, the hag faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Night Hag", "diam": 25.0, "size": "M", "height": 25.0, "color": (92, 74, 110)}
TAGS = {"category": "monster", "race": "night hag", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["claws", "staff"], "gear": ["heartstone", "soul bag", "skull staff", "candles", "mirror", "hooded robe", "cobwebs"],
        "armor": "none", "features": ["ridged horns", "hood", "hooked nose", "long claws", "lank hair"],
        "pose": "standing tall, holding up a heartstone"}
INFO = {}


def build():
    return rustmodel.build("night_hag", INFO)  # dnd-models/src/models/night_hag.rs


def measure_height(m):
    """Crown of the head above the base top (hump and staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/night_hag.py",
#  "items": [
#   {"id": "detail:night_hag", "name": "Night Hag", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/night_hag.jpg", "hp": 112, "armor_class": 17, "challenge": 5.0, "stat_block": "Night Hag (SRD 5.1)", "engraved": "HP 112",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["caves", "feywild", "forest", "jungle", "nine-hells", "ruins", "shadowfell", "swamp", "urban"],
#     "features": ["hood", "hooked nose", "lank hair", "long claws", "ridged horns"],
#     "gear": ["candles", "cobwebs", "heartstone", "hooded robe", "mirror", "skull staff", "soul bag"],
#     "origin": ["britannic", "germanic", "norse", "slavic"],
#     "pose": ["standing tall, holding up a heartstone"],
#     "race": ["night hag"],
#     "resistance": ["bludgeoning", "cold", "fire", "piercing", "slashing"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "staff"]}}
#  ]}
# ///
