"""Primeval Owlbear (#1152), 50 mm base: an old, hulking owlbear on all fours, both forepaws planted
on a toppled standing stone, the head thrust out low over it, glaring under a heavy brow.

It is a new sculpt, not the Owlbear (#73) scaled up: a quadruped with a long, low back, a towering
shoulder hump and bowed, heavy forelimbs. What marks it as primeval: a tall crest of blade feathers
running from the crown down the spine to the rump, longest over the hump; heavier ear tufts and beak;
and two broken spear shafts from old hunts still standing in its flank. The stone it has pushed over
is carved with a spiral and banded grooves and patched with moss; a horned beast skull lies beside it.

It reuses the Owlbear's head, paws, limbs and feather and fur passes.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Primeval Owlbear", "diam": 50.0, "size": "L", "height": 42.0, "color": (128, 112, 94)}
TAGS = {"category": "monster", "race": "owlbear", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fur", "feathers", "claws", "beak", "crest", "broken spears", "standing stone",
                     "skull"],
        "pose": "braced on all fours"}
INFO = {}


def build():
    return rustmodel.build("primeval_owlbear", INFO)  # dnd-models/src/models/primeval_owlbear.rs


def measure_height(m):
    """Crown of the head above the base top (crest and ear tufts excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/primeval_owlbear.py",
#  "items": [
#   {"id": "detail:primeval_owlbear", "name": "Primeval Owlbear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 42.0, "preview": "dnd-minis/previews/detail/primeval_owlbear.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["feywild", "forest", "hills", "jungle", "mountain"],
#     "features": ["beak", "broken spears", "claws", "crest", "feathers", "fur", "skull", "standing stone"],
#     "pose": ["braced on all fours"],
#     "race": ["owlbear"],
#     "role": ["monster"]}}
#  ]}
# ///
