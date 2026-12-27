"""Giant Octopus, Large, 50 mm base: an octopus sprawled over a sunken ship's cannon. It feels down the muzzle for its
supper and holds up the ball it has already pulled out, while the crab it is after sits on top of its head, claws up.

Body: a full mantle leaning back over the head, its hide pebbled in low domes with warts between them; eyes on turrets
under heavy lids, with horizontal slit pupils and horns above; a siphon on its right side; skin between the arms.
Arms: eight tapering arms with two staggered rows of suckers. One goes down the bore, one is coiled round the ball, two
hang over the barrel to the sand in front, one lies over the breech, one is wound round the chase, one reaches back over
the sand, and one comes up behind the mantle to feel for whatever is walking about up there.
Crab: on the crown, legs dug in, both claws raised, one larger than the other.

Base (rocky, under rippled sand): the ship's gun with reinforce rings, trunnion, knob and barnacles, on what is left of
its carriage; a wooden truck, a heap of shot, a starfish, a scallop, kelp, stones.

Engraved HP 52 (SRD 5.1 Giant Octopus).

Conventions: millimetres, Z up, the octopus faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Octopus", "diam": 50.0, "size": "L", "height": 28.0, "color": (168, 120, 116)}
TAGS = {"category": "monster", "race": "giant octopus", "creature_type": "beast", "role": "grappler",
        "weapons": [], "gear": ["cannon", "cannonballs"], "armor": "none",
        "features": ["tentacles", "suckers", "mantle", "slit pupils", "siphon", "papillae", "web", "crab", "starfish",
                     "shell", "kelp", "barnacles", "seabed base"],
        "pose": "sprawled over a cannon, one arm down the muzzle"}
INFO = {}


def build():
    return rustmodel.build("giant_octopus", INFO)  # dnd-models/src/models/giant_octopus.rs


def measure_height(m):
    """Top of the mantle above the base top (the crab and the raised arms excluded)."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_octopus.py",
#  "items": [
#   {"id": "detail:giant_octopus", "name": "Giant Octopus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "hp": 52, "armor_class": 11, "challenge": 1.0, "stat_block": "Giant Octopus (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["water"],
#     "features": ["barnacles", "crab", "kelp", "mantle", "papillae", "seabed base", "shell", "siphon", "slit pupils", "starfish", "suckers", "tentacles", "web"],
#     "gear": ["cannon", "cannonballs"],
#     "pose": ["sprawled over a cannon, one arm down the muzzle"],
#     "race": ["giant octopus"],
#     "role": ["grappler"]}}
#  ]}
# ///
