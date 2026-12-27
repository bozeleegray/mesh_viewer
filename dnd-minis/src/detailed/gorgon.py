"""Gorgon, Large, 50 mm base: a great bull clad in overlapping plates of iron, head lowered and horns
forward, snorting a rolling cloud of petrifying vapour from its nostrils across the ground in front of
it, where a fleeing goat has already turned to stone mid-leap.

Body: a deep-chested, humped bull swept along a spline (the Giant Lizard's technique) on four
legs with cloven hooves (`minotaur.hoof_ops`) and the Minotaur's bull head (`minotaur.bull_head_ops`)
with its ringed horns, lowered and turned a little. Armour: rows of overlapping iron plates over the
back, flanks, neck and legs (flat, bevelled slabs, each set with a row of rivets along its upper edge),
a heavy plated crest over the hump, and a tufted tail with a plated root.

Vapour: two jets from the nostrils swelling into a billowing cloud of lumpy puffs that rolls along the
ground and envelops the stone goat.

Detail pass (#750): the plates are staggered and shingled (varied sizes, each tipped so its trailing
edge overlaps the next row); iron bands down the neck, a riveted shaffron on the brow, and greaves with
rolled rims on the lower legs; the legs are shaped (forearm and gaskin muscle, knee and hock joints,
fetlocks); the tail is a heavy taper; the kit's horns are replaced by heavier ones that sweep out and
curve hard forward, and the nostrils flare; the cloud is lighter and the stone goat stands at its edge.

Base (rocky): cracked ground, rubble and the petrified goat (a stocky goat body caught mid-leap,
cracked across, its hind hooves still on the ground).

Engraved HP 114 (SRD 5.1 Gorgon).

Conventions: millimetres, Z up, the gorgon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gorgon", "diam": 50.0, "size": "L", "height": 26.0, "color": (110, 112, 116)}
TAGS = {"category": "monster", "race": "gorgon", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["gore", "hooves", "petrifying breath"], "gear": ["petrified goat"], "armor": "plate",
        "features": ["iron plates", "rivets", "horns", "petrifying breath", "cloven hooves", "tail tuft"],
        "pose": "head lowered, breathing vapour"}
INFO = {}


def build():
    return rustmodel.build("gorgon", INFO)  # dnd-models/src/models/gorgon.rs


def measure_height(m):
    """Top of the crest over the hump above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gorgon.py",
#  "items": [
#   {"id": "detail:gorgon", "name": "Gorgon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/gorgon.jpg", "hp": 114, "armor_class": 19, "challenge": 5.0, "stat_block": "Gorgon (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "plane-of-earth"],
#     "features": ["cloven hooves", "horns", "iron plates", "petrifying breath", "rivets", "tail tuft"],
#     "gear": ["petrified goat"],
#     "origin": ["greek", "roman"],
#     "pose": ["head lowered, breathing vapour"],
#     "race": ["gorgon"],
#     "role": ["brute"],
#     "weapons": ["gore", "hooves", "petrifying breath"]}}
#  ]}
# ///
