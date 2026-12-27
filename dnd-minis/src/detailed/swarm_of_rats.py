"""Swarm of Rats (new monster), Medium, 25 mm base: a seething heap of rats pouring out of a broken
sewer grate across wet cobbles, some climbing over the others, heads up and snapping.

Each rat is built from one parametric spline body (`rat_ops`, the swept-section technique of the
Giant Weasel at small scale): a narrow pointed snout (sturdier on FDM) with large, thin round ears,
beady eyes close to the snout, whisker pads dotted with follicles (resin), a nose and incisors, a
plump body, short legs with small feet and a long, thin, naked tail that curls away. Each rat takes a
size, a nose-up pitch, raised forepaws (rearing) or only its forequarters (emerging), and an open
mouth (a dropped lower jaw on long incisors; resin). Eight rats: one scrambling steeply up over the
others, one rearing on top of the heap, one coming up out of the drain between the broken bars, the
rest at different headings and sizes with their tails tangled. Fur: short streaks lying back along
each rat (anisotropic noise in the nearest rat's frame; resin).

Base (cobblestone, a sewer): a broken iron grate (bars and a frame, riveted, pitted with rust on
resin) over a drain pit cut into the base, with standing water rippling round the emerging rat; wet
puddles (resin; on FDM they leave webs in the cobble joints), a broken crock, a rag, a dropped coin
pouch with coins spilled from its mouth, a gnawed bone and a cheese rind.

Engraved HP 24 (SRD 5.1 Swarm of Rats).

Conventions: millimetres, Z up, the swarm faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Swarm of Rats", "diam": 25.0, "size": "M", "height": 8.0, "color": (122, 108, 100)}
TAGS = {"category": "monster", "race": "swarm of rats", "creature_type": "beast", "role": "swarm",
        "weapons": ["bites"], "gear": ["grate", "bone", "cheese"], "armor": "none",
        "features": ["swarm", "tails", "whiskers", "climbing"], "pose": "pouring out of a drain"}


def build():
    return rustmodel.build("swarm_of_rats")  # dnd-models/src/models/swarm_of_rats.rs


def measure_height(m):
    """Top of the heap above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_rats.py",
#  "items": [
#   {"id": "detail:swarm_of_rats", "name": "Swarm of Rats", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 8.0, "preview": "dnd-minis/previews/detail/swarm_of_rats.jpg", "hp": 24, "armor_class": 10, "challenge": 0.25, "stat_block": "Swarm of Rats (SRD 5.1)", "engraved": "HP 24",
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
