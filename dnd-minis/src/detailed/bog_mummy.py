"""Bog Mummy, Medium, 25 mm base: an ancient sacrifice preserved in the peat, risen waist-deep from a
black bog pool, its leathery, flattened, shrivelled body stained dark, a braided leather noose still knotted
round its neck, a pointed sheepskin cap on its head, reaching out with long, tanned fingers.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), shrunken and squeezed thin,
emerging from the bog slab at the hips. Skin: wrinkled leather (crisp folds as noise plus sagging creases),
ribs showing, shrunken muscles. Head: the kit face shrunken onto the skull: hollow cheeks, sunken closed
eyes, lips drawn back, a few strands of hair under the cap. Noose: a braided thong (a twisted pair of cords)
round the neck with a slip knot and a trailing end. Cap: a pointed sheepskin cap with a chin strap. Hands:
long fingers (`ghoul._hand`).

Base (earth): the bog: a dark peat-water slab with ripple rings, tussocks of sedge grass, a cut peat
bank and a bog-oak root.

Folklore undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bog Mummy", "diam": 25.0, "size": "M", "height": 18.0, "color": (92, 70, 50)}
TAGS = {"category": "monster", "race": "bog mummy", "creature_type": "undead", "role": "brute",
        "weapons": ["claws"], "gear": ["noose", "sheepskin cap"], "armor": "none",
        "features": ["leathery skin", "shrivelled", "ribs", "noose"], "pose": "rising from a bog, reaching"}
INFO = {}


def build():
    return rustmodel.build("bog_mummy", INFO)  # dnd-models/src/models/bog_mummy.rs


def measure_height(m):
    """Top of the head above the base top (cap point excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bog_mummy.py",
#  "items": [
#   {"id": "detail:bog_mummy", "name": "Bog Mummy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/bog_mummy.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["swamp"],
#     "features": ["leathery skin", "noose", "ribs", "shrivelled"],
#     "gear": ["noose", "sheepskin cap"],
#     "pose": ["rising from a bog, reaching"],
#     "race": ["bog mummy"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///
