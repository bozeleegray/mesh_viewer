"""Swarm of Rats, Medium, 25 mm base: the rats have come up the cellar drain for the cheese, and the cellar cat makes its
last stand on top of it.

A keg stands on the cobbles with a wheel of cheese on it. Rats pour out of the broken grate and up the staves; one climbs
over the back of another, one has a seat in the gap where a wedge was cut and eats with both paws, and the first has come
over the edge of the wheel with its teeth bared. The cat meets it side on: back arched, hackles up, ears flat, tail like a
bottle brush, one paw drawn back with its claws out.

Ten rats, each about 6 mm long without the tail: coat of overlapping locks, cupped ears, beady eyes in their sockets,
whisker pads, incisors (jaws parted on four of them), forepaws with toes, long hind feet and a ringed, naked tail.
Cheese: holes, the marks of the cloth on the rind, rows of bites along the edge, crumbs on the floor.
Base (cobblestone): the iron frame of the drain with its bars broken out and one bent up, a shaft with water in it.

Engraved HP 24 (SRD 5.1 Swarm of Rats).

Conventions: millimetres, Z up, the swarm faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Swarm of Rats", "diam": 25.0, "size": "M", "height": 18.0, "color": (122, 108, 100)}
TAGS = {"category": "monster", "race": "swarm of rats", "creature_type": "beast", "role": "swarm",
        "weapons": ["bites"], "gear": ["grate", "keg", "cheese"], "armor": "none",
        "features": ["swarm", "tails", "fur", "climbing", "cat"], "pose": "swarming up a keg"}


def build():
    return rustmodel.build("swarm_of_rats")  # dnd-models/src/models/swarm_of_rats.rs


def measure_height(m):
    """Top of the cat's tail above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_rats.py",
#  "items": [
#   {"id": "detail:swarm_of_rats", "name": "Swarm of Rats", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 8.0, "hp": 24, "armor_class": 10, "challenge": 0.25, "stat_block": "Swarm of Rats (SRD 5.1)", "engraved": "HP 24",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "ruins", "sewer", "swamp", "urban"],
#     "features": ["climbing", "swarm", "tails", "whiskers"],
#     "gear": ["bone", "cheese", "grate"],
#     "pose": ["pouring out of a drain"],
#     "race": ["swarm of rats"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bites"]}}
#  ]}
# ///
