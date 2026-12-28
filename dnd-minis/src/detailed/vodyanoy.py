"""Vodyanoy, Medium, 25 mm base: the old man of the water from Slavic folklore, enthroned on a sunken log in his
mill-pond, one webbed palm pressing down the upturned pot in which he keeps a drowned soul.

Detail pass: sculpted from scratch, no longer the human kit with tubes for hair.
- Body: fat and sagging: a belly hanging over a rope belt, heavy breasts, hunched shoulders, frog's thighs and calves
  in trousers rolled at the knee, long webbed feet awash (`_web`).
- Head: a frog's: broad and flat, a wide down-turned mouth with rolled lips, bulging eyes under heavy lids with slit
  pupils, a swollen throat, warts; a long curved clay pipe.
- Beard, moustache and hair: overlapping locks of waterweed that run over whatever is under them (`_drape`), some with
  bladders; a water-lily behind the ear.
- Coat: a cloth shell offset from the body, open over the belly, with sleeves, turned cuffs, a rolled edge, buttons,
  folds and a ragged hem. Water always drips from its left skirt; that is how he is known when he walks on land.

Base: one height field of rippled water and mud bank; the log with bark, end rings and a frog; a catfish, his mount,
surfacing between his feet; lily pads, reedmace, two more soul pots and part of a wrecked mill-wheel.

Folklore spirit (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Vodyanoy", "diam": 25.0, "size": "M", "height": 18.1, "color": (96, 116, 90)}
TAGS = {"category": "monster", "race": "vodyanoy", "creature_type": "fey", "role": "lure",
        "weapons": ["drowning grasp"], "gear": ["coat", "pipe", "soul pots"], "armor": "none",
        "features": ["frog face", "weed beard", "webbed hands", "webbed feet", "warts", "catfish", "mill-wheel"],
        "pose": "seated on a sunken log, a hand on a soul pot"}
INFO = {}


def build():
    return rustmodel.build("vodyanoy", INFO)  # dnd-models/src/models/vodyanoy.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vodyanoy.py",
#  "items": [
#   {"id": "detail:vodyanoy", "name": "Vodyanoy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.1, "preview": "dnd-minis/previews/detail/vodyanoy.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["swamp", "water"],
#     "features": ["catfish", "frog face", "mill-wheel", "warts", "webbed feet", "webbed hands", "weed beard"],
#     "gear": ["coat", "pipe", "soul pots"],
#     "origin": ["slavic"],
#     "pose": ["seated on a sunken log, a hand on a soul pot"],
#     "race": ["vodyanoy"],
#     "role": ["lure"],
#     "weapons": ["drowning grasp"]}}
#  ]}
# ///
