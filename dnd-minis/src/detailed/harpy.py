"""Harpy, Medium, 25 mm base: a vulture-winged woman perched on a crag, head thrown back in her luring
song, wings half raised and mantled over her prey, talons hooked over the lip of the rock.

Body: a lean woman's torso leaning forward from the hips over the crag (collarbones, shoulder blades, a
narrow waist), feathered from the breast down: overlapping, shingled contour feathers (broad rounded
teardrops lying flat, rooted high and lapping downward) over the chest, belly, hips and the thick
feathered thighs, like a bird's breast. Shoulders, neck, face and upper back are bare.

Wings in place of arms: a muscled humerus raised out and back from each shoulder to the elbow, the
forearm rising to a high wrist; eight long primaries fanning from the hand (the outermost shorter, as on
a vulture), eight secondaries hanging from the forearm and four tertials from the upper arm, each a
flat tapering feather with a raised shaft, shingled over the next; two rows of covert feathers over the
roots on both faces. At each wrist a small three-fingered hand juts from the leading edge, its fingers
ending in hooked claws.

Legs: bird legs crouched on the rock: feathered thighs, a bare scaly tarsus running forward and down
from the backward hock, three long forward toes gripping the top of the crag and curling over its front
lip so the talons hook into the rock face, and a hind toe braced behind. A fan of seven tail feathers
spreads from the rump over the back of the rock.

Head: tipped back and turned to her right, mouth open in song (`human.head_ops` face: brow, nose,
eyes, lips), a wild mane of long hair in loose strands sweeping back from a centre parting over the
shoulders and down the back, two locks falling forward over the collarbones.

Base (rocky): the crag (a rounded block with a fractured top, chips and a crack), a human skull at its
foot, a femur, a broken rib, two moulted feathers and pebbles. Engraved HP 38 (SRD 5.1 Harpy).

Conventions: millimetres, Z up, the harpy faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Harpy", "diam": 25.0, "size": "M", "height": 26.0, "color": (138, 118, 100)}
TAGS = {"category": "monster", "race": "harpy", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": ["rock", "skull", "bones", "feathers"], "armor": "none",
        "features": ["wings", "feathers", "talons", "claws", "long hair", "tail feathers", "bird legs",
                     "singing"],
        "pose": "perched, wings raised, singing"}
INFO = {}


def build():
    return rustmodel.build("harpy", INFO)  # dnd-models/src/models/harpy.rs


def measure_height(m):
    return INFO.get("top")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/harpy.py",
#  "items": [
#   {"id": "detail:harpy", "name": "Harpy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/harpy.jpg", "hp": 38, "armor_class": 11, "challenge": 1.0, "stat_block": "Harpy (SRD 5.1)", "engraved": "HP 38",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["arctic", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp"],
#     "features": ["bird legs", "claws", "feathers", "long hair", "singing", "tail feathers", "talons", "wings"],
#     "gear": ["bones", "feathers", "rock", "skull"],
#     "origin": ["greek", "roman"],
#     "pose": ["perched, wings raised, singing"],
#     "race": ["harpy"],
#     "role": ["monster"]}}
#  ]}
# ///
