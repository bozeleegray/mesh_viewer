"""Yeti, Large, 50 mm base: a hulking, shaggy beast of the high glaciers, rearing up on a snowdrift to roar,
one long arm flung up with its claws spread and the other dragging low, its whole body hung with long,
matted, frost-clotted white fur, on a wind-scoured snowfield with ice rocks and a half-buried shield.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), built ape-like: a massive
chest and shoulders, a short neck, a hunched back, very long arms, short heavy legs and broad flat feet.
Fur: long, layered locks combed down the body over a shaggy noise-textured coat. Each lock is cast
from inside a limb or the torso, follows the surface down and with the wind (re-projected onto the coat
so it lies in it), and is laid as a chain of soft, flat ellipsoids tapering to its tip; some tips carry
a clot of frost. The locks are densest on the back, shoulders, forearms and legs. Face: a bare, flat,
ape-like face with a heavy brow, deep-set small eyes, a broad flat nose and a wide roaring gape with big
fangs, incisors and a grooved tongue. Hands: broad, heavy paws (`_paw`): a thick palm, four short stout
fingers and a thumb, with thick hooked claws. Icicles hang from the fur of the elbows, forearm and chin.
Feet: broad, with stubby clawed toes.

Base (rocky): a snowfield, a snow sheet whose drifts are carved by the wind into sastrugi (sharp ridges
with scooped lee faces), a line of the yeti's footprints, a scoured ice patch with cracks, ice rocks, a
half-buried round shield (iron rim, boss, crossed bands, plank seams) and scattered bones.

Engraved HP 51 (SRD 5.1 Yeti).

Conventions: millimetres, Z up, the yeti faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yeti", "diam": 50.0, "size": "L", "height": 50.0, "color": (230, 232, 236)}
TAGS = {"category": "monster", "race": "yeti", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws", "chilling gaze"], "gear": [], "armor": "none",
        "features": ["shaggy fur", "fangs", "claws", "roaring"], "pose": "rearing roar, arm raised"}
INFO = {}


def build():
    return rustmodel.build("yeti", INFO)  # dnd-models/src/models/yeti.rs


def measure_height(m):
    """Crown of the head above the base top (raised arm excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yeti.py",
#  "items": [
#   {"id": "detail:yeti", "name": "Yeti", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/yeti.jpg", "hp": 51, "armor_class": 12, "challenge": 3.0, "stat_block": "Yeti (Monster Manual 2014)", "engraved": "HP 51",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["cold", "slashing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["claws", "fangs", "roaring", "shaggy fur"],
#     "immunity": ["cold"],
#     "pose": ["rearing roar, arm raised"],
#     "race": ["yeti"],
#     "role": ["brute"],
#     "weapons": ["chilling gaze", "claws"]}}
#  ]}
# ///
