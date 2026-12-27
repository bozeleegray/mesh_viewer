"""Kubikajiri, Medium, 25 mm base: the head-gnawer of Japanese folklore, a yokai said to be the restless ghost of one
buried without a head, which roams graveyards at night digging up the dead in search of its own head and gnawing on
the skulls it finds. A gaunt, hunched figure in a torn white burial kimono crouches on a dug-up grave mound
beside a toppled gravestone, an inscribed grave marker and sotoba planks, a skull clutched to its mouth in long bony
fingers, its eyes wild under lank, tangled hair.

Built directly as one signed-distance field in the 25 mm frame: a dug-up grave mound with spilled earth and a hole;
the kubikajiri: a gaunt crouching figure with a bony spine and ribs, long thin arms with long fingers holding a
skull to its mouth, knobbly knees and long feet; a torn burial kimono (katabira) thickened over the back and the
left shoulder and sleeve, slipped off the right shoulder, falling behind the haunches to a hem torn into tongues;
the head thrust forward, pitched down and rolled to its right so the hollow-cheeked face with wild eyes and a gaping
mouth shows above the skull whose crown it gnaws; lank, tangled strands of hair parted on the crown and hanging
straight down; a toppled stone gravestone, a grave marker (haka) behind the dug hole with a carved inscription
(山田之墓), leaning sotoba planks, a stone toro lantern (base, ringed pole, platform, firebox with fire windows,
roof with upturned corners, jewel) and scattered bones.

Base (rocky): a night graveyard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kubikajiri", "diam": 25.0, "size": "M", "height": 13.0, "color": (190, 185, 170)}
TAGS = {"category": "monster", "race": "kubikajiri", "creature_type": "undead", "role": "graveyard ghoul",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["gaunt ghoul", "torn burial kimono", "lank tangled hair", "gnawing a skull", "graveyard", "inscribed grave marker", "stone lantern"],
        "pose": "crouched on a dug-up grave gnawing a skull"}
INFO = {}


def build():
    return rustmodel.build("kubikajiri", INFO)  # dnd-models/src/models/kubikajiri.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kubikajiri.py",
#  "items": [
#   {"id": "detail:kubikajiri", "name": "Kubikajiri", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/kubikajiri.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["gaunt ghoul", "gnawing a skull", "graveyard", "inscribed grave marker", "lank tangled hair", "stone lantern", "torn burial kimono"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a dug-up grave gnawing a skull"],
#     "race": ["kubikajiri"],
#     "role": ["graveyard ghoul"]}}
#  ]}
# ///
