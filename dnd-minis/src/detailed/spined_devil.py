"""Spined Devil (spinagon), Small, 25 mm base: a gargoyle-like scout of the Hells perched on a crag, about to loose
the spines of its tail.

It squats on a ledge of broken rock, wings half open, its infernal fork grounded in the right hand and the left claw
reaching out. The tail arches up behind the back and over the head like a scorpion's; the tip is a club of long
spines aimed at whoever is in front. Below the crag lies a shield that has already caught two of them, still burning.

Head: broad and low, with a gaping underslung jaw, fangs, deep eyes under a spiked brow, a flat snout, ragged ears and
a crest of quills instead of horns.
Body: pot-bellied, with a ribbed chest, digitigrade legs and three-clawed feet hooked over the ledge. Quills stand
in rows down the back and tail, on the shoulders, elbows, knees and jaw.
Wings: `imp` panels between a bowed arm and three fingers with claws.
Fork: three curved tines on a collar, a bound haft and a butt spike.

Base (rocky): three tilted, broken slabs of rock, a split lava crust, the shield with boss, rim and planks, and rubble.

No SRD stat block, so the base is engraved with the name only. Size (Small), the fork, the fiery tail spines, flight
and the home plane (Nine Hells) are from the summary at https://www.aidedd.org/monster/spined-devil; the pose and scene
are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Spined Devil", "diam": 25.0, "size": "S", "height": 21.0, "color": (150, 84, 62)}
TAGS = {"category": "monster", "race": "spined devil", "creature_type": "fiend", "role": "scout",
        "weapons": ["infernal fork", "tail spines", "claws"], "gear": ["shield"], "armor": "none",
        "features": ["wings", "spines", "tail", "fangs", "claws", "pointed ears", "digitigrade", "flames"],
        "pose": "perched on a crag, tail arched over the head"}
INFO = {}


def build():
    return rustmodel.build("spined_devil", INFO)  # dnd-models/src/models/spined_devil.rs


def measure_height(m):
    """Top of the skull, without the quills, wings or tail, above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spined_devil.py",
#  "items": [
#   {"id": "detail:spined_devil", "name": "Spined Devil", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["nine-hells"],
#     "features": ["claws", "digitigrade", "fangs", "flames", "pointed ears", "spines", "tail", "wings"],
#     "gear": ["shield"],
#     "pose": ["perched on a crag, tail arched over the head"],
#     "race": ["spined devil"],
#     "role": ["scout"],
#     "weapons": ["claws", "infernal fork", "tail spines"]}}
#  ]}
# ///
