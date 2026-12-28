"""Brazen Gorgon, Large, 50 mm base: a hollow bull of brass, a walking furnace built by the followers of Moloch,
charging with its ribs thrown open and a victim caught in the fire inside.

Body: no flesh anywhere. The forequarters and the haunches are two shells of overlapping brass lames (`Lame`, a short
elliptical drum with a rolled edge), joined only by a spine beam above and a fire trough below. Between them stands
the cage: the ribs on the right are shut, with the fire showing between the bars; the ribs on the left have swung up
on their hinges like a jaw. The legs are plated columns turning on bolted hinge discs.

Head: a bull mask of plate with hollow slanted eyes, a ring in the nose, fire in the open mouth, a flame sigil on
the brow and long banded horns. Two flues on the hump burn off the smoke.

Victim: a human who has got head, shoulders and one arm out over the trough, one hand clutching at the air and
the other braced on the rim. Sword and shield lie on the floor where they fell.

Base (flagstone): the floor of a temple, with burning hoofprints, a skull and broken stone.

No SRD stat block, so the name only is engraved. Size (Large), type (construct) and the opening ribs come from online
listings of the 2024 stat block.

Conventions: millimetres, Z up, the gorgon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Brazen Gorgon", "diam": 50.0, "size": "L", "height": 35.5, "color": (176, 134, 66)}
TAGS = {"category": "monster", "race": "gorgon", "creature_type": "construct", "role": "brute",
        "weapons": ["gore", "hooves", "burning rib cage"], "gear": ["trapped victim", "fallen sword", "fallen shield"],
        "armor": "plate",
        "features": ["hollow brass body", "open ribs", "inner fire", "horns", "nose ring", "cloven hooves", "flues"],
        "pose": "charging, ribs open on a trapped victim"}
INFO = {}


def build():
    return rustmodel.build("brazen_gorgon", INFO)  # dnd-models/src/models/brazen_gorgon.rs


def measure_height(m):
    """Top of the open ribs / flue fire above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/brazen_gorgon.py",
#  "items": [
#   {"id": "detail:brazen_gorgon", "name": "Brazen Gorgon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 35.5, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["forest", "grassland", "hills", "nine-hells", "temple"],
#     "features": ["cloven hooves", "flues", "hollow brass body", "horns", "inner fire", "nose ring", "open ribs"],
#     "gear": ["fallen shield", "fallen sword", "trapped victim"],
#     "pose": ["charging, ribs open on a trapped victim"],
#     "race": ["gorgon"],
#     "role": ["brute"],
#     "weapons": ["burning rib cage", "gore", "hooves"]}}
#  ]}
# ///
