"""Temple Scholar (#1755), aasimar, Medium NPC, 25 mm base: he reads aloud with a finger under the line; the line goes
on beneath the temple cat asleep on the other page, and he recites that part from memory rather than wake it.

- Pose: kneeling at the book stand, bent over the page, the left hand lifted with the prayer beads.
- Clothes: plain robe with a crossed collar, shaved head with a star on the forehead, reed pen behind the ear, a thin
  ring of light with short rays behind the head.
- Base: tiles with eight-pointed stars, folding stand with stars cut into its boards, a lamp hanging from a post,
  books with an inkwell, his slippers.

NPC of the Desert Temple (`village:desert_temple`). The SRD has no temple scholar; the base carries the Acolyte
stand-in named in the issue (HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Temple Scholar", "diam": 25.0, "size": "M", "height": 15.3, "color": (214, 188, 120)}
TAGS = {"category": "npc", "race": "aasimar", "creature_type": "humanoid", "role": "scholar", "armor": "none",
        "weapons": [],
        "gear": ["book", "book stand", "prayer beads", "reed pen", "hanging lamp", "inkwell"],
        "features": ["halo", "sleeping cat", "star tiles", "shaved head"],
        "pose": "kneeling, reading aloud from a book on a stand"}
INFO = {}


def build():
    return rustmodel.build("temple_scholar", INFO)  # dnd-models/src/models/temple_scholar.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/temple_scholar.py",
#  "items": [
#   {"id": "detail:temple_scholar", "name": "Temple Scholar", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 15.3, "hp": 9, "armor_class": 10, "challenge": 0.25, "stat_block": "Acolyte (SRD 5.1)", "engraved": "HP 9 (Acolyte)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "temple", "urban"],
#     "features": ["halo", "shaved head", "sleeping cat", "star tiles"],
#     "gear": ["book", "book stand", "hanging lamp", "inkwell", "prayer beads", "reed pen"],
#     "pose": ["kneeling, reading aloud from a book on a stand"],
#     "race": ["aasimar"],
#     "role": ["scholar"]}}
#  ]}
# ///
