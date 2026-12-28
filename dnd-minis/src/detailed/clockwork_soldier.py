"""Clockwork Soldier, Medium, 25 mm base: a wind-up guardsman on the march, a halberd leaning on its
shoulder, one boot planted on the head of another automaton, its winding key turning in its back.

Detail pass: sculpted from scratch as a machine (it was a barrel with round-ended tubes for limbs and a
box for an axe). Two primitives give it hard edges: `Lathe` (a turned profile about any axis) and `Plate`
(a cut outline with holes and an optional ground edge).

Torso: a turned cuirass with a rolled waist and collar and riveted bands, a bolted round window in the
chest onto a meshing gear train, a pressure gauge for a belt buckle and a fauld of two lames. Head: a
nutcracker's face on a drum helm: ringed lens eyes under a riveted brow band, a nasal, a brass moustache,
and a hinged jaw with a row of teeth, below a bristle crest. Limbs: turned sleeves on pinned hinge joints
with slotted bolts, three-lame pauldrons, domed knee cops, a piston behind each shin, and laminated boots
with a sole and heel. Hands: a palm block, three jointed fingers and a thumb. Back: a toothed ratchet
wheel with its pawl, the two-bowed key turned part way round, and vent slots.

Halberd: a crescent blade with a ground edge, a beaked fluke, a long spike, a socket, langets and a shod butt.

Base (flagstone): the fallen automaton's head with its neck spring sprung out, loose gears, a spanner,
a hex nut and a screw.

Generic construct (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is laid out with z = 0
at the floor and lifted onto the base at the end.
"""
from detailkit import rustmodel

META = {"name": "Clockwork Soldier", "diam": 25.0, "size": "M", "height": 25.0, "color": (168, 140, 88)}
TAGS = {"category": "monster", "race": "clockwork", "creature_type": "construct", "role": "guardian",
        "weapons": ["halberd"], "gear": ["winding key", "gears"], "armor": "plate",
        "features": ["gears", "rivets", "hinge joints", "winding key"], "pose": "marching, halberd shouldered"}
HELM_TOP = 25.7  # top of the helmet dome above the floor (crest and halberd excluded)


def build():
    return rustmodel.build("clockwork_soldier")  # dnd-models/src/models/clockwork_soldier.rs


def measure_height(m):
    """Top of the helmet dome above the base top (crest and halberd excluded)."""
    return HELM_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/clockwork_soldier.py",
#  "items": [
#   {"id": "detail:clockwork_soldier", "name": "Clockwork Soldier", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/clockwork_soldier.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["laboratory"],
#     "features": ["gears", "hinge joints", "rivets", "winding key"],
#     "gear": ["gears", "winding key"],
#     "pose": ["marching, halberd shouldered"],
#     "race": ["clockwork"],
#     "role": ["guardian"],
#     "weapons": ["halberd"]}}
#  ]}
# ///
