"""Bone Golem, Large, 50 mm base: the dead of a whole catacomb, raised as one body, tearing itself out of the wall they were stacked in.

Detail pass, sculpted from scratch:
- Pose: hunched forward on a fist the size of a man, the other arm thrown up with its claw open; the trailing leg is still
  half in the heap of bones that pours out of the burst wall.
- Body: every limb is a thick sheaf of thigh and shin bones round a core, each with its own knuckle ends, bound with rope at
  the wrists, thigh and shin. A beast's rib cage is packed with skulls that look out between the ribs; skulls make up the
  shoulders, the leading knee and the whole of the planted fist. A bare backbone with tall spines runs from the pelvis to the neck.
- Head: one great skull with ringed bull's horns, the jaw dropped open.
- Relics of those who tried before: a sword driven into its back, a shield split under its fist.
- Base: flagstones cracked round the fist, and an ossuary wall stacked as in the Paris catacombs, thigh-bone ends in courses
  with a row of skulls between them, in a broken stone frame.
In FDM the bones are thicker and fewer, and the ribs are closed by a deeper core.

Generic construct (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""

from detailkit import rustmodel

META = {"name": "Bone Golem", "diam": 50.0, "size": "L", "height": 36.4, "color": (196, 186, 160)}
TAGS = {"category": "monster", "race": "bone golem", "creature_type": "construct", "role": "brute",
        "weapons": ["fists", "claws"], "gear": [], "armor": "none",
        "features": ["bones", "skulls", "horns", "rib cage"],
        "pose": "tearing itself out of an ossuary wall, one fist planted, one claw raised"}
INFO = {}


def build():
    return rustmodel.build("bone_golem", INFO)  # dnd-models/src/models/bone_golem.rs


def measure_height(m):
    """Top of the skull above the base top (horns and the raised claw excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_golem.py",
#  "items": [
#   {"id": "detail:bone_golem", "name": "Bone Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.4, "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["tomb"],
#     "features": ["bones", "horns", "rib cage", "skulls"],
#     "pose": ["tearing itself out of an ossuary wall, one fist planted, one claw raised"],
#     "race": ["bone golem"],
#     "role": ["brute"],
#     "weapons": ["claws", "fists"]}}
#  ]}
# ///
