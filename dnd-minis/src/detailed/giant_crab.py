"""Giant Crab, Medium, 25 mm base: a shore crab straddling a tide pool, its crusher claw raised and open and the
cutter claw reaching low across the front.

Detail pass:
- Shell: one modelled carapace (`_Shell`) with toothed margins, raised regions that meet in grooves, and granules
  that thin out towards the back; closed mouthparts, stalked eyes in notched orbits, curled antennae.
- Claws: swollen palms with a wrist collar, granule rows, hinge pins, hooked fingers and peg teeth.
- Legs: arched, with the knees above the shell; spined upper edges, grooved faces, curved points planted on the sand.
- Base: rippled wet sand, a tide pool, a starfish, kelp, and a barnacled rock under the right hind leg.

`_chela`, `_seg` and `_walking_leg` are the earlier limb helpers, still used by the Chuul, the Glabrezu and the
Bake-kani.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Crab", "diam": 25.0, "size": "M", "height": 14.4, "color": (176, 104, 74)}
TAGS = {"category": "monster", "race": "giant crab", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["rock", "tide pool", "starfish", "kelp", "barnacles", "pebbles"], "armor": "none", "features": ["shell", "pincers",
        "many legs"], "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("giant_crab", INFO)  # dnd-models/src/models/giant_crab.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_crab.py",
#  "items": [
#   {"id": "detail:giant_crab", "name": "Giant Crab", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.4, "preview": "dnd-minis/previews/detail/giant_crab.jpg", "hp": 13, "armor_class": 15, "challenge": 0.125, "stat_block": "Giant Crab (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "desert", "underdark", "water"],
#     "features": ["many legs", "pincers", "shell"],
#     "gear": ["barnacles", "kelp", "pebbles", "rock", "starfish", "tide pool"],
#     "pose": ["rearing"],
#     "race": ["giant crab"],
#     "role": ["animal"]}}
#  ]}
# ///
