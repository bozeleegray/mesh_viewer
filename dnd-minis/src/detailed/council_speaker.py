"""Council Speaker (#1765), half-elf, Medium NPC, 25 mm base: she strikes her staff on the root and opens the meeting;
the frog in the speaker's chair beside her will not yield the floor.

- Pose: one foot on the root, the staff planted, the open hand raised, speaking.
- Clothes: twig circlet, long robe, mantle with an embroidered vine and a hem of leaves, scroll tube; a bell hangs in
  the ring of the staff.
- Base: the chair carved from a stump with the croaking frog on its seat, roots, mushrooms, fallen leaves.

NPC of the Council Hall (`village:forest_council_hall`). The SRD has no council speaker; the base carries the Noble
stand-in named in the issue (HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Council Speaker", "diam": 25.0, "size": "M", "height": 23.3, "color": (74, 110, 96)}
TAGS = {"category": "npc", "race": "half-elf", "creature_type": "humanoid", "role": "speaker", "armor": "none",
        "weapons": ["staff"],
        "gear": ["scroll tube", "staff bell"],
        "features": ["croaking frog", "stump chair", "twig circlet", "leaf-hemmed mantle", "mushrooms"],
        "pose": "striking a staff on a root, one open hand raised"}
INFO = {}


def build():
    return rustmodel.build("council_speaker", INFO)  # dnd-models/src/models/council_speaker.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/council_speaker.py",
#  "items": [
#   {"id": "detail:council_speaker", "name": "Council Speaker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.3, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["forest"],
#     "features": ["croaking frog", "leaf-hemmed mantle", "mushrooms", "stump chair", "twig circlet"],
#     "gear": ["scroll tube", "staff bell"],
#     "pose": ["striking a staff on a root, one open hand raised"],
#     "race": ["half-elf"],
#     "role": ["speaker"],
#     "weapons": ["staff"]}}
#  ]}
# ///
