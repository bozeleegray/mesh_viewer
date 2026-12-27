"""Ahool, Large, 50 mm base: the giant bat cryptid of the Javan rainforest, a huge grey bat with a
monkey-like face, said to have a three-metre wingspan and to cry "ahOOOL" as it swoops over the
rivers. It hunches on a branch over a jungle river with its vast wings half spread, shrieking, a
fish it has just snatched from the water in one foot.

Body: a compact, ape-like trunk (`human.solve_pose`, `torso_ops`, short legs and the arms forming the
wing-bones) under a shaggy coat: rows of tapering locks down the chest, back and thighs, a ruff round the
neck and a ragged tuft on the crown.
- Wings: two great membrane wings on the Bone Devil's wing kit (`bone_devil._wing`: arm, three
  finger bones and membranes, untorn) rooted at the shoulders, with the thumb claws hooked forward.
- Head: oversized and monkey-like, thrown up in a shriek: scowling brows, big eyes, squashed nose, tall
  hollow ears and a dropped jaw with four fangs and a tongue.
- Feet: the right grips the branch; the left has let go of it to clutch a river carp, whose tail still
  trails in the splash it was snatched from (which also supports it in printing).

Base (earth): a gnarled jungle branch rising from a root flare at the rim, with a creeper wound round it
and leafy lianas looped beneath; a winding river with flow lines, rings round the splash and boulders on
its banks; arching ferns behind.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ahool", "diam": 50.0, "size": "L", "height": 30.0, "color": (96, 92, 90)}
TAGS = {"category": "monster", "race": "ahool", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["bat wings", "monkey face", "fangs", "claws", "fur", "fish"], "pose": "perched on a branch, wings spread, shrieking, clutching a fish"}
INFO = {}


def build():
    return rustmodel.build("ahool", INFO)  # dnd-models/src/models/ahool.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ahool.py",
#  "items": [
#   {"id": "detail:ahool", "name": "Ahool", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/ahool.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["jungle"],
#     "features": ["bat wings", "claws", "fangs", "fish", "fur", "monkey face"],
#     "pose": ["perched on a branch, wings spread, shrieking, clutching a fish"],
#     "race": ["ahool"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
