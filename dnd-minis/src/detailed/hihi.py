"""Hihi, Medium, 25 mm base: the giant baboon of Japanese folklore, an ancient monkey grown huge and shaggy with age,
strong enough to carry off people, which laughs with its upper lip flipped up over its eyes and demands maiden
sacrifices from villages until a hero and his dog slay it. It crouches on a mountain shrine's stone steps beside a
toppled offering box, huge and shaggy, mid-laugh with its upper lip rolled back over its face, one great hand
clutching the shrine's torn shimenawa rope and paper streamers.

Built directly as one signed-distance field in the 25 mm frame: a flight of four mossy stone steps cut into a rocky
bank, each tread laid from two or three dressed blocks, rising to a landing with a hokora shrine (a stone plinth,
a body with pillars and lattice doors, a steep gable roof with crossed chigi at both ends and katsuogi logs on the
ridge, a suzu bell under the eave on a twisted bell rope) and a stone lantern beside the foot of the steps; the
hihi: a hulking, hunched ape body crouched on the steps (haunches on the third step, feet gripping the edge of the
first), in a shaggy coat of five layered rows of fur locks and a long mane, long muscled arms (deltoid, biceps,
knobbly elbows, forearm bulges, fur hanging from them) with big knuckled hands (one knuckle-walking on the step,
one raised fist gripping the torn rope); a long baboon muzzle with a nose pad, the upper lip flipped up and back
over the eyes in a fat rolled fold, the upper gums bared with a U of teeth and long fangs, the jaw dropped open
with lower teeth and a tongue; a toppled offering box spilling coins.

Base (rocky): a mountain shrine.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hihi", "diam": 25.0, "size": "M", "height": 15.0, "color": (120, 80, 50)}
TAGS = {"category": "monster", "race": "hihi", "creature_type": "monstrosity", "role": "giant baboon",
        "weapons": [], "gear": ["shimenawa rope", "shide streamers"], "armor": "none",
        "features": ["giant baboon", "shaggy mane", "layered shaggy coat", "flipped lip laugh", "long muzzle",
                     "bared teeth and fangs", "knuckled hands", "stone steps", "moss", "stone lantern",
                     "hokora shrine with chigi", "bell rope", "offering box"],
        "pose": "crouched on shrine steps, laughing"}
INFO = {}


def build():
    return rustmodel.build("hihi", INFO)  # dnd-models/src/models/hihi.rs


def measure_height(m):
    """Top of its head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hihi.py",
#  "items": [
#   {"id": "detail:hihi", "name": "Hihi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/hihi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "temple"],
#     "features": ["bared teeth and fangs", "bell rope", "flipped lip laugh", "giant baboon", "hokora shrine with chigi", "knuckled hands", "layered shaggy coat", "long muzzle", "moss", "offering box", "shaggy mane", "stone lantern", "stone steps"],
#     "gear": ["shide streamers", "shimenawa rope"],
#     "origin": ["japanese"],
#     "pose": ["crouched on shrine steps, laughing"],
#     "race": ["hihi"],
#     "role": ["giant baboon"]}}
#  ]}
# ///
