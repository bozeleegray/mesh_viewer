"""Allosaurus, Large, 50 mm base: a halfling naturalist has hidden in a hollow log. The allosaurus stands with one foot
on it and pushes its open jaws at one end; the halfling comes crawling out of the other, screaming, one hand out for the
sketchbook.

Allosaurus: one body swept along a line from the tip of the tail, raised over the halfling, across the hips to the neck,
which bends round so that the head is seen from the side by whoever looks at the front. Head with a flat horn before each
eye, ridges along the snout, hollows in the skull before the eye, slit pupils, lips, teeth curved back, a tongue. Rows of
small scales with three rows of big ones along each flank, keeled scutes down the back, rings of loose skin on the neck.
Short arms with three hooked claws; bird legs with scutes on shank and toes, one foot on the ground, the other on the log,
its claws in the bark.
Halfling: curly hair, round spectacles, scarf, rolled-up sleeves, the strap of a satchel.

Base (earth): the log with furrowed bark, splintered ends, the stub of a branch and shelf fungi; a cycad with its crown of
fronds and a cone, ferns, horsetails, stones; the sketchbook, open at a portrait of the allosaurus, the pencil, the hat.

Engraved HP 51 (SRD Allosaurus).

Conventions: millimetres, Z up, the scene faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Allosaurus", "diam": 50.0, "size": "L", "height": 23.3, "color": (122, 112, 86)}
TAGS = {"category": "monster", "race": "allosaurus", "creature_type": "beast", "role": "beast",
        "weapons": ["bite", "claws"], "gear": ["sketchbook", "hat"], "armor": "none",
        "features": ["dinosaur", "theropod", "open jaws", "teeth", "lacrimal horns", "scales", "dorsal scutes",
                     "clawed arms", "halfling", "hollow log", "cycad", "ferns", "horsetails", "stones"],
        "pose": "one foot on a hollow log, jaws open at the hole, tail raised"}
INFO = {}


def build():
    return rustmodel.build("allosaurus", INFO)  # dnd-models/src/models/allosaurus.rs


def measure_height(m):
    """Top of the hips above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/allosaurus.py",
#  "items": [
#   {"id": "detail:allosaurus", "name": "Allosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 23.3, "hp": 51, "armor_class": 13, "challenge": 2.0, "stat_block": "Allosaurus (SRD 5.2)", "engraved": "HP 51",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["clawed arms", "cycad", "dinosaur", "dorsal scutes", "ferns", "halfling", "hollow log", "horsetails", "lacrimal horns", "open jaws", "scales", "stones", "teeth", "theropod"],
#     "gear": ["hat", "sketchbook"],
#     "pose": ["one foot on a hollow log, jaws open at the hole, tail raised"],
#     "race": ["allosaurus"],
#     "role": ["beast"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
