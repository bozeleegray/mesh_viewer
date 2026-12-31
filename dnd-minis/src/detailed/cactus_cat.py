"""Cactus Cat (#2765), Medium, 25 mm base: the cat of American tall tales from the deserts of the Southwest, with thorns for fur, blades of
bone on its forelegs and a branched tail. It slashes a cactus, comes back some nights later when the sap has fermented, drinks it and
shrieks until morning.

- Cat: the party's last guest, slumped against the saguaro with its cheek on the ribs and one foreleg round it. Cross-eyed, one lid lower
  than the other, tongue out, a cactus flower behind its ear. It raises a cup hollowed out of a cactus, which runs over.
- Elf owl in its door in the saguaro above: brows down, bags under its eyes. It has not slept.
- Saguaro with ribs, tufts of spines, two arms and flowers. The sap runs from the lower of two cuts into a bowl and ferments there.
- Base: desert soil, an empty bowl on its side, a small barrel cactus in flower, stones.

FDM: thicker thorns, whiskers, petals and toes, fewer of them, fewer ribs, no bags under the owl's eyes.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side; the saguaro is at -X.
"""
from detailkit import rustmodel

META = {"name": "Cactus Cat", "diam": 25.0, "size": "M", "height": 13.6, "color": (112, 142, 88)}
TAGS = {"category": "monster", "race": "cactus cat", "creature_type": "monstrosity", "role": "cactus tapper", "armor": "none",
        "weapons": ["blades of bone", "thorns", "bite"], "gear": ["cup", "bowl"],
        "features": ["thorns for fur", "branched tail", "crossed eyes", "flower behind the ear", "saguaro", "sleepless owl"],
        "pose": "slumped against a saguaro, one foreleg round it, raising a cup"}
INFO = {}


def build():
    return rustmodel.build("cactus_cat", INFO)  # dnd-models/src/models/cactus_cat.rs


def measure_height(m):
    """Tip of the higher ear above the base top, without the saguaro."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cactus_cat.py",
#  "items": [
#   {"id": "detail:cactus_cat", "name": "Cactus Cat", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.6, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert"],
#     "features": ["branched tail", "crossed eyes", "flower behind the ear", "saguaro", "sleepless owl", "thorns for fur"],
#     "gear": ["bowl", "cup"],
#     "origin": ["american"],
#     "pose": ["slumped against a saguaro, one foreleg round it, raising a cup"],
#     "race": ["cactus cat"],
#     "role": ["cactus tapper"],
#     "weapons": ["bite", "blades of bone", "thorns"]}}
#  ]}
# ///
