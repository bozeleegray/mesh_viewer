"""Rhinoceros, Large, 50 mm base: the great armoured grazer of the savanna, short-sighted and
short-tempered, that answers a threat by charging it. It is in mid-charge at a heavy trot, its head
dropped low so the long front horn points forward at whatever it is running down, its tail up.

Built in the 25 mm frame and scaled x1.8 onto the 50 mm base (as the Allosaurus and Giant Owl are):
- Body: a deep, heavy barrel slung low between short legs, the forequarters massive under a low shoulder
  hump, the back line dipping behind the withers and rising again to a round rump.
- Hide: the rhino's plated look. Deep skin folds cut across the body behind the shoulder, in front of
  the hip and round the neck, each with a raised lip on its front edge, so the hide reads as overlapping
  plates. Over that, thick, smooth hide with a fine grain and a network of shallow creases, sagging creases low
  on the flanks, and broken, sagging wrinkles round the legs and the neck.
- Head: long and low, pitched down for the charge. A long, curved front horn rises from the nose and
  sweeps forward and up; a short second horn stands behind it. The horns are grooved lengthwise like
  matted fibre. A pointed, hooked upper lip, nostrils, a mouth line, small deep-set eyes under heavy
  brows, and two leaf-shaped, cupped ears with pointed tips, turned forward.
- Legs: short, columnar legs at a trot (left fore and right hind forward, the others pushing off), with
  heavy shoulders and thighs, thick wrinkled knees and hocks, and round three-toed feet with broad nails.
- Tail: short, carried out behind in the charge, ending in a flat, grooved tassel.
- An oxpecker rides on its shoulders.

Base (earth): a dry plain with tufts of dry grass, clods of earth thrown up behind the pushing hind
foot, a broken hunting spear trampled in its path, and stones.

SRD 5.1 stat block: Rhinoceros, HP 45.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Rhinoceros", "diam": 50.0, "size": "L", "height": 22.0, "color": (128, 120, 110)}
TAGS = {"category": "monster", "race": "rhinoceros", "creature_type": "beast", "role": "beast",
        "weapons": ["gore", "horn"], "gear": [], "armor": "none",
        "features": ["horns", "skin folds", "wrinkled hide", "tail", "hooves", "oxpecker", "dry grass",
                     "broken spear", "earth clods", "stones"],
        "pose": "charging trot, head dropped low with the front horn forward, tail raised"}
INFO = {}


def build():
    return rustmodel.build("rhinoceros", INFO)  # dnd-models/src/models/rhinoceros.rs


def measure_height(m):
    """Top of the shoulder hump or the horn tip above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rhinoceros.py",
#  "items": [
#   {"id": "detail:rhinoceros", "name": "Rhinoceros", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "hp": 45, "armor_class": 11, "challenge": 2.0, "stat_block": "Rhinoceros (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["broken spear", "dry grass", "earth clods", "hooves", "horns", "oxpecker", "skin folds", "stones", "tail", "wrinkled hide"],
#     "pose": ["charging trot, head dropped low with the front horn forward, tail raised"],
#     "race": ["rhinoceros"],
#     "role": ["beast"],
#     "weapons": ["gore", "horn"]}}
#  ]}
# ///
