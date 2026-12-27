"""Grendel, Large, 50 mm base: the man-eating monster of the Old English poem Beowulf, the Anglo-Saxon epic of
Britannic legend, a descendant of Cain who stalks out of the fens and misty moors by night to raid Heorot, the
mead-hall of King Hrothgar of the Danes, and carry off his thanes, until the hero Beowulf tears off his arm.
No blade can bite him; his hand ends in nails like steel, and from his eyes shines an unlovely light like
flame. He is shown inside the hall, lurching forward across the floorboards, one clawed hand reaching for
the next sleeper, the other dragging a mead bench he has wrenched aside by its end.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to Large:
a hulking, stooped man-shape, broader and heavier than the Troll, with a deep chest, massive shoulders and
a hunched upper back, long heavy arms and thick legs with sinew. A shaggy, matted pelt grows in hanging
locks over the shoulders, back, upper arms, forearms, hips and thighs; the chest, belly, hands and face
are bare hide.
- Head: low and thrust forward, a heavy overhanging brow, deep sockets with big domed eyes (for the flame
  light), a broad flat nose, a wide gaping mouth with uneven fangs and a tongue, small flat ears, and a
  matted mane down the back of the neck.
- Hands: long-fingered and knuckled with long hooked nails (`ghoul._hand`, scaled up); the left reaches
  forward, fingers spread; the right is clenched round the end of the bench seat. Feet: splayed and clawed.

Base: the plank floor of Heorot, boards with seams, nail heads and wear; the dragged mead bench, its far
end still on the floor; a thane's round shield with a boss, dropped flat; a sword that could not bite him;
a drinking horn spilled on the boards.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Grendel", "diam": 50.0, "size": "L", "height": 44.0, "color": (96, 88, 74)}
TAGS = {"category": "monster", "race": "grendel", "creature_type": "giant", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["shaggy pelt", "steel-like nails", "glowing eyes", "fangs", "hunched back",
                     "mead hall", "mead bench", "dropped shield", "sword"],
        "pose": "lurching forward, one claw reaching, dragging a mead bench"}
INFO = {}


def build():
    return rustmodel.build("grendel", INFO)  # dnd-models/src/models/grendel.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grendel.py",
#  "items": [
#   {"id": "detail:grendel", "name": "Grendel", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/grendel.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["grassland", "swamp", "urban"],
#     "features": ["dropped shield", "fangs", "glowing eyes", "hunched back", "mead bench", "mead hall", "shaggy pelt", "steel-like nails", "sword"],
#     "origin": ["britannic"],
#     "pose": ["lurching forward, one claw reaching, dragging a mead bench"],
#     "race": ["grendel"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
