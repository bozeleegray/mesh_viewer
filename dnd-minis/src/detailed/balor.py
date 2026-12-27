"""Balor, Large, 50 mm base: the tyrant king of the Fomorians in Irish mythology, a giant with one great eye
that wreaks destruction on whatever it looks upon. In the Cath Maige Tuired the eye is opened only on the
battlefield, its lid so heavy that it is lifted by a polished handle through the lid; Balor of the Evil Eye
keeps his tower on Tory Island and is slain at the Second Battle of Mag Tuired by his grandson Lugh, whose
sling-stone drives the eye out through the back of his head. Here the giant stands on the scorched shore,
his left fist hauling up the lid of the eye by its handle, a great spear grounded in his right hand.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to Large:
an upright, heavy-limbed giant with a deep chest and thick neck, bare arms with bronze bracers, a pleated
belted kilt to the knee, a heavy cloak hanging from the shoulders down the back, pinned at the chest with a
ring brooch, a twisted torc at the throat, and bare, broad feet.
- Head: long locks falling down the back, a long forked beard and moustache, a heavy brow ridge broken in the
  middle by the single great eye (eyeball, iris ring and pupil) under a thick, wrinkled upper lid raised by a
  bar handle on two posts; a broad nose and deep scowl lines.
- Left arm raised, the fist round the handle bar; right fist round the spear shaft, the butt on the rock.

Base (rocky): the shore of Tory Island scorched by the gaze, a blasted tree stump with its broken branches,
cracks running out in front of him, a warrior's round shield dropped on the ground, and loose stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Balor", "diam": 50.0, "size": "L", "height": 46.0, "color": (104, 92, 80)}
TAGS = {"category": "monster", "race": "fomorian", "creature_type": "giant", "role": "tyrant king",
        "weapons": ["spear", "evil eye"], "gear": ["cloak", "torc", "bracers", "kilt"], "armor": "none",
        "features": ["one great eye", "eyelid handle", "forked beard", "long hair", "scorched ground",
                     "blasted tree stump", "dropped shield"],
        "pose": "standing, hauling up the lid of the eye by its handle, spear grounded"}
INFO = {}


def build():
    return rustmodel.build("balor", INFO)  # dnd-models/src/models/balor.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/balor.py",
#  "items": [
#   {"id": "detail:balor", "name": "Balor", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["coast", "hills", "mountain"],
#     "features": ["blasted tree stump", "dropped shield", "eyelid handle", "forked beard", "long hair", "one great eye", "scorched ground"],
#     "gear": ["bracers", "cloak", "kilt", "torc"],
#     "origin": ["irish"],
#     "pose": ["standing, hauling up the lid of the eye by its handle, spear grounded"],
#     "race": ["fomorian"],
#     "role": ["tyrant king"],
#     "weapons": ["evil eye", "spear"]}}
#  ]}
# ///
